use std::path::{Path, PathBuf};

use shared::world::{BlockId, ItemId};

use super::judge::read_verdict;
use super::*;

/// The bug caught: a request of the bench checks a block or an item the game does not have, and
/// can never be reached.
#[test]
fn every_check_of_the_bench_names_blocks_and_items_of_the_game() {
    let cases = cases().expect("cases.ron reads");
    let blocks: Vec<&str> = BlockId::all().filter_map(BlockId::name).collect();
    let items: Vec<String> = ItemId::all().map(|item| item.name()).collect();
    let mut ids = Vec::new();
    for case in &cases {
        assert!(!ids.contains(&&case.id), "{} twice", case.id);
        ids.push(&case.id);
        assert!(!case.checks.is_empty(), "{}: no check", case.id);
        for check in &case.checks {
            match check {
                Check::Laid { block, .. } => assert!(
                    blocks.iter().any(|name| name.contains(block.as_str())),
                    "{}: no block holds {block}",
                    case.id
                ),
                Check::Holds { item, .. } => {
                    assert!(items.contains(item), "{}: no item {item}", case.id)
                }
                Check::HoldsLike { text, .. } => assert!(
                    items.iter().any(|name| name.contains(text.as_str())),
                    "{}: no item holds {text}",
                    case.id
                ),
                _ => {}
            }
        }
    }
    // a tag picks its requests, an id its own
    let smoke = pick(cases.clone(), &["smoke".to_string()]);
    assert!(!smoke.is_empty() && smoke.len() < cases.len());
    let first = ids[0].to_string();
    let one = pick(cases, &[first]);
    assert_eq!(one.len(), 1);
}

#[test]
fn the_verdict_of_the_judge_is_read_from_its_json_even_in_a_fence() {
    let verdict = read_verdict(
        "Here:\n```json\n{\"score\": 6.5, \"reason\": \"ok\", \"faults\": [\"no door\"]}\n```",
    )
    .unwrap();
    assert_eq!((verdict.score, verdict.faults.len()), (6.5, 1));
    assert!(read_verdict("no idea").is_err());
    assert!(read_verdict("{\"reason\": \"no score\"}").is_err());
}

/// A stand-in for `claude` in `dir`: in a thread (with `--mcp-config`), each message has it call
/// the bridge's `command` with a `/fill` of planks beside the player, over curl as Claude Code
/// would, and end with its tokens; without, it is the judge, and gives its mark in a fence.
/// Its JSON goes out through `printf '%s'`: the `echo` of dash, `/bin/sh` on the CI's
/// Ubuntu, turns the `\n` of the fence into line breaks, and the judge read no result.
fn building_claude(dir: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let script = dir.join("claude");
    let text = r#"#!/bin/sh
config=""
while [ $# -gt 0 ]; do
  case $1 in --mcp-config) config=$2 ;; esac
  shift
done
if [ -z "$config" ]; then
  cat > /dev/null
  printf '%s\n' '{"type":"result","is_error":false,"result":"```json\n{\"score\": 7, \"reason\": \"a box of planks\", \"faults\": [\"no roof\"]}\n```","total_cost_usd":0.001,"usage":{"input_tokens":5,"output_tokens":20}}'
  exit 0
fi
url=$(sed -e 's/.*"url":"\([^"]*\)".*/\1/' "$config")
token=$(sed -e 's/.*Bearer \([0-9a-f]*\).*/\1/' "$config")
while IFS= read -r line; do
  echo '{"type":"system","subtype":"init","session_id":"s-1"}'
  printf '%s\n' "$line" | sed 's/^{/{"isReplay":true,/'
  echo '{"type":"assistant","message":{"content":[{"type":"tool_use","name":"mcp__rustcraft__command","input":{"line":"/fill ~2 ~ ~2 ~6 ~4 ~6 oak_planks"}}]}}'
  curl -s "$url" -H "Authorization: Bearer $token" -H 'Content-Type: application/json' \
    -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"command","arguments":{"line":"/fill ~2 ~ ~2 ~6 ~4 ~6 oak_planks"}}}' > /dev/null
  echo '{"type":"user","message":{"content":[{"type":"tool_result","content":"filled"}]}}'
  echo '{"type":"assistant","message":{"content":[{"type":"text","text":"Built."}]}}'
  echo '{"type":"result","is_error":false,"duration_ms":10,"num_turns":2,"result":"Built.","total_cost_usd":0.002,"usage":{"input_tokens":10,"output_tokens":30}}'
