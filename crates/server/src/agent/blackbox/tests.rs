use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::super::claude::{Event, Failure, Usage};
use super::request::{self, is_follow_up, FOLLOW_MS};
use super::*;

/// A black box with a session open in `dir`, the folder of a bridge.
fn opened(dir: &Path) -> BlackBox {
    let blackbox = BlackBox::default();
    blackbox.set_world(WorldInfo {
        seed: Some(7),
        mode: "Survival".into(),
        difficulty: "Normal".into(),
        solo: true,
    });
    blackbox.open(dir, "My world", json!({ "claude": null }));
    blackbox
}

fn lines(file: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    text.lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect()
}

fn request_file(blackbox: &BlackBox, req: u32, name: &str) -> PathBuf {
    blackbox.request_dir(req).unwrap().join(name)
}

fn read_json(file: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
}

fn asked(message: &str) -> Setup {
    Setup {
        message: message.into(),
        context: format!("{message}\n[Game: {{}}]"),
        ..Default::default()
    }
}

fn ended(cost_usd: f64) -> Event {
    Event::Ended {
        ms: 10,
        turns: 2,
        words: "done".into(),
        usage: Usage {
            input: 5,
            output: 20,
            cost_usd,
            ..Default::default()
        },
    }
}

/// The bug caught: a line lost its place: not under the request its thread works on, or
/// without the fields every reader relies on.
#[test]
fn a_line_of_a_thread_goes_to_its_request_and_the_timeline_with_the_common_fields() {
    let dir = tempfile::tempdir().unwrap();
    let blackbox = opened(dir.path());
    blackbox.clock(1200, 7.5);
    let req = blackbox
        .begin(0, asked("build a tower"))
        .expect("a request");
    blackbox.record(
        Src::Brain,
        "need_raised",
        Some(0),
        json!({ "need": "torches" }),
    );
    // a thread that works on no request, and the server itself
    blackbox.record(Src::Body, "state", Some(3), json!({ "life": 20 }));
    blackbox.record(Src::World, "noon", None, Value::Null);

    let brain = lines(&request_file(&blackbox, req, "brain.jsonl"));
    assert_eq!(brain.len(), 1);
    let line = &brain[0];
    for field in ["t_ms", "tick", "day", "req", "thread", "src", "ev"] {
        assert!(line.get(field).is_some(), "{field}: {line}");
    }
    assert_eq!((&line["req"], &line["src"]), (&json!(req), &json!("brain")));
    assert_eq!(line["need"], "torches");
    assert_eq!(line["tick"], 1200);

    let timeline = lines(&blackbox.session_dir().unwrap().join(TIMELINE_FILE));
    let of = |ev: &str| {
        timeline
            .iter()
            .find(|line| line["ev"] == ev)
            .unwrap()
            .clone()
    };
    assert_eq!(of("need_raised")["req"], json!(req));
    assert!(of("state").get("req").is_none() && of("noon").get("thread").is_none());
    // the request's first line tells it was asked
    assert_eq!(of("asked")["message"], "build a tower");
}

/// The bug caught: an agent started for a request wrote its lines under none, or under the
/// request asked after.
#[test]
fn an_agent_put_to_work_on_a_request_writes_under_its_number() {
    let dir = tempfile::tempdir().unwrap();
    let blackbox = opened(dir.path());
    let first = blackbox.begin(0, asked("build a house")).unwrap();
    blackbox.work_on(1, first);
    blackbox.turn_end(0, TurnEnd::Done, true);
    // the watch wakes Claude while the agent works
    let watch = Setup {
        origin: Origin::Watch,
        ..asked("[Watch: night falls]")
    };
    let second = blackbox.begin(0, watch).unwrap();
    assert_ne!(first, second);
    blackbox.claude(1, &Event::Text("laying the walls".into()), None);
    assert_eq!(blackbox.request_of(1), Some(first));
    let claude = lines(&request_file(&blackbox, first, "claude.jsonl"));
    assert!(claude
        .iter()
        .any(|line| line["thread"] == 1 && line["ev"] == "text"));
    let request = blackbox.request(first).unwrap();
    assert!(request.threads.contains(&1));
    assert_eq!(request.outcome(), Outcome::Running);
}

