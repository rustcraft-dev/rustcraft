//! The traces of the threads of `/claude`: what each costs (the tokens and the money of its
//! answers, as Claude Code counts them in its `result` lines, each answer's own: an end line has
//! its cost in `cost_usd` and the total its process told in `total_cost_usd`), the time each tool of the bridge
//! takes to answer it, and its failures. The game is told them as they change
//! (`ClaudeNews::Trace`, shown under the title of a thread), and they are written as they come
//! to a file per session of the threads, `<game folder>/agent/traces/<date>.jsonl`: one JSON
//! object per line, a call, an answer, the end of an answer, a failure, a stop, and the summary
//! of each thread when the threads stop (`tools/dev/claude_traces.py` sums it up).

use std::collections::{BTreeMap, VecDeque};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde_json::{json, Value};
use shared::claude::{ThreadTrace, ToolTrace, TRACE_TOOLS};

use super::claude::{call_detail, Event, Usage};
use super::roles::Role;

/// The folder of the traces, in that of the bridge.
pub const TRACES_DIR: &str = "traces";

/// What a thread has cost so far.
#[derive(Debug, Default)]
pub struct Trace {
    total: ThreadTrace,
    tools: BTreeMap<String, ToolTrace>,
    /// The calls not answered yet, the oldest first, with when they were made: Claude Code
    /// answers them in the order of the calls.
    open: VecDeque<(String, Instant)>,
    /// What the calls of the API of the answer under way used so far, by call: what a stop
    /// costs, whose answer tells no cost.
    under_way: BTreeMap<String, Usage>,
}

impl Trace {
    /// Takes `event` of the thread, which came at `now`: the line of the file it makes, if any.
    pub fn take(&mut self, event: &Event, now: Instant) -> Option<Value> {
        Some(match event {
            Event::Called { tool, input } => {
                self.open.push_back((tool.clone(), now));
                let entry = self.tool(tool);
                entry.calls += 1;
                json!({ "event": "call", "tool": tool, "detail": call_detail(tool, input) })
            }
            Event::Answered { ok, text } => {
                let (tool, since) = self.open.pop_front()?;
                let ms = now.saturating_duration_since(since).as_millis() as u64;
                let entry = self.tool(&tool);
                entry.ms += ms;
                entry.longest_ms = entry.longest_ms.max(ms);
                if !ok {
                    entry.refused += 1;
                }
                let mut line = json!({ "event": "answer", "tool": tool, "ok": ok, "ms": ms });
                if !ok {
                    line["why"] = json!(super::claude::answer_detail(text));
                }
                line
            }
            Event::Spent { message, usage } => {
                self.under_way.insert(message.clone(), *usage);
                return None;
            }
            Event::Ended {
                ms, turns, usage, ..
            } => {
                self.under_way.clear();
                let total = &mut self.total;
                total.answers += 1;
                total.turns += turns;
                total.ms += ms;
                total.input_tokens += usage.input;
                total.cache_read_tokens += usage.cache_read;
                total.cache_write_tokens += usage.cache_write;
                total.output_tokens += usage.output;
                total.cost_usd += usage.cost_usd;
                // what a tool left open was given up
                self.open.clear();
                json!({
                    "event": "end",
                    "ms": ms,
                    "turns": turns,
                    "input_tokens": usage.input,
                    "cache_read_tokens": usage.cache_read,
                    "cache_write_tokens": usage.cache_write,
                    "output_tokens": usage.output,
                    "cost_usd": usage.cost_usd,
                    "total_cost_usd": usage.told.usd,
                })
            }
            Event::Failed(why) => {
                self.total.failures += 1;
                self.open.clear();
                self.under_way.clear();
                json!({ "event": "fail", "why": format!("{why:?}") })
            }
            Event::Session(_) | Event::Read(_) | Event::Text(_) | Event::Failing => return None,
        })
    }

    /// The thread was stopped: its open calls are not answered, and the answer under way, which
    /// Claude Code ends without telling its cost, costs its tokens at `rate` dollars a weighted
    /// token (`claude::weight`), if known: counted, and told estimated.
    pub fn stopped(&mut self, rate: Option<f64>) -> Value {
        self.open.clear();
        let mut line = json!({ "event": "stop" });
        let spent = std::mem::take(&mut self.under_way);
        if spent.is_empty() {
            return line;
        }
        let total = &mut self.total;
        let mut weight = 0.0;
        for usage in spent.values() {
            total.input_tokens += usage.input;
            total.cache_read_tokens += usage.cache_read;
            total.cache_write_tokens += usage.cache_write;
            total.output_tokens += usage.output;
            weight += usage.weight();
        }
        let tokens = |of: fn(&Usage) -> u64| spent.values().map(of).sum::<u64>();
        line["input_tokens"] = json!(tokens(|usage| usage.input));
        line["cache_read_tokens"] = json!(tokens(|usage| usage.cache_read));
        line["cache_write_tokens"] = json!(tokens(|usage| usage.cache_write));
        line["output_tokens"] = json!(tokens(|usage| usage.output));
        if let Some(rate) = rate {
            let cost = weight * rate;
            total.cost_usd += cost;
            line["cost_usd"] = json!(cost);
            line["estimated"] = json!(true);
        }
        line
    }

