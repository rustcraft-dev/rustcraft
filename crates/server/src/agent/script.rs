//! The scripts of the agents (`run_script`): a short program in Rhai (https://rhai.rs) that an
//! agent writes once, instead of a call of a tool per decision, and that the server runs. It calls
//! the same tools the agent has (`call("build", #{...})`, and the shortcuts below), in loops, with
//! its own parameters and chance, so that a street of twelve houses, each its own, is one call.
//!
//! - It runs in a thread of its own; each tool it calls goes to the world tick as the agent's own
//!   call would (`super::http::Call`, its thread with it, so the same refusals and the same
//!   places shown), and the script waits for its answer. The tick takes `CALLS_PER_TICK` calls
//!   of the scripts at most, the others the next ticks.
//! - Its limits: `MAX_SOURCE` bytes of source, `MAX_OPERATIONS` steps of Rhai, `MAX_CALLS` calls
//!   of tools, `MAX_SECONDS` seconds, strings, arrays and maps bounded, no module, no file, no
//!   network: it reaches the world through the tools only.
//! - It stops at once when its thread stops, or when the agent calls `stop_script`.
//! - Its edits are one step of the player's undo (`WorldEdits::merge_since`): all the edits made
//!   while it ran, the player's own included, if they made any.
//! - Its answer: what it returned, what it wrote with `log` or `print`, its calls, its edits, its
//!   steps and its time; or where it failed and why.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use rhai::{Array, Dynamic, Engine, EvalAltResult, Map, Scope, INT};
use serde_json::{json, Map as JsonMap, Value};
use shared::claude::ThreadId;

use super::api::Request;
use super::http::{Call, Reply};

/// The longest source of a script, in bytes.
pub const MAX_SOURCE: usize = 16 * 1024;
/// The most steps of Rhai a script takes.
pub const MAX_OPERATIONS: u64 = 5_000_000;
/// The most calls of tools a script makes.
pub const MAX_CALLS: u32 = 400;
/// The longest a script runs, in seconds: within the time the bridge waits for an answer
/// (`super::http`).
pub const MAX_SECONDS: u64 = 240;
/// The most calls of the scripts the world tick takes, all scripts together.
pub const CALLS_PER_TICK: usize = 8;
/// The most lines a script logs.
const MAX_LOG: usize = 200;
/// The longest a call of a tool is waited for: past the longest `wait` and a long build.
const CALL_TIME: Duration = Duration::from_secs(180);

/// The tools a script may not call: itself, those that take back edits (its edits are one step
/// of the undo), those that direct agents, and pictures (it could not look at them).
const NOT_IN_SCRIPTS: [&str; 10] = [
    "run_script",
    "stop_script",
    "undo",
    "redo",
    "look",
    "start_agent",
    "tell_agent",
    "stop_agent",
    "teleport",
    "plan",
];

/// A script under way, as the bridge keeps it.
pub struct Running {
    pub id: u32,
    pub thread: Option<ThreadId>,
    /// Set to stop it.
    cancel: Arc<AtomicBool>,
    /// The answer of the call of `run_script`, once it ended.
    pub reply: Option<Reply>,
    /// Behind a lock for the bridge to be `Sync`.
    end: Mutex<Receiver<Ended>>,
    /// The steps the player's undo ever kept before it started (`WorldEdits::history_kept`).
    pub undo_before: u64,
    /// What it was started with, to keep it in the library once it did its work.
    pub source: String,
    pub params: Value,
    pub name: Option<String>,
    pub description: Option<String>,
    pub skill: Option<String>,
}

/// How a script ended.
#[derive(Debug, Clone, PartialEq)]
pub struct Ended {
    /// What it returned, or why it failed.
    pub result: Result<Value, String>,
    pub log: Vec<String>,
    pub calls: u32,
    pub refused: u32,
    pub operations: u64,
    pub ms: u64,
    pub seed: u64,
}

/// The scripts under way in the world.
#[derive(Default)]
pub struct Scripts {
    pub running: Vec<Running>,
    next: u32,
}

/// What the agent asked `run_script` for.
pub struct Asked {
    pub source: Option<String>,
    pub params: Option<Value>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub skill: Option<String>,
}

