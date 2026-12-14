//! The judge of the bench: Claude Code given the pictures of the work and the brief of the
//! request, which answers a mark out of 10 and why, in JSON. It runs as the threads do, with no
//! tool at all, none of the player's settings, and its system prompt alone.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use base64::Engine;
use serde::Serialize;
use serde_json::{json, Value};

use super::Options;

/// What the judge is told it is.
const JUDGE: &str = "You judge the work of a builder in a voxel game like Minecraft. You are \
    given pictures drawn by a simple renderer (each block one flat colour, its faces shaded, no \
    texture): first from above, then from two opposite corners up high. Compare what you see \
    with the brief: the shape, the size, the materials, the parts asked for (doors, windows, \
    roof, light...), whether it stands on the ground, and how good it looks for a player. \
    Answer with one JSON object and nothing else: {\"score\": a number from 0 (nothing of the \
    brief) to 10 (all of it, and beautiful), \"reason\": one or two sentences, \"faults\": the \
    faults you see, as short strings}.";

/// What the judge said.
#[derive(Debug, Clone, Serialize, Default, PartialEq)]
pub struct Verdict {
    pub score: f32,
    pub reason: String,
    pub faults: Vec<String>,
    /// What the judge cost.
    pub tokens: u64,
    pub cost_usd: f64,
}

/// Has the judge look at `pictures` (named JPEGs) of the work asked by `prompt`, as `brief`
/// says it should be.
pub fn judge(
    options: &Options,
    prompt: &str,
    brief: &str,
    pictures: &[(&str, Vec<u8>)],
) -> Result<Verdict, String> {
    let program = options
        .program
        .clone()
        .unwrap_or_else(super::super::claude::find_claude);
    let mut arguments: Vec<String> = [
        "--print",
        "--input-format",
        "stream-json",
        "--output-format",
        "stream-json",
        "--verbose",
        "--restricted",
        "--tools",
        "",
        "--strict-mcp-config",
        "--disable-slash-commands",
        "--system-prompt",
        JUDGE,
    ]
    .map(String::from)
    .to_vec();
    if let Some(model) = &options.judge_model {
        arguments.extend(["--model".into(), model.clone()]);
    }
    let dir = options.out.join(".judge");
    std::fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    let mut child = Command::new(&program)
        .args(&arguments)
        .current_dir(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| format!("{}: {err}", program.display()))?;
    let mut content: Vec<Value> = pictures
        .iter()
        .flat_map(|(name, jpeg)| {
            let data = base64::engine::general_purpose::STANDARD.encode(jpeg);
            [
                json!({ "type": "text", "text": format!("Picture: {name}") }),
                json!({
                    "type": "image",
                    "source": { "type": "base64", "media_type": "image/jpeg", "data": data },
                }),
            ]
        })
        .collect();
    content.push(json!({
        "type": "text",
        "text": format!("The player asked: {prompt}\nThe brief: {brief}\nYour JSON verdict:"),
    }));
    let message = json!({ "type": "user", "message": { "role": "user", "content": content } });
    if let Some(mut input) = child.stdin.take() {
        writeln!(input, "{message}").map_err(|err| err.to_string())?;
        // dropped: no more messages, it ends after its answer
    }
    let stdout = child.stdout.take().ok_or("no output")?;
    let mut result = None;
    for line in BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if message["type"] == "result" {
            result = Some(message);
        }
    }
    let output = child.wait_with_output().map_err(|err| err.to_string())?;
    let Some(result) = result else {
        let errors = String::from_utf8_lossy(&output.stderr);
        return Err(format!("no result: {}", errors.trim()));
    };
    if result["is_error"] == true {
        return Err(format!("{}", result["result"]));
    }
    let usage = super::super::claude::Usage::of(&result);
    let mut verdict = read_verdict(result["result"].as_str().unwrap_or_default())?;
    verdict.tokens = usage.input + usage.cache_read + usage.cache_write + usage.output;
    verdict.cost_usd = usage.cost_usd;
    Ok(verdict)
}

/// The verdict in `text`: its first JSON object, which may come inside a fence of code.
pub fn read_verdict(text: &str) -> Result<Verdict, String> {
    let start = text
        .find('{')
        .ok_or_else(|| format!("no JSON in {text:?}"))?;
    let end = text
        .rfind('}')
        .ok_or_else(|| format!("no JSON in {text:?}"))?;
    let value: Value =
        serde_json::from_str(&text[start..=end]).map_err(|err| format!("{err}: {text:?}"))?;
    let score = value["score"]
        .as_f64()
        .ok_or_else(|| format!("no score in {text:?}"))?;
    let faults = value["faults"].as_array().into_iter().flatten();
    Ok(Verdict {
        score: score as f32,
        reason: value["reason"].as_str().unwrap_or_default().to_string(),
        faults: faults.filter_map(Value::as_str).map(String::from).collect(),
        ..Default::default()
    })
}