    /// What its answers cost a weighted token (`claude::weight`), once one told its cost: the
    /// cost of all the threads over their weight.
    pub fn rate<'a>(traces: impl IntoIterator<Item = &'a Trace>) -> Option<f64> {
        let (mut cost, mut weight) = (0.0, 0.0);
        for trace in traces {
            let total = &trace.total;
            cost += total.cost_usd;
            weight += super::claude::weight(
                total.input_tokens,
                total.cache_read_tokens,
                total.cache_write_tokens,
                total.output_tokens,
            );
        }
        (cost > 0.0 && weight > 0.0).then_some(cost / weight)
    }

    /// The calls not answered yet, the oldest first, with when they were made.
    pub fn open_calls(&self) -> VecDeque<(String, Instant)> {
        self.open.clone()
    }

    fn tool(&mut self, tool: &str) -> &mut ToolTrace {
        self.tools
            .entry(tool.to_string())
            .or_insert_with(|| ToolTrace {
                tool: tool.to_string(),
                ..Default::default()
            })
    }

    /// What it has cost, its tools the longest in time first.
    pub fn view(&self) -> ThreadTrace {
        let mut tools: Vec<ToolTrace> = self.tools.values().cloned().collect();
        tools.sort_by(|a, b| b.ms.cmp(&a.ms).then(b.calls.cmp(&a.calls)));
        tools.truncate(TRACE_TOOLS);
        ThreadTrace {
            tools,
            ..self.total.clone()
        }
    }
}

/// How a role is named in the file.
pub fn role_name(role: Role) -> &'static str {
    match role {
        Role::Claude => "claude",
        Role::Agent => "agent",
        Role::Inspector => "inspector",
    }
}

/// The file of the traces of a session of the threads, created at its first line.
pub struct TraceLog {
    path: PathBuf,
    file: Option<BufWriter<File>>,
    start: Instant,
    /// The file could not be written: told once in the log.
    broken: bool,
}