/// What a script is started with.
pub struct Start {
    pub thread: Option<ThreadId>,
    pub source: String,
    pub params: Value,
    /// The tools it may call: those of its thread, but `NOT_IN_SCRIPTS`.
    pub tools: Vec<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub skill: Option<String>,
}

/// Why `source` cannot run, if it cannot: too long, empty, or wrong (its errors of syntax).
pub fn check(source: &str) -> Result<(), String> {
    if source.len() > MAX_SOURCE {
        return Err(format!("a script is {MAX_SOURCE} bytes at most"));
    }
    if source.trim().is_empty() {
        return Err("the script is empty".into());
    }
    compile(&engine_alone(), source).map(|_| ())
}

impl Scripts {
    /// Starts a script checked (`check`) that calls its tools through `calls`, and answers
    /// `reply` once it ends: its number.
    pub fn start(
        &mut self,
        start: Start,
        calls: Sender<Call>,
        reply: Reply,
        undo_before: u64,
    ) -> u32 {
        self.next += 1;
        let id = self.next;
        let cancel = Arc::new(AtomicBool::new(false));
        let (ended, end) = mpsc::channel();
        let tools: Vec<String> = start
            .tools
            .into_iter()
            .filter(|tool| !NOT_IN_SCRIPTS.contains(&tool.as_str()))
            .collect();
        let job = Job {
            thread: start.thread,
            source: start.source.clone(),
            params: start.params.clone(),
            tools,
            calls,
            cancel: cancel.clone(),
            script: id,
        };
        // a thread that cannot start drops `ended`: the script is told stopped
        let _ = std::thread::Builder::new()
            .name(format!("script {id}"))
            .spawn(move || {
                let _ = ended.send(job.run());
            });
        self.running.push(Running {
            id,
            thread: start.thread,
            cancel,
            reply: Some(reply),
            end: Mutex::new(end),
            undo_before,
            source: start.source,
            params: start.params,
            name: start.name,
            description: start.description,
            skill: start.skill,
        });
        id
    }

    /// Stops the script `id`, if it is the thread `thread`'s.
    pub fn stop(&mut self, id: u32, thread: Option<ThreadId>) -> Result<(), String> {
        let running = self
            .running
            .iter()
            .find(|r| r.id == id && r.thread == thread);
        match running {
            Some(running) => {
                running.cancel.store(true, Ordering::Relaxed);
                Ok(())
            }
            None => Err(format!("no script {id} of yours under way")),
        }
    }

    /// Stops the scripts of the threads `stopped` tells.
    pub fn stop_of(&mut self, stopped: impl Fn(Option<ThreadId>) -> bool) {
        for running in &self.running {
            if stopped(running.thread) {
                running.cancel.store(true, Ordering::Relaxed);
            }
        }
    }

    /// Stops them all.
    pub fn stop_all(&mut self) {
        self.stop_of(|_| true);
    }

    /// The scripts that ended since the last call, with how.
    pub fn take_ended(&mut self) -> Vec<(Running, Ended)> {
        let mut ended = Vec::new();
        let mut index = 0;
        while index < self.running.len() {
            let end = match self.running[index].end.lock() {
                Ok(end) => end.try_recv(),
                Err(_) => Err(mpsc::TryRecvError::Disconnected),
            };
            match end {
                Ok(end) => ended.push((self.running.remove(index), end)),
                Err(mpsc::TryRecvError::Disconnected) => {
                    let running = self.running.remove(index);
                    let end = Ended {
                        result: Err("the script stopped".into()),
                        log: Vec::new(),
                        calls: 0,
                        refused: 0,
                        operations: 0,
                        ms: 0,
                        seed: 0,
                    };
                    ended.push((running, end));
                }
                Err(mpsc::TryRecvError::Empty) => index += 1,
            }
        }
        ended
    }
}

/// The answer of `run_script`: what the script returned and logged, or why it failed.
pub fn answer(id: u32, end: &Ended, edits: u64) -> Value {
    let mut fields = json!({
        "script": id,
        "log": end.log,
        "calls": end.calls,
        "refused": end.refused,
        "operations": end.operations,
        "seconds": end.ms as f64 / 1000.0,
        "seed": end.seed,
        "edits": edits,
    });
    match &end.result {
        Ok(result) => {
            fields["ok"] = json!(true);
            fields["result"] = result.clone();
        }
        Err(why) => {
            fields["ok"] = json!(false);
            fields["error"] = json!(format!("the script failed: {why}"));
        }
    }
    fields
}