/// The bug caught: Claude's events were cut or dropped: the arguments and the answers of the
/// tools, what it read and said, what it cost.
#[test]
fn every_event_of_claude_is_written_whole_and_its_cost_counts_in_the_request() {
    let dir = tempfile::tempdir().unwrap();
    let blackbox = opened(dir.path());
    let req = blackbox.begin(0, asked("build")).unwrap();
    let long = "x".repeat(TIMELINE_STRING * 3);
    let input = json!({ "cells": long });
    let events = [
        Event::Session("s-1".into()),
        Event::Read("build".into()),
        Event::Text("On it.".into()),
        Event::Called {
            tool: "build".into(),
            input: input.clone(),
        },
        Event::Answered {
            ok: false,
            text: long.clone(),
        },
        Event::Spent {
            message: "m-1".into(),
            usage: Usage::default(),
        },
        ended(0.25),
        Event::Failing,
        Event::Failed(Failure::Other("out of credit".into())),
    ];
    for event in &events {
        let answered = matches!(event, Event::Answered { .. }).then_some(("build", 40));
        blackbox.claude(0, event, answered);
    }
    let claude = lines(&request_file(&blackbox, req, "claude.jsonl"));
    let names: Vec<&str> = claude.iter().filter_map(|l| l["ev"].as_str()).collect();
    for event in &events {
        let (name, _) = request::claude_line(event, None);
        assert!(names.contains(&name), "{name}: {names:?}");
    }
    let called = claude.iter().find(|l| l["ev"] == "called").unwrap();
    assert_eq!(called["input"], input);
    let answered = claude.iter().find(|l| l["ev"] == "answered").unwrap();
    assert_eq!(
        (&answered["text"], &answered["tool"]),
        (&json!(long), &json!("build"))
    );
    // the timeline has them cut
    let timeline = lines(&blackbox.session_dir().unwrap().join(TIMELINE_FILE));
    let short = timeline.iter().find(|l| l["ev"] == "answered").unwrap();
    assert!(short["text"].as_str().unwrap().len() < long.len());

    blackbox.turn_end(0, TurnEnd::Failed("out of credit".into()), false);
    let written = read_json(&request_file(&blackbox, req, REQUEST_FILE));
    assert!((written["cost_usd"].as_f64().unwrap() - 0.25).abs() < 1e-9);
    assert_eq!(written["outcome"], "failed");
    assert!(written["refused"].as_u64() > Some(0) && written["calls"].as_u64() > Some(0));
    assert_eq!(written["message"], "build");
    assert!(written["context"].as_str().unwrap().contains("[Game:"));
}

/// The bug caught: a correction of the player was taken for a new request, and the one it
/// corrected for one that went well.
#[test]
fn a_message_that_corrects_the_last_follows_it_and_marks_it_corrected() {
    let dir = tempfile::tempdir().unwrap();
    let blackbox = opened(dir.path());
    let first = blackbox.begin(0, asked("build a tower")).unwrap();
    blackbox.turn_end(0, TurnEnd::Done, false);
    assert_eq!(blackbox.request(first).unwrap().outcome(), Outcome::Done);
    let second = blackbox.begin(0, asked("non, plus haute")).unwrap();
    let request = blackbox.request(second).unwrap();
    assert_eq!(request.follows, Some(first));
    let written = read_json(&request_file(&blackbox, first, REQUEST_FILE));
    assert_eq!(written["outcome"], "corrected");
    assert_eq!(written["corrected_by"], json!(second));
    // the watch follows nothing, and nothing follows it
    let watch = Setup {
        origin: Origin::Watch,
        ..asked("[Watch: night falls]")
    };
    let woken = blackbox.begin(0, watch).unwrap();
    assert_eq!(blackbox.request(woken).unwrap().follows, None);
    let third = blackbox.begin(0, asked("encore une")).unwrap();
    assert_eq!(blackbox.request(third).unwrap().follows, Some(second));
    // a friend's message never follows the host's
    let friend = Setup {
        origin: Origin::Friend("Alex".into()),
        ..asked("non")
    };
    let friend = blackbox.begin(0, friend).unwrap();
    assert_eq!(blackbox.request(friend).unwrap().follows, None);
}

#[test]
fn a_message_follows_soon_after_or_with_words_that_correct() {
    let late = Some(FOLLOW_MS * 3);
    assert!(is_follow_up(None, "build a tower"));
    assert!(is_follow_up(Some(FOLLOW_MS / 2), "build a tower"));
    assert!(!is_follow_up(late, "build a tower"));
    for message in [
        "Non, à gauche",
        "plutôt en pierre",
        "il manque le toit",
        "No.",
    ] {
        assert!(is_follow_up(late, message), "{message}");
    }
    // a word that only starts like one
    assert!(!is_follow_up(late, "nonante blocs"));
}

#[test]
fn the_language_of_a_message_is_guessed_from_its_words() {
    assert_eq!(request::guess_lang("non, plus haute"), Some("fr"));
    assert_eq!(request::guess_lang("construis une tour à côté"), Some("fr"));
    assert_eq!(request::guess_lang("build me a tower"), Some("en"));
    assert_eq!(request::guess_lang("42"), None);
}

/// The bug caught: the sessions piled up on the disk with no end.
#[test]
fn the_oldest_sessions_are_removed_as_one_opens() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join(SESSIONS_DIR);
    let extra = 5;
    for n in 0..KEPT_SESSIONS + extra {
        let session = root.join(format!("2000-01-01-00-{n:02}-old"));
        std::fs::create_dir_all(&session).unwrap();
        std::fs::write(session.join(SESSION_FILE), "{}").unwrap();
    }
    let blackbox = opened(dir.path());
    blackbox.record(Src::World, "opened", None, json!({}));
    let mut kept: Vec<String> = std::fs::read_dir(&root)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    kept.sort();
    assert!(kept.len() <= KEPT_SESSIONS, "{kept:?}");
    assert!(!kept.contains(&"2000-01-01-00-00-old".to_string()));
    let newest = format!("2000-01-01-00-{:02}-old", KEPT_SESSIONS + extra - 1);
    assert!(kept.contains(&newest), "{kept:?}");
    assert!(blackbox.session_dir().unwrap().exists());

    // past the bytes, the oldest go too
    let heavy = tempfile::tempdir().unwrap();
    for n in 0..3 {
        let session = heavy.path().join(format!("2000-01-0{n}"));
        std::fs::create_dir_all(&session).unwrap();
        std::fs::write(session.join(TIMELINE_FILE), vec![b'x'; 1000]).unwrap();
    }
    prune(heavy.path(), KEPT_SESSIONS, 1500);
    let left: Vec<_> = std::fs::read_dir(heavy.path()).unwrap().collect();
    assert_eq!(left.len(), 1);
    assert!(heavy.path().join("2000-01-02").exists());
}

