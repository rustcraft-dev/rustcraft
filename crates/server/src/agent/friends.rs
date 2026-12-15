//! The friends of the host of a solo world opened to friends, who talk to the host's Claude
//! (`docs/rfcs/agent-bridge.md`, Friends): what each one may have it do (`FriendRight`), given
//! by the host alone, and how much (`FriendQuota`), kept in the folder of the world
//! (`FRIENDS_FILE`, beside its memory) from one opening to the next.
//!
//! A solo world knows its players by name (`ServerAuth::Offline`): so does this.
//!
//! What a right allows is decided here and checked by the server for each call of a thread that
//! works for a friend (`may`), never left to Claude: a friend who talks Claude into more gets a
//! refusal.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use shared::claude::{FriendAccess, FriendQuota, FriendRight};

use super::api::Request;
use super::errands;
use crate::network::permissions::same_name;

/// The file of the rights of the friends, in the folder of the memory of the world.
pub const FRIENDS_FILE: &str = "friends.json";

/// A quota given more is cut to this: messages in an hour.
const MOST_MESSAGES_PER_HOUR: u32 = 1000;
/// A quota given more is cut to this: dollars a day.
const MOST_USD_PER_DAY: f64 = 1000.0;

const HOUR_MS: u64 = 3_600_000;
const DAY_MS: u64 = 24 * HOUR_MS;

/// The commands a thread working for a friend with `Read` may run: they only tell.
const READ_COMMANDS: &[&str] = &["list", "find", "locate"];
/// The commands it may run with `Build` besides: they lay blocks in a box, one step of the undo.
/// Every other command is refused to a friend, whatever their right: it acts as the host, an
/// operator (`ban`, `op`, `give`, `gamemode`, `tp`, `undo`...).
const BUILD_COMMANDS: &[&str] = &["fill", "setblock", "replace", "stack"];

/// Why a message of a friend is not handed to Claude.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The host gave them no right.
    NoRight,
    /// They wrote as many messages as their quota allows in the last hour.
    Messages,
    /// Claude's work for them cost as much as their quota allows today.
    Spending,
}

/// A friend, as kept in the file.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
struct Kept {
    name: String,
    right: FriendRight,
    quota: FriendQuota,
    /// The day `usd_today` counts, in days since the Unix epoch.
    #[serde(default)]
    day: u64,
    #[serde(default)]
    usd_today: f64,
}

/// A friend, as the bridge knows them.
#[derive(Debug, Clone)]
struct Friend {
    kept: Kept,
    /// When they wrote to Claude in the last hour, Unix time (ms).
    asked_ms: VecDeque<u64>,
    /// Whether the host was told they reached their quota, since they last did not.
    host_told: bool,
}

impl Friend {
    fn new(name: &str) -> Self {
        Self {
            kept: Kept {
                name: name.to_string(),
                right: FriendRight::None,
                quota: FriendQuota::default(),
                day: 0,
                usd_today: 0.0,
            },
            asked_ms: VecDeque::new(),
            host_told: false,
        }
    }

    /// Forgets what is older than an hour, and the spending of a day before.
    fn age(&mut self, now_ms: u64) {
        while self
            .asked_ms
            .front()
            .is_some_and(|at| now_ms.saturating_sub(*at) >= HOUR_MS)
        {
            self.asked_ms.pop_front();
        }
        let today = now_ms / DAY_MS;
        if self.kept.day != today {
            self.kept.day = today;
            self.kept.usd_today = 0.0;
        }
    }

    fn over_quota(&self) -> Option<Refusal> {
        let quota = self.kept.quota;
        if self.asked_ms.len() as u64 >= u64::from(quota.messages_per_hour) {
            Some(Refusal::Messages)
        } else if self.kept.usd_today >= quota.usd_per_day {
            Some(Refusal::Spending)
        } else {
            None
        }
    }
}