/// What a script runs with, in its thread.
struct Job {
    thread: Option<ThreadId>,
    source: String,
    params: Value,
    tools: Vec<String>,
    calls: Sender<Call>,
    cancel: Arc<AtomicBool>,
    script: u32,
}

/// What the functions of a script share.
struct Shared {
    start: Instant,
    thread: Option<ThreadId>,
    tools: Vec<String>,
    calls: Sender<Call>,
    cancel: Arc<AtomicBool>,
    log: Mutex<Vec<String>>,
    made: AtomicU32,
    refused: AtomicU32,
    rng: Mutex<StdRng>,
    script: u32,
}

impl Shared {
    /// Whether the script ran its `MAX_SECONDS`.
    fn late(&self) -> bool {
        self.start.elapsed() > Duration::from_secs(MAX_SECONDS)
    }

    fn log(&self, line: String) {
        if let Ok(mut log) = self.log.lock() {
            if log.len() < MAX_LOG {
                log.push(line);
            }
        }
    }

    /// Calls the tool `op` with `arguments`, as the thread would: its answer, `ok` with it.
    fn call(&self, op: &str, arguments: Value) -> Result<Value, String> {
        if self.cancel.load(Ordering::Relaxed) {
            return Err("stopped".into());
        }
        if !self.tools.iter().any(|tool| tool == op) {
            return Err(format!("a script cannot call {op}"));
        }
        if self.made.fetch_add(1, Ordering::Relaxed) >= MAX_CALLS {
            return Err(format!("a script calls {MAX_CALLS} tools at most"));
        }
        let mut fields = match arguments {
            Value::Object(fields) => fields,
            Value::Null => JsonMap::new(),
            _ => return Err(format!("the arguments of {op} are a map")),
        };
        fields.insert("op".into(), op.into());
        let request: Request = serde_json::from_value(Value::Object(fields))
            .map_err(|err| format!("wrong arguments for {op}: {err}"))?;
        let (reply, answer) = Reply::new();
        let call = Call {
            thread: self.thread,
            request,
            reply,
            script: Some(self.script),
        };
        self.calls.send(call).map_err(|_| "the bridge closed")?;
        let start = Instant::now();
        loop {
            match answer.recv_timeout(Duration::from_millis(100)) {
                Ok(answer) => {
                    if answer["ok"] == false {
                        self.refused.fetch_add(1, Ordering::Relaxed);
                    }
                    return Ok(answer);
                }
                Err(RecvTimeoutError::Timeout) if start.elapsed() < CALL_TIME => {
                    if self.cancel.load(Ordering::Relaxed) {
                        return Err("stopped".into());
                    }
                    if self.late() {
                        return Err("too long".into());
                    }
                }
                Err(_) => return Err(format!("no answer to {op}")),
            }
        }
    }

    /// `call`, a refusal of the tool failing the script.
    fn must(&self, op: &str, arguments: Value) -> Result<Dynamic, Fail> {
        let answer = self.call(op, arguments).map_err(fail)?;
        if answer["ok"] == false {
            let why = answer["error"].as_str().unwrap_or("refused");
            return Err(fail(format!("{op}: {why}")));
        }
        to_dynamic(&answer)
    }
}

/// An engine with the limits of the scripts, and none of their tools: to read a source.
fn engine_alone() -> Engine {
    let mut engine = Engine::new();
    engine
        .set_max_operations(MAX_OPERATIONS)
        .set_max_call_levels(32)
        .set_max_expr_depths(64, 32)
        .set_max_string_size(64 * 1024)
        .set_max_array_size(100_000)
        .set_max_map_size(10_000)
        .set_max_modules(0);
    engine
}

fn compile(engine: &Engine, source: &str) -> Result<rhai::AST, String> {
    engine.compile(source).map_err(|err| err.to_string())
}

type Fail = Box<EvalAltResult>;

fn fail(why: impl Into<String>) -> Fail {
    why.into().into()
}

fn to_json(value: &Dynamic) -> Result<Value, Fail> {
    rhai::serde::from_dynamic::<Value>(value)
}