done
"#;
    std::fs::write(&script, text).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    script
}

/// The bug caught: the bench lost what a run did: its checks read nothing of the world, the
/// judge was not asked or not read, the tokens of the threads or the report went missing.
#[test]
fn a_request_of_the_bench_is_checked_on_the_world_judged_and_reported() {
    let dir = tempfile::tempdir().unwrap();
    let options = Options {
        program: Some(building_claude(dir.path())),
        models: Models::default(),
        judge_model: None,
        judge: true,
        inspection: false,
        inspect_from: None,
        direct_cells: None,
        speed: 0.0,
        land: Land::Flat,
        out: dir.path().join("out"),
        assets: Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets"),
    };
    let case = Case {
        id: "box".into(),
        tags: Vec::new(),
        prompt: "a box of planks beside me".into(),
        brief: Some("a box of planks".into()),
        mode: Mode::Creative,
        time: TimeOfDay::Noon,
        start: Start::Dry,
        seed: None,
        checks: vec![
            Check::Laid {
                block: "planks".into(),
                min: 20,
            },
            Check::Answered,
            // never true: the score tells the share of the checks held
            Check::Unchanged,
        ],
        minutes: 2.0,
        ticks: 0,
        until_checks: false,
    };
    let case_prompt = case.prompt.clone();
    let outcomes = run(&[case], &options);
    let outcome = &outcomes[0];
    assert!(outcome.error.is_none(), "{outcome:?}");
    let held: Vec<bool> = outcome.checks.iter().map(|checked| checked.ok).collect();
    assert_eq!(held, [true, true, false], "{outcome:?}");
    assert!(!outcome.reached);
    let verdict = outcome.judge.as_ref().expect("the judge looked");
    assert!(verdict.score > 0.0 && !verdict.faults.is_empty());
    // a part of the checks and the judge's mark
    assert!(
        outcome.score > 0.0 && outcome.score < 100.0,
        "{}",
        outcome.score
    );
    assert!(outcome.tokens > 0 && outcome.calls > 0, "{outcome:?}");
    let out = &options.out;
    for file in [
        "report.json",
        "report.md",
        "box/top.jpg",
        "box/south-east.jpg",
        "box/trace.jsonl",
    ] {
        assert!(out.join(file).exists(), "{file}");
    }
    // the bench writes the session of the black box the game writes, closed, with its request
    let session = outcome
        .session
        .as_ref()
        .expect("a session of the black box");
    let head: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(session.join("session.json")).unwrap())
            .unwrap();
    assert!(
        head["ended_at"].is_string(),
        "the session is closed: {head}"
    );
    let request = session.join("requests/0001/request.json");
    let request: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(request).unwrap()).unwrap();
    assert_eq!(request["message"], case_prompt);
    let report: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    assert_eq!(report["cases"][0]["id"], "box");
    // the judge costs too, beside the threads, and the total holds both
    let totals = &report["totals"];
    let (threads, judge) = (
        totals["cost_usd"].as_f64().unwrap(),
        totals["judge_cost_usd"].as_f64().unwrap(),
    );
    assert!(threads > 0.0 && judge > 0.0, "{totals}");
    assert_eq!(judge, verdict.cost_usd);
    let total = totals["total_cost_usd"].as_f64().unwrap();
    assert!((total - (threads + judge)).abs() < 1e-9, "{totals}");
}