/// The friends of the host of the world, their rights and what they used of their quotas.
#[derive(Default)]
pub struct Friends {
    /// The file they are kept in: none for a world without a folder.
    file: Option<PathBuf>,
    friends: Vec<Friend>,
}

/// `quota` within bounds: never negative, never endless.
fn bounded(quota: FriendQuota) -> FriendQuota {
    let usd = match quota.usd_per_day {
        usd if usd.is_finite() => usd.clamp(0.0, MOST_USD_PER_DAY),
        _ => 0.0,
    };
    FriendQuota {
        messages_per_hour: quota.messages_per_hour.min(MOST_MESSAGES_PER_HOUR),
        usd_per_day: usd,
    }
}

impl Friends {
    /// Reads the friends of the world whose memory is in `memory_dir`, unless they are those
    /// read already.
    pub fn attach(&mut self, memory_dir: Option<&Path>) {
        let file = memory_dir.map(|dir| dir.join(FRIENDS_FILE));
        if file == self.file {
            return;
        }
        let kept: Vec<Kept> = file
            .as_ref()
            .and_then(|file| std::fs::read_to_string(file).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        self.friends = kept
            .into_iter()
            .map(|mut kept| {
                kept.quota = bounded(kept.quota);
                Friend {
                    kept,
                    asked_ms: VecDeque::new(),
                    host_told: false,
                }
            })
            .collect();
        self.file = file;
    }

    fn save(&self) {
        let Some(file) = &self.file else {
            return;
        };
        let kept: Vec<&Kept> = self.friends.iter().map(|friend| &friend.kept).collect();
        let written = serde_json::to_string_pretty(&kept)
            .map_err(|err| err.to_string())
            .and_then(|text| {
                if let Some(dir) = file.parent() {
                    std::fs::create_dir_all(dir).map_err(|err| err.to_string())?;
                }
                super::write_private(file, &text).map_err(|err| err.to_string())
            });
        if let Err(err) = written {
            bevy::log::warn!("{}: {err}", file.display());
        }
    }

    fn get(&self, name: &str) -> Option<&Friend> {
        self.friends
            .iter()
            .find(|friend| same_name(&friend.kept.name, name))
    }

    fn get_mut(&mut self, name: &str) -> &mut Friend {
        let index = match self
            .friends
            .iter()
            .position(|friend| same_name(&friend.kept.name, name))
        {
            Some(index) => index,
            None => {
                self.friends.push(Friend::new(name));
                self.friends.len() - 1
            }
        };
        &mut self.friends[index]
    }

    /// The right of the friend `name`: none for one the host never gave one.
    pub fn right_of(&self, name: &str) -> FriendRight {
        self.get(name)
            .map_or(FriendRight::None, |friend| friend.kept.right)
    }

    /// Gives the friend `name` the right `right` and the quota `quota`, kept in the world: the
    /// host's order alone (`ClaudeOrder::Friend`).
    pub fn set(&mut self, name: &str, right: FriendRight, quota: FriendQuota) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let friend = self.get_mut(name);
        friend.kept.right = right;
        friend.kept.quota = bounded(quota);
        friend.host_told = false;
        self.save();
    }

    /// Counts a message of the friend `name` to Claude at `now_ms` (Unix time), if their right
    /// and their quota let them write it: their right then.
    pub fn admit(&mut self, name: &str, now_ms: u64) -> Result<FriendRight, Refusal> {
        let right = self.right_of(name);
        if right == FriendRight::None {
            return Err(Refusal::NoRight);
        }
        let friend = self.get_mut(name);
        friend.age(now_ms);
        if let Some(over) = friend.over_quota() {
            return Err(over);
        }
        friend.asked_ms.push_back(now_ms);
        friend.host_told = false;
        Ok(right)
    }

    /// Whether the host is to be told that `name` reached their quota: once, until they write
    /// within it again or the host changes it.
    pub fn tell_host_once(&mut self, name: &str) -> bool {
        let friend = self.get_mut(name);
        !std::mem::replace(&mut friend.host_told, true)
    }