/// The bug caught: the cost of writing was not known, to tell whether it slows the server's
/// ticks; the session did not tell its world.
#[test]
fn a_session_tells_its_world_and_what_writing_cost_its_ticks() {
    let dir = tempfile::tempdir().unwrap();
    let blackbox = opened(dir.path());
    let session = blackbox.session_dir().unwrap();
    let head = read_json(&session.join(SESSION_FILE));
    assert_eq!(
        (&head["seed"], &head["world"]),
        (&json!(7), &json!("My world"))
    );
    assert!(head["commit"].is_string() && head["mode"] == "Survival");
    for tick in 1..=20 {
        blackbox.clock(tick, 0.0);
        blackbox.record(Src::Body, "state", None, json!({ "tick": tick }));
    }
    let cost = blackbox.cost().unwrap();
    assert!(cost.ticks >= 20 && cost.lines >= 20 && cost.bytes > 0);
    blackbox.close();
    assert!(!blackbox.is_open());
    let head = read_json(&session.join(SESSION_FILE));
    assert!(head["cost"]["ms_per_tick"].is_number() && head["ended_at"].is_string());
    // closed, nothing more is written
    blackbox.record(Src::Body, "late", None, json!({}));
    let timeline = lines(&session.join(TIMELINE_FILE));
    assert!(timeline.iter().all(|line| line["ev"] != "late"));
}

/// The bug caught: a black box that cannot write panicked the server, or tried at each line.
#[test]
fn a_session_that_cannot_be_written_breaks_quietly() {
    let dir = tempfile::tempdir().unwrap();
    // the folder of the sessions is a file
    std::fs::write(dir.path().join(SESSIONS_DIR), "").unwrap();
    let blackbox = opened(dir.path());
    blackbox.record(Src::World, "x", None, json!({}));
    assert!(blackbox.begin(0, asked("hello")).is_none());
    assert!(!blackbox.is_open());
    blackbox.open(dir.path(), "again", Value::Null);
    assert!(!blackbox.is_open());
}

#[test]
fn nothing_is_written_while_no_session_is_open() {
    let blackbox = BlackBox::default();
    blackbox.record(Src::World, "x", Some(0), json!({}));
    assert!(blackbox.begin(0, asked("hello")).is_none());
    assert_eq!(blackbox.request_of(0), None);
    assert!(blackbox.session_dir().is_none());
}

/// Not a test of behaviour: what writing a busy request costs a tick, printed for the report
/// of the lot (`--ignored --nocapture`). A tick of a request at work writes a few lines at most.
#[test]
#[ignore = "measure: prints the cost of writing"]
fn measure_the_cost_of_writing_a_tick() {
    let dir = tempfile::tempdir().unwrap();
    let blackbox = opened(dir.path());
    let req = blackbox.begin(0, asked("build a tower")).unwrap();
    let ticks = 20_000;
    let answer = "y".repeat(1500);
    for tick in 1..=ticks {
        blackbox.clock(tick, tick as f64 / 24_000.0);
        // a call and its answer every 20 ticks (a second), a body line every 5 s
        if tick % 20 == 0 {
            let called = Event::Called {
                tool: "body_go".into(),
                input: json!({ "to": [1, 2, 3] }),
            };
            blackbox.claude(0, &called, None);
            let answered = Event::Answered {
                ok: true,
                text: answer.clone(),
            };
            blackbox.claude(0, &answered, Some(("body_go", 50)));
        }
        if tick % 100 == 0 {
            blackbox.record(
                Src::Body,
                "state",
                Some(0),
                json!({ "life": 20, "at": [1, 2, 3] }),
            );
            blackbox.turn_end(0, TurnEnd::Done, true);
        }
    }
    let cost = blackbox.cost().unwrap();
    let request = std::fs::metadata(request_file(&blackbox, req, REQUEST_FILE)).unwrap();
    let claude = std::fs::read_to_string(request_file(&blackbox, req, "claude.jsonl")).unwrap();
    for line in claude.lines().take(2) {
        println!("{}", cut_strings(serde_json::from_str(line).unwrap(), 80));
    }
    println!(
        "ticks {} lines {} bytes {} spent {:?} ms/tick {:.4} request.json {} bytes",
        cost.ticks,
        cost.lines,
        cost.bytes,
        cost.spent,
        cost.ms_per_tick(),
        request.len()
    );
}