impl TraceLog {
    /// The file of a session that starts now, in the folder `dir` of the bridge.
    pub fn new(dir: &Path) -> Self {
        let stamp = super::memory::stamp(shared::utils::unix_time_ms());
        let name: String = stamp
            .trim_end_matches(" UTC")
            .chars()
            .map(|c| if c.is_ascii_digit() { c } else { '-' })
            .collect();
        let mut path = dir.join(TRACES_DIR).join(format!("{name}.jsonl"));
        // two sessions in a minute
        let mut again = 1;
        while path.exists() {
            again += 1;
            path = dir.join(TRACES_DIR).join(format!("{name}-{again}.jsonl"));
        }
        Self {
            path,
            file: None,
            start: Instant::now(),
            broken: false,
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Writes `line` of the thread `thread` (`role`, `title`), with the time since the session
    /// started.
    pub fn write(&mut self, (thread, role, title): (u32, Role, &str), mut line: Value) {
        if self.broken {
            return;
        }
        line["at_ms"] = json!(self.start.elapsed().as_millis() as u64);
        line["thread"] = json!(thread);
        line["role"] = json!(role_name(role));
        line["title"] = json!(title);
        let written = self.open().and_then(|file| {
            writeln!(file, "{line}")?;
            file.flush()
        });
        if let Err(err) = written {
            bevy::log::warn!("The traces of Claude are not written: {err}");
            self.broken = true;
        }
    }

    fn open(&mut self) -> std::io::Result<&mut BufWriter<File>> {
        if self.file.is_none() {
            if let Some(dir) = self.path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            self.file = Some(BufWriter::new(File::create(&self.path)?));
        }
        Ok(self.file.as_mut().expect("opened above"))
    }
}

/// The line of the summary of a thread.
pub fn summary(trace: &ThreadTrace) -> Value {
    let mut line = serde_json::to_value(trace).unwrap_or_default();
    line["event"] = json!("summary");
    line
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::super::claude::{Failure, Usage};
    use super::*;

    fn called(tool: &str) -> Event {
        Event::Called {
            tool: tool.into(),
            input: json!({}),
        }
    }

    fn answered(ok: bool) -> Event {
        Event::Answered {
            ok,
            text: "{}".into(),
        }
    }

    #[test]
    fn each_tool_is_timed_from_its_call_to_its_answer_and_its_refusals_counted() {
        let mut trace = Trace::default();
        let start = Instant::now();
        let later = |ms| start + Duration::from_millis(ms);
        // two calls at once, answered in their order
        trace.take(&called("build"), later(0));
        trace.take(&called("look"), later(0));
        trace.take(&answered(true), later(900));
        trace.take(&answered(false), later(1000));
        trace.take(&called("build"), later(2000));
        trace.take(&answered(true), later(2100));
        let view = trace.view();
        let build = view.tools.iter().find(|t| t.tool == "build").unwrap();
        let look = view.tools.iter().find(|t| t.tool == "look").unwrap();
        assert_eq!((build.calls, build.refused), (2, 0));
        assert_eq!((look.calls, look.refused), (1, 1));
        assert!(build.longest_ms > look.ms / 2 && build.ms > build.longest_ms);
        // the longest in time first
        assert!(view.tools[0].ms >= view.tools[1].ms);
        assert_eq!(view.calls(), (3, 1));
    }

    #[test]
    fn the_tokens_and_the_cost_of_the_answers_add_up_and_failures_are_counted() {
        let mut trace = Trace::default();
        let now = Instant::now();
        let usage = Usage {
            input: 10,
            cache_read: 1000,
            cache_write: 200,
            output: 50,
            cost_usd: 0.01,
            ..Default::default()
        };
        for _ in 0..2 {
            let ended = Event::Ended {
                ms: 1000,
                turns: 3,
                words: String::new(),
                usage,
            };
            let line = trace.take(&ended, now).unwrap();
            assert_eq!(line["output_tokens"], 50);
        }
        trace.take(&Event::Failed(Failure::NotSignedIn), now);
        let view = trace.view();
        assert_eq!((view.answers, view.turns, view.failures), (2, 6, 1));
        assert_eq!(view.tokens(), 2 * (10 + 1000 + 200 + 50));
        assert!((view.cost_usd - 0.02).abs() < 1e-9);
    }

    /// The bug caught: an answer stopped midway (by the player, or the world that closed) was
    /// never counted: Claude Code tells no cost for it. Its calls of the API count their tokens,
    /// each its last telling, and cost them at the rate of the answers that told theirs.
    #[test]
    fn an_answer_stopped_midway_counts_what_its_calls_spent() {
        let mut trace = Trace::default();
        let spent = |message: &str, input, output| Event::Spent {
            message: message.into(),
            usage: Usage {
                input,
                output,
                ..Default::default()
            },
        };
        // the first call told twice as it went on, then a second call
        trace.take(&spent("a", 1000, 10), Instant::now());
        trace.take(&spent("a", 1000, 200), Instant::now());
        trace.take(&spent("b", 3000, 100), Instant::now());
        let rate = 1e-6;
        let line = trace.stopped(Some(rate));
        let view = trace.view();
        assert_eq!(view.tokens(), 1000 + 200 + 3000 + 100);
        let weight = super::super::claude::weight(4000, 0, 0, 300);
        assert!((view.cost_usd - weight * rate).abs() < 1e-12, "{view:?}");
        assert_eq!(line["estimated"], true);
        // stopped again with nothing under way: nothing more
        trace.stopped(Some(rate));
        assert_eq!(trace.view().tokens(), view.tokens());
        // with no rate known, the tokens count and no cost is made up
        let mut unknown = Trace::default();
        unknown.take(&spent("c", 500, 5), Instant::now());
        let line = unknown.stopped(None);
        assert_eq!(unknown.view().tokens(), 505);
        assert!(line.get("cost_usd").is_none());
    }

    #[test]
    fn an_answer_with_no_call_open_counts_nothing() {
        let mut trace = Trace::default();
        assert!(trace.take(&answered(true), Instant::now()).is_none());
        trace.take(&called("here"), Instant::now());
        trace.stopped(None);
        assert!(trace.take(&answered(true), Instant::now()).is_none());
        assert_eq!(trace.view().calls(), (1, 0));
    }

    #[test]
    fn the_file_of_a_session_has_a_json_line_per_event_named_by_its_thread() {
        let dir = tempfile::tempdir().unwrap();
        let mut log = TraceLog::new(dir.path());
        assert!(!log.path().exists(), "created at its first line");
        log.write(
            (2, Role::Agent, "House"),
            json!({ "event": "call", "tool": "build" }),
        );
        log.write((0, Role::Claude, "Claude"), json!({ "event": "stop" }));
        // another session in the same minute gets a file of its own
        let other = TraceLog::new(dir.path());
        assert_ne!(other.path(), log.path());
        let text = std::fs::read_to_string(log.path()).unwrap();
        let lines: Vec<Value> = text
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(
            (&lines[0]["thread"], &lines[0]["role"]),
            (&json!(2), &json!("agent"))
        );
        assert!(lines[1]["at_ms"].is_u64());
    }
}