/// A map of a script, from a JSON object.
fn to_map(value: &Value) -> Result<Map, Fail> {
    to_dynamic(value)?
        .try_cast::<Map>()
        .ok_or_else(|| fail("not a map"))
}

fn to_dynamic(value: &Value) -> Result<Dynamic, Fail> {
    rhai::serde::to_dynamic(value)
}

/// `[x, y, z]` of an array of three numbers.
fn point(value: &Array) -> Result<Value, Fail> {
    if value.len() != 3 {
        return Err(fail("a point is [x, y, z]"));
    }
    let numbers: Result<Vec<f64>, _> = value
        .iter()
        .map(|n| n.as_int().map(|i| i as f64).or_else(|_| n.as_float()))
        .collect();
    let numbers = numbers.map_err(|_| fail("a point is three numbers"))?;
    Ok(json!(numbers
        .iter()
        .map(|n| n.round() as i64)
        .collect::<Vec<_>>()))
}

impl Job {
    fn run(self) -> Ended {
        let start = Instant::now();
        // on a thread of its own: nothing of the simulation
        #[allow(clippy::disallowed_methods)]
        let seed = self.params["seed"]
            .as_u64()
            .unwrap_or_else(|| rand::thread_rng().gen_range(0..1_000_000));
        let shared = Arc::new(Shared {
            start,
            thread: self.thread,
            tools: self.tools,
            calls: self.calls,
            cancel: self.cancel,
            log: Mutex::new(Vec::new()),
            made: AtomicU32::new(0),
            refused: AtomicU32::new(0),
            rng: Mutex::new(StdRng::seed_from_u64(seed)),
            script: self.script,
        });
        let operations = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let mut engine = engine_alone();
        {
            let (shared, operations) = (shared.clone(), operations.clone());
            engine.on_progress(move |count| {
                operations.store(count, Ordering::Relaxed);
                let late = shared.late();
                (late || shared.cancel.load(Ordering::Relaxed))
                    .then(|| Dynamic::from(if late { "too long" } else { "stopped" }))
            });
        }
        let logged = shared.clone();
        engine.on_print(move |text| logged.log(text.to_string()));
        let logged = shared.clone();
        engine.on_debug(move |text, _, _| logged.log(text.to_string()));
        register(&mut engine, &shared);
        let result = run_source(&engine, &self.source, &self.params);
        let log = shared.log.lock().map(|log| log.clone()).unwrap_or_default();
        Ended {
            result,
            log,
            calls: shared.made.load(Ordering::Relaxed).min(MAX_CALLS),
            refused: shared.refused.load(Ordering::Relaxed),
            operations: operations.load(Ordering::Relaxed),
            ms: start.elapsed().as_millis() as u64,
            seed,
        }
    }
}

fn run_source(engine: &Engine, source: &str, params: &Value) -> Result<Value, String> {
    let ast = compile(engine, source)?;
    let mut scope = Scope::new();
    let params = match params {
        Value::Null => Dynamic::from(Map::new()),
        params => to_dynamic(params).map_err(|err| err.to_string())?,
    };
    scope.push_constant("params", params);
    let value = engine
        .eval_ast_with_scope::<Dynamic>(&mut scope, &ast)
        .map_err(|err| match *err {
            EvalAltResult::ErrorTerminated(why, _) => format!("{why}"),
            err => err.to_string(),
        })?;
    if value.is_unit() {
        return Ok(Value::Null);
    }
    to_json(&value).map_err(|err| err.to_string())
}