/// The bugs caught: the model given to a part went to another, a part the bench does not know
/// was taken silently, or the model of every part was lost for those not named.
#[test]
fn each_part_of_the_bench_gets_the_model_named_for_it_and_the_others_the_common_one() {
    let models = models_of(Some("sonnet".into()), Some("claude=opus,inspector=haiku")).unwrap();
    assert_eq!(models.claude.as_deref(), Some("opus"));
    assert_eq!(models.agents.as_deref(), Some("sonnet"));
    assert_eq!(models.inspector.as_deref(), Some("haiku"));
    let none = models_of(None, Some("agents=haiku")).unwrap();
    assert_eq!((none.claude, none.inspector), (None, None));
    assert_eq!(models_of(None, None).unwrap(), Models::default());
    for wrong in ["judge=haiku", "agents", "agents="] {
        assert!(models_of(None, Some(wrong)).is_err(), "{wrong}");
    }
    // and the settings of the world of a request carry them
    let dir = tempfile::tempdir().unwrap();
    let options = Options {
        program: Some(building_claude(dir.path())),
        models: models.clone(),
        judge_model: None,
        judge: false,
        inspection: false,
        inspect_from: Some(7),
        direct_cells: Some(0),
        speed: 0.0,
        land: Land::Flat,
        out: dir.path().join("out"),
        assets: Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets"),
    };
    let case = Case {
        id: "ask".into(),
        tags: Vec::new(),
        prompt: "what time is it".into(),
        brief: None,
        mode: Mode::Creative,
        time: TimeOfDay::Noon,
        start: Start::Dry,
        seed: None,
        checks: vec![Check::Answered],
        minutes: 1.0,
        ticks: 0,
        until_checks: false,
    };
    run(&[case], &options);
    let settings = options.out.join("ask/game").join(crate::agent::AGENT_DIR);
    let settings = Settings::load(&settings);
    assert_eq!(settings.models, models);
    assert_eq!((settings.inspect_from, settings.direct_cells), (7, 0));
}

/// The bug caught: the requests of survival started on a sandy islet out at sea, with no tree
/// within a hundred blocks, so that they measured a crossing of the sea and the Drowners rather
/// than the play. A request that starts in the woods stands on dry ground, a tree in sight, in
/// the world of the seed of the bench.
#[test]
fn a_request_started_in_the_woods_stands_on_dry_ground_with_a_tree_in_sight() {
    let case = Case {
        start: Start::Woods,
        mode: Mode::Survival,
        ..cases()
            .expect("cases.ron reads")
            .into_iter()
            .next()
            .expect("a case")
    };
    let options = Options {
        program: None,
        models: Models::default(),
        judge_model: None,
        judge: false,
        inspection: false,
        inspect_from: None,
        direct_cells: None,
        speed: 0.0,
        land: Land::Generated,
        out: PathBuf::new(),
        assets: PathBuf::new(),
    };
    let (world_map, _) = world(&case, &options);
    let player = &world_map.players[&HOST];
    let feet = (player.position - bevy::math::Vec3::Y * PLAYER_HEIGHT / 2.0)
        .floor()
        .as_ivec3();
    let ground = world_map
        .chunks
        .get_block(feet - IVec3::Y)
        .map(|block| block.id);
    assert!(
        ground
            .is_some_and(|block| block.get_visibility() == shared::world::BlockTransparency::Solid),
        "stands on {ground:?} at {feet}"
    );
    let sight = crate::agent::brain::skills::SIGHT;
    let tree = crate::agent::brain::skills::seen_blocks(&world_map.chunks, feet, sight, |block| {
        crate::agent::brain::horizon::of_tree(block)
    });
    assert!(!tree.is_empty(), "no tree in sight of {feet}");
}

/// The bug caught: a case made from a game (`just claude-run <N> --case`) played in the world of
/// the bench rather than in that of the game, or from another place: the player stands where it
/// stood, in the world of its seed.
#[test]
fn a_case_from_a_game_starts_where_its_player_stood_in_the_world_of_its_seed() {
    let at = IVec3::new(388, 78, 268);
    let case = Case {
        start: Start::At(at.x, at.y, at.z),
        seed: Some(2_640_073_401),
        mode: Mode::Survival,
        time: TimeOfDay::Tick(13_747),
        ..cases()
            .expect("cases.ron reads")
            .into_iter()
            .next()
            .expect("a case")
    };
    let options = Options {
        program: None,
        models: Models::default(),
        judge_model: None,
        judge: false,
        inspection: false,
        inspect_from: None,
        direct_cells: None,
        speed: 0.0,
        land: Land::Generated,
        out: PathBuf::new(),
        assets: PathBuf::new(),
    };
    let (world_map, generator) = world(&case, &options);
    let player = &world_map.players[&HOST];
    let feet = (player.position - bevy::math::Vec3::Y * PLAYER_HEIGHT / 2.0)
        .floor()
        .as_ivec3();
    assert_eq!(feet, at);
    let seed = case.seed.unwrap();
    let column = |generator: &WorldGenerator| generator.terrain().column_shape(at.x, at.z).height;
    assert_eq!(
        generator.map(|generator| column(&generator)),
        Some(column(&WorldGenerator::new(seed))),
        "not the world of the seed of the case"
    );
    assert_eq!(case.time.tick(), 13_747);
}