    /// Adds `usd` to what Claude's work for the friend `name` cost today.
    pub fn spend(&mut self, name: &str, usd: f64, now_ms: u64) {
        if !(usd.is_finite() && usd > 0.0) {
            return;
        }
        let friend = self.get_mut(name);
        friend.age(now_ms);
        friend.kept.usd_today += usd;
        self.save();
    }

    /// The friends the host's drawer shows at `now_ms`: those given a right, and those in the
    /// world now (`here`), named as they are there.
    pub fn view(&mut self, here: &[String], now_ms: u64) -> Vec<FriendAccess> {
        for name in here {
            if self.get(name).is_none() {
                self.friends.push(Friend::new(name));
            }
        }
        let mut view: Vec<FriendAccess> = self
            .friends
            .iter_mut()
            .filter_map(|friend| {
                friend.age(now_ms);
                let present = here.iter().find(|name| same_name(name, &friend.kept.name));
                if present.is_none() && friend.kept.right == FriendRight::None {
                    return None;
                }
                Some(FriendAccess {
                    name: present.cloned().unwrap_or_else(|| friend.kept.name.clone()),
                    right: friend.kept.right,
                    quota: friend.kept.quota,
                    messages_this_hour: friend.asked_ms.len() as u32,
                    usd_today: friend.kept.usd_today,
                    here: present.is_some(),
                })
            })
            .collect();
        view.sort_by_key(|friend| (!friend.here, friend.name.to_lowercase()));
        view
    }
}

/// The word of `right`, as Claude reads it in the messages of friends (`[Friend Bob, right
/// propose]`).
pub fn right_word(right: FriendRight) -> &'static str {
    match right {
        FriendRight::None => "none",
        FriendRight::Read => "read",
        FriendRight::Propose => "propose",
        FriendRight::Build => "build",
    }
}

/// The least right a command line needs, if a friend's right may run it at all.
fn command_right(line: &str) -> Option<FriendRight> {
    let name = errands::command_of(line);
    if READ_COMMANDS.contains(&name) {
        Some(FriendRight::Read)
    } else if BUILD_COMMANDS.contains(&name) {
        Some(FriendRight::Build)
    } else {
        None
    }
}

/// The least right `request` needs, for a thread that works for a friend; none for what no
/// right allows: moving the host, playing their hands or a body, undoing their edits, the
/// commands of the operators, the memory, the routines and the inventions of the world.
fn needs(request: &Request) -> Option<FriendRight> {
    use FriendRight::{Build, Propose, Read};
    if request.only_reads() {
        return Some(Read);
    }
    match request {
        Request::Plan { .. } => Some(Read),
        Request::Command { line, lines } => {
            let lines: Vec<&String> = line.iter().chain(lines).collect();
            lines
                .iter()
                .map(|line| command_right(line))
                .try_fold(Read, |most, right| Some(most.max(right?)))
        }
        Request::Propose { .. } => Some(Propose),
        Request::Build { .. }
        | Request::Furnish(_)
        | Request::Terraform(_)
        | Request::Path(_)
        | Request::Scatter(_)
        | Request::RunScript { .. }
        | Request::StopScript { .. }
        | Request::TellAgent { .. }
        | Request::StopAgent { .. } => Some(Build),
        // an agent of its own without a body, never one of the host's taken up again
        Request::StartAgent {
            body: false,
            resume: false,
            ..
        } => Some(Build),
        _ => None,
    }
}