/// The functions of the scripts: the tools, their shortcuts, the shapes of `build`, chance.
fn register(engine: &mut Engine, shared: &Arc<Shared>) {
    // a tool: its answer, or the script fails with its error
    let s = shared.clone();
    engine.register_fn(
        "call",
        move |op: &str, arguments: Map| -> Result<Dynamic, Fail> {
            s.must(op, to_json(&Dynamic::from(arguments))?)
        },
    );
    let s = shared.clone();
    engine.register_fn("call", move |op: &str| s.must(op, Value::Null));
    // a tool whose refusal the script handles itself: the answer, `ok` false and its `error`
    let s = shared.clone();
    engine.register_fn(
        "try_call",
        move |op: &str, arguments: Map| -> Result<Dynamic, Fail> {
            match s.call(op, to_json(&Dynamic::from(arguments))?) {
                Ok(answer) => to_dynamic(&answer),
                Err(why) if why == "stopped" => Err(fail(why)),
                Err(why) => to_dynamic(&json!({ "ok": false, "error": why })),
            }
        },
    );

    // the shortcuts of the tools
    let tool = |name: &'static str| {
        let s = shared.clone();
        move |arguments: Value| s.must(name, arguments)
    };
    let here = tool("here");
    engine.register_fn("here", move || here(Value::Null));
    let build = tool("build");
    engine.register_fn("build", move |shapes: Array| {
        build(json!({ "shapes": to_json(&Dynamic::from(shapes))? }))
    });
    let blocks = tool("blocks");
    engine.register_fn("blocks", move |min: Array, max: Array| {
        blocks(json!({ "min": point(&min)?, "max": point(&max)? }))
    });
    let terrain = tool("terrain");
    engine.register_fn("terrain", move |x1: INT, z1: INT, x2: INT, z2: INT| {
        terrain(json!({ "min": [x1, z1], "max": [x2, z2] }))
    });
    // the height of the ground of a column: the y of its top block
    let ground = tool("terrain");
    engine.register_fn("ground", move |x: INT, z: INT| -> Result<INT, Fail> {
        let answer = ground(json!({ "min": [x, z], "max": [x, z] }))?;
        let answer = to_json(&answer)?;
        answer["ground"][0][0]
            .as_i64()
            .ok_or_else(|| fail(format!("no ground at {x} {z}")))
    });
    let command = tool("command");
    engine.register_fn("command", move |line: &str| {
        command(json!({ "line": line }))
    });
    let wait = tool("wait");
    engine.register_fn("wait", move |seconds: rhai::FLOAT| {
        wait(json!({ "seconds": seconds }))
    });
    engine.register_fn("wait", {
        let wait = tool("wait");
        move |seconds: INT| wait(json!({ "seconds": seconds }))
    });
    let find = tool("find");
    engine.register_fn("find", move |block: &str, radius: INT| {
        find(json!({ "block": block, "radius": radius }))
    });
    let inspect = tool("inspect");
    engine.register_fn("inspect", move |at: Array| {
        inspect(json!({ "at": point(&at)? }))
    });
    for name in ["terraform", "path", "scatter", "furnish", "mobs", "act"] {
        let tool = tool(name);
        engine.register_fn(name, move |arguments: Map| {
            tool(to_json(&Dynamic::from(arguments))?)
        });
    }
    // waits, a second at a time, until the world reaches `event`: "day", "night", "dawn" or
    // "dusk"; true once it came, false after `most` seconds
    let s = shared.clone();
    engine.register_fn(
        "wait_for",
        move |event: &str, most: INT| -> Result<bool, Fail> {
            let wanted: fn(f64) -> bool = match event {
                "day" => |hour| (6.0..18.0).contains(&hour),
                "night" => |hour| !(6.0..18.0).contains(&hour),
                "dawn" => |hour| (5.0..7.0).contains(&hour),
                "dusk" => |hour| (17.0..19.0).contains(&hour),
                _ => return Err(fail("wait_for takes day, night, dawn or dusk")),
            };
            for _ in 0..=most.max(0) {
                let here = s.call("here", Value::Null).map_err(fail)?;
                if here["hour"].as_f64().is_some_and(wanted) {
                    return Ok(true);
                }
                s.call("wait", json!({ "seconds": 1 })).map_err(fail)?;
            }
            Ok(false)
        },
    );

    // the shapes of `build`, as maps a script may change before it builds them
    for shape in [
        "box", "cylinder", "sphere", "dome", "cone", "pyramid", "line", "roof",
    ] {
        engine.register_fn(shape, move |from: Array, to: Array, block: &str| -> Result<Map, Fail> {
            let shape = json!({ "shape": shape, "from": point(&from)?, "to": point(&to)?, "block": block });
            to_map(&shape)
        });
    }
    engine.register_fn("hollow", |from: Array, to: Array, block: &str| -> Result<Map, Fail> {
        let shape = json!({ "shape": "box", "fill": "hollow", "from": point(&from)?, "to": point(&to)?, "block": block });
        to_map(&shape)
    });
    engine.register_fn(
        "offset",
        |at: Array, dx: INT, dy: INT, dz: INT| -> Result<Array, Fail> {
            let at = point(&at)?;
            let get = |i: usize| at[i].as_i64().unwrap_or_default();
            Ok(vec![
                Dynamic::from(get(0) + dx),
                Dynamic::from(get(1) + dy),
                Dynamic::from(get(2) + dz),
            ])
        },
    );

    // chance, from the seed of the run (`params.seed`, else drawn and told in the answer)
    let s = shared.clone();
    engine.register_fn("rand", move |low: INT, high: INT| -> INT {
        let (low, high) = (low.min(high), low.max(high));
        s.rng
            .lock()
            .map_or(low, |mut rng| rng.gen_range(low..=high))
    });
    let s = shared.clone();
    engine.register_fn("rand_float", move || -> rhai::FLOAT {
        s.rng.lock().map_or(0.0, |mut rng| rng.gen())
    });
    let s = shared.clone();
    engine.register_fn("chance", move |p: rhai::FLOAT| -> bool {
        s.rng.lock().is_ok_and(|mut rng| rng.gen::<f64>() < p)
    });
    let s = shared.clone();
    engine.register_fn("pick", move |items: Array| -> Dynamic {
        if items.is_empty() {
            return Dynamic::UNIT;
        }
        let index = s
            .rng
            .lock()
            .map_or(0, |mut rng| rng.gen_range(0..items.len()));
        items[index].clone()
    });
    let s = shared.clone();
    engine.register_fn("log", move |value: Dynamic| s.log(value.to_string()));
}

/// The tool `run_script` and `stop_script`, described for an agent.
pub fn tools() -> Vec<Value> {
    vec![
        json!({
            "name": "run_script",
            "description": format!(
                "Runs a short program in Rhai (a Rust-like script) that calls your tools in \
                 loops: prefer it to many calls for repetitive or parametric work (a street of \
                 houses each different, rows of trees, a wall around a zone, a survey of many \
                 columns). Its functions: `call(tool, #{{...}})` (any of your tools but look, \
                 undo, redo and those that direct agents; fails the script on a refusal), \
                 `try_call(tool, #{{...}})` (returns the answer, `ok` false on a refusal), \
                 `here()`, `build([shapes])`, `box/hollow/cylinder/sphere/dome/cone/pyramid/\
                 line/roof(from, to, block)` (a shape as a map: add `fill`, `axis`, `repeat`... \
                 as `build` takes), `blocks(min, max)`, `terrain(x1, z1, x2, z2)`, `ground(x, z)` \
                 (the y of the top block), `find(block, radius)`, `inspect(at)`, \
                 `command(line)`, `terraform/path/scatter/furnish/mobs/act(#{{...}})`, \
                 `wait(seconds)`, `wait_for(\"night\"|\"day\"|\"dawn\"|\"dusk\", most_seconds)`, \
                 `offset(at, dx, dy, dz)`, `rand(low, high)`, `rand_float()`, `chance(p)`, \
                 `pick(array)` (from `params.seed`), `log(value)`. `params` holds your \
                 parameters. Answers once it ended with what it returned, its log, its calls and \
                 its edits, which are one step of the player's undo. Limits: {MAX_SOURCE} bytes, \
                 {MAX_CALLS} calls, {MAX_SECONDS} s. Give it a `name` and a `description` to \
                 keep it in the library once it did its work well; `skill` runs one of the \
                 library with your `params` instead of `source`."
            ),
            "inputSchema": {
                "type": "object",
                "properties": {
                    "source": { "type": "string" },
                    "params": { "type": "object" },
                    "name": { "type": "string" },
                    "description": { "type": "string" },
                    "skill": { "type": "string" },
                },
                "additionalProperties": false,
            },
        }),
        json!({
            "name": "stop_script",
            "description": "Stops a script of yours under way (its number, as `run_script` \
                answers it). What it built stays.",
            "inputSchema": {
                "type": "object",
                "properties": { "script": { "type": "integer" } },
                "required": ["script"],
                "additionalProperties": false,
            },
        }),
    ]
}