/// Whether a thread that works for the friend `name`, whose right is `right`, may ask
/// `request`; why not, for Claude, if it may not.
pub fn may(request: &Request, right: FriendRight, name: &str) -> Result<(), String> {
    match needs(request) {
        Some(needed) if right >= needed => Ok(()),
        Some(needed) => Err(format!(
            "you work for {name}, a friend of the host whose right is `{}`: this needs `{}`. \
             Tell {name} the host can give it, and do nothing more for them",
            right_word(right),
            right_word(needed),
        )),
        None => Err(format!(
            "you work for {name}, a friend of the host: no right lets a friend do this (it acts \
             as the host). Tell {name} so, and do nothing more for them"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Map, Value};

    const ALL: [FriendRight; 4] = [
        FriendRight::None,
        FriendRight::Read,
        FriendRight::Propose,
        FriendRight::Build,
    ];

    fn friends_in(dir: &Path) -> Friends {
        let mut friends = Friends::default();
        friends.attach(Some(dir));
        friends
    }

    /// The least arguments a tool takes, read from its schema.
    fn least_arguments(schema: &Value) -> Map<String, Value> {
        let mut fields = Map::new();
        let required = schema["required"].as_array().cloned().unwrap_or_default();
        for name in required.iter().filter_map(Value::as_str) {
            let property = &schema["properties"][name];
            let value = match property["enum"]
                .as_array()
                .and_then(|values| values.first())
            {
                Some(first) => first.clone(),
                None => match property["type"].as_str() {
                    Some("integer") | Some("number") => json!(1),
                    Some("boolean") => json!(false),
                    Some("array") => json!([]),
                    Some("object") => Value::Object(least_arguments(property)),
                    _ => json!("x"),
                },
            };
            fields.insert(name.to_string(), value);
        }
        fields
    }

    /// A request for each tool of every kit that its least arguments make, by its name.
    fn requests_of_every_tool() -> Vec<(String, Request)> {
        use super::super::mcp::{self, Kit};
        let kits = [
            Kit::Claude,
            Kit::Director,
            Kit::Builder,
            Kit::Body,
            Kit::Inspector,
        ];
        let mut tools: Vec<Value> = kits
            .iter()
            .flat_map(|kit| mcp::tools_of(Some(0), *kit))
            .collect();
        tools.extend(mcp::tools(None));
        let mut requests: Vec<(String, Request)> = Vec::new();
        for tool in tools {
            let name = tool["name"].as_str().unwrap_or_default().to_string();
            if requests.iter().any(|(known, _)| *known == name) {
                continue;
            }
            let mut fields = least_arguments(&tool["inputSchema"]);
            fields.insert("op".into(), name.clone().into());
            if let Ok(request) = serde_json::from_value(Value::Object(fields)) {
                requests.push((name, request));
            }
        }
        requests
    }

    fn request(value: Value) -> Request {
        serde_json::from_value(value).expect("a request")
    }

    /// The bugs caught: a friend the host gave nothing talked to Claude, or one past their quota
    /// went on writing; an hour or a day later, they could not write again.
    #[test]
    fn a_friend_without_a_right_is_refused_and_one_over_quota_too() {
        let dir = tempfile::tempdir().unwrap();
        let mut friends = friends_in(dir.path());
        let now = 10 * DAY_MS;
        assert_eq!(friends.admit("Bob", now), Err(Refusal::NoRight));

        let quota = FriendQuota::default();
        friends.set("Bob", FriendRight::Read, quota);
        for at in 0..quota.messages_per_hour {
            assert!(friends.admit("bob", now + u64::from(at)).is_ok(), "{at}");
        }
        let full = now + u64::from(quota.messages_per_hour);
        assert_eq!(friends.admit("Bob", full), Err(Refusal::Messages));
        assert!(friends.tell_host_once("Bob"));
        assert!(!friends.tell_host_once("Bob"), "the host was told twice");
        assert!(friends.admit("Bob", now + HOUR_MS).is_ok(), "an hour later");

        friends.spend("Bob", quota.usd_per_day, now + HOUR_MS);
        assert_eq!(
            friends.admit("Bob", now + 2 * HOUR_MS),
            Err(Refusal::Spending)
        );
        assert!(friends.admit("Bob", now + DAY_MS).is_ok(), "a day later");
    }

    /// The bug caught: the rights given by the host were lost as the world closed, or a quota
    /// came back without bounds.
    #[test]
    fn a_right_is_kept_in_the_world_and_read_back() {
        let dir = tempfile::tempdir().unwrap();
        let mut friends = friends_in(dir.path());
        let quota = FriendQuota {
            messages_per_hour: 3,
            usd_per_day: 0.5,
        };
        friends.set("Bob", FriendRight::Propose, quota);
        friends.set(
            "Eve",
            FriendRight::Build,
            FriendQuota {
                messages_per_hour: u32::MAX,
                usd_per_day: f64::INFINITY,
            },
        );
        let mut again = friends_in(dir.path());
        assert_eq!(again.right_of("BOB"), FriendRight::Propose);
        assert_eq!(again.right_of("Ann"), FriendRight::None);
        let view = again.view(&["Ann".to_string()], DAY_MS);
        let bob = view.iter().find(|friend| friend.name == "Bob").unwrap();
        assert_eq!((bob.quota, bob.here), (quota, false));
        let eve = view.iter().find(|friend| friend.name == "Eve").unwrap();
        assert!(eve.quota.usd_per_day.is_finite());
        assert!(eve.quota.messages_per_hour < u32::MAX);
        assert!(view
            .iter()
            .any(|friend| friend.name == "Ann" && friend.here));
    }

    /// The bug caught: a right allowed something the right below it refused, so that taking a
    /// right back left more allowed than before.
    #[test]
    fn each_right_allows_what_the_one_below_does_and_more() {
        let requests = requests_of_every_tool();
        assert!(!requests.is_empty());
        for (name, request) in &requests {
            let allowed: Vec<bool> = ALL
                .iter()
                .map(|right| may(request, *right, "Bob").is_ok())
                .collect();
            assert!(!allowed[0], "{name} is allowed without a right");
            assert!(
                allowed.windows(2).all(|pair| pair[1] || !pair[0]),
                "{name}: {allowed:?}"
            );
        }
        // each right allows something the one below does not
        for pair in ALL.windows(2) {
            assert!(
                requests.iter().any(|(_, request)| {
                    may(request, pair[1], "Bob").is_ok() && may(request, pair[0], "Bob").is_err()
                }),
                "{pair:?}"
            );
        }
    }

    /// The bug caught: a friend had Claude move the host, play their hands or a body, undo their
    /// edits or run the commands of an operator, whatever their right.
    #[test]
    fn no_right_lets_a_friend_move_the_host_or_take_their_hand() {
        let refused = [
            json!({ "op": "teleport", "to": "0 80 0", "asked": "take me there" }),
            json!({ "op": "act", "steps": [] }),
            json!({ "op": "body_control", "body": "player", "action": "take_hand" }),
            json!({ "op": "undo" }),
            json!({ "op": "redo" }),
            json!({ "op": "start_agent", "title": "Me", "task": "play", "body": true }),
            json!({ "op": "start_agent", "title": "Old", "task": "", "resume": true }),
            json!({ "op": "command", "line": "/op Bob" }),
            json!({ "op": "command", "lines": ["/fill 0 0 0 1 1 1 stone", "/gamemode creative"] }),
            json!({ "op": "command", "line": "tp Bob 0 80 0" }),
            json!({ "op": "command", "line": "/undo" }),
        ];
        for value in refused {
            let request = request(value.clone());
            for right in ALL {
                assert!(
                    may(&request, right, "Bob").is_err(),
                    "{value} with {right:?}"
                );
            }
        }
        // what a builder friend does have: a box of blocks
        let fill = request(json!({ "op": "command", "line": "/fill 0 0 0 1 1 1 stone" }));
        assert!(may(&fill, FriendRight::Build, "Bob").is_ok());
        assert!(may(&fill, FriendRight::Propose, "Bob").is_err());
    }
}