/// The calls of the scripts taken in this tick, out of `calls`: the others wait in `waiting` for
/// the next ticks, the oldest first.
pub fn budget(calls: Vec<Call>, waiting: &mut Vec<Call>) -> Vec<Call> {
    let mut taken = Vec::new();
    let mut scripts = 0;
    let older = std::mem::take(waiting);
    for call in older.into_iter().chain(calls) {
        if call.script.is_some() {
            if scripts >= CALLS_PER_TICK {
                waiting.push(call);
                continue;
            }
            scripts += 1;
        }
        taken.push(call);
    }
    taken
}

/// Answers of the tools for the tests: what a script is told of each call, by tool.
#[cfg(test)]
pub fn answering(
    calls: Receiver<Call>,
    answers: std::collections::HashMap<&'static str, Value>,
) -> std::thread::JoinHandle<Vec<Request>> {
    std::thread::spawn(move || {
        let mut asked = Vec::new();
        while let Ok(call) = calls.recv() {
            let name = format!("{:?}", call.request).to_lowercase();
            let answer = answers
                .iter()
                .find(|(tool, _)| name.starts_with(&tool.replace('_', "")))
                .map(|(_, answer)| answer.clone())
                .unwrap_or_else(|| json!({ "ok": true }));
            asked.push(call.request);
            call.reply.send(answer);
        }
        asked
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tools(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    /// Runs `source` with `params`, its calls answered as `answers` says by tool: how it ended,
    /// and the requests it made.
    fn run(
        source: &str,
        params: Value,
        answers: Vec<(&'static str, Value)>,
    ) -> (Ended, Vec<Request>) {
        let (calls, taken) = mpsc::channel();
        let answering = answering(taken, answers.into_iter().collect());
        let mut scripts = Scripts::default();
        let (reply, _) = Reply::new();
        let start = Start {
            thread: Some(1),
            source: source.into(),
            params,
            tools: tools(&["here", "build", "terrain", "command", "wait", "undo"]),
            name: None,
            description: None,
            skill: None,
        };
        scripts.start(start, calls, reply, 0);
        let running = scripts.running.pop().unwrap();
        let ended = running.end.lock().unwrap().recv().expect("it ends");
        drop(scripts);
        (ended, answering.join().unwrap())
    }

    /// The bug caught: a script did not reach the tools, or lost what they answered.
    #[test]
    fn a_script_calls_its_tools_in_a_loop_and_returns_what_it_built() {
        let source = r#"
            let feet = here().feet;
            let shapes = [];
            for i in 0..params.count {
                shapes.push(box(offset([0, 0, 0], i * 4, 0, 0), offset([2, 2, 2], i * 4, 0, 0), "oak_planks"));
            }
            let done = build(shapes);
            log("built " + shapes.len());
            #{ changed: done.changed, houses: shapes.len(), x: feet[0] }
        "#;
        let answers = vec![
            ("here", json!({ "ok": true, "feet": [5, 1, 0] })),
            ("build", json!({ "ok": true, "changed": 81 })),
        ];
        let (ended, asked) = run(source, json!({ "count": 3 }), answers);
        let result = ended.result.expect("it ran");
        assert_eq!(result["houses"], 3);
        assert_eq!(result["changed"], 81);
        assert_eq!(ended.log, ["built 3"]);
        assert_eq!(ended.calls, 2);
        match &asked[1] {
            Request::Build { shapes, .. } => assert_eq!(shapes.len(), 3),
            other => panic!("{other:?}"),
        }
    }

    /// The bug caught: a script took back the player's edits, or called a tool its thread does
    /// not have.
    #[test]
    fn a_script_may_not_undo_nor_call_a_tool_its_thread_lacks() {
        for source in [r#"call("undo")"#, r#"call("scatter", #{})"#] {
            let (ended, asked) = run(source, Value::Null, Vec::new());
            assert!(ended.result.is_err(), "{source}");
            assert!(asked.is_empty(), "{source}: nothing reached the world");
        }
    }

    #[test]
    fn a_refusal_fails_the_script_unless_it_tries() {
        let refused = vec![(
            "command",
            json!({ "ok": false, "error": "no such command" }),
        )];
        let (ended, _) = run(r#"command("/nothing")"#, Value::Null, refused.clone());
        assert!(ended.result.unwrap_err().contains("no such command"));
        let (ended, _) = run(
            r#"try_call("command", #{ line: "/nothing" }).ok"#,
            Value::Null,
            refused,
        );
        assert_eq!(ended.result, Ok(json!(false)));
        assert_eq!(ended.refused, 1);
    }

    /// The bug caught: a script that never ends held its thread for good.
    #[test]
    fn a_script_that_never_ends_is_stopped_at_its_limit() {
        let (ended, _) = run("loop { }", Value::Null, Vec::new());
        assert!(ended.result.is_err());
        assert!(ended.operations > 0);
    }

    /// The bug caught: a script past its time went on waiting for its tool, longer than the
    /// bridge waits for the script, whose answer was lost.
    #[test]
    fn a_script_out_of_time_does_not_wait_for_its_tool_any_longer() {
        let (calls, _taken) = mpsc::channel::<Call>();
        let time = Duration::from_secs(MAX_SECONDS + 1);
        let shared = Shared {
            start: Instant::now().checked_sub(time).expect("that far back"),
            thread: Some(2),
            tools: tools(&["wait"]),
            calls,
            cancel: Arc::default(),
            log: Mutex::default(),
            made: AtomicU32::new(0),
            refused: AtomicU32::new(0),
            rng: Mutex::new(StdRng::seed_from_u64(0)),
            script: 1,
        };
        // never answered
        let why = shared.call("wait", json!({ "seconds": 1.0 })).unwrap_err();
        assert!(why.contains("too long"), "{why}");
    }

    #[test]
    fn a_script_stopped_while_it_waits_for_a_tool_ends_at_once() {
        let (calls, taken) = mpsc::channel::<Call>();
        let mut scripts = Scripts::default();
        let (reply, _) = Reply::new();
        let start = Start {
            thread: Some(2),
            source: "wait(100); 1".into(),
            params: Value::Null,
            tools: tools(&["wait"]),
            name: None,
            description: None,
            skill: None,
        };
        let id = scripts.start(start, calls, reply, 0);
        // its call came, and is never answered
        let _call = taken.recv().unwrap();
        assert!(scripts.stop(id, Some(3)).is_err(), "another thread's");
        scripts.stop(id, Some(2)).unwrap();
        let ended = scripts.running[0].end.lock().unwrap().recv().unwrap();
        let why = ended.result.unwrap_err();
        assert!(why.contains("stopped"), "{why}");
    }

    #[test]
    fn the_chance_of_a_script_follows_its_seed() {
        let source = "let a = []; for i in 0..20 { a.push(rand(0, 1000)); } a";
        let params = json!({ "seed": 7 });
        let (one, _) = run(source, params.clone(), Vec::new());
        let (two, _) = run(source, params, Vec::new());
        assert_eq!(one.result, two.result);
        assert_eq!(one.seed, 7);
    }

    #[test]
    fn a_script_with_an_error_of_syntax_or_too_long_does_not_start() {
        assert!(check("let = ;").is_err());
        assert!(check("  ").is_err());
        assert!(check(&"1;".repeat(MAX_SOURCE)).is_err());
        assert!(check("let x = 1; x + 1").is_ok());
    }

    /// The bug caught: the scripts took the whole tick, or their calls were lost.
    #[test]
    fn the_tick_takes_a_few_calls_of_the_scripts_and_the_others_later() {
        let call = |script| {
            let (reply, _) = Reply::new();
            Call {
                thread: Some(1),
                request: Request::Here,
                reply,
                script,
            }
        };
        let mut waiting = Vec::new();
        let calls: Vec<Call> = (0..CALLS_PER_TICK * 2 + 1)
            .map(|_| call(Some(1)))
            .chain([call(None)])
            .collect();
        let taken = budget(calls, &mut waiting);
        assert_eq!(
            taken.len(),
            CALLS_PER_TICK + 1,
            "the agent's own call is never held back"
        );
        assert_eq!(waiting.len(), CALLS_PER_TICK + 1);
        let taken = budget(Vec::new(), &mut waiting);
        assert_eq!(taken.len(), CALLS_PER_TICK);
        assert_eq!(budget(Vec::new(), &mut waiting).len(), 1);
        assert!(waiting.is_empty());
    }
}
