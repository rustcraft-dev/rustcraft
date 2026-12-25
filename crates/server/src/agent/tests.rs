use std::sync::mpsc;

use bevy::math::{IVec3, Vec3};
use serde_json::json;
use shared::world::{BlockId, ChunkMap};
use shared::CHUNK_SIZE;

use super::api::*;
use super::http::{answer, parse_head, Call, Head};

const TOKEN: &str = "0123456789abcdef";
const PING: &[u8] = br#"{"op":"ping"}"#;

/// A POST to `/` bearing `token`, if any.
fn post(token: Option<&str>) -> Head {
    Head {
        method: "POST".into(),
        path: "/".into(),
        authorization: token.map(|token| format!("Bearer {token}")),
        ..Default::default()
    }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

#[test]
fn a_request_head_is_read_whatever_the_case_of_its_headers() {
    let head = parse_head(
        "POST / HTTP/1.1\r\nhost: 127.0.0.1\r\ncontent-LENGTH: 12\r\n\
         AUTHORIZATION: Bearer abc\r\nConnection: Close\r\n",
    )
    .unwrap();
    assert_eq!(head.method, "POST");
    assert_eq!(head.path, "/");
    assert_eq!(head.content_length, Some(12));
    assert_eq!(head.authorization.as_deref(), Some("Bearer abc"));
    assert!(head.close);
    assert!(!head.chunked);
    // HTTP/1.0 closes unless it asks to keep the connection
    assert!(parse_head("POST / HTTP/1.0\r\n").unwrap().close);
    assert!(
        !parse_head("POST / HTTP/1.0\r\nConnection: keep-alive\r\n")
            .unwrap()
            .close
    );
}

#[test]
fn a_head_that_is_no_http_request_is_refused() {
    for wrong in [
        "",
        "hello",
        "GET / SPDY/3\r\n",
        "POST / HTTP/1.1 extra\r\n",
        "POST / HTTP/1.1\r\nno colon\r\n",
        "POST / HTTP/1.1\r\nContent-Length: many\r\n",
    ] {
        assert!(parse_head(wrong).is_err(), "{wrong:?}");
    }
}

#[test]
fn a_request_without_the_token_never_reaches_the_server() {
    let (calls, received) = mpsc::channel::<Call>();
    let lowercase = Head {
        authorization: Some(format!("bearer {TOKEN}")),
        ..post(None)
    };
    let bare = Head {
        authorization: Some(TOKEN.to_string()),
        ..post(None)
    };
    for head in [
        post(None),
        post(Some("wrong")),
        post(Some("")),
        lowercase,
        bare,
    ] {
        let (status, value) = answer(&head, PING, TOKEN, &calls);
        assert_eq!(status, 401, "{head:?}");
        assert_eq!(value["ok"], false);
    }
    let elsewhere = Head {
        path: "/other".into(),
        ..post(Some(TOKEN))
    };
    assert_eq!(answer(&elsewhere, PING, TOKEN, &calls).0, 404);
    let get = Head {
        method: "GET".into(),
        ..post(Some(TOKEN))
    };
    assert_eq!(answer(&get, PING, TOKEN, &calls).0, 405);
    assert!(received.try_recv().is_err());
}

#[test]
fn a_body_that_is_no_request_is_refused_before_the_server() {
    let (calls, received) = mpsc::channel::<Call>();
    for body in [
        &b"not json"[..],
        br#"{"op":"fly"}"#,
        br#"{"op":"blocks","min":[0,0,0]}"#,
        br#"{"op":"say","text":"hi","colour":"red"}"#,
        br#"{"op":"build","palette":["stone"],"cells":[0,0,0.5,0]}"#,
    ] {
        let (status, _) = answer(&post(Some(TOKEN)), body, TOKEN, &calls);
        assert_eq!(status, 400, "{}", String::from_utf8_lossy(body));
    }
    assert!(received.try_recv().is_err());
}

#[test]
fn a_request_bearing_the_token_gets_the_answer_of_the_server() {
    let (calls, received) = mpsc::channel::<Call>();
    let server = std::thread::spawn(move || {
        let call = received.recv().unwrap();
        let request = call.request.clone();
        call.reply.send(ok(json!({ "world": "test" })));
        request
    });
    let (status, value) = answer(&post(Some(TOKEN)), PING, TOKEN, &calls);
    assert_eq!(server.join().unwrap(), Request::Ping);
    assert_eq!(status, 200);
    assert_eq!(value["ok"], true);
    assert_eq!(value["world"], "test");
}

#[test]
fn a_closed_bridge_says_so() {
    let (calls, received) = mpsc::channel::<Call>();
    drop(received);
    assert_eq!(answer(&post(Some(TOKEN)), PING, TOKEN, &calls).0, 503);
    // a request taken, whose answer the bridge dropped as it closed
    let (calls, received) = mpsc::channel::<Call>();
    let server = std::thread::spawn(move || drop(received.recv().unwrap()));
    assert_eq!(answer(&post(Some(TOKEN)), PING, TOKEN, &calls).0, 503);
    server.join().unwrap();
}

/// The cells of a build without shapes, on a world where nothing is loaded.
fn build(palette: &[String], cells: &[i32]) -> Result<crate::world_edit::CellEdit, String> {
    cell_edit(&ChunkMap::default(), palette, cells, &[])
}

#[test]
fn a_build_with_a_wrong_cell_or_block_is_refused() {
    let stone = names(&["stone"]);
    assert_eq!(build(&stone, &[]).map(|edit| edit.len()), Ok(0));
    assert!(
        build(&stone, &[0, 0, 0]).is_err(),
        "a cell without its block"
    );
    assert!(build(&stone, &[0, 0, 0, 1]).is_err(), "out of the palette");
    assert!(build(&stone, &[0, 0, 0, -1]).is_err());
    assert!(build(&names(&["no_such_block"]), &[]).is_err());
    assert!(build(&names(&["stone@sideways"]), &[]).is_err());
}

#[test]
fn a_door_is_built_whole_and_a_fence_may_be() {
    let door = BlockId::all()
        .find(|id| id.door_top().is_some())
        .expect("a door");
    let built = build(&names(&[door.name().unwrap()]), &[0, 0, 0, 0]).unwrap();
    let top = built.at(IVec3::Y).flatten().map(|block| block.id);
    assert_eq!(top, door.door_top());
    let fence = BlockId::all().find(|id| id.is_tall() && id.name().is_some());
    let fence = fence.and_then(|id| id.name()).expect("a fence");
    assert!(build(&names(&[fence]), &[0, 0, 0, 0]).is_ok());
}

/// The bug caught: the agents' blocks came out turned otherwise than they named them, or named
/// otherwise than they read them back.
#[test]
fn every_block_that_turns_is_built_from_the_side_named_and_read_back_so() {
    use crate::network::names::{agent_block, agent_name};
    use shared::players::blocks::{placed_from, side_placed_from};
    use shared::world::world_edit::may_put;
    let mut turning = 0;
    for id in BlockId::all() {
        let Some(name) = id.name() else { continue };
        for (word, side) in [
            ("north", IVec3::NEG_Z),
            ("south", IVec3::Z),
            ("east", IVec3::X),
            ("west", IVec3::NEG_X),
        ] {
            let Some(placed) = placed_from(id, side) else {
                continue;
            };
            if side_placed_from(&placed).is_none() || !may_put(&placed) {
                continue;
            }
            turning += 1;
            let cell = format!("{name}@{word}");
            let built = build(&names(&[cell.as_str()]), &[0, 0, 0, 0]).unwrap();
            let block = built.at(IVec3::ZERO).flatten();
            assert_eq!(
                block.map(|b| (b.id, b.direction, b.level)),
                Some((placed.id, placed.direction, placed.level)),
                "{cell}"
            );
            assert_eq!(agent_name(&placed), cell);
            assert_eq!(agent_block(&agent_name(&placed)), Ok(placed), "{cell}");
        }
        // named without a side, it is placed from the north
        if let Some(north) = placed_from(id, IVec3::NEG_Z).filter(may_put) {
            if side_placed_from(&north).is_some() {
                assert_eq!(agent_block(name), Ok(north), "{name}");
            }
        }
    }
    assert!(turning > 0, "some block turns");
}

#[test]
fn a_cell_given_twice_is_one_cell_of_the_build() {
    let edit = build(
        &names(&["stone", "air"]),
        &[0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1],
    )
    .unwrap();
    assert_eq!(edit.len(), 2);
}

#[test]
fn what_blocks_reads_a_build_takes_back() {
    let mut chunks = ChunkMap::with_loaded_region(IVec3::ZERO, IVec3::splat(CHUNK_SIZE - 1));
    chunks.fill_box(IVec3::ZERO, IVec3::new(1, 0, 0), BlockId::Stone);
    // x from -1, in a chunk not loaded, to 1; y from 0 to 1; one z
    let read = read_blocks(&chunks, [1, 1, 0], [-1, 0, 0]);
    assert_eq!(read["ok"], true);
    assert_eq!(read["min"], json!([-1, 0, 0]));
    assert_eq!(read["size"], json!([3, 2, 1]));
    let palette: Vec<String> = serde_json::from_value(read["palette"].clone()).unwrap();
    let cells: Vec<i64> = serde_json::from_value(read["cells"].clone()).unwrap();
    assert_eq!(palette[0], "air");
    // in the order of x, then z, then y
    let cell = |x: i32, y: i32| cells[(y * 3 + x + 1) as usize];
    assert_eq!(cell(-1, 0), -1, "a cell of a chunk not loaded");
    assert_eq!(cell(0, 1), 0, "air");
    assert_eq!(cell(0, 0), cell(1, 0));
    assert!(cell(0, 0) > 0);
    // the palette read is one a build takes
    let back: Vec<i32> = [0, 0, 0, cell(0, 0) as i32].into();
    assert_eq!(build(&palette, &back).map(|edit| edit.len()), Ok(1));
}

#[test]
fn a_read_too_large_is_refused() {
    let chunks = ChunkMap::default();
    let side = (READ_CELLS as f64).cbrt() as i32 + 1;
    let read = read_blocks(&chunks, [0, 0, 0], [side, side, side]);
    assert_eq!(read["ok"], false);
}

#[test]
fn the_facing_follows_the_compass_north_toward_minus_z() {
    assert_eq!(cardinal(Vec3::NEG_Z), "north");
    assert_eq!(cardinal(Vec3::Z), "south");
    assert_eq!(cardinal(Vec3::X), "east");
    assert_eq!(cardinal(Vec3::NEG_X), "west");
    // looking down, a little ahead
    assert_eq!(cardinal(Vec3::new(0.1, -1.0, 0.0)), "east");
}

#[test]
fn the_agent_never_speaks_under_a_players_or_the_servers_name() {
    let taken = ["Ada", crate::network::commands::SERVER_AUTHOR];
    let allowed = |name: &str| say_name_allowed(name, taken.iter().copied());
    assert!(allowed(DEFAULT_SAY_NAME));
    assert!(allowed("Claude 2"));
    assert!(!allowed("ada"));
    assert!(!allowed(
        &crate::network::commands::SERVER_AUTHOR.to_uppercase()
    ));
    assert!(!allowed(""));
    assert!(!allowed(" Claude"));
    assert!(!allowed(&"x".repeat(SAY_NAME_CHARS + 1)));
    assert!(!allowed("<b>Claude</b>"));
}

/// A POST to `/mcp` bearing the token.
fn post_mcp() -> Head {
    Head {
        path: "/mcp".into(),
        ..post(Some(TOKEN))
    }
}

#[test]
fn an_mcp_client_is_answered_its_version_and_the_tools_of_the_bridge() {
    let (calls, received) = mpsc::channel::<Call>();
    let initialize = br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2099-01-01","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}"#;
    let (status, value) = answer(&post_mcp(), initialize, TOKEN, &calls);
    assert_eq!(status, 200);
    assert_eq!(value["id"], 1);
    assert_eq!(value["result"]["protocolVersion"], "2099-01-01");
    assert_eq!(
        value["result"]["serverInfo"]["name"],
        super::mcp::SERVER_NAME
    );
    // a notification is taken, with nothing to answer
    let initialized = br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    assert_eq!(
        answer(&post_mcp(), initialized, TOKEN, &calls),
        (202, serde_json::Value::Null)
    );
    let list = br#"{"jsonrpc":"2.0","id":"two","method":"tools/list"}"#;
    let (_, value) = answer(&post_mcp(), list, TOKEN, &calls);
    assert_eq!(value["id"], "two");
    let tools = value["result"]["tools"].as_array().expect("tools");
    assert!(!tools.is_empty());
    for tool in tools {
        assert!(tool["description"]
            .as_str()
            .is_some_and(|text| !text.is_empty()));
        assert_eq!(tool["inputSchema"]["type"], "object", "{tool}");
    }
    // without the token, nothing
    let bare = Head {
        authorization: None,
        ..post_mcp()
    };
    assert_eq!(answer(&bare, list, TOKEN, &calls).0, 401);
    assert!(received.try_recv().is_err());
}

#[test]
fn the_call_of_a_tool_is_the_request_of_the_same_name() {
    use super::mcp::{read_as, Kit, Rpc};
    let call = |name: &str, arguments: serde_json::Value| {
        let message = json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call",
            "params": { "name": name, "arguments": arguments } });
        read_as(message.to_string().as_bytes(), None, Kit::Body)
    };
    assert_eq!(
        call("here", json!({})),
        Rpc::Call {
            id: json!(7),
            request: Request::Here
        }
    );
    assert_eq!(
        call("blocks", json!({ "min": [0, 1, 2], "max": [3, 4, 5] })),
        Rpc::Call {
            id: json!(7),
            request: Request::Blocks {
                min: [0, 1, 2],
                max: [3, 4, 5]
            }
        }
    );
    // wrong arguments are the tool's error, for the model to read and fix
    let Rpc::Answer(wrong) = call("blocks", json!({ "min": [0, 1] })) else {
        panic!("answered at once");
    };
    assert_eq!(wrong["result"]["isError"], true);
    // no tool of that name: neither an unknown request nor one the tools leave out
    for name in ["fly", "say", "ping"] {
        let Rpc::Answer(unknown) = call(name, json!({})) else {
            panic!("answered at once");
        };
        assert!(unknown["error"]["code"].is_i64(), "{name}: {unknown}");
    }
    // what the server answered goes back as the text of the result
    let refused = super::mcp::tool_result(json!(7), &error("no"));
    assert_eq!(refused["result"]["isError"], true);
    let done = super::mcp::tool_result(json!(7), &ok(json!({ "changed": 3 })));
    assert_eq!(done["result"]["isError"], false);
    let text = done["result"]["content"][0]["text"].as_str().unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(text).unwrap()["changed"],
        3
    );
}

/// The names of the tools the thread `thread` is served with the kit `kit`.
fn tool_names(thread: Option<u32>, kit: super::mcp::Kit) -> Vec<String> {
    let tools = super::mcp::tools_of(thread, kit);
    let names = tools.iter().filter_map(|tool| tool["name"].as_str());
    names.map(str::to_string).collect()
}

/// The bugs caught: Claude could do the work of a place itself, or not even a small build; an
/// agent could direct others; the body of an agent was not its own.
#[test]
fn claude_builds_small_things_itself_and_hands_large_ones_over() {
    use super::mcp::{read_as, tools_of, Kit, Rpc, DIRECT, WORK};
    use shared::claude::MAIN_THREAD;
    let kit = |thread| match thread {
        Some(MAIN_THREAD) => Kit::Claude,
        _ => Kit::Body,
    };
    let names = |thread| tool_names(thread, kit(thread));
    let (claude, agent) = (names(Some(MAIN_THREAD)), names(Some(1)));
    for tool in names(None) {
        assert!(agent.contains(&tool), "an agent has the tools of the world");
    }
    // only a thread is told where its player asked to go; an outside agent has `/tp`
    assert!(!names(None).iter().any(|name| name == "teleport"));
    assert!([&claude, &agent]
        .iter()
        .all(|all| all.iter().any(|name| name == "teleport")));
    for directing in ["start_agent", "tell_agent", "stop_agent"] {
        assert!(claude.iter().any(|name| name == directing));
        assert!(!agent.iter().any(|name| name == directing));
    }
    // Claude lays a small build itself; the work over a place or with hands is the agents'
    for work in WORK {
        assert!(agent.iter().any(|name| name == work), "{work}");
        let direct = DIRECT.contains(&work);
        assert_eq!(claude.iter().any(|name| name == work), direct, "{work}");
    }
    // with the direct mode off, Claude only directs
    let director = tool_names(Some(MAIN_THREAD), Kit::Director);
    assert!(!director.iter().any(|name| WORK.contains(&name.as_str())));
    assert!(director.iter().any(|name| name == "start_agent"));
    // Claude plays the player and the Claude player; an agent only a body of its own
    for playing in ["body_control", "body_state"] {
        assert!(claude.iter().any(|name| name == playing));
    }
    let bodies_named = |thread| -> Vec<serde_json::Value> {
        tools_of(thread, kit(thread))
            .iter()
            .filter_map(|tool| tool["inputSchema"]["properties"].get("body").cloned())
            .flat_map(|body| body["enum"].as_array().cloned().unwrap_or_default())
            .collect()
    };
    let agent_bodies = bodies_named(Some(1));
    assert!(!agent_bodies.is_empty());
    assert!(
        agent_bodies.iter().all(|body| body == "self"),
        "{agent_bodies:?}"
    );
    assert!(!bodies_named(Some(MAIN_THREAD))
        .iter()
        .any(|body| body == "self"));
    let build = br#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"build","arguments":{"palette":["stone"],"cells":[0,0,0,0]}}}"#;
    for thread in [1, MAIN_THREAD].map(Some) {
        let read = read_as(build, thread, kit(thread));
        assert!(matches!(read, Rpc::Call { .. }));
    }
    let terraform = br#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"terraform","arguments":{}}}"#;
    let Rpc::Answer(refused) = read_as(terraform, Some(MAIN_THREAD), Kit::Claude) else {
        panic!("Claude has no terraform");
    };
    assert!(refused["error"]["code"].is_i64(), "{refused}");
}

/// The bugs caught: an agent without a body was served the tools of the bodies (thousands of
/// tokens at each of its turns) or could call them; one with a body lost them.
#[test]
fn a_builder_without_a_body_has_no_body_tools_and_one_with_a_body_has_them() {
    use super::mcp::{read_as, Kit, Rpc, WORK};
    let builder = tool_names(Some(1), Kit::Builder);
    let body = tool_names(Some(1), Kit::Body);
    let of_bodies: Vec<String> = super::body::agent_tools()
        .iter()
        .chain(&super::brain::goal::tools(true))
        .chain([&super::body::team_board_tool()])
        .filter_map(|tool| tool["name"].as_str().map(str::to_string))
        .collect();
    assert!(!of_bodies.is_empty());
    for name in &of_bodies {
        assert!(!builder.contains(name), "{name} served to a builder");
        assert!(body.contains(name), "{name} not served to a body");
    }
    for work in WORK {
        assert!(builder.iter().any(|name| name == work), "{work}");
    }
    // the rest is the same: a builder is a body less its body
    let rest: Vec<&String> = body
        .iter()
        .filter(|name| !of_bodies.contains(name))
        .collect();
    assert_eq!(rest, builder.iter().collect::<Vec<_>>());
    // a builder is refused the tool itself; a body has it (and reads its arguments)
    let state = br#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"body_state","arguments":{"body":"self"}}}"#;
    let no_tool = |rpc: Rpc| matches!(rpc, Rpc::Answer(answer) if answer["error"]["code"].is_i64());
    assert!(no_tool(read_as(state, Some(1), Kit::Builder)));
    assert!(!no_tool(read_as(state, Some(1), Kit::Body)));
}

/// The bugs caught: a path written for a kit was read as another's, or a kit was given to a
/// thread whose part it is not (an inspector's for Claude, Claude's for an agent).
#[test]
fn the_path_of_a_thread_names_its_kit_and_no_other() {
    use super::mcp::Kit;
    use shared::claude::MAIN_THREAD;
    let kits = [
        Kit::Claude,
        Kit::Director,
        Kit::Builder,
        Kit::Body,
        Kit::Inspector,
    ];
    for kit in kits {
        let claude = matches!(kit, Kit::Claude | Kit::Director);
        let thread = if claude { MAIN_THREAD } else { 3 };
        assert_eq!(Kit::of_path(thread, kit.suffix()), Some(kit), "{kit:?}");
        let other = if claude { 3 } else { MAIN_THREAD };
        assert_ne!(Kit::of_path(other, kit.suffix()), Some(kit), "{kit:?}");
    }
    assert_eq!(Kit::of_path(3, "/nothing"), None);
}

#[test]
fn the_call_of_a_tool_comes_with_the_thread_of_its_path() {
    // a tool every kit has, the inspector's too
    let here = br#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"blocks","arguments":{"min":[0,0,0],"max":[1,1,1]}}}"#;
    let paths = [
        ("/mcp", None),
        ("/mcp/0", Some(0)),
        ("/mcp/12", Some(12)),
        ("/mcp/12/build", Some(12)),
        ("/mcp/12/inspect", Some(12)),
    ];
    for (path, thread) in paths {
        let (calls, received) = mpsc::channel::<Call>();
        let server = std::thread::spawn(move || {
            let call = received.recv().unwrap();
            call.reply.send(ok(json!({})));
            call.thread
        });
        let head = Head {
            path: path.into(),
            ..post_mcp()
        };
        assert_eq!(answer(&head, here, TOKEN, &calls).0, 200);
        assert_eq!(server.join().unwrap(), thread, "{path}");
    }
    let (calls, _received) = mpsc::channel::<Call>();
    for path in [
        "/mcp/",
        "/mcp/x",
        "/mcpx",
        "/mcp/-1",
        "/mcp/0/build",
        "/mcp/3/x",
    ] {
        let head = Head {
            path: path.into(),
            ..post_mcp()
        };
        assert_eq!(answer(&head, here, TOKEN, &calls).0, 404, "{path}");
    }
}

#[test]
fn the_call_of_a_tool_waits_for_the_answer_of_the_server() {
    let (calls, received) = mpsc::channel::<Call>();
    let server = std::thread::spawn(move || {
        let call = received.recv().unwrap();
        let request = call.request.clone();
        call.reply.send(ok(json!({ "undo": 1 })));
        request
    });
    let undo = br#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"undo"}}"#;
    let (status, value) = answer(&post_mcp(), undo, TOKEN, &calls);
    assert_eq!(server.join().unwrap(), Request::Undo);
    assert_eq!(status, 200);
    assert_eq!(value["result"]["isError"], false);
}

mod claude {
    use super::super::api::cell_edit;
    use super::super::claude::{chat_lines, Event, Failure, Reading, Told};
    use super::super::guide;
    use shared::messages::CHAT_MAX_MESSAGE_LENGTH;
    use shared::world::ChunkMap;

    fn read(lines: &[&str]) -> (Vec<Event>, Reading) {
        let mut reading = Reading::default();
        let events = lines
            .iter()
            .flat_map(|line| reading.events_of(line))
            .collect();
        (events, reading)
    }

    #[test]
    fn the_output_of_claude_code_tells_its_conversation_and_its_texts() {
        let (events, reading) = read(&[
            r#"{"type":"system","subtype":"init","session_id":"abc","tools":[]}"#,
            r#"{"type":"rate_limit_event","rate_limit_info":{}}"#,
            r#"{"type":"assistant","message":{"content":[{"type":"thinking","thinking":""},{"type":"text","text":" On it. "},{"type":"tool_use","name":"mcp__rustcraft__here","input":{}}]}}"#,
            r#"{"type":"user","message":{"content":[{"type":"tool_result","content":[{"type":"text","text":"{\"ok\":true}"}]}]}}"#,
            r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"mcp__rustcraft__command","input":{"line":"/time set day"}}]}}"#,
            r#"{"type":"user","message":{"content":[{"type":"tool_result","content":"no such time","is_error":true}]}}"#,
            r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Done: a house."}]}}"#,
            "not json",
            r#"{"type":"result","subtype":"success","is_error":false,"result":"Done: a house.","duration_ms":4200,"num_turns":3}"#,
        ]);
        assert_eq!(
            events,
            [
                Event::Session("abc".into()),
                Event::Text("On it.".into()),
                Event::Called {
                    tool: "here".into(),
                    input: serde_json::json!({})
                },
                Event::Answered {
                    ok: true,
                    text: r#"{"ok":true}"#.into()
                },
                Event::Called {
                    tool: "command".into(),
                    input: serde_json::json!({ "line": "/time set day" })
                },
                Event::Answered {
                    ok: false,
                    text: "no such time".into()
                },
                Event::Text("Done: a house.".into()),
                Event::Ended {
                    ms: 4200,
                    turns: 3,
                    words: "Done: a house.".into(),
                    usage: Default::default(),
                },
            ]
        );
        assert_eq!(reading.end(""), None);
    }

    /// The result of an answer that used `answer` tokens, its process telling a total of
    /// `total` dollars and `all` tokens, as Claude Code does.
    fn result(total: f64, answer: u64, all: u64) -> String {
        serde_json::json!({
            "type": "result",
            "is_error": false,
            "result": "done",
            "total_cost_usd": total,
            "usage": { "input_tokens": answer, "output_tokens": 0 },
            "modelUsage": { "a-model": { "inputTokens": all, "outputTokens": 0 } },
        })
        .to_string()
    }

    /// The costs of the answers `lines` tell, and the last total.
    fn costs(reading: &mut Reading, lines: &[String]) -> (Vec<f64>, Told) {
        let mut costs = Vec::new();
        let mut told = Told::default();
        for line in lines {
            for event in reading.events_of(line) {
                if let Event::Ended { usage, .. } = event {
                    costs.push(usage.cost_usd);
                    told = usage.told;
                }
            }
        }
        (costs, told)
    }

    fn near(a: &[f64], b: &[f64]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9)
    }

    /// The bug caught: each answer was counted with the cost of all those before it in its
    /// process, Claude Code telling in each `result` the total of its process: the game showed
    /// $1.99 for $0.44. An answer counts what the total rose by; a process that resumed a
    /// conversation and took its total back counts only its own answers, one that did not take
    /// it back all it tells.
    #[test]
    fn each_answer_counts_its_own_cost_and_not_the_total_of_its_process() {
        let mut reading = Reading::default();
        let lines = [
            result(0.10, 1000, 1000),
            result(0.25, 1500, 2500),
            result(0.30, 500, 3000),
        ];
        let (first, told) = costs(&mut reading, &lines);
        assert!(near(&first, &[0.10, 0.15, 0.05]), "{first:?}");
        assert!((first.iter().sum::<f64>() - told.usd).abs() < 1e-9);

        // resumed: the total taken back, then not
        let (taken_back, _) = costs(
            &mut Reading::resuming(Some(told)),
            &[result(0.40, 1000, 4000)],
        );
        assert!(near(&taken_back, &[0.10]), "{taken_back:?}");
        let (anew, _) = costs(
            &mut Reading::resuming(Some(told)),
            &[result(0.08, 1000, 1000)],
        );
        assert!(near(&anew, &[0.08]), "{anew:?}");
        // taken back, what it was told to cost unknown (the world opened again): the share of
        // the answer's tokens
        let (unknown, _) = costs(
            &mut Reading::resuming(None),
            &[result(0.40, 10_000, 40_000)],
        );
        assert!(near(&unknown, &[0.10]), "{unknown:?}");
    }

    #[test]
    fn a_message_told_back_is_read_and_not_an_answer_of_a_tool() {
        let (events, _) = read(&[
            r#"{"type":"user","isReplay":true,"message":{"role":"user","content":"one\ntwo"}}"#,
            r#"{"type":"user","isReplay":true,"message":{"role":"user","content":[{"type":"text","text":"three"}]}}"#,
        ]);
        assert_eq!(
            events,
            [Event::Read("one\ntwo".into()), Event::Read("three".into())]
        );
    }

    #[test]
    fn a_process_that_dies_in_its_second_answer_failed() {
        let init = r#"{"type":"system","subtype":"init","session_id":"abc"}"#;
        let result = r#"{"type":"result","subtype":"success","is_error":false,"result":"done"}"#;
        let (_, reading) = read(&[init, result]);
        assert_eq!(reading.end(""), None);
        let (_, reading) = read(&[init, result, init]);
        assert!(matches!(reading.end(""), Some(Failure::Other(_))));
    }

    #[test]
    fn the_thread_shows_calls_and_answers_short() {
        use super::super::claude::{answer_detail, call_detail, DETAIL_CHARS};
        use serde_json::json;
        assert_eq!(
            call_detail("command", &json!({ "line": "/time set day" })),
            "/time set day"
        );
        assert_eq!(call_detail("here", &json!({})), "");
        let build = call_detail(
            "build",
            &json!({ "palette": ["stone", "glass"], "cells": [0, 0, 0, 0, 1, 0, 0, 1] }),
        );
        assert!(
            build.contains("stone") && build.contains("glass"),
            "{build}"
        );
        // a long argument or answer is cut
        let long = "x".repeat(DETAIL_CHARS * 3);
        assert!(
            call_detail("command", &json!({ "line": long }))
                .chars()
                .count()
                <= DETAIL_CHARS + 1
        );
        assert!(answer_detail(&long).chars().count() <= DETAIL_CHARS + 1);
        // an error is its text; the answer of a command, the server's text alone
        assert_eq!(
            answer_detail(r#"{"ok":false,"error":"too far"}"#),
            "too far"
        );
        assert_eq!(
            answer_detail(r#"{"ok":true,"answer":"Set the time"}"#),
            "Set the time"
        );
        assert_eq!(answer_detail(r#"{"ok":true}"#), "");
        // the cells of a read are counted, not shown
        let cells: Vec<u32> = (0..1000).collect();
        let read =
            answer_detail(&json!({ "ok": true, "size": [10, 10, 10], "cells": cells }).to_string());
        assert!(read.contains("size") && !read.contains("999"), "{read}");
    }

    #[test]
    fn the_guide_tells_the_slot_of_each_piece_of_armour() {
        let guide = guide::agent("player", "world");
        for piece in shared::players::armour::ArmourPiece::ALL {
            assert!(
                guide.contains(&piece.slot().to_string()),
                "{piece:?} in {guide}"
            );
        }
    }

    #[test]
    fn a_failure_of_claude_code_is_told_once() {
        // signed out: the error in a message, then in the result
        let (events, _) = read(&[
            r#"{"type":"system","subtype":"init","session_id":"abc"}"#,
            r#"{"type":"assistant","message":{"content":[{"type":"text","text":"Not logged in"}]},"error":"authentication_failed"}"#,
            r#"{"type":"result","subtype":"success","is_error":true,"result":"Not logged in"}"#,
        ]);
        assert_eq!(events[1..], [Event::Failed(Failure::NotSignedIn)]);
        // an error in the result with no text: its errors tell why, else its kind
        let (events, reading) =
            read(&[r#"{"type":"result","subtype":"error_during_execution","is_error":true}"#]);
        assert_eq!(events, [Event::Failing]);
        assert_eq!(
            reading.end("No conversation found with session ID: abc\n"),
            Some(Failure::Other(
                "No conversation found with session ID: abc".into()
            ))
        );
        assert_eq!(
            reading.end(""),
            Some(Failure::Other("error_during_execution".into()))
        );
        // a result with no error ends well, whatever the errors say
        let (_, reading) = read(&[r#"{"type":"result","subtype":"success","is_error":false}"#]);
        assert_eq!(reading.end("a warning\n"), None);
        // an output that ended with no result: the last line of the errors
        let (events, reading) = read(&[]);
        assert!(events.is_empty());
        let outdated = reading.end("Usage: claude\nerror: unknown option '--restricted'\n\n");
        assert!(matches!(outdated, Some(Failure::Outdated(why)) if why.contains("--restricted")));
        assert!(matches!(reading.end(""), Some(Failure::Other(_))));
    }

    #[test]
    fn a_long_answer_is_cut_in_lines_of_the_chat_between_words() {
        let long_word = "x".repeat(CHAT_MAX_MESSAGE_LENGTH * 2 + 5);
        let sentence = "a few words ".repeat(CHAT_MAX_MESSAGE_LENGTH / 4);
        let text = format!("First line.\n\n  {sentence}\n{long_word} end");
        let lines = chat_lines(&text);
        assert_eq!(lines[0], "First line.");
        for line in &lines {
            let count = line.chars().count();
            assert!((1..=CHAT_MAX_MESSAGE_LENGTH).contains(&count), "{count}");
        }
        // nothing lost, nothing added
        let words = |text: &str| text.split_whitespace().collect::<String>();
        assert_eq!(words(&lines.join(" ")), words(&text));
        assert!(lines.len() > 3);
    }

    /// The bug caught: a tool of the work the agents were never told of, so never used.
    #[test]
    fn the_guide_of_the_agents_names_every_tool_of_their_work() {
        let guide = guide::agent("player", "world");
        for tool in super::super::mcp::WORK {
            assert!(guide.contains(&format!("`{tool}`")), "{tool}");
        }
    }

    #[test]
    fn every_block_the_guide_names_can_be_built() {
        let guide = guide::agent("player", "world");
        let blocks = guide
            .lines()
            .find_map(|line| line.strip_prefix("Blocks: "))
            .expect("the blocks of the game");
        let names: Vec<String> = blocks.split(", ").map(str::to_string).collect();
        assert!(names.len() > 1);
        assert!(cell_edit(&ChunkMap::default(), &names, &[], &[]).is_ok());
        // the commands a thread may run, Claude itself left out
        let claude = guide::claude("player", "world", super::super::roles::DIRECT_CELLS);
        for guide in [guide, claude] {
            let commands: Vec<&str> = guide.lines().filter(|line| line.starts_with('/')).collect();
            assert!(commands.iter().any(|line| line.starts_with("/fill ")));
            assert!(!commands.iter().any(|line| line.starts_with("/claude")));
        }
    }
}

mod hands {
    use bevy::math::{IVec3, Vec3};
    use bevy::platform::collections::HashMap;
    use bevy::prelude::Transform;
    use serde_json::json;
    use shared::messages::{NetworkAction, PlayerFrameInput, PlayerId};
    use shared::players::armour::ArmourPiece;
    use shared::players::inventory::InventoryAction;
    use shared::players::Player;
    use shared::world::{stack, BlockData, BlockDirection, BlockId, ChunkMap, ItemId};
    use shared::{CHUNK_SIZE, MAX_INVENTORY_ACTIONS_PER_INPUT, REALTIME_TICKS_PER_SECOND};

    use super::super::api::{act_answer, slots_of};
    use super::super::hands::{Hands, Step, MAX_HOLD_SECS, STALL};

    const PLAYER: PlayerId = 1;
    const OTHER: PlayerId = 2;
    /// Where the eyes of the players are: above the floor of `chunks`.
    const EYES: Vec3 = Vec3::new(0.5, 3.6, 0.5);

    fn step(value: serde_json::Value) -> Step {
        serde_json::from_value(value).expect("a step")
    }

    fn players() -> HashMap<PlayerId, Player> {
        [PLAYER, OTHER]
            .into_iter()
            .map(|id| {
                let mut player =
                    Player::new(id, format!("p{id}"), Vec3::ZERO, Transform::default());
                player.position = EYES - Vec3::Y * (player.standing_eyes() - player.position).y;
                (id, player)
            })
            .collect()
    }

    /// A floor of stone at y = 1, under the players.
    fn chunks() -> ChunkMap {
        let mut chunks =
            ChunkMap::with_loaded_region(IVec3::splat(-1), IVec3::splat(CHUNK_SIZE - 1));
        chunks.fill_box(IVec3::new(-4, 1, -4), IVec3::new(4, 1, 4), BlockId::Stone);
        chunks
    }

    fn input(seq: u32) -> PlayerFrameInput {
        PlayerFrameInput {
            seq,
            camera: Transform::from_translation(EYES),
            ..Default::default()
        }
    }

    /// The inputs of one tick of the server, `PLAYER`'s and `OTHER`'s, after `hands` lent theirs.
    fn tick(
        hands: &mut Hands,
        players: &HashMap<PlayerId, Player>,
        chunks: &ChunkMap,
    ) -> [PlayerFrameInput; 2] {
        let mut inputs = [input(0), input(0)];
        let [mine, other] = &mut inputs;
        hands.lend(
            [(PLAYER, mine), (OTHER, other)].into_iter(),
            players,
            chunks,
            &HashMap::default(),
        );
        inputs
    }

    #[test]
    fn a_step_that_does_nothing_or_aims_out_of_reach_is_refused() {
        let players = players();
        let player = &players[&PLAYER];
        let mobs = HashMap::default();
        let check = |value| step(value).check(player, &mobs);
        assert!(check(json!({ "click": "use", "block": [1, 1, 0], "face": "up" })).is_ok());
        assert!(check(json!({ "inventory": [{ "QuickMoveSlot": 9 }] })).is_ok());
        assert!(check(json!({})).is_err(), "nothing to do");
        assert!(
            check(json!({ "click": "use", "block": [60, 1, 0] })).is_err(),
            "out of reach"
        );
        assert!(
            check(json!({ "block": [1, 1, 0], "look": [1, 0, 0] })).is_err(),
            "two aims"
        );
        assert!(
            check(json!({ "click": "hit", "face": "up" })).is_err(),
            "a face of no block"
        );
        assert!(check(json!({ "hotbar": shared::HOTBAR_SLOTS })).is_err());
        assert!(check(json!({ "keys": ["jump"], "hold": MAX_HOLD_SECS + 1.0 })).is_err());
        assert!(
            check(json!({ "click": "hit", "mob": "12345" })).is_err(),
            "no such mob"
        );
        // a field the game does not know is no step
        assert!(serde_json::from_value::<Step>(json!({ "jump": true })).is_err());
    }

    #[test]
    fn the_inventory_actions_of_a_step_come_before_its_click_aimed_at_the_block() {
        let players = players();
        let chunks = chunks();
        let mut hands = Hands::default();
        let block = IVec3::new(2, 1, 0);
        hands.order(
            7,
            PLAYER,
            vec![
                step(json!({ "inventory": [{ "QuickMoveSlot": 9 }] })),
                step(
                    json!({ "hotbar": 3, "click": "use", "block": block.to_array(), "face": "up" }),
                ),
            ],
        );
        let [mine, other] = tick(&mut hands, &players, &chunks);
        assert_eq!(mine.inventory_actions, [InventoryAction::QuickMoveSlot(9)]);
        assert!(mine.inputs.is_empty(), "the click waits for the actions");
        assert_eq!(other, input(0), "the hands are those of their player only");

        let [mine, _] = tick(&mut hands, &players, &chunks);
        assert!(mine.inventory_actions.is_empty());
        assert!(mine.inputs.contains(&NetworkAction::RightClick));
        assert_eq!(mine.hotbar_slot, 3);
        // aimed at the top face of the block: the ray of the player meets it there
        let top = block.as_vec3() + Vec3::new(0.5, 0.95, 0.5);
        let way = (top - mine.camera.translation).normalize();
        assert!(way.dot(mine.camera.forward().as_vec3()) > 0.999);
        let hit = shared::world::raycast::raycast(
            &chunks,
            &mine.camera,
            &players[&PLAYER].position,
            mine.view_mode,
        )
        .expect("the ray meets the floor");
        assert_eq!(hit.position, block);
        assert!(
            hands.take_finished().is_empty(),
            "done once the server simulated it"
        );

        let [mine, _] = tick(&mut hands, &players, &chunks);
        assert_eq!(mine, input(0), "nothing past the last step");
        let done = hands.take_finished();
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].ticket, 7);
        assert!(done[0].notes.is_empty(), "the ray met the block aimed at");
    }

    #[test]
    fn a_block_in_the_way_of_the_aim_is_noted() {
        let players = players();
        let mut chunks = chunks();
        // a wall between the eyes and the cell aimed at
        let aimed = IVec3::new(3, 2, 0);
        chunks.set_block(
            IVec3::new(2, 3, 0),
            BlockData::new(BlockId::Stone, BlockDirection::Front),
        );
        chunks.set_block(
            IVec3::new(2, 2, 0),
            BlockData::new(BlockId::Stone, BlockDirection::Front),
        );
        let mut hands = Hands::default();
        hands.order(
            1,
            PLAYER,
            vec![step(json!({ "click": "hit", "block": aimed.to_array() }))],
        );
        tick(&mut hands, &players, &chunks);
        tick(&mut hands, &players, &chunks);
        let done = hands.take_finished();
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].notes.len(), 1, "{:?}", done[0].notes);
    }

    #[test]
    fn many_inventory_actions_and_a_long_hold_take_as_many_inputs_as_they_need() {
        let players = players();
        let chunks = chunks();
        let mut hands = Hands::default();
        let actions = MAX_INVENTORY_ACTIONS_PER_INPUT + 3;
        let hold = 0.25;
        hands.order(
            1,
            PLAYER,
            vec![
                step(json!({ "inventory": vec![json!({ "QuickMoveSlot": 9 }); actions] })),
                step(json!({ "keys": ["forward", "sprint"], "hold": hold })),
            ],
        );
        let mut given = Vec::new();
        let mut held = 0;
        // as many ticks as it may need, and some
        for _ in 0..(actions + REALTIME_TICKS_PER_SECOND as usize) {
            let [mine, _] = tick(&mut hands, &players, &chunks);
            assert!(mine.inventory_actions.len() <= MAX_INVENTORY_ACTIONS_PER_INPUT);
            assert!(mine.inventory_actions.is_empty() || mine.inputs.is_empty());
            given.extend(mine.inventory_actions);
            if mine.inputs.contains(&NetworkAction::MoveForward)
                && mine.inputs.contains(&NetworkAction::Sprint)
            {
                held += 1;
            }
        }
        assert_eq!(given.len(), actions);
        assert_eq!(
            held,
            (hold * REALTIME_TICKS_PER_SECOND as f32).round() as usize
        );
        assert_eq!(hands.take_finished().len(), 1);
    }

    #[test]
    fn an_input_the_server_already_simulated_takes_nothing() {
        let mut players = players();
        players.get_mut(&PLAYER).unwrap().last_input_seq = 10;
        let chunks = chunks();
        let mut hands = Hands::default();
        hands.order(
            1,
            PLAYER,
            vec![step(json!({ "click": "use", "look": [1, 0, 0] }))],
        );
        let mut old = input(10);
        hands.lend(
            [(PLAYER, &mut old)].into_iter(),
            &players,
            &chunks,
            &HashMap::default(),
        );
        assert_eq!(old, input(10));
        let mut new = input(11);
        hands.lend(
            [(PLAYER, &mut new)].into_iter(),
            &players,
            &chunks,
            &HashMap::default(),
        );
        assert!(new.inputs.contains(&NetworkAction::RightClick));
    }

    #[test]
    fn an_act_whose_player_sends_no_input_is_given_up() {
        let mut hands = Hands::default();
        hands.order(4, PLAYER, vec![step(json!({ "keys": ["jump"] }))]);
        let now = std::time::Instant::now();
        assert!(hands.take_stalled(now).is_empty());
        assert_eq!(hands.take_stalled(now + STALL), [4]);
        assert!(hands.clear().is_empty(), "given up once");
    }

    /// The bug caught: an act waiting behind a long one of the same player was given up as if
    /// the player sent no input, though theirs went to the first.
    #[test]
    fn an_act_waiting_behind_another_of_its_player_is_not_given_up() {
        let mut hands = Hands::default();
        let hold = step(json!({ "keys": ["jump"], "hold": MAX_HOLD_SECS }));
        hands.order(1, PLAYER, vec![hold.clone()]);
        hands.order(2, PLAYER, vec![hold]);
        let ordered = std::time::Instant::now();
        while std::time::Instant::now() == ordered {}
        let mut taken = input(1);
        hands.lend(
            [(PLAYER, &mut taken)].into_iter(),
            &players(),
            &chunks(),
            &HashMap::default(),
        );
        assert!(hands.take_stalled(ordered + STALL).is_empty());
    }

    #[test]
    fn the_answer_of_an_act_tells_the_slots_it_changed() {
        let mut players = players();
        let player = players.get_mut(&PLAYER).unwrap();
        let helmet = ItemId::all()
            .find(|item| {
                item.armour()
                    .is_some_and(|armour| armour.piece == ArmourPiece::Helmet)
            })
            .expect("a helmet");
        player.inventory.inner.insert(9, stack(helmet, 1));
        let before = slots_of(player);
        let stack = player.inventory.inner.remove(&9).unwrap();
        player
            .inventory
            .inner
            .insert(ArmourPiece::Helmet.slot(), stack);
        let answer = act_answer(player, &before, vec!["a note".into()]);
        assert_eq!(answer["ok"], true);
        let name = &before[&9];
        assert_eq!(
            answer["changed"],
            json!([[9, name, null], [ArmourPiece::Helmet.slot(), null, name]])
        );
        assert_eq!(answer["notes"], json!(["a note"]));
    }
}

/// The threads of `/claude` on a server without a network, their calls handed to the bridge as
/// its endpoint hands them, Claude Code a stand-in that reads its messages and never answers: the
/// threads stay at work.
#[cfg(unix)]
mod at_work {
    use std::path::{Path, PathBuf};
    use std::sync::mpsc::{self, Receiver, Sender};

    use bevy::math::{IVec3, Vec3};
    use bevy::prelude::{App, Transform};
    use bevy_renet::{RenetClient, RenetServer};
    use serde_json::{json, Value};
    use shared::claude::{Activity, ActivityKind, ClaudeNews, ClaudeOrder, ThreadId, MAIN_THREAD};
    use shared::features::FeatureCodec;
    use shared::messages::ServerToClientMessage;
    use shared::players::{Player, PLAYER_HEIGHT};
    use shared::world::{BlockId, ChunkMap};
    use shared::{GameFolderPaths, GameServerConfig, SoloHost};

    use super::super::api::Request;
    use super::super::http::{Call, Reply};
    use super::super::AgentBridge;
    use crate::testing::{connect_local, tick_app};
    use crate::ServerWorldMap;

    pub const HOST: u64 = 1;
    /// The most updates of the server a call is waited for.
    const MAX_UPDATES: usize = 2_000;

    /// A stand-in for `claude` in `dir` that reads its messages and says nothing.
    fn silent_claude(dir: &Path) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let script = dir.join("claude");
        std::fs::write(&script, "#!/bin/sh\nwhile IFS= read -r line; do :; done\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        script
    }

    /// A floor of stone, its top at y = 0, the air above it loaded, the host standing on it at
    /// the origin and looking along +x.
    pub fn world() -> ServerWorldMap {
        let mut chunks =
            ChunkMap::with_loaded_region(IVec3::new(-32, -16, -32), IVec3::new(31, 31, 31));
        chunks.fill_box(
            IVec3::new(-32, -16, -32),
            IVec3::new(31, 0, 31),
            BlockId::Stone,
        );
        chunks.take_changed_blocks();
        let mut world_map = ServerWorldMap {
            name: "bridge".into(),
            chunks,
            ..Default::default()
        };
        let center = Vec3::new(0.5, 1.0 + PLAYER_HEIGHT / 2.0, 0.5);
        let eyes = center + Vec3::Y * PLAYER_HEIGHT / 3.0;
        let camera = Transform::from_translation(eyes).looking_to(Vec3::X, Vec3::Y);
        let player = Player::new(HOST, format!("player {HOST}"), center, camera);
        world_map.players.insert(HOST, player);
        world_map
    }

    /// A solo world whose player wrote `message` to Claude, which works on it; where the calls
    /// of its threads go.
    pub struct Desk {
        pub app: App,
        /// The game of the player, which the server tells of the threads.
        host: RenetClient,
        calls: Sender<Call>,
        _dir: tempfile::TempDir,
    }

    impl Desk {
        pub fn new(message: &str) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let program = silent_claude(dir.path());
            Self::open(dir, program, message)
        }

        /// The solo world of the game folder in `dir`, opened again, whose player writes
        /// `message` to Claude, which `program` stands in for.
        pub fn open(dir: tempfile::TempDir, program: PathBuf, message: &str) -> Self {
            let mut app = tick_app(world(), 1);
            {
                let mut config = app.world_mut().resource_mut::<GameServerConfig>();
                config.is_solo = true;
                config.solo_host = Some(SoloHost::new(HOST));
            }
            app.world_mut()
                .resource_mut::<GameFolderPaths>()
                .game_folder_path = dir.path().join("game");
            let host = connect_local(&mut app, HOST);
            app.world_mut()
                .resource_mut::<AgentBridge>()
                .threads
                .program = Some(program);
            app.world_mut()
                .resource_mut::<ServerWorldMap>()
                .claude_messages
                .push((HOST, message.to_string()));
            app.update();
            let (calls, taken) = mpsc::channel();
            let mut bridge = app.world_mut().resource_mut::<AgentBridge>();
            let link = bridge.link.as_mut().expect("the bridge opened for Claude");
            *link.calls.lock().unwrap() = taken;
            link.calls_tx = calls.clone();
            let bridge = app.world().resource::<AgentBridge>();
            assert!(bridge.threads.is_working(MAIN_THREAD));
            Self {
                app,
                host,
                calls,
                _dir: dir,
            }
        }

        /// Closes the world, its threads with it: the folder of the game, to open it again.
        pub fn close(self) -> tempfile::TempDir {
            drop(self.app);
            self._dir
        }

        /// The folder of the game.
        pub fn folder(&self) -> &Path {
            self._dir.path()
        }

        /// Updates the server until `done` holds, the news of the threads told meanwhile.
        /// Claude Code runs beside it: past `LONGEST` it has failed, if the world had its ticks
        /// too, which a loaded machine takes longer to play.
        pub fn until(&mut self, mut done: impl FnMut(&mut Self) -> bool) -> Vec<ClaudeNews> {
            const LONGEST: std::time::Duration = std::time::Duration::from_secs(60);
            const MOST_TICKS: u64 = 200 * shared::TICKS_PER_SECOND;
            let start = std::time::Instant::now();
            let mut ticks = 0;
            let mut news = Vec::new();
            while !done(self) {
                news.extend(self.news());
                ticks += 1;
                assert!(
                    start.elapsed() < LONGEST || ticks < MOST_TICKS,
                    "never came: {news:?}"
                );
                std::thread::yield_now();
            }
            news.extend(self.news());
            news
        }

        /// Updates the server until `done` holds of all the news told so far, which it returns.
        /// The same limits as `until`; `done` sees every news, none of them taken away by a
        /// call of `news` beside it.
        pub fn until_news(
            &mut self,
            mut done: impl FnMut(&[ClaudeNews]) -> bool,
        ) -> Vec<ClaudeNews> {
            let mut news = Vec::new();
            let rest = self.until(|desk| {
                news.extend(desk.news());
                done(&news)
            });
            news.extend(rest);
            news
        }

        /// What the server told the game of its player of the threads since the last call.
        pub fn news(&mut self) -> Vec<ClaudeNews> {
            // what the last tick told, sent at the next
            self.app.update();
            let mut server = self.app.world_mut().resource_mut::<RenetServer>();
            for packet in server.get_packets_to_send(HOST).unwrap() {
                self.host.process_packet(&packet);
            }
            let mut news = Vec::new();
            for channel in shared::STC_CHANNELS {
                while let Some(payload) = self.host.receive_message(channel) {
                    let message = shared::payload_to_game_message(&payload);
                    if let Ok(ServerToClientMessage::Feature(message)) = message {
                        news.extend(ClaudeNews::decode(&message).ok());
                    }
                }
            }
            news
        }

        /// The activities of the thread `thread` the server told, of the kind `kind`.
        pub fn activities(&mut self, thread: ThreadId, kind: ActivityKind) -> Vec<Activity> {
            let news = self.news().into_iter();
            news.filter_map(|news| match news {
                ClaudeNews::Activity(activity)
                    if (activity.thread, activity.kind) == (thread, kind) =>
                {
                    Some(activity)
                }
                _ => None,
            })
            .collect()
        }

        /// What the thread `thread` is answered to `request`, updating the server until it is.
        pub fn call(&mut self, thread: ThreadId, request: Value) -> Value {
            let answer = self.send(thread, request.clone());
            self.wait(answer, &request)
        }

        /// Hands the call of `request` by `thread` to the bridge, answered on the way.
        pub fn send(&mut self, thread: ThreadId, request: Value) -> Receiver<Value> {
            let request: Request = serde_json::from_value(request).expect("a request");
            let (reply, answer) = Reply::new();
            let call = Call {
                thread: Some(thread),
                request,
                reply,
                script: None,
            };
            self.calls.send(call).unwrap();
            answer
        }

        /// The answer of a call sent, updating the server until it came.
        pub fn wait(&mut self, answer: Receiver<Value>, request: &Value) -> Value {
            for _ in 0..MAX_UPDATES {
                self.app.update();
                if let Ok(answer) = answer.try_recv() {
                    return answer;
                }
            }
            panic!("no answer to {request} in {MAX_UPDATES} updates");
        }

        /// `call`, which succeeds.
        pub fn done(&mut self, thread: ThreadId, request: Value) -> Value {
            let answer = self.call(thread, request.clone());
            assert_eq!(answer["ok"], true, "{request}: {answer}");
            answer
        }

        /// Claude starts an agent: its id.
        pub fn start_agent(&mut self) -> ThreadId {
            let started = self.done(
                MAIN_THREAD,
                json!({ "op": "start_agent", "title": "Work", "task": "build it" }),
            );
            serde_json::from_value(started["agent"].clone()).unwrap()
        }

        /// The player writes `message` to the thread `thread`, from the threads of the game.
        pub fn tell(&mut self, thread: ThreadId, message: &str) {
            let order = ClaudeOrder::Tell {
                thread,
                message: message.to_string(),
            };
            let mut bridge = self.app.world_mut().resource_mut::<AgentBridge>();
            bridge.orders.push((HOST, order));
            self.app.update();
        }

        /// The player types `line` in the chat of its game, a command of its own.
        pub fn types(&mut self, line: &str) {
            use shared::messages::{ChatMessageRequest, ClientToServerMessage};
            use shared::ChannelResolvableExt;
            let message = ClientToServerMessage::ChatMessage(ChatMessageRequest {
                content: line.to_string(),
            });
            let channel = message.get_channel_id();
            self.host
                .send_message(channel, shared::game_message_to_payload(message));
            let packets = self.host.get_packets_to_send();
            let mut server = self.app.world_mut().resource_mut::<RenetServer>();
            for packet in packets {
                server.process_packet_from(&packet, HOST).unwrap();
            }
            for _ in 0..5 {
                self.news();
            }
        }

        /// The player walks `by`, its eyes with it, and turns to look along `look`.
        pub fn walk(&mut self, by: Vec3, look: Vec3) {
            let mut world_map = self.app.world_mut().resource_mut::<ServerWorldMap>();
            let player = world_map.players.get_mut(&HOST).unwrap();
            player.position += by;
            let eyes = player.camera_transform.translation + by;
            player.camera_transform = Transform::from_translation(eyes).looking_to(look, Vec3::Y);
        }

        pub fn player(&self) -> &Player {
            &self.app.world().resource::<ServerWorldMap>().players[&HOST]
        }

        pub fn block(&self, at: IVec3) -> Option<BlockId> {
            let world_map = self.app.world().resource::<ServerWorldMap>();
            world_map.chunks.get_block(at).map(|block| block.id)
        }
    }

    /// The feet of a player, in whole blocks.
    pub fn feet_block(player: &Player) -> IVec3 {
        (player.position - Vec3::Y * PLAYER_HEIGHT / 2.0)
            .floor()
            .as_ivec3()
    }

    /// The bug caught: a `/fill ~...` of an agent fell where the player had walked to since they
    /// asked, not where they asked from.
    #[test]
    fn the_commands_of_a_thread_take_their_tildes_from_where_the_player_asked() {
        let mut desk = Desk::new("a glass block two steps ahead of me");
        let agent = desk.start_agent();
        let asked = feet_block(desk.player());
        desk.walk(Vec3::new(9.0, 0.0, 5.0), Vec3::NEG_Z);
        let walked = desk.player().position;
        let fill = json!({ "op": "command", "line": "/fill ~2 ~ ~ ~2 ~ ~ glass" });
        desk.done(agent, fill.clone());
        let glass = BlockId::from_name("glass");
        assert_eq!(desk.block(asked + IVec3::X * 2), glass, "at the anchor");
        let now = feet_block(desk.player()) + IVec3::X * 2;
        assert_ne!(desk.block(now), glass, "not where the player is now");
        // the player stays where it walked to
        assert_eq!(desk.player().position, walked);

        // `here` tells both
        let here = desk.done(agent, json!({ "op": "here" }));
        let feet = |value: &Value| -> Vec3 { serde_json::from_value(value.clone()).unwrap() };
        let asked_feet = feet(&here["asked"]["feet"]);
        assert_eq!(asked_feet.floor().as_ivec3(), asked);
        assert_ne!(feet(&here["feet"]).floor().as_ivec3(), asked);

        // written to directly, the agent works from where the player is then
        desk.tell(agent, "one more there");
        desk.done(agent, fill);
        assert_eq!(desk.block(now), glass, "from the new anchor");
    }

    /// The bug caught: Claude's own commands took `~` from where the player is now too.
    #[test]
    fn claude_s_commands_take_their_tildes_from_the_player_s_last_message() {
        let mut desk = Desk::new("a block of glass under my feet");
        let asked = feet_block(desk.player());
        desk.walk(Vec3::new(-7.0, 0.0, 3.0), Vec3::Z);
        let fill = json!({ "op": "command", "line": "fill ~ ~-1 ~ ~ ~-1 ~ glass" });
        desk.done(MAIN_THREAD, fill);
        assert_eq!(desk.block(asked - IVec3::Y), BlockId::from_name("glass"));
    }
}

/// The places the threads work at, told to the game.
#[cfg(unix)]
mod activity {
    use bevy::math::IVec3;
    use serde_json::json;
    use shared::claude::{Activity, ActivityKind};

    use super::at_work::Desk;

    /// Whether `area` holds `at`.
    fn holds(activity: &Activity, at: IVec3) -> bool {
        activity.area.is_some_and(|(min, max)| {
            let (min, max) = (IVec3::from(min), IVec3::from(max));
            at.cmpge(min).all() && at.cmple(max).all()
        })
    }

    /// The bug caught: the game was not told where an agent builds, or told a box that misses
    /// the blocks it lays.
    #[test]
    fn a_build_of_an_agent_tells_the_box_it_lays_its_blocks_in() {
        let mut desk = Desk::new("a small wall");
        let agent = desk.start_agent();
        desk.news();
        let cells = [
            IVec3::new(3, 1, 3),
            IVec3::new(3, 3, 3),
            IVec3::new(6, 1, -2),
        ];
        let flat: Vec<i32> = cells.iter().flat_map(|at| [at.x, at.y, at.z, 0]).collect();
        desk.done(
            agent,
            json!({ "op": "build", "palette": ["glass"], "cells": flat }),
        );
        // answered once it stands whole
        let glass = shared::world::BlockId::from_name("glass");
        assert!(cells.iter().all(|at| desk.block(*at) == glass));
        let builds = desk.activities(agent, ActivityKind::Build);
        for at in cells {
            assert!(
                builds.iter().all(|build| holds(build, at)),
                "{at} in {builds:?}"
            );
        }
        // told at each layer it laid, from the bottom up
        let mut layers: Vec<i32> = cells.iter().map(|at| at.y).collect();
        layers.sort_unstable();
        layers.dedup();
        let told: Vec<i32> = builds
            .iter()
            .map(|build| build.at[1].floor() as i32)
            .collect();
        assert_eq!(told, layers, "{builds:?}");
    }

    /// The bug caught: a read was told several times, or not at all, or without its box.
    #[test]
    fn a_read_of_a_box_is_told_once_with_its_box() {
        let mut desk = Desk::new("what is there?");
        let agent = desk.start_agent();
        desk.news();
        let (min, max) = (IVec3::new(-4, 0, 2), IVec3::new(2, 3, 5));
        let read = json!({ "op": "blocks", "min": max.to_array(), "max": min.to_array() });
        desk.done(agent, read);
        let reads = desk.activities(agent, ActivityKind::Read);
        assert_eq!(reads.len(), 1, "{reads:?}");
        assert!(holds(&reads[0], min) && holds(&reads[0], max), "{reads:?}");
    }
}

/// The tools that shape a landscape, used by an agent of `/claude`.
#[cfg(unix)]
mod landscape {
    use bevy::math::IVec3;
    use serde_json::json;
    use shared::claude::ActivityKind;
    use shared::world::BlockId;

    use super::at_work::Desk;

    /// The bug caught: a terraform took more than one undo to take back, or none.
    #[test]
    fn one_undo_takes_a_whole_terraform_back() {
        let mut desk = Desk::new("a pond and a hill");
        let agent = desk.start_agent();
        let hollow = json!({ "op": "terraform", "brush": "lower", "center": [6, 0],
            "radius": 4.0, "amount": 3 });
        let lowered = desk.done(agent, hollow);
        assert!(lowered["changed"].as_u64().unwrap() > 0, "{lowered}");
        assert_eq!(desk.block(IVec3::new(6, 0, 0)), None, "dug");
        desk.done(agent, json!({ "op": "undo" }));
        assert_eq!(desk.block(IVec3::new(6, 0, 0)), Some(BlockId::Stone));
        assert_eq!(desk.block(IVec3::new(6, -1, 0)), Some(BlockId::Stone));
    }

    /// The bug caught: a dig of an agent was laid from the bottom up, its top last, so that
    /// nothing showed until it ended; or it told no layer at all.
    #[test]
    fn a_dig_of_an_agent_goes_down_layer_by_layer_and_a_raise_goes_up() {
        let mut desk = Desk::new("dig here, then make a mound");
        let agent = desk.start_agent();
        desk.news();
        let dig = json!({ "op": "terraform", "brush": "lower", "center": [-8, 0],
            "radius": 3.0, "amount": 4, "soft": 0 });
        desk.done(agent, dig);
        let layers: Vec<i32> = desk
            .activities(agent, ActivityKind::Build)
            .iter()
            .map(|build| build.at[1].floor() as i32)
            .collect();
        assert!(layers.len() > 1, "{layers:?}");
        assert!(
            layers.windows(2).all(|pair| pair[0] > pair[1]),
            "down: {layers:?}"
        );

        let mound = json!({ "op": "terraform", "brush": "raise", "center": [8, 8],
            "radius": 3.0, "amount": 4, "soft": 0 });
        desk.done(agent, mound);
        let layers: Vec<i32> = desk
            .activities(agent, ActivityKind::Build)
            .iter()
            .map(|build| build.at[1].floor() as i32)
            .collect();
        assert!(layers.len() > 1, "{layers:?}");
        assert!(
            layers.windows(2).all(|pair| pair[0] < pair[1]),
            "up: {layers:?}"
        );
    }

    /// The bug caught: a road took several undos to take back, or left its lanterns.
    #[test]
    fn one_undo_takes_a_whole_road_back() {
        let mut desk = Desk::new("a road to the east");
        let agent = desk.start_agent();
        let road = json!({ "op": "path", "points": [[20, 0]], "width": 3, "lanterns": 4 });
        let told = desk.done(agent, road);
        let route = told["route"].as_array().unwrap();
        assert!(route.len() > 1, "{told}");
        assert!(told["lanterns"].as_u64().unwrap() > 0, "{told}");
        let gravel = BlockId::from_name("gravel");
        assert_eq!(desk.block(IVec3::new(10, 0, 0)), gravel);
        desk.done(agent, json!({ "op": "undo" }));
        for x in -1..=21 {
            for z in -3..=3 {
                assert_eq!(desk.block(IVec3::new(x, 0, z)), Some(BlockId::Stone));
                for y in 1..=3 {
                    assert_eq!(desk.block(IVec3::new(x, y, z)), None, "{x} {y} {z}");
                }
            }
        }
    }

    /// The bug caught: the tools of the landscape did not chain: a road over a flattened
    /// ground, trees beside it, each its own step of the undo, every one taken back in turn.
    #[test]
    fn a_flattened_place_its_road_and_its_trees_are_three_steps_of_the_undo() {
        let mut desk = Desk::new("a little park");
        let agent = desk.start_agent();
        let flatten = json!({ "op": "terraform", "brush": "raise", "min": [-20, -12],
            "max": [20, 12], "amount": 2, "soft": 0 });
        desk.done(agent, flatten);
        assert_eq!(
            desk.block(IVec3::new(0, 2, 6)),
            Some(BlockId::Stone),
            "raised"
        );
        let road = json!({ "op": "path", "points": [[-18, 0], [18, 0]], "width": 3 });
        let route = desk.done(agent, road);
        let on_top = route["route"]
            .as_array()
            .unwrap()
            .iter()
            .all(|at| at[1] == 2);
        assert!(on_top, "the road runs on the raised ground: {route}");
        let trees = json!({ "op": "scatter", "min": [-18, 4], "max": [18, 10],
            "kinds": ["oak"], "density": 0.2 });
        let grown = desk.done(agent, trees);
        let placed = grown["placed"].as_array().unwrap();
        assert!(!placed.is_empty(), "{grown}");
        assert!(
            placed.iter().all(|one| one["at"][1] == 3),
            "on the raised ground: {grown}"
        );
        let gravel = BlockId::from_name("gravel");
        assert_eq!(desk.block(IVec3::new(0, 2, 0)), gravel);
        // the trees go first, then the road, then the ground
        desk.done(agent, json!({ "op": "undo" }));
        let first: [i32; 3] = serde_json::from_value(placed[0]["at"].clone()).unwrap();
        assert_eq!(desk.block(IVec3::from(first)), None, "the trees are gone");
        assert_eq!(desk.block(IVec3::new(0, 2, 0)), gravel, "the road stays");
        desk.done(agent, json!({ "op": "undo" }));
        assert_eq!(desk.block(IVec3::new(0, 2, 0)), Some(BlockId::Stone));
        desk.done(agent, json!({ "op": "undo" }));
        assert_eq!(
            desk.block(IVec3::new(0, 2, 6)),
            None,
            "the ground back down"
        );
    }
}

/// What Claude remembers of a world, and its conversation, from a session to the next.
#[cfg(unix)]
mod memory {
    use std::path::{Path, PathBuf};

    use serde_json::{json, Value};
    use shared::claude::{ClaudeNews, ThreadLine, MAIN_THREAD};

    use super::super::memory::{Store, MEMORY_DIR};
    use super::at_work::{feet_block, Desk};
    use bevy::math::Vec3;

    /// A stand-in for `claude` in `dir` that writes its arguments in `args.log` and its input in
    /// `input.log`, tells its conversation (`s-1`) and each message it read, and ends its answer to a message that says
    /// "finish". It cannot resume the conversation `gone`.
    pub fn recording_claude(dir: &Path) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let script = dir.join("claude");
        let text = r#"#!/bin/sh
dir=$(dirname "$0")
printf '%s' "$*" | tr '\n' ' ' >> "$dir/args.log"; echo >> "$dir/args.log"
case " $* " in *" --resume gone "*) echo "No conversation found with session ID: gone" >&2; exit 1;; esac
echo '{"type":"system","subtype":"init","session_id":"s-1"}'
while IFS= read -r line; do
  printf '%s\n' "$line" >> "$dir/input.log"
  printf '%s\n' "$line" | sed 's/^{/{"isReplay":true,/'
  case "$line" in *finish*) echo '{"type":"result","is_error":false,"duration_ms":1,"num_turns":1,"result":"done"}';; esac
done
"#;
        std::fs::write(&script, text).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        script
    }

    pub fn open(dir: tempfile::TempDir, message: &str) -> Desk {
        let program = recording_claude(dir.path());
        Desk::open(dir, program, message)
    }

    pub fn read(dir: &Path, file: &str) -> String {
        std::fs::read_to_string(dir.join(file)).unwrap_or_default()
    }

    /// The memory of the world of the desk.
    fn store(desk: &Desk) -> Store {
        let world = desk.folder().join("game").join("saves").join("bridge");
        Store::new(world.join(MEMORY_DIR), "bridge")
    }

    fn places(answer: &Value) -> Vec<(String, [i32; 3])> {
        let places = answer["places"].as_array().cloned().unwrap_or_default();
        places
            .iter()
            .map(|place| {
                let name = place["name"].as_str().unwrap_or_default().to_string();
                (name, serde_json::from_value(place["at"].clone()).unwrap())
            })
            .collect()
    }

    /// The bugs caught: closing the world forgot the places the player named; a place named
    /// "here" was not where the player stood as they said it; an agent was not told the places.
    #[test]
    fn a_place_named_here_is_found_again_after_the_world_opened_again() {
        let mut desk = open(tempfile::tempdir().unwrap(), "here is my base");
        let base = feet_block(desk.player());
        desk.walk(Vec3::new(8.0, 0.0, -6.0), Vec3::Z);
        desk.done(
            MAIN_THREAD,
            json!({ "op": "remember", "section": "places", "key": "my base" }),
        );
        let here = desk.done(MAIN_THREAD, json!({ "op": "here" }));
        let base = [base.x, base.y, base.z];
        assert_eq!(places(&here), vec![("my base".to_string(), base)]);

        let agent = desk.start_agent();
        // its task tells it the places
        desk.until(|desk| read(desk.folder(), "input.log").contains("memory"));
        let here = desk.done(agent, json!({ "op": "here" }));
        assert_eq!(places(&here), vec![("my base".to_string(), base)]);

        let dir = desk.close();
        let mut desk = open(dir, "build next to my base");
        let here = desk.done(MAIN_THREAD, json!({ "op": "here" }));
        assert_eq!(places(&here), vec![("my base".to_string(), base)]);
        // and Claude has it from the start, with a word that the world opened again
        let args = read(desk.folder(), "args.log");
        let last = args.lines().last().unwrap_or_default();
        assert!(last.contains("my base"), "{last}");
    }

    /// The bug caught: the conversation of Claude started anew each time the world opened.
    #[test]
    fn claude_resumes_its_conversation_when_the_world_opens_again() {
        let mut desk = open(tempfile::tempdir().unwrap(), "hello");
        let store = store(&desk);
        desk.until(|_| store.session().is_some());
        let dir = desk.close();

        let mut desk = open(dir, "hello again");
        desk.until(|desk| read(desk.folder(), "input.log").contains("hello again"));
        let args = read(desk.folder(), "args.log");
        let runs: Vec<&str> = args.lines().collect();
        assert!(!runs[0].contains("--resume"), "{args}");
        let session = store.session().unwrap();
        assert!(
            runs.last()
                .unwrap()
                .contains(&format!("--resume {session}")),
            "{args}"
        );
    }

    /// The bug caught: a conversation the CLI no longer has made the first `/claude` after the
    /// world opened fail, its message lost.
    #[test]
    fn a_conversation_that_cannot_be_resumed_starts_anew_without_a_failure() {
        let dir = tempfile::tempdir().unwrap();
        let world = dir.path().join("game").join("saves").join("bridge");
        Store::new(world.join(MEMORY_DIR), "bridge")
            .keep_session("gone")
            .unwrap();
        let mut desk = open(dir, "are you there");
        let news = desk.until(|desk| read(desk.folder(), "input.log").contains("are you there"));
        let args = read(desk.folder(), "args.log");
        let runs: Vec<&str> = args.lines().collect();
        assert!(runs[0].contains("--resume gone"), "{args}");
        assert!(!runs.last().unwrap().contains("--resume"), "{args}");
        let failed = news.iter().any(|news| {
            matches!(
                news,
                ClaudeNews::Line {
                    thread: MAIN_THREAD,
                    line: ThreadLine::Failed(_)
                }
            )
        });
        assert!(!failed, "{news:?}");
        assert!(desk
            .app
            .world()
            .resource::<super::super::AgentBridge>()
            .threads
            .is_working(MAIN_THREAD));
    }

    /// The bug caught: an agent at work when the world closed was lost, its task and its cost
    /// with it. It is kept in the memory of the world (its line in the journal, its task, where
    /// it was, its conversation), Claude is told when the world opens again, and the agent taken
    /// up again goes on in its conversation.
    #[test]
    fn an_agent_interrupted_by_the_closing_world_is_told_to_claude_and_taken_up_again() {
        let mut desk = open(tempfile::tempdir().unwrap(), "build a villa");
        let agent = desk.start_agent();
        desk.until(|desk| {
            let bridge = desk.app.world().resource::<super::super::AgentBridge>();
            let told = bridge.threads.session_of(agent).is_some();
            told && read(desk.folder(), "input.log").contains("build it")
        });
        let store = store(&desk);
        assert!(store.interrupted().is_empty());
        let dir = desk.close();

        let interrupted = store.interrupted();
        assert_eq!(interrupted.len(), 1, "{interrupted:?}");
        assert_eq!(interrupted[0].task, "build it");
        assert_eq!(interrupted[0].session.as_deref(), Some("s-1"));
        let journal = store.load().journal;
        assert!(
            journal
                .iter()
                .any(|line| line.contains(&interrupted[0].title)),
            "{journal:?}"
        );

        let mut desk = open(dir, "hello again");
        desk.until(|desk| read(desk.folder(), "input.log").contains("hello again"));
        let told = read(desk.folder(), "input.log");
        let told = told.lines().last().unwrap_or_default();
        assert!(told.contains(&interrupted[0].title), "{told}");
        let title = interrupted[0].title.clone();
        let resumed = desk.done(
            MAIN_THREAD,
            json!({ "op": "start_agent", "title": title, "task": "", "resume": true }),
        );
        let resumed: u32 = serde_json::from_value(resumed["agent"].clone()).unwrap();
        assert_ne!(resumed, MAIN_THREAD);
        let config = format!("threads/{resumed}.json");
        desk.until(|desk| {
            let args = read(desk.folder(), "args.log");
            args.lines()
                .any(|run| run.contains(&config) && run.contains("--resume s-1"))
        });
        assert!(store.interrupted().is_empty());
        // taken up once only
        let again = desk.call(
            MAIN_THREAD,
            json!({ "op": "start_agent", "title": title, "task": "", "resume": true }),
        );
        assert_eq!(again["ok"], false, "{again}");
        let _ = agent;
    }

    /// The bug caught: the work of the agents was not written in the journal of the world.
    #[test]
    fn an_agent_that_ends_writes_its_work_in_the_journal() {
        let mut desk = open(tempfile::tempdir().unwrap(), "a glass block");
        let agent = desk.start_agent();
        let at = feet_block(desk.player()) + bevy::math::IVec3::new(3, 0, 0);
        desk.done(
            agent,
            json!({ "op": "build", "palette": ["glass"], "cells": [at.x, at.y, at.z, 0] }),
        );
        desk.tell(agent, "finish");
        let store = store(&desk);
        desk.until(|_| !store.load().journal.is_empty());
        let journal = store.load().journal;
        let line = journal.back().unwrap();
        // its title, where it built, and what
        assert!(line.contains("Work"), "{line}");
        assert!(
            line.contains(&format!("{} {} {}", at.x, at.y, at.z)),
            "{line}"
        );
    }
}

/// The builds of the agents, named in the memory, undone by name, and the zones they build in.
#[cfg(unix)]
mod builds {
    use bevy::math::IVec3;
    use serde_json::{json, Value};
    use shared::claude::{ThreadId, MAIN_THREAD};
    use shared::world::{BlockData, BlockDirection, BlockId};

    use super::super::builds::file_of;
    use super::super::memory::{Store, MEMORY_DIR};
    use super::super::AgentBridge;
    use super::at_work::{feet_block, Desk};
    use super::memory::open;
    use crate::ServerWorldMap;

    fn store(desk: &Desk) -> Store {
        let world = desk.folder().join("game").join("saves").join("bridge");
        Store::new(world.join(MEMORY_DIR), "bridge")
    }

    fn build(desk: &mut Desk, thread: ThreadId, cells: &[IVec3]) -> Value {
        let cells: Vec<i32> = cells.iter().flat_map(|at| [at.x, at.y, at.z, 0]).collect();
        let request = json!({ "op": "build", "palette": ["glass"], "cells": cells });
        desk.call(thread, request)
    }

    fn set(desk: &mut Desk, at: IVec3, block: Option<BlockId>) {
        let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
        match block {
            Some(id) => world_map
                .chunks
                .set_block(at, BlockData::new(id, BlockDirection::Front)),
            None => {
                world_map.chunks.remove_block(at);
            }
        }
    }

    fn working(desk: &Desk, id: ThreadId) -> bool {
        desk.app
            .world()
            .resource::<AgentBridge>()
            .threads
            .is_working(id)
    }

    /// The bugs caught: a build could not be taken back once the player built something else
    /// since, nor after the world closed; undoing it put air over what the player changed since.
    #[test]
    fn a_build_undone_by_name_comes_back_after_the_world_opened_again() {
        let mut desk = open(tempfile::tempdir().unwrap(), "a glass wall");
        let agent = desk.start_agent();
        let base = feet_block(desk.player()) + IVec3::new(3, 0, 0);
        let wall: Vec<IVec3> = (0..3).map(|y| base + IVec3::Y * y).collect();
        let built = build(&mut desk, agent, &wall);
        assert_eq!(built["ok"], true, "{built}");
        desk.tell(agent, "finish");
        let store = store(&desk);
        desk.until(|_| !store.load().builds.is_empty());
        let memory = store.load();
        let (name, kept) = memory.builds.last().unwrap().clone();
        assert!(file_of(&store.dir, &kept.id).exists());
        let dir = desk.close();

        // the world as it was saved, with a cell the player changed since
        let mut desk = open(dir, "take the wall away");
        let glass = BlockId::from_name("glass").unwrap();
        for at in &wall {
            set(&mut desk, *at, Some(glass));
        }
        let changed = wall[1];
        set(&mut desk, changed, Some(BlockId::Stone));
        let undone = desk.done(MAIN_THREAD, json!({ "op": "undo_build", "name": name }));
        assert_eq!(undone["kept_changed"], 1, "{undone}");
        assert_eq!(desk.block(wall[0]), None);
        assert_eq!(desk.block(wall[2]), None);
        assert_eq!(desk.block(changed), Some(BlockId::Stone));
        // forgotten once undone
        desk.until(|_| store.load().build(&name).is_none());
        assert!(!file_of(&store.dir, &kept.id).exists());
        let again = desk.call(MAIN_THREAD, json!({ "op": "undo_build", "name": name }));
        assert_eq!(again["ok"], false, "{again}");
    }

    /// The bug caught: two agents built over each other; Claude, who directs, was held back.
    #[test]
    fn an_agent_cannot_build_in_the_zone_of_another_at_work_but_claude_can() {
        let mut desk = open(tempfile::tempdir().unwrap(), "two towers");
        let (first, second) = (desk.start_agent(), desk.start_agent());
        let at = feet_block(desk.player()) + IVec3::new(4, 0, 0);
        assert_eq!(build(&mut desk, first, &[at])["ok"], true);
        let refused = build(&mut desk, second, &[at + IVec3::X]);
        assert_eq!(refused["ok"], false, "{refused}");
        assert!(desk.block(at + IVec3::X).is_none());
        let far = at + IVec3::new(0, 0, 20);
        assert_eq!(build(&mut desk, second, &[far])["ok"], true);
        let claude = build(&mut desk, MAIN_THREAD, &[at + IVec3::X]);
        assert_eq!(claude["ok"], true, "{claude}");

        // a zone given as the agent starts holds the others off before its first edit
        let zone = json!({ "min": [-20, 1, -20], "max": [-16, 6, -16] });
        let started = desk.done(
            MAIN_THREAD,
            json!({ "op": "start_agent", "title": "Shed", "task": "a shed", "zone": zone }),
        );
        let third: ThreadId = serde_json::from_value(started["agent"].clone()).unwrap();
        let inside = IVec3::new(-18, 2, -18);
        assert_eq!(build(&mut desk, first, &[inside])["ok"], false);
        assert_eq!(build(&mut desk, third, &[inside])["ok"], true);
    }

    /// The bug caught: the place of an agent stayed held once it ended.
    #[test]
    fn a_zone_is_freed_once_its_agent_ends() {
        let mut desk = open(tempfile::tempdir().unwrap(), "a tower, then a porch");
        let first = desk.start_agent();
        let at = feet_block(desk.player()) + IVec3::new(4, 0, 0);
        assert_eq!(build(&mut desk, first, &[at])["ok"], true);
        desk.tell(first, "finish");
        desk.until(|desk| !working(desk, first));
        let second = desk.start_agent();
        let beside = build(&mut desk, second, &[at + IVec3::X]);
        assert_eq!(beside["ok"], true, "{beside}");
    }
}

/// What the game tells Claude by itself, and the routines the player asked for.
#[cfg(unix)]
mod initiative {
    use std::path::Path;

    use bevy::math::IVec3;
    use serde_json::{json, Value};
    use shared::claude::MAIN_THREAD;
    use shared::{GameFolderPaths, GameServerConfig, SoloHost, DAY_DURATION_IN_TICKS};

    use super::super::memory::{Store, MEMORY_DIR};
    use super::super::watch::{self, NIGHT_NOTICE};
    use super::super::AgentBridge;
    use super::at_work::{feet_block, world, Desk, HOST};
    use super::memory::{open, read, recording_claude};
    use crate::init::ServerTime;
    use crate::testing::{connect_local, tick_app};

    /// Sets the time of the world a little before the night `night` falls.
    fn dusk(app: &mut bevy::prelude::App, night: u64) {
        app.world_mut().resource_mut::<ServerTime>().0 =
            DAY_DURATION_IN_TICKS * night - NIGHT_NOTICE + 10;
    }

    fn memory_dir(folder: &Path) -> std::path::PathBuf {
        folder
            .join("game")
            .join("saves")
            .join("bridge")
            .join(MEMORY_DIR)
    }

    fn told(desk: &Desk, what: &str) -> bool {
        read(desk.folder(), "input.log").contains(what)
    }

    fn glass(desk: &mut Desk, x: i32) -> Value {
        let at = feet_block(desk.player()) + IVec3::new(x, 0, 0);
        let build = json!({ "op": "build", "palette": ["glass"], "cells": [at.x, at.y, at.z, 0] });
        desk.call(MAIN_THREAD, build)
    }

    /// The bugs caught: the watch never woke Claude, or woke it and let it act on its own; a
    /// routine was kept without the player's words, or did not run when its time came, or not
    /// after the world opened again.
    #[test]
    fn claude_may_not_act_on_a_watch_but_may_on_a_routine_the_player_asked() {
        let mut desk = open(tempfile::tempdir().unwrap(), "hello, finish");
        // the night is told by the game itself; a visitor wakes Claude
        dusk(&mut desk.app, 2);
        let _visitor = connect_local(&mut desk.app, HOST + 1);
        desk.until(|desk| told(desk, "[Watch:"));
        assert!(!told(&desk, "night falls"), "the night woke Claude");
        let refused = glass(&mut desk, 3);
        assert_eq!(refused["ok"], false, "{refused}");
        desk.done(MAIN_THREAD, json!({ "op": "here" }));

        let asked = "each evening light a torch";
        // the stand-in answers until a message says finish: Claude works on it meanwhile
        desk.tell(MAIN_THREAD, &format!("{asked} by the door"));
        let routine = |asked: &str| json!({ "op": "routine", "name": "Torch", "when": "night", "do": "a torch", "asked": asked });
        let unasked = desk.call(MAIN_THREAD, routine("every night build a castle"));
        assert_eq!(unasked["ok"], false, "{unasked}");
        desk.done(MAIN_THREAD, routine(asked));
        desk.tell(MAIN_THREAD, "finish");
        dusk(&mut desk.app, 3);
        desk.until(|desk| told(desk, "[Routine"));
        let built = glass(&mut desk, 4);
        assert_eq!(built["ok"], true, "{built}");

        // the routine comes back with the world, and Claude sees it in its memory
        let dir = desk.close();
        let store = Store::new(memory_dir(dir.path()), "bridge");
        assert!(store
            .load()
            .ongoing
            .iter()
            .any(|(key, _)| key.contains("Torch")));
        let mut desk = open(dir, "hello again, finish");
        desk.until(|desk| {
            let bridge = desk.app.world().resource::<AgentBridge>();
            !bridge.watcher.routines().is_empty()
        });
    }

    /// The bug caught: the watch started Claude by itself, which costs, while the player never
    /// talked to it; a routine the player asked for did not.
    #[test]
    fn a_watch_never_starts_claude_but_a_routine_the_player_asked_does() {
        let dir = tempfile::tempdir().unwrap();
        let program = recording_claude(dir.path());
        let mut app = tick_app(world(), 1);
        {
            let mut config = app.world_mut().resource_mut::<GameServerConfig>();
            config.is_solo = true;
            config.solo_host = Some(SoloHost::new(HOST));
        }
        app.world_mut()
            .resource_mut::<GameFolderPaths>()
            .game_folder_path = dir.path().join("game");
        let _host = connect_local(&mut app, HOST);
        app.world_mut()
            .resource_mut::<AgentBridge>()
            .threads
            .program = Some(program);
        dusk(&mut app, 2);
        for _ in 0..watch::WATCH_EVERY * 4 {
            app.update();
        }
        let bridge = app.world().resource::<AgentBridge>();
        assert!(!bridge.threads.has_claude() && !bridge.is_open());
        assert!(read(dir.path(), "args.log").is_empty());

        let kept = json!({ "routines": [{
            "name": "Torch", "when": "night", "do": "a torch", "asked": "each evening a torch"
        }] });
        let file = memory_dir(dir.path()).join(watch::ROUTINES_FILE);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, kept.to_string()).unwrap();
        // the world opens again with it
        app.world_mut().resource_mut::<AgentBridge>().watcher = watch::Watcher::default();
        dusk(&mut app, 3);
        for _ in 0..watch::WATCH_EVERY * 400 {
            app.update();
            if read(dir.path(), "input.log").contains("[Routine") {
                return;
            }
            std::thread::yield_now();
        }
        panic!(
            "the routine never woke Claude: {}",
            read(dir.path(), "args.log")
        );
    }
}

/// The inspector that looks at what an agent built, and has it corrected.
#[cfg(unix)]
mod inspection {
    use std::collections::BTreeSet;

    use bevy::math::IVec3;
    use serde_json::json;
    use shared::claude::{ClaudeNews, ThreadId, MAIN_THREAD};

    use super::super::mcp::{self, WORK};
    use super::super::roles::{self, Settings};
    use super::super::threads::{Threads, MAX_CORRECTIONS};
    use super::super::AgentBridge;
    use super::at_work::{feet_block, Desk};
    use super::memory::{open, read};

    fn threads(desk: &Desk) -> &Threads {
        &desk.app.world().resource::<AgentBridge>().threads
    }

    /// The agent `agent` builds a block of glass `x` blocks ahead of where the player stands.
    fn build(desk: &mut Desk, agent: ThreadId, x: i32) -> IVec3 {
        let at = feet_block(desk.player()) + IVec3::new(x, 0, 0);
        desk.done(
            agent,
            json!({ "op": "build", "palette": ["glass"], "cells": [at.x, at.y, at.z, 0] }),
        );
        at
    }

    /// Sets the settings of `/claude` of the desk to `settings`.
    fn set(desk: &Desk, settings: &Settings) {
        let file = roles::settings_file(&desk.folder().join("game").join(super::super::AGENT_DIR));
        std::fs::write(file, serde_json::to_string(settings).unwrap()).unwrap();
    }

    /// Starts an agent that builds, and lets it end: it and its inspector, who looks at any
    /// build however small.
    fn built_and_inspected(desk: &mut Desk) -> (ThreadId, ThreadId) {
        let settings = Settings {
            inspect_from: 1,
            ..Settings::default()
        };
        set(desk, &settings);
        let builder = desk.start_agent();
        build(desk, builder, 3);
        desk.tell(builder, "finish");
        desk.until(|desk| threads(desk).inspector_of(builder).is_some());
        (builder, threads(desk).inspector_of(builder).unwrap())
    }

    /// The bugs caught: an agent that built was not checked; one that built nothing was.
    #[test]
    fn an_agent_that_built_is_inspected_and_one_that_built_nothing_is_not() {
        let mut desk = open(tempfile::tempdir().unwrap(), "a tower");
        let idle = desk.start_agent();
        desk.tell(idle, "finish");
        desk.until(|desk| !threads(desk).is_working(idle));
        assert_eq!(threads(&desk).inspector_of(idle), None);

        let (_, inspector) = built_and_inspected(&mut desk);
        assert!(threads(&desk).is_inspector(inspector));
        assert!(threads(&desk).is_working(inspector));
        // it is given the task of the agent it inspects, which its process logs once it has
        // read it: wait for the log rather than read it at once
        let folder = desk.folder().to_path_buf();
        desk.until(|_| read(&folder, "input.log").contains("Its task: build it"));
    }

    /// The bugs caught: an inspector could build or run commands, write to another agent, or
    /// send corrections without end.
    #[test]
    fn the_inspector_only_reads_and_corrects_its_agent_at_most_twice() {
        let tools = mcp::tools_of(Some(2), mcp::Kit::Inspector);
        let names: Vec<&str> = tools
            .iter()
            .filter_map(|tool| tool["name"].as_str())
            .collect();
        for acting in WORK
            .iter()
            .chain(&["command", "undo", "redo", "teleport", "start_agent"])
        {
            assert!(!names.contains(acting), "{acting} in {names:?}");
        }
        assert!(!names.iter().any(|name| name.starts_with("body_")));
        assert!(names.contains(&"look") && names.contains(&"tell_agent"));

        let mut desk = open(tempfile::tempdir().unwrap(), "a tower and a wall");
        let other = desk.start_agent();
        let (builder, inspector) = built_and_inspected(&mut desk);

        // the server refuses what it has no tool for
        let at = feet_block(desk.player()) + IVec3::new(-4, 0, 0);
        let refused = desk.call(
            inspector,
            json!({ "op": "build", "palette": ["glass"], "cells": [at.x, at.y, at.z, 0] }),
        );
        assert_eq!(refused["ok"], false);
        assert_ne!(desk.block(at), shared::world::BlockId::from_name("glass"));
        let command = json!({ "op": "command", "line": "/time set day" });
        assert_eq!(desk.call(inspector, command)["ok"], false);
        let to_other = json!({ "op": "tell_agent", "agent": other, "message": "fix it" });
        assert_eq!(desk.call(inspector, to_other)["ok"], false);

        let fix = json!({ "op": "tell_agent", "agent": builder, "message": "a hole at 1 2 3" });
        for _ in 0..MAX_CORRECTIONS {
            desk.done(inspector, fix.clone());
        }
        assert_eq!(
            desk.call(inspector, fix)["ok"],
            false,
            "past the rounds allowed"
        );

        // the agent makes them, ends, and the same inspector looks again
        desk.tell(builder, "finish");
        let news =
            desk.until(|desk| read(desk.folder(), "input.log").contains("made your corrections"));
        let inspectors: BTreeSet<ThreadId> = news
            .iter()
            .filter_map(|news| match news {
                ClaudeNews::Thread(head) => Some(head.id),
                _ => None,
            })
            .filter(|id| threads(&desk).is_inspector(*id))
            .chain([inspector])
            .collect();
        assert_eq!(inspectors.len(), 1, "one inspector for one work");
        assert_eq!(threads(&desk).inspector_of(builder), Some(inspector));
        assert_eq!(threads(&desk).inspector_of(other), None);
        assert!(!threads(&desk).is_inspector(MAIN_THREAD));
    }

    /// The bugs caught: a small build had an inspector (an agent and its tokens for a few
    /// torches), or a large one went without.
    #[test]
    fn a_small_build_is_not_inspected_and_a_large_one_is() {
        let mut desk = open(tempfile::tempdir().unwrap(), "a bench and a house");
        let from = Settings::default().inspect_from;
        let at = feet_block(desk.player());
        let small = desk.start_agent();
        let large = desk.start_agent();
        for (agent, blocks) in [(small, from - 1), (large, from)] {
            let mut bridge = desk.app.world_mut().resource_mut::<AgentBridge>();
            bridge
                .threads
                .built(agent, Some((at, at + IVec3::ONE)), blocks);
            desk.tell(agent, "finish");
        }
        desk.until(|desk| {
            !threads(desk).is_working(small) && threads(desk).inspector_of(large).is_some()
        });
        assert_eq!(threads(&desk).inspector_of(small), None);
        // the switch of the inspection still wins over the size
        let off = Settings {
            inspection: false,
            ..Settings::default()
        };
        set(&desk, &off);
        let unseen = desk.start_agent();
        let mut bridge = desk.app.world_mut().resource_mut::<AgentBridge>();
        bridge.threads.built(unseen, Some((at, at)), from * 2);
        desk.tell(unseen, "finish");
        desk.until(|desk| !threads(desk).is_working(unseen));
        assert_eq!(threads(&desk).inspector_of(unseen), None);
    }

    /// The url of the MCP server in the configuration of the thread `id`.
    fn url_of(desk: &Desk, id: ThreadId) -> String {
        let file = super::super::threads::mcp_config_of(
            &desk.folder().join("game").join(super::super::AGENT_DIR),
            id,
        );
        let config: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        config["mcpServers"][mcp::SERVER_NAME]["url"]
            .as_str()
            .unwrap()
            .to_string()
    }

    /// The bug caught: an agent started without a body was still served the tools of the
    /// bodies, or one with a body lost them, or an inspector could act.
    #[test]
    fn an_agent_started_without_a_body_is_given_the_builders_path() {
        let mut desk = open(tempfile::tempdir().unwrap(), "a wall, and gather wood");
        let builder = desk.start_agent();
        assert!(
            url_of(&desk, builder).ends_with(&format!("/{builder}{}", mcp::Kit::Builder.suffix()))
        );
        let started = desk.done(
            MAIN_THREAD,
            json!({ "op": "start_agent", "title": "Wood", "task": "gather wood", "body": true }),
        );
        let body: ThreadId = serde_json::from_value(started["agent"].clone()).unwrap();
        assert!(url_of(&desk, body).ends_with(&format!("/{body}{}", mcp::Kit::Body.suffix())));
        assert_eq!(threads(&desk).kit_of(body), Some(mcp::Kit::Body));
        let (_, inspector) = built_and_inspected(&mut desk);
        assert!(url_of(&desk, inspector).ends_with(mcp::Kit::Inspector.suffix()));
        assert_eq!(threads(&desk).kit_of(MAIN_THREAD), Some(mcp::Kit::Claude));
    }

    /// A build of glass of `cells` cells in a row, ahead of the player, `z` blocks to its side.
    fn row(desk: &Desk, cells: u64, z: i32) -> serde_json::Value {
        let at = feet_block(desk.player()) + IVec3::new(2, 0, z);
        let to = at + IVec3::new(cells as i32 - 1, 0, 0);
        json!({ "op": "build", "palette": [], "shapes": [{
            "shape": "line", "from": at.to_array(), "to": to.to_array(), "block": "glass"
        }] })
    }

    /// The bugs caught: Claude laid a build larger than its limit itself, by one call or by
    /// several small ones, instead of handing it to an agent; or was refused one within it.
    #[test]
    fn a_build_of_claude_larger_than_its_limit_is_refused_and_names_start_agent() {
        let mut desk = open(tempfile::tempdir().unwrap(), "a row of glass");
        // a limit the floor of the desk holds
        let most = 8;
        set(
            &desk,
            &Settings {
                direct_cells: most,
                ..Settings::default()
            },
        );
        let refused = desk.call(MAIN_THREAD, row(&desk, most + 1, 1));
        assert_eq!(refused["ok"], false, "{refused}");
        assert!(refused.to_string().contains("start_agent"), "{refused}");
        let laid = desk.done(MAIN_THREAD, row(&desk, most, 1));
        assert!(
            laid["undo"].as_u64().is_some_and(|steps| steps > 0),
            "{laid}"
        );
        let glass = shared::world::BlockId::from_name("glass");
        assert_eq!(
            desk.block(feet_block(desk.player()) + IVec3::new(2, 0, 1)),
            glass
        );
        // a second one fits in twice the limit since the player's message, a third no more
        desk.done(MAIN_THREAD, row(&desk, most, 2));
        assert_eq!(desk.call(MAIN_THREAD, row(&desk, 1, 3))["ok"], false);
        // an agent has no such limit
        let agent = desk.start_agent();
        desk.done(agent, row(&desk, most * 2, 4));
    }
}

/// The bodies Claude plays (`super::body`): the Claude player, a real player under the rules,
/// and the hand of the player.
#[cfg(unix)]
mod bodies {
    use bevy::math::{IVec3, Vec3};
    use serde_json::{json, Value};
    use shared::claude::{ClaudeNews, ClaudeOrder, MAIN_THREAD};
    use shared::messages::NetworkAction;
    use shared::players::game_mode::GameMode;
    use shared::world::BlockId;

    use super::super::AgentBridge;
    use super::at_work::{Desk, HOST};
    use crate::bots::BotStyle;
    use crate::ServerWorldMap;

    /// A solo world in survival whose player asked Claude to play, the bodies played exactly.
    /// No mob but those of the test: one that came by itself pushes a body off its work.
    fn desk() -> Desk {
        let mut desk = Desk::new("play with me");
        desk.app.insert_resource(shared::world::WorldRules {
            mob_spawning: false,
            ..Default::default()
        });
        desk.app
            .world_mut()
            .resource_mut::<ServerWorldMap>()
            .game_mode = GameMode::Survival;
        desk.app
            .world_mut()
            .resource_mut::<AgentBridge>()
            .bodies
            .style = BotStyle::exact();
        desk
    }

    /// `body_state` of `body` once its order is no longer working.
    fn ended(desk: &mut Desk, body: &str) -> Value {
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_state", "body": body, "wait": 30.0 }),
        )
    }

    fn claude_player(desk: &Desk) -> shared::players::Player {
        let bridge = desk.app.world().resource::<AgentBridge>();
        let id = bridge.bodies.claude().expect("spawned");
        desk.app.world().resource::<ServerWorldMap>().players[&id].clone()
    }

    /// The bug caught: the Claude player did not walk under the rules of a player, or broke a
    /// block at once, or with nothing to pick up. Spawned by its tool, it walks to a goal, then
    /// breaks a block in the time a hand takes in survival, which drops its item.
    #[test]
    fn the_claude_player_walks_to_a_goal_and_breaks_a_block_under_survival_rules() {
        let mut desk = desk();
        let spawned = desk.done(
            MAIN_THREAD,
            json!({ "op": "body_control", "body": "claude", "action": "spawn" }),
        );
        assert_eq!(spawned["mode"], GameMode::Survival.name());
        let claude = claude_player(&desk);
        assert_eq!(claude.game_mode, GameMode::Survival);
        assert!(claude.inventory.inner.is_empty(), "its own inventory");

        let goal = Vec3::new(6.5, 1.0, 3.5);
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_go", "body": "claude", "to": goal.to_array() }),
        );
        let state = ended(&mut desk, "claude");
        assert_eq!(state["order"]["state"], "done", "{state}");
        let claude = claude_player(&desk);
        let feet = claude.position - Vec3::Y * claude.height / 2.0;
        assert!(feet.distance(goal) < 1.0, "walked to {feet}, not {goal}");

        // a block of dirt in the floor, beside it
        let cell = IVec3::new(7, 0, 4);
        {
            let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
            world_map.chunks.fill_box(cell, cell, BlockId::Dirt);
        }
        let ordered = desk.app.world().resource::<crate::init::ServerTime>().0;
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_break", "body": "claude", "at": cell.to_array() }),
        );
        let state = ended(&mut desk, "claude");
        assert_eq!(state["order"]["state"], "done", "{state}");
        assert_eq!(desk.block(cell), None, "broken");
        let broken = desk.app.world().resource::<crate::init::ServerTime>().0;
        assert!(
            broken > ordered + 1,
            "a hand takes several ticks to break dirt: {ordered} to {broken}"
        );
        let world_map = desk.app.world().resource::<ServerWorldMap>();
        let held = !claude_player(&desk).inventory.inner.is_empty();
        assert!(
            held || !world_map.dropped_items.ids().is_empty(),
            "the block dropped its item"
        );
    }

    fn spawn(desk: &mut Desk) {
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_control", "body": "claude", "action": "spawn" }),
        );
    }

    fn feet_of(player: &shared::players::Player) -> Vec3 {
        player.position - Vec3::Y * player.height / 2.0
    }

    /// The bug caught: one order at a time, a second one cancelling the first, so that each
    /// gesture cost Claude a call and a wait. Orders given with `queue` play one after the
    /// other, a wait answering once all are done; an order without it replaces the queue.
    #[test]
    fn queued_orders_play_one_after_the_other_and_a_new_order_replaces_the_queue() {
        let mut desk = desk();
        spawn(&mut desk);
        let first = Vec3::new(5.5, 1.0, 2.5);
        let second = Vec3::new(5.5, 1.0, -3.5);
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_go", "body": "claude", "to": first.to_array() }),
        );
        let queued = desk.done(
            MAIN_THREAD,
            json!({ "op": "body_go", "body": "claude", "to": second.to_array(), "queue": true }),
        );
        assert!(queued["queued"].as_u64() > Some(1), "{queued}");
        let state = ended(&mut desk, "claude");
        assert_eq!(state["order"]["state"], "done", "{state}");
        let feet = feet_of(&claude_player(&desk));
        assert!(
            feet.distance(second) < 1.0,
            "the last order queued was played: {feet}"
        );

        // a new order without `queue` drops what was queued
        for (to, queue) in [(first, false), (second, true), (first, false)] {
            desk.done(
                MAIN_THREAD,
                json!({ "op": "body_go", "body": "claude", "to": to.to_array(), "queue": queue }),
            );
        }
        let bridge = desk.app.world().resource::<AgentBridge>();
        let brain = bridge.bodies.brain(super::super::body::Body::Claude);
        assert_eq!(brain.queue().count(), 1, "the queue was replaced");
        let state = ended(&mut desk, "claude");
        let feet = feet_of(&claude_player(&desk));
        assert_eq!(state["order"]["state"], "done", "{state}");
        assert!(feet.distance(first) < 1.0, "{feet}");
    }

    /// The bug caught: Claude could not read what its bodies saw. `body_memory` lists the ore
    /// lying in sight of the Claude player, and not the one buried in the floor.
    #[test]
    fn body_memory_lists_the_ore_a_body_saw_and_not_the_one_buried() {
        let mut desk = desk();
        spawn(&mut desk);
        let feet = feet_of(&claude_player(&desk)).floor().as_ivec3();
        let ore = shared::world::ores::ORES[0].block;
        let open = feet + IVec3::new(2, 0, 0);
        let buried = feet + IVec3::new(1, -4, 1);
        {
            let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
            world_map.chunks.fill_box(open, open, ore);
            world_map.chunks.fill_box(buried, buried, ore);
        }
        for _ in 0..shared::TICKS_PER_SECOND * 2 {
            desk.app.update();
        }
        let answer = desk.done(
            MAIN_THREAD,
            json!({ "op": "body_memory", "body": "claude", "kind": "ore" }),
        );
        let seen: Vec<IVec3> = answer["things"]
            .as_array()
            .unwrap()
            .iter()
            .map(|thing| serde_json::from_value::<[i32; 3]>(thing["at"].clone()).unwrap())
            .map(IVec3::from_array)
            .collect();
        assert!(seen.contains(&open), "{answer}");
        assert!(!seen.contains(&buried), "{answer}");
    }

    /// A task that stands still for some ticks: what an instinct or a need puts in front of
    /// the queue.
    struct Pause(u32);

    impl super::super::brain::skill::Skill for Pause {
        fn name(&self) -> String {
            "pause".into()
        }
        fn tick(
            &mut self,
            _: &super::super::brain::skill::SkillCtx,
        ) -> super::super::brain::skill::Step {
            use super::super::brain::skill::Step;
            match self.0.checked_sub(1) {
                Some(left) => {
                    self.0 = left;
                    Step::Orders(Default::default())
                }
                None => Step::Done,
            }
        }
        fn progress(&self) -> String {
            "pause".into()
        }
    }

    /// `body_state` of `body` once its queue is done, however long it takes.
    fn finished(desk: &mut Desk, body: &str) -> Value {
        for _ in 0..20 {
            let state = ended(desk, body);
            if state["order"]["state"] != "working" && state["order"]["state"] != "stuck" {
                return state;
            }
        }
        panic!("never finished");
    }

    /// The cells of the plan `shapes`, a JSON list, and the blocks they hold once built.
    fn cells_of(chunks: &shared::world::ChunkMap, shapes: &Value) -> Vec<(IVec3, Option<BlockId>)> {
        let shapes: Vec<crate::agent::shapes::ShapeOrder> =
            serde_json::from_value(shapes.clone()).unwrap();
        crate::agent::brain::build::turned_cells_of(chunks, &shapes)
            .unwrap()
            .into_iter()
            .map(|(cell, block)| (cell, block.map(|block| block.id)))
            .collect()
    }

    /// The cells of a plan the world holds as the plan wants them.
    fn built(desk: &Desk, cells: &[(IVec3, Option<BlockId>)]) -> usize {
        cells
            .iter()
            .filter(|(cell, block)| desk.block(*cell) == *block)
            .count()
    }

    /// The bug caught: a plan was left half built, its blocks laid twice, its scaffolding left
    /// standing, or a build put on hold started again from its first block. In creative, the
    /// Claude player builds a small house and a tall column, put on hold half way and given
    /// back: every cell ends as the plan wants it, nothing was laid while on hold, and no
    /// scaffolding is left.
    #[test]
    fn a_body_builds_a_plan_whole_and_resumes_it_after_an_interruption() {
        let mut desk = desk();
        desk.app
            .world_mut()
            .resource_mut::<ServerWorldMap>()
            .game_mode = GameMode::Creative;
        spawn(&mut desk);
        let shapes = json!([
            { "shape": "box", "from": [4, 1, 4], "to": [6, 2, 6], "block": "oak_planks", "fill": "walls" },
            { "shape": "line", "from": [9, 1, -3], "to": [9, 7, -3], "block": "cobblestone" },
        ]);
        let cells = {
            let world_map = desk.app.world().resource::<ServerWorldMap>();
            cells_of(&world_map.chunks, &shapes)
        };
        let answer = desk.done(
            MAIN_THREAD,
            json!({ "op": "body_build", "body": "claude", "shapes": shapes }),
        );
        assert_eq!(
            answer["blocks"].as_u64(),
            Some(cells.len() as u64),
            "{answer}"
        );
        desk.until(|desk| built(desk, &cells) >= 3);
        {
            let mut bridge = desk.app.world_mut().resource_mut::<AgentBridge>();
            let brain = bridge.bodies.brain_mut(super::super::body::Body::Claude);
            brain.push_front(Box::new(Pause(shared::TICKS_PER_SECOND as u32 * 2)));
        }
        // what the last order of the build was about takes a tick or two to land
        for _ in 0..3 {
            desk.app.update();
        }
        let on_hold = built(&desk, &cells);
        for _ in 0..shared::TICKS_PER_SECOND {
            desk.app.update();
        }
        assert_eq!(built(&desk, &cells), on_hold, "nothing laid while on hold");
        let state = finished(&mut desk, "claude");
        assert_eq!(state["order"]["state"], "done", "{state}");
        assert_eq!(built(&desk, &cells), cells.len(), "the whole plan");
        // no scaffolding left: around the column, only air above the floor
        for dx in -2..=2 {
            for dz in -2..=2 {
                for y in 1..=7 {
                    let at = IVec3::new(9 + dx, y, -3 + dz);
                    if (dx, dz) != (0, 0) {
                        assert_eq!(desk.block(at), None, "scaffolding left at {at}");
                    }
                }
            }
        }
    }

    /// The bug caught: a build the inventory cannot pay for started and stopped half way. In
    /// survival with an empty inventory it is refused before the first block, naming what is
    /// missing.
    #[test]
    fn a_build_the_inventory_cannot_pay_for_is_refused_naming_what_is_missing() {
        let mut desk = desk();
        spawn(&mut desk);
        let refused = desk.call(
            MAIN_THREAD,
            json!({ "op": "body_build", "body": "claude", "shapes": [
                { "shape": "box", "from": [4, 1, 4], "to": [5, 1, 4], "block": "cobblestone" },
            ] }),
        );
        assert_eq!(refused["ok"], false, "{refused}");
        let item = BlockId::Cobblestone.picked_item().unwrap();
        let why = refused["error"].as_str().unwrap_or_default();
        assert!(why.contains(&item.name()), "{why}");
        assert_eq!(desk.block(IVec3::new(4, 1, 4)), None, "nothing started");
    }

    /// Blocks of the content a player turns by where it stands as it lays them on a floor, each
    /// of the four ways (a stair, a furnace...): read from the data, not named.
    fn blocks_turned_on_a_floor() -> Vec<BlockId> {
        use shared::players::blocks::{lays_turned_as, placed_from, side_placed_from};
        use shared::world::world_edit::may_put;
        let sides = [IVec3::NEG_Z, IVec3::Z, IVec3::X, IVec3::NEG_X];
        BlockId::all()
            .filter(|id| id.name().is_some() && id.picked_item().is_some())
            .filter(|id| !matches!(id.get_hitbox(), shared::world::BlockHitbox::None))
            .filter(|id| {
                sides.iter().all(|side| {
                    placed_from(*id, *side).is_some_and(|placed| {
                        may_put(&placed)
                            && side_placed_from(&placed) == Some(*side)
                            && lays_turned_as(&placed, IVec3::Y, -side.as_vec3() - Vec3::Y)
                    })
                })
            })
            .collect()
    }

    /// The bug caught: `body_build` laid the blocks that turn (stairs, furnaces, doors...) the
    /// way the body happened to look, not the way the plan turns them, and called the plan
    /// built on their kind alone. Each block of the plan, named from each of the four sides,
    /// ends turned as the plan says, and one of them already there but turned otherwise is
    /// broken and laid again.
    #[test]
    fn a_body_lays_every_block_turned_as_the_plan_turns_it() {
        let mut desk = desk();
        desk.app
            .world_mut()
            .resource_mut::<ServerWorldMap>()
            .game_mode = GameMode::Creative;
        spawn(&mut desk);
        let blocks = blocks_turned_on_a_floor();
        assert!(!blocks.is_empty(), "some block turns on a floor");
        let mut shapes = Vec::new();
        for (row, id) in blocks.iter().take(2).enumerate() {
            let name = id.name().unwrap();
            for (column, side) in ["north", "south", "east", "west"].iter().enumerate() {
                let at = [3 + 3 * column as i32, 1, 3 + 3 * row as i32];
                shapes.push(json!({ "shape": "box", "from": at, "to": at, "block": format!("{name}@{side}") }));
            }
        }
        let shapes = Value::Array(shapes);
        let cells = {
            let world_map = desk.app.world().resource::<ServerWorldMap>();
            let shapes: Vec<crate::agent::shapes::ShapeOrder> =
                serde_json::from_value(shapes.clone()).unwrap();
            crate::agent::brain::build::turned_cells_of(&world_map.chunks, &shapes).unwrap()
        };
        // the first one is there already, turned otherwise
        let (first, wanted) = cells[0];
        let wanted = wanted.unwrap();
        {
            let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
            let other = [IVec3::Z, IVec3::NEG_Z]
                .into_iter()
                .filter_map(|side| shared::players::blocks::placed_from(wanted.id, side))
                .find(|other| other.direction != wanted.direction)
                .unwrap();
            world_map.chunks.set_block(first, other);
        }
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_build", "body": "claude", "shapes": shapes }),
        );
        let state = finished(&mut desk, "claude");
        // in creative, a stack taken from the catalog for a block is used again for the next
        // block of its kind, not one more taken each time
        {
            let player = claude_player(&desk);
            for id in blocks.iter().take(2) {
                let item = id.picked_item().unwrap();
                let stacks = player
                    .inventory
                    .inner
                    .values()
                    .filter(|stack| stack.item_id == item)
                    .count();
                assert!(stacks <= 1, "{stacks} stacks of {}", item.name());
            }
        }
        assert_eq!(state["order"]["state"], "done", "{state}");
        let world_map = desk.app.world().resource::<ServerWorldMap>();
        for (cell, block) in &cells {
            let block = block.unwrap();
            let there = world_map.chunks.get_block(*cell);
            assert_eq!(
                there.map(|there| (there.id, there.direction)),
                Some((block.id, block.direction)),
                "at {cell}"
            );
        }
    }

    /// A cheap block, read from the data: full, broken by a hand into itself, the softest; not
    /// `but`.
    fn a_cheap_block(but: BlockId) -> BlockId {
        BlockId::all()
            .filter(|block| *block != but && !block.is_container())
            .filter(|block| {
                matches!(block.get_hitbox(), shared::world::BlockHitbox::FullBlock)
                    && block.is_harvested_by(None)
                    && block.get_hardness().is_some_and(|hardness| hardness > 0.0)
            })
            .filter(|block| {
                block.picked_item().is_some_and(|item| {
                    matches!(block.get_drop_table().as_slice(), [(_, dropped, 1)] if *dropped == item)
                })
            })
            .min_by(|a, b| a.get_hardness().unwrap().total_cmp(&b.get_hardness().unwrap()))
            .expect("a block a hand gets back")
    }

    /// The food that feeds most and does nothing else, read from the content.
    fn a_wholesome_food() -> shared::world::ItemId {
        shared::world::ItemId::ENGINE
            .into_iter()
            .filter(|item| item.food_effect().is_none() && item.get_max_stack() > 1)
            .filter_map(|item| Some((item, item.food_value()?.0)))
            .max_by_key(|(_, food)| *food)
            .map(|(item, _)| item)
            .expect("a food")
    }

    /// Puts a hostile of `kind` that hunts `prey` at `offset` from its feet: its id.
    fn a_hunter_at(
        desk: &mut Desk,
        prey: u64,
        kind: shared::world::MobKind,
        offset: Vec3,
    ) -> shared::world::MobId {
        let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
        let feet = world_map.players[&prey].position - Vec3::Y * 0.9;
        let mut mob = shared::world::ServerMob::new(kind, feet + offset);
        mob.position += Vec3::Y * mob.height / 2.0;
        mob.target = shared::world::MobTarget::Player(prey);
        let mob_id = world_map.mobs.keys().max().map_or(1, |id| id + 1);
        world_map.mobs.insert(mob_id, mob);
        mob_id
    }

    /// The items `id` holds of `item`.
    fn held(desk: &Desk, id: u64, item: shared::world::ItemId) -> u32 {
        let world_map = desk.app.world().resource::<ServerWorldMap>();
        world_map.players[&id].inventory.total_of(item)
    }

    fn put_stack(desk: &mut Desk, id: u64, slot: u32, item: shared::world::ItemId, nb: u32) {
        let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
        let player = world_map.players.get_mut(&id).unwrap();
        player
            .inventory
            .inner
            .insert(slot, shared::world::stack(item, nb));
    }

    /// The bug caught: in survival, the scaffolding of a build was made of the blocks of the
    /// plan (a body short of them stopped half way, and a dear block went up and down as a
    /// pillar), and what was taken down lay on the ground. A body that holds the blocks of a
    /// tall column and a cheap block a hand gets back raises its scaffolding of the cheap one,
    /// lays every block of the plan, and has all its scaffolding back in its inventory.
    #[test]
    fn in_survival_the_scaffolding_is_a_cheap_block_and_comes_back_to_the_inventory() {
        let mut desk = desk();
        spawn(&mut desk);
        let id = desk
            .app
            .world()
            .resource::<AgentBridge>()
            .bodies
            .claude()
            .unwrap();
        let plan_block = BlockId::Cobblestone;
        let cheap = a_cheap_block(plan_block);
        let shapes = json!([
            { "shape": "line", "from": [9, 1, -3], "to": [9, 7, -3], "block": plan_block.name().unwrap() },
        ]);
        let cells = {
            let world_map = desk.app.world().resource::<ServerWorldMap>();
            cells_of(&world_map.chunks, &shapes)
        };
        let (plan_item, cheap_item) = (
            plan_block.picked_item().unwrap(),
            cheap.picked_item().unwrap(),
        );
        put_stack(&mut desk, id, 10, plan_item, cells.len() as u32);
        put_stack(&mut desk, id, 11, cheap_item, 32);
        let answer = desk.done(
            MAIN_THREAD,
            json!({ "op": "body_build", "body": "claude", "shapes": shapes }),
        );
        assert!(
            answer["uses"][cheap_item.name()].as_u64() > Some(0),
            "the scaffolding is of the cheap block: {answer}"
        );
        let lowest = std::cell::Cell::new(u32::MAX);
        desk.until(|desk| {
            lowest.set(lowest.get().min(held(desk, id, cheap_item)));
            built(desk, &cells) == cells.len()
                && !desk
                    .app
                    .world()
                    .resource::<AgentBridge>()
                    .bodies
                    .brain(super::super::body::Body::Claude)
                    .is_busy()
        });
        assert!(
            lowest.get() < 32,
            "the scaffolding was raised of the cheap block"
        );
        assert_eq!(
            held(&desk, id, plan_item),
            0,
            "every block of the plan laid"
        );
        // what was taken down is picked up
        desk.until(|desk| held(desk, id, cheap_item) == 32);
        for dx in -2..=2 {
            for dz in -2..=2 {
                for y in 1..=7 {
                    let at = IVec3::new(9 + dx, y, -3 + dz);
                    if (dx, dz) != (0, 0) {
                        assert_eq!(desk.block(at), None, "scaffolding left at {at}");
                    }
                }
            }
        }
    }

    /// The bug caught: a body low on health before a pack stood and died, went up a pillar and
    /// stayed there for good, lost its task, or left its pillar standing. Low on health and
    /// hungry, hunted by a pack, the Claude player goes up a pillar out of their reach and eats
    /// there; once the pack is gone, it heals, comes down breaking its pillar, and ends the walk
    /// it was on.
    #[test]
    fn a_body_low_on_health_before_a_pack_heals_on_a_pillar_and_resumes_its_task() {
        use crate::agent::brain::instincts::Doctrine;
        let mut desk = desk();
        spawn(&mut desk);
        let id = desk
            .app
            .world()
            .resource::<AgentBridge>()
            .bodies
            .claude()
            .unwrap();
        let food = a_wholesome_food();
        let block = a_cheap_block(BlockId::Cobblestone).picked_item().unwrap();
        put_in_slot(&mut desk, id, 0, the_best_weapon());
        put_stack(&mut desk, id, 1, block, 16);
        put_stack(&mut desk, id, 2, food, 16);
        let goal = Vec3::new(-10.5, 1.0, 10.5);
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_go", "body": "claude", "to": goal.to_array() }),
        );
        let ground = {
            let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
            let player = world_map.players.get_mut(&id).unwrap();
            player.health = Doctrine::default().retreat - 2;
            player.food = shared::players::hunger::MAX_FOOD / 2;
            feet_of(player).y
        };
        let kind = a_melee_hunter();
        for offset in [
            Vec3::new(5.0, 0.0, 0.0),
            Vec3::new(-5.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, 5.0),
        ] {
            a_hunter_at(&mut desk, id, kind, offset);
        }
        // up its pillar, out of their reach, it eats
        let mut highest = ground;
        let mut pillar = None;
        desk.until(|desk| {
            let player = claude_player(desk);
            let feet = feet_of(&player);
            if feet.y > highest {
                highest = feet.y;
                pillar = Some(feet.floor().as_ivec3());
            }
            player.is_dead() || (highest >= ground + 2.0 && held(desk, id, food) < 16)
        });
        assert!(!claude_player(&desk).is_dead(), "the body died going up");
        // the pack goes away (day came, or they lost interest): it comes down once healed, and
        // walks on
        desk.app
            .world_mut()
            .resource_mut::<ServerWorldMap>()
            .mobs
            .clear();
        desk.until(|desk| claude_player(desk).is_dead() || !is_busy(desk));
        let player = claude_player(&desk);
        assert!(!player.is_dead(), "the body died");
        assert!(
            player.health > Doctrine::default().retreat,
            "it healed: {}",
            player.health
        );
        let state = finished(&mut desk, "claude");
        assert_eq!(state["order"]["state"], "done", "{state}");
        assert!(
            feet_of(&player).distance(goal) < 1.5,
            "the walk went on to its goal: {}",
            feet_of(&player)
        );
        let top = pillar.unwrap();
        for y in (ground as i32)..top.y {
            let at = IVec3::new(top.x, y, top.z);
            assert_eq!(desk.block(at), None, "its pillar left standing at {at}");
        }
    }

    /// The bug caught: a body killed on its pillar still thought it stood on it once back higher
    /// up (it died in a mine, it came back at the surface), and dug the ground under its feet
    /// down to the height of the foot of that pillar, a shaft it never got out of.
    #[test]
    fn a_body_killed_on_its_pillar_leaves_the_ground_it_comes_back_on() {
        use crate::agent::brain::instincts::Doctrine;
        let mut desk = desk();
        spawn(&mut desk);
        let id = desk
            .app
            .world()
            .resource::<AgentBridge>()
            .bodies
            .claude()
            .unwrap();
        let block = a_cheap_block(BlockId::Cobblestone);
        put_stack(&mut desk, id, 1, block.picked_item().unwrap(), 16);
        let ground = {
            let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
            let player = world_map.players.get_mut(&id).unwrap();
            player.health = Doctrine::default().retreat - 2;
            feet_of(player).y
        };
        a_hunter_at(&mut desk, id, a_melee_hunter(), Vec3::new(5.0, 0.0, 0.0));
        desk.until(|desk| {
            let player = claude_player(desk);
            player.is_dead() || feet_of(&player).y >= ground + 2.0
        });
        assert!(!claude_player(&desk).is_dead(), "the body died going up");

        // it comes back on a hill, higher than the foot of its pillar
        let foot = IVec3::new(-10, ground as i32, 10);
        let top = foot + IVec3::Y * 7;
        {
            let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
            world_map.mobs.clear();
            world_map
                .chunks
                .fill_box(foot - IVec3::new(2, 0, 2), top + IVec3::new(2, 0, 2), block);
            let height = world_map.players[&id].height;
            world_map.spawn = top.as_vec3() + Vec3::new(0.5, 1.0 + height / 2.0, 0.5);
        }
        kill(&mut desk, id);
        desk.until(|desk| !claude_player(desk).is_dead());
        let back = feet_of(&claude_player(&desk));
        assert!(back.y > top.y as f32, "back on the hill, not at {back}");
        for _ in 0..shared::TICKS_PER_SECOND * 20 {
            desk.app.update();
        }
        let under = back.floor().as_ivec3() - IVec3::Y;
        assert_eq!(
            desk.block(under),
            Some(block),
            "it dug the ground at {under}"
        );
    }

    /// The bug caught: a body before a pack fought it down to its threshold of retreat, and the
    /// blows of a pack, falling faster than it could climb, killed it there. Before a pack it
    /// cannot beat, with health over that threshold but not much, the Claude player goes up a
    /// pillar at once, stays up while the pack is about (healed or not), lives through a whole
    /// minute of it, and walks on once it is gone.
    #[test]
    fn a_body_with_some_health_left_lives_through_a_pack_it_cannot_beat() {
        use crate::agent::brain::instincts;
        let mut desk = desk();
        spawn(&mut desk);
        let id = desk
            .app
            .world()
            .resource::<AgentBridge>()
            .bodies
            .claude()
            .unwrap();
        let food = a_wholesome_food();
        let block = a_cheap_block(BlockId::Cobblestone).picked_item().unwrap();
        put_stack(&mut desk, id, 1, block, 16);
        put_stack(&mut desk, id, 2, food, 16);
        let goal = Vec3::new(-10.5, 1.0, 10.5);
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_go", "body": "claude", "to": goal.to_array() }),
        );
        let ground = {
            let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
            let player = world_map.players.get_mut(&id).unwrap();
            // over the threshold of retreat: enough to fight one hostile, not a pack
            player.health = instincts::Doctrine::default().retreat + instincts::RECOVERY / 2;
            feet_of(player).y
        };
        let kind = a_melee_hunter();
        for offset in [
            Vec3::new(4.0, 0.0, 0.0),
            Vec3::new(-4.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, 4.0),
            Vec3::new(1.0, 0.0, -4.0),
        ] {
            a_hunter_at(&mut desk, id, kind, offset);
        }
        // a minute of the pack about it
        let mut ticks = 0;
        let mut highest = ground;
        let mut lowest_health = claude_player(&desk).health;
        desk.until(|desk| {
            ticks += 1;
            // a pack it cannot beat: its blows never wear the hunters down
            for mob in desk
                .app
                .world_mut()
                .resource_mut::<ServerWorldMap>()
                .mobs
                .values_mut()
            {
                mob.damage = 0;
            }
            let player = claude_player(desk);
            highest = highest.max(feet_of(&player).y);
            lowest_health = lowest_health.min(player.health);
            player.is_dead() || ticks >= 60 * shared::TICKS_PER_SECOND
        });
        let left = desk.app.world().resource::<ServerWorldMap>().mobs.len();
        assert!(
            !claude_player(&desk).is_dead(),
            "the pack killed the body (lowest health {lowest_health}, {left} mobs left)"
        );
        assert!(
            highest >= ground + 2.0,
            "it never went up out of reach (lowest health {lowest_health}, {left} mobs left)"
        );
        desk.app
            .world_mut()
            .resource_mut::<ServerWorldMap>()
            .mobs
            .clear();
        desk.until(|desk| claude_player(desk).is_dead() || !is_busy(desk));
        assert!(!claude_player(&desk).is_dead(), "the body died");
        let state = finished(&mut desk, "claude");
        assert_eq!(state["order"]["state"], "done", "{state}");
    }

    /// The bug caught: a body struck at a hostile through the player between them, or with
    /// the sweep of its sword, and hurt them. With the player of the world in the line of the
    /// blow, the Claude player steps aside, kills the hostile, and the player keeps its health.
    #[test]
    fn a_body_never_strikes_through_a_player_in_its_line_of_fire() {
        let mut desk = desk();
        spawn(&mut desk);
        let id = desk
            .app
            .world()
            .resource::<AgentBridge>()
            .bodies
            .claude()
            .unwrap();
        put_in_slot(&mut desk, id, 0, the_best_weapon());
        {
            let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
            world_map.mobs.clear();
            let feet = feet_of(&world_map.players[&id]);
            // the player of the world one step ahead of the body, the hostile behind them
            let host = world_map.players.get_mut(&HOST).unwrap();
            host.position = feet + Vec3::new(1.5, host.height / 2.0, 0.0);
        }
        let health = desk.player().health;
        let mob = a_hunter_at(&mut desk, id, a_melee_hunter(), Vec3::new(3.0, 0.0, 0.0));
        desk.until(|desk| {
            let world_map = desk.app.world().resource::<ServerWorldMap>();
            !world_map.mobs.contains_key(&mob) || world_map.players[&id].is_dead()
        });
        let world_map = desk.app.world().resource::<ServerWorldMap>();
        assert!(!world_map.players[&id].is_dead(), "the body died first");
        assert!(!world_map.mobs.contains_key(&mob), "the hostile is dead");
        assert!(desk.player().health >= health, "the player was struck");
    }

    /// Kills the player `id`, as a fall into the void would.
    fn kill(desk: &mut Desk, id: u64) {
        let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
        let player = world_map.players.get_mut(&id).unwrap();
        player.invulnerable_ticks = 0;
        player.hurt(1000, shared::players::game_mode::DamageSource::Void);
        assert!(player.is_dead());
    }

    fn is_busy(desk: &Desk) -> bool {
        desk.app
            .world()
            .resource::<AgentBridge>()
            .bodies
            .brain(super::super::body::Body::Claude)
            .is_busy()
    }

    /// The bug caught: a body that died lost its task (or played it as a ghost), and nothing
    /// remembered where its things lie. Killed half way through a walk, the Claude player comes
    /// back and ends the walk (doctrine `after: resume`, the default), and the bodies remember
    /// where it died; with `after: ask`, it comes back and waits, until Claude resumes it.
    #[test]
    fn a_body_that_dies_during_a_task_comes_back_to_it_as_its_doctrine_says() {
        let mut desk = desk();
        spawn(&mut desk);
        let id = desk
            .app
            .world()
            .resource::<AgentBridge>()
            .bodies
            .claude()
            .unwrap();
        let goal = Vec3::new(-12.5, 1.0, 12.5);
        let walk = json!({ "op": "body_go", "body": "claude", "to": goal.to_array() });
        desk.done(MAIN_THREAD, walk.clone());
        for _ in 0..5 {
            desk.app.update();
        }
        kill(&mut desk, id);
        let state = finished(&mut desk, "claude");
        assert_eq!(state["order"]["state"], "done", "{state}");
        assert!(feet_of(&claude_player(&desk)).distance(goal) < 1.0);
        let remembered = desk.done(
            MAIN_THREAD,
            json!({ "op": "body_memory", "body": "claude", "kind": "death", "within": 1000.0 }),
        );
        assert!(
            remembered["things"]
                .as_array()
                .is_some_and(|things| !things.is_empty()),
            "{remembered}"
        );

        // asked first: it comes back, and waits
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_doctrine", "body": "claude", "after": "ask" }),
        );
        let back = Vec3::new(10.5, 1.0, -10.5);
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_go", "body": "claude", "to": back.to_array() }),
        );
        for _ in 0..5 {
            desk.app.update();
        }
        kill(&mut desk, id);
        desk.until(|desk| !claude_player(desk).is_dead());
        let respawned = feet_of(&claude_player(&desk));
        for _ in 0..shared::TICKS_PER_SECOND * 2 {
            desk.app.update();
        }
        assert!(is_busy(&desk), "the walk waits");
        assert!(
            feet_of(&claude_player(&desk)).distance(respawned) < 0.5,
            "it waited where it came back"
        );
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_control", "body": "claude", "action": "resume" }),
        );
        let state = finished(&mut desk, "claude");
        assert_eq!(state["order"]["state"], "done", "{state}");
        assert!(feet_of(&claude_player(&desk)).distance(back) < 1.0);
    }

    /// The bug caught: the queue of a body was lost when the world closed, and a goal of an
    /// hour started again only if Claude remembered it. A goal under way when the bridge closes
    /// is taken up again, planned from what the body holds, when the Claude player comes back.
    #[test]
    fn a_goal_under_way_is_taken_up_again_when_the_body_comes_back() {
        let mut desk = desk();
        spawn(&mut desk);
        let diamond = crate::agent::brain::goal::tests::diamond_item();
        let started = desk.done(
            MAIN_THREAD,
            json!({ "op": "body_goal", "body": "claude", "have": diamond.name() }),
        );
        assert_eq!(started["state"], "working", "{started}");
        for _ in 0..10 {
            desk.app.update();
        }
        // the world closes
        desk.app.world_mut().resource_scope(
            |world, mut bridge: bevy::prelude::Mut<AgentBridge>| {
                let mut world_map = world.resource_mut::<ServerWorldMap>();
                let host = bridge.host();
                bridge.bodies.close(&mut world_map, host);
            },
        );
        assert!(desk
            .app
            .world()
            .resource::<AgentBridge>()
            .bodies
            .claude()
            .is_none());
        // and the body comes back
        spawn(&mut desk);
        for _ in 0..5 {
            desk.app.update();
        }
        let plan = desk.done(MAIN_THREAD, json!({ "op": "body_plan", "body": "claude" }));
        assert_eq!(plan["goal"], started["goal"], "{plan}");
        assert_eq!(plan["state"], "working", "{plan}");
    }

    /// The bug caught: the board of the team was lost when the world closed. Saved with the
    /// memory of the bodies, it is read back as it was.
    #[test]
    fn the_team_board_is_loaded_back_as_it_was_saved() {
        let dir = tempfile::tempdir().unwrap();
        let mut bodies = super::super::body::Bodies::default();
        bodies.attach_memory(Some(dir.path().to_path_buf()));
        bodies.board.chest = Some(IVec3::new(3, 64, -7));
        bodies.board.notes.push("the oaks are north".to_string());
        bodies
            .board
            .doing
            .insert("Claude".to_string(), "mining".to_string());
        bodies.save_memory();
        let mut again = super::super::body::Bodies::default();
        again.attach_memory(Some(dir.path().to_path_buf()));
        assert_eq!(again.board, bodies.board);
    }

    /// The bug caught: once the player's own body had ended a goal and its hand was given back,
    /// the goals of the Claude player were shown on no quest card.
    #[test]
    fn the_quest_card_shows_the_claude_player_once_the_hand_is_given_back() {
        use shared::claude::QuestState;

        let mut desk = desk();
        let hand = |action| json!({ "op": "body_control", "body": "player", "action": action });
        let shown = |desk: &Desk| {
            let bridge = desk.app.world().resource::<AgentBridge>();
            let world_map = desk.app.world().resource::<ServerWorldMap>();
            bridge.goals.quest(&bridge.bodies, world_map, HOST)
        };
        desk.done(MAIN_THREAD, hand("take_hand"));
        let feet = feet_of(&desk.app.world().resource::<ServerWorldMap>().players[&HOST]);
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_goal", "body": "player", "reach_y": feet.y.floor() as i32 }),
        );
        for _ in 0..5 {
            desk.app.update();
        }
        assert_eq!(shown(&desk).unwrap().state, QuestState::Reached);
        desk.done(MAIN_THREAD, hand("give_back"));
        spawn(&mut desk);
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_goal", "body": "claude", "reach_y": -20 }),
        );
        let quest = shown(&desk).expect("the goal of the Claude player is shown");
        assert_eq!(quest.body, "claude");
    }

    /// The bug caught: the memory, the board and the queues of the bodies were taken for saved
    /// once a write had failed (a full disk), and lost unless they changed again.
    #[test]
    fn what_could_not_be_saved_is_saved_the_next_time() {
        let mut desk = desk();
        spawn(&mut desk);
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_goal", "body": "claude", "reach_y": -20 }),
        );
        let mut bridge = desk.app.world_mut().resource_mut::<AgentBridge>();
        let store = bridge.link.as_ref().unwrap().memory.as_ref().unwrap();
        let dir = store.dir.clone();
        let bodies = &mut bridge.bodies;
        bodies.board.notes.push("the oaks are north".to_string());
        // a file stands where the folder goes: nothing can be written
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.parent().unwrap()).unwrap();
        std::fs::write(&dir, "").unwrap();
        bodies.save_memory();
        std::fs::remove_file(&dir).unwrap();
        bodies.save_memory();
        for file in [
            super::super::body::TEAM_BOARD_FILE,
            crate::agent::brain::memory::WORLD_MEMORY_FILE,
            crate::agent::brain::saved::SAVED_QUEUES_FILE,
        ] {
            assert!(dir.join(file).exists(), "{file}");
        }
    }

    /// The bug caught: the board of the team went on telling that agents were at work whose
    /// bodies had left the world, or whose session had closed.
    #[test]
    fn the_team_board_forgets_an_agent_once_its_body_is_gone() {
        let mut desk = desk();
        let names: Vec<String> = (0..2)
            .map(|_| {
                let started = desk.done(
                    MAIN_THREAD,
                    json!({ "op": "start_agent", "title": "Wood", "task": "gather wood", "body": true }),
                );
                started["body"].as_str().unwrap().to_string()
            })
            .collect();
        for _ in 0..3 {
            desk.app.update();
        }
        let doing = |desk: &Desk| -> Vec<String> {
            let bodies = &desk.app.world().resource::<AgentBridge>().bodies;
            bodies.board.doing.keys().cloned().collect()
        };
        assert_eq!(doing(&desk), names);
        {
            let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
            let id = *world_map
                .players
                .iter()
                .find(|(_, player)| player.name == names[0])
                .unwrap()
                .0;
            crate::bots::remove(&mut world_map, id);
        }
        desk.app.update();
        assert_eq!(doing(&desk), names[1..]);
        desk.app.world_mut().resource_scope(
            |world, mut bridge: bevy::prelude::Mut<AgentBridge>| {
                let mut world_map = world.resource_mut::<ServerWorldMap>();
                let host = bridge.host();
                bridge.bodies.close(&mut world_map, host);
            },
        );
        assert!(doing(&desk).is_empty());
    }

    /// The bug caught: the body of an agent appeared beside the player wherever its work was,
    /// or anywhere in survival. Started with a place of work, it appears near it in creative;
    /// in survival, one whose work is far from the player appears beside the player.
    #[test]
    fn the_body_of_an_agent_appears_near_its_work_as_the_mode_allows() {
        let positions = |desk: &mut Desk, at: [i32; 3]| -> Vec3 {
            let started = desk.done(
                MAIN_THREAD,
                json!({ "op": "start_agent", "title": "Wood", "task": "gather wood", "body": true, "at": at }),
            );
            let name = started["body"].as_str().unwrap().to_string();
            for _ in 0..3 {
                desk.app.update();
            }
            let world_map = desk.app.world().resource::<ServerWorldMap>();
            let body = world_map
                .players
                .values()
                .find(|player| player.name == name)
                .expect("spawned");
            feet_of(body)
        };
        let mut desk = desk();
        desk.app
            .world_mut()
            .resource_mut::<ServerWorldMap>()
            .game_mode = GameMode::Creative;
        let work = IVec3::new(20, 1, -20);
        let feet = positions(&mut desk, work.to_array());
        assert!(feet.distance(work.as_vec3()) < 6.0, "near its work: {feet}");

        let mut desk = self::desk();
        let far = (super::super::body::WORK_NEAR as i32 + 16, 1, 0);
        let feet = positions(&mut desk, [far.0, far.1, far.2]);
        let host = feet_of(desk.player());
        assert!(
            feet.distance(host) < 8.0,
            "beside the player, not at {feet}"
        );
    }

    /// The bug caught: a body sent through chunks the server has not loaded walked on into
    /// them (and fell through the world), or tried for ever without a word. It stops at the edge
    /// of what is loaded, alive, and its task says it is stuck or failed.
    #[test]
    fn a_body_sent_into_unloaded_chunks_stops_at_their_edge_and_says_so() {
        let mut desk = desk();
        spawn(&mut desk);
        let far = Vec3::new(200.5, 1.0, 0.5);
        {
            let chunks = &desk.app.world().resource::<ServerWorldMap>().chunks;
            let goal = shared::world::global_block_to_chunk_pos(&far.floor().as_ivec3());
            assert!(
                !chunks.is_chunk_loaded(goal),
                "the goal lies in chunks not loaded"
            );
        }
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_go", "body": "claude", "to": far.to_array() }),
        );
        let state = ended(&mut desk, "claude");
        let player = claude_player(&desk);
        assert!(!player.is_dead(), "{state}");
        let feet = feet_of(&player);
        assert!(feet.y >= 0.0, "fell through the world: {feet}");
        let chunks = &desk.app.world().resource::<ServerWorldMap>().chunks;
        assert!(
            chunks.is_chunk_loaded(shared::world::global_block_to_chunk_pos(
                &feet.floor().as_ivec3()
            )),
            "it stands where the world is loaded: {feet}"
        );
        let order = state["order"]["state"].as_str().unwrap_or_default();
        assert!(order == "stuck" || order == "failed", "{state}");
    }

    /// The bug caught: `body_state` with `wait` slept through a danger until the order ended.
    /// Hurt in the middle of a long walk, the body answers the wait at once, the order still
    /// under way, with the event.
    #[test]
    fn a_wait_answers_as_soon_as_the_body_is_hurt() {
        let mut desk = desk();
        spawn(&mut desk);
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_go", "body": "claude", "to": [28.5, 1.0, 28.5] }),
        );
        let request = json!({ "op": "body_state", "body": "claude", "wait": 30.0 });
        let answer = desk.send(MAIN_THREAD, request.clone());
        for _ in 0..5 {
            desk.app.update();
        }
        let id = desk
            .app
            .world()
            .resource::<AgentBridge>()
            .bodies
            .claude()
            .unwrap();
        desk.app
            .world_mut()
            .resource_mut::<ServerWorldMap>()
            .players
            .get_mut(&id)
            .unwrap()
            .health -= 2;
        let state = desk.wait(answer, &request);
        assert_eq!(state["order"]["state"], "working", "{state}");
        let events = state["events"].as_array().cloned().unwrap_or_default();
        assert!(!events.is_empty(), "{state}");
    }

    /// The bug caught: Claude had to poll its bodies to learn a task ended. The end of a task
    /// reaches its conversation by itself, as a line about the body.
    #[test]
    fn the_end_of_a_task_reaches_the_conversation_of_claude_unasked() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().to_path_buf();
        let mut desk = super::memory::open(dir, "play with me");
        desk.app
            .world_mut()
            .resource_mut::<AgentBridge>()
            .bodies
            .style = BotStyle::exact();
        spawn(&mut desk);
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_go", "body": "claude", "to": [4.5, 1.0, 4.5] }),
        );
        let news = super::super::BODY_NEWS.trim().to_string();
        desk.until(|_| {
            super::memory::read(&folder, "input.log")
                .lines()
                .any(|line| line.contains(&news))
        });
    }

    /// A hostile that walks at its prey and strikes it in reach, read from the content.
    fn a_melee_hunter() -> shared::world::MobKind {
        shared::world::MobKind::ALL
            .into_iter()
            .filter(|kind| kind.is_hostile() && !kind.is_projectile() && kind.walk_speed() > 0.0)
            .filter(|kind| kind.hunt().is_some())
            .filter(|kind| kind.strike().is_some_and(|strike| strike.reach <= 2.0))
            .min_by_key(|kind| kind.health())
            .expect("a hostile that strikes in reach")
    }

    /// The item that strikes hardest, read from the content.
    fn the_best_weapon() -> shared::world::ItemId {
        shared::world::ItemId::ENGINE
            .into_iter()
            .filter(|item| item.get_max_stack() == 1)
            .max_by_key(|item| item.attack_damage())
            .unwrap()
    }

    fn put_in_slot(desk: &mut Desk, id: u64, slot: u32, item: shared::world::ItemId) {
        let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
        let player = world_map.players.get_mut(&id).unwrap();
        player.inventory.inner.insert(
            slot,
            shared::world::ItemStack {
                item_id: item,
                item_type: item.get_default_type(),
                nb: 1,
            },
        );
    }

    /// The bug caught: a body played by Claude stood still under the blows of a hostile until
    /// Claude, polling, noticed it, and lost its task if it fought. With no order about it, the
    /// Claude player strikes back at a hostile hunting it, kills it before it dies, and then
    /// walks on to where it was going.
    #[test]
    fn a_hunted_body_strikes_back_unordered_kills_the_hostile_and_resumes_its_task() {
        let mut desk = desk();
        spawn(&mut desk);
        let id = desk
            .app
            .world()
            .resource::<AgentBridge>()
            .bodies
            .claude()
            .unwrap();
        put_in_slot(&mut desk, id, 0, the_best_weapon());
        let goal = Vec3::new(-12.5, 1.0, 12.5);
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_go", "body": "claude", "to": goal.to_array() }),
        );
        let mob = {
            let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
            let feet = world_map.players[&id].position - Vec3::Y * 0.9;
            let kind = a_melee_hunter();
            let mut mob = shared::world::ServerMob::new(kind, feet + Vec3::new(5.0, 0.0, 0.0));
            mob.position += Vec3::Y * mob.height / 2.0;
            mob.target = shared::world::MobTarget::Player(id);
            let mob_id = world_map.mobs.keys().max().map_or(1, |id| id + 1);
            world_map.mobs.insert(mob_id, mob);
            mob_id
        };
        desk.until(|desk| {
            let world_map = desk.app.world().resource::<ServerWorldMap>();
            !world_map.mobs.contains_key(&mob) || world_map.players[&id].is_dead()
        });
        let world_map = desk.app.world().resource::<ServerWorldMap>();
        assert!(!world_map.players[&id].is_dead(), "the body died first");
        assert!(!world_map.mobs.contains_key(&mob), "the hostile is dead");
        let state = finished(&mut desk, "claude");
        assert_eq!(state["order"]["state"], "done", "{state}");
        let feet = feet_of(&claude_player(&desk));
        assert!(
            feet.distance(goal) < 1.5,
            "the walk went on to its goal: {feet}"
        );
    }

    /// The bug caught: a body struck back at whoever hurt it, a player too. Hurt with a player
    /// beside it and no hostile near, the Claude player never strikes, and the player keeps its
    /// health.
    #[test]
    fn a_body_never_strikes_a_player_with_the_default_doctrine() {
        let mut desk = desk();
        spawn(&mut desk);
        let id = desk
            .app
            .world()
            .resource::<AgentBridge>()
            .bodies
            .claude()
            .unwrap();
        put_in_slot(&mut desk, id, 0, the_best_weapon());
        let health = desk.player().health;
        {
            let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
            world_map.mobs.clear();
            world_map.players.get_mut(&id).unwrap().health -= 3;
        }
        for _ in 0..shared::TICKS_PER_SECOND * 3 {
            desk.app.update();
            let world_map = desk.app.world().resource::<ServerWorldMap>();
            let orders = &world_map.bots.driver(id).unwrap().orders;
            assert!(orders.attack.is_none() && !orders.strike, "{orders:?}");
        }
        assert!(desk.player().health >= health, "the player was struck");
    }

    /// The bug caught: the body of an agent was Claude's to play, or shared one name with
    /// another, or stayed in the world once the agent ended; the team board was not shared.
    /// Two agents started with a body each play their own, under distinct names; one writes
    /// on the team board and Claude reads it; a stopped agent's body leaves the world.
    #[test]
    fn agents_started_with_a_body_play_their_own_and_it_leaves_with_them() {
        let mut desk = desk();
        let start = |desk: &mut Desk, title: &str| -> (u32, String) {
            let started = desk.done(
                MAIN_THREAD,
                json!({ "op": "start_agent", "title": title, "task": "gather wood", "body": true, "role": "lumberjack" }),
            );
            let agent = serde_json::from_value(started["agent"].clone()).unwrap();
            (agent, started["body"].as_str().unwrap().to_string())
        };
        let (first, first_name) = start(&mut desk, "Wood");
        let (second, second_name) = start(&mut desk, "More wood");
        assert_ne!(first_name, second_name);
        for _ in 0..3 {
            desk.app.update();
        }
        let names: Vec<String> = {
            let world_map = desk.app.world().resource::<ServerWorldMap>();
            world_map
                .players
                .values()
                .map(|player| player.name.clone())
                .collect()
        };
        assert!(
            names.contains(&first_name) && names.contains(&second_name),
            "{names:?}"
        );

        // each plays its own, and only its own
        desk.done(
            first,
            json!({ "op": "body_go", "body": "self", "to": [3.5, 1.0, -3.5] }),
        );
        let refused = desk.call(
            first,
            json!({ "op": "body_go", "body": "claude", "to": [3.5, 1.0, -3.5] }),
        );
        assert_eq!(refused["ok"], false, "{refused}");
        let state = desk.call(MAIN_THREAD, json!({ "op": "body_state", "body": "claude" }));
        assert_eq!(state["ok"], false, "Claude has no Claude player: {state}");
        let theirs = desk.done(
            first,
            json!({ "op": "body_state", "body": "self", "wait": 30.0 }),
        );
        assert_eq!(
            theirs["name"].as_str(),
            Some(first_name.as_str()),
            "{theirs}"
        );

        // the team board is shared
        desk.done(
            second,
            json!({ "op": "team_board", "doing": "felling the oaks", "note": "the chest is full" }),
        );
        let board = desk.done(MAIN_THREAD, json!({ "op": "team_board" }));
        let doing = board["board"]["doing"][second_name.as_str()]
            .as_str()
            .unwrap_or_default();
        assert!(doing.contains("felling"), "{board}");

        // a stopped agent's body leaves
        desk.done(MAIN_THREAD, json!({ "op": "stop_agent", "agent": second }));
        for _ in 0..3 {
            desk.app.update();
        }
        let world_map = desk.app.world().resource::<ServerWorldMap>();
        assert!(!world_map
            .players
            .values()
            .any(|player| player.name == second_name));
        assert!(world_map
            .players
            .values()
            .any(|player| player.name == first_name));
    }

    /// The `Pilot` frames and `Piloting` news the game of the player was told.
    fn piloting(news: &[ClaudeNews]) -> (Vec<bool>, usize) {
        let switches = news
            .iter()
            .filter_map(|news| match news {
                ClaudeNews::Piloting(on) => Some(*on),
                _ => None,
            })
            .collect();
        let frames = news
            .iter()
            .filter(|news| matches!(news, ClaudeNews::Pilot(_)))
            .count();
        (switches, frames)
    }

    /// The `Pilot` frames told after the hand was let go (`Piloting(false)`): those of the tick
    /// it was let go in may come before.
    fn frames_after_let_go(news: &[ClaudeNews]) -> usize {
        let after = news
            .iter()
            .skip_while(|news| !matches!(news, ClaudeNews::Piloting(false)));
        after
            .filter(|news| matches!(news, ClaudeNews::Pilot(_)))
            .count()
    }

    /// Claude takes the hand of the player and walks it east: what its game is told.
    fn take_and_walk(desk: &mut Desk) -> Vec<ClaudeNews> {
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_control", "body": "player", "action": "take_hand" }),
        );
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_go", "body": "player", "to": [8.5, 1.0, 0.5] }),
        );
        let mut news = Vec::new();
        for _ in 0..10 {
            news.extend(desk.news());
        }
        news
    }

    /// The bug caught: the task of a piloted player went on, or the server stumbled, once the
    /// player left the world. Gone half way through a walk, the hand is let go and the task
    /// stops, said failed.
    #[test]
    fn a_piloted_player_who_leaves_ends_its_task() {
        let mut desk = desk();
        take_and_walk(&mut desk);
        {
            let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
            world_map.players.remove(&HOST);
        }
        for _ in 0..5 {
            desk.app.update();
        }
        let bridge = desk.app.world().resource::<AgentBridge>();
        assert!(!bridge.bodies.piloting(), "the hand was let go");
        let brain = bridge.bodies.brain(super::super::body::Body::Player);
        assert!(!brain.is_busy(), "the task stopped");
        assert!(
            matches!(
                brain.last().map(|ended| &ended.outcome),
                Some(crate::agent::brain::tasks::Outcome::Failed(_))
            ),
            "said failed"
        );
    }

    /// The bug caught: the hand of the player was simulated on the server instead of played by
    /// its game, or kept after the player took it back. Its game is told it is played, gets the
    /// inputs of the pilot, walking, and none once the player took the hand back.
    #[test]
    fn the_hand_of_the_player_goes_to_its_game_until_it_takes_it_back() {
        let mut desk = desk();
        let news = take_and_walk(&mut desk);
        let (switches, frames) = piloting(&news);
        assert_eq!(switches, [true]);
        assert!(frames > 0, "the inputs of the pilot go to its game");
        let walks = news.iter().any(|news| match news {
            ClaudeNews::Pilot(input) => input.inputs.contains(&NetworkAction::MoveForward),
            _ => false,
        });
        assert!(walks, "the pilot walks the player");
        assert!(
            desk.player().position.x < 2.0,
            "the server did not move it itself"
        );

        let mut bridge = desk.app.world_mut().resource_mut::<AgentBridge>();
        bridge.orders.push((HOST, ClaudeOrder::TakeBack));
        let mut news = Vec::new();
        for _ in 0..10 {
            news.extend(desk.news());
        }
        let (switches, _) = piloting(&news);
        assert_eq!(switches, [false]);
        assert_eq!(
            frames_after_let_go(&news),
            0,
            "no input of Claude once taken back"
        );
        let refused = desk.call(
            MAIN_THREAD,
            json!({ "op": "body_go", "body": "player", "to": [0.5, 1.0, 0.5] }),
        );
        assert_eq!(refused["ok"], false, "{refused}");
    }

    /// The bug caught: a hand given back kept being played.
    #[test]
    fn the_hand_given_back_is_played_no_more() {
        let mut desk = desk();
        take_and_walk(&mut desk);
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_control", "body": "player", "action": "give_back" }),
        );
        let mut news = Vec::new();
        for _ in 0..10 {
            news.extend(desk.news());
        }
        let (switches, _) = piloting(&news);
        assert_eq!(switches, [false]);
        assert_eq!(frames_after_let_go(&news), 0);
    }

    /// The bug caught: an order for a body that is not there went nowhere, or to the player.
    /// It is refused, and the refusal names the tool that brings the body.
    #[test]
    fn an_order_for_a_body_not_there_is_refused() {
        let mut desk = desk();
        for body in ["claude", "player"] {
            let refused = desk.call(
                MAIN_THREAD,
                json!({ "op": "body_go", "body": body, "to": [3.5, 1.0, 0.5] }),
            );
            assert_eq!(refused["ok"], false, "{refused}");
            let why = refused["error"].as_str().unwrap_or_default();
            assert!(why.contains("body_control"), "{why}");
        }
        let said = desk.call(
            MAIN_THREAD,
            json!({ "op": "body_say", "body": "claude", "text": "hello" }),
        );
        assert_eq!(said["ok"], false);
        // an agent never plays
        let agent = desk.start_agent();
        let refused = desk.call(
            agent,
            json!({ "op": "body_control", "body": "claude", "action": "spawn" }),
        );
        assert_eq!(refused["ok"], false);
        assert!(desk
            .app
            .world()
            .resource::<AgentBridge>()
            .bodies
            .claude()
            .is_none());
    }
}

/// The traces of the threads: told to the game and written to the file of the session.
#[cfg(unix)]
mod traces {
    use std::path::{Path, PathBuf};

    use serde_json::Value;
    use shared::claude::{ClaudeNews, MAIN_THREAD};

    use super::super::AgentBridge;
    use super::at_work::Desk;

    /// A stand-in for `claude` that calls `here`, is answered with a refusal, and ends its
    /// answer with the tokens and the cost Claude Code tells.
    fn costly_claude(dir: &Path) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let script = dir.join("claude");
        let text = r#"#!/bin/sh
while IFS= read -r line; do
  echo '{"type":"system","subtype":"init","session_id":"s-1"}'
  printf '%s\n' "$line" | sed 's/^{/{"isReplay":true,/'
  echo '{"type":"assistant","message":{"content":[{"type":"tool_use","name":"mcp__rustcraft__here","input":{}}]}}'
  echo '{"type":"user","message":{"content":[{"type":"tool_result","content":"too far","is_error":true}]}}'
  echo '{"type":"result","is_error":false,"duration_ms":2000,"num_turns":2,"result":"done","total_cost_usd":0.05,"usage":{"input_tokens":7,"cache_read_input_tokens":900,"cache_creation_input_tokens":100,"output_tokens":40}}'
done
"#;
        std::fs::write(&script, text).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        script
    }

    /// A stand-in for `claude` that answers the messages that say "answer", telling, as Claude
    /// Code does, the total of its process at each answer, each answer costing $0.10 and 1000
    /// tokens, and takes back the total of the conversation it resumes.
    fn adding_claude(dir: &Path) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let script = dir.join("claude");
        let text = r#"#!/bin/sh
dir=$(dirname "$0")
session="s-$$"
answers=0
while [ $# -gt 0 ]; do
  [ "$1" = --resume ] && session="$2" && answers=$(cat "$dir/answers-$2" 2>/dev/null || echo 0)
  shift
done
echo "{\"type\":\"system\",\"subtype\":\"init\",\"session_id\":\"$session\"}"
while IFS= read -r line; do
  printf '%s\n' "$line" | sed 's/^{/{"isReplay":true,/'
  case "$line" in *answer*) ;; *) continue;; esac
  answers=$((answers + 1))
  echo "$answers" > "$dir/answers-$session"
  echo "{\"type\":\"result\",\"is_error\":false,\"result\":\"done\",\"total_cost_usd\":0.$answers,\"usage\":{\"input_tokens\":1000,\"output_tokens\":0},\"modelUsage\":{\"m\":{\"inputTokens\":${answers}000,\"outputTokens\":0}}}"
done
"#;
        std::fs::write(&script, text).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        script
    }

    /// The bug caught: an agent written to again, whose new process resumed its conversation
    /// and took its total back, was counted the cost of its first answer twice.
    #[test]
    fn an_agent_that_answers_twice_in_two_processes_costs_its_two_answers() {
        let dir = tempfile::tempdir().unwrap();
        let program = adding_claude(dir.path());
        let mut desk = Desk::open(dir, program, "build");
        let agent = desk.start_agent();
        let answers = |desk: &Desk| {
            let bridge = desk.app.world().resource::<AgentBridge>();
            let traces = bridge.threads.traces();
            let (.., trace) = traces.into_iter().find(|(id, ..)| *id == agent).unwrap();
            trace
        };
        let working = |desk: &Desk| {
            let bridge = desk.app.world().resource::<AgentBridge>();
            bridge.threads.is_working(agent)
        };
        desk.tell(agent, "answer");
        desk.until(|desk| answers(desk).answers == 1 && !working(desk));
        desk.tell(agent, "answer again");
        desk.until(|desk| answers(desk).answers == 2);
        let trace = answers(&desk);
        assert!((trace.cost_usd - 0.2).abs() < 1e-9, "{trace:?}");
    }

    /// The bug caught: the cost of a thread was lost: neither the game nor a file was told its
    /// tokens, its money, its tools and their refusals.
    #[test]
    fn the_cost_of_a_thread_is_told_to_the_game_and_written_to_the_file_of_the_session() {
        let dir = tempfile::tempdir().unwrap();
        let program = costly_claude(dir.path());
        let mut desk = Desk::open(dir, program, "build");
        let mut traces = Vec::new();
        desk.until(|desk| {
            traces.extend(desk.news().into_iter().filter_map(|news| match news {
                ClaudeNews::Trace { thread, trace } if thread == MAIN_THREAD => Some(trace),
                _ => None,
            }));
            traces.iter().any(|trace| trace.answers > 0)
        });
        let trace = traces.last().unwrap();
        assert!(trace.tokens() > 0 && trace.cost_usd > 0.0, "{trace:?}");
        assert_eq!(trace.calls(), (1, 1));

        let bridge = desk.app.world().resource::<AgentBridge>();
        let file = bridge.threads.trace_file().expect("a file").to_path_buf();
        let lines = |file: &Path| -> Vec<Value> {
            let text = std::fs::read_to_string(file).unwrap_or_default();
            text.lines()
                .map(|l| serde_json::from_str(l).unwrap())
                .collect()
        };
        let events: Vec<Value> = lines(&file).iter().map(|l| l["event"].clone()).collect();
        for event in ["call", "answer", "end"] {
            assert!(events.contains(&Value::from(event)), "{event}: {events:?}");
        }
        // the threads stop with the world: the summary of each closes the file
        let _folder = desk.close();
        let last = lines(&file).pop().unwrap();
        assert_eq!(last["event"], "summary");
        assert!(last["output_tokens"].as_u64() > Some(0));
    }
}

/// The scripts of the agents (`super::script`), run by the bridge in the world.
mod scripts {
    use bevy::math::IVec3;
    use serde_json::json;
    use shared::claude::MAIN_THREAD;
    use shared::world::BlockId;

    use super::at_work::Desk;

    /// The bug caught: the calls of a script never reached the world, or its builds were as many
    /// steps of the undo as calls, which the player would take back one by one.
    #[test]
    fn the_builds_of_a_script_are_made_in_the_world_and_undone_in_one_step() {
        let mut desk = Desk::new("a row of posts");
        let agent = desk.start_agent();
        let source = r#"
            for i in 0..params.posts {
                build([box([i * 3, 0, 8], [i * 3, 2, 8], "oak_planks")]);
            }
            params.posts
        "#;
        let ran = desk.done(
            agent,
            json!({ "op": "run_script", "source": source, "params": { "posts": 3 } }),
        );
        assert_eq!(ran["result"], 3, "{ran}");
        assert!(ran["edits"].as_u64() >= Some(3), "{ran}");
        let planks = BlockId::from_name("oak_planks");
        let posts = [0, 3, 6].map(|x| IVec3::new(x, 1, 8));
        for at in posts {
            assert_eq!(desk.block(at), planks, "a post at {at}");
        }
        desk.done(agent, json!({ "op": "undo" }));
        for at in posts {
            assert_eq!(
                desk.block(at),
                None,
                "every post is taken back at once: {at}"
            );
        }
    }

    /// The bug caught: the player undid an edit of a script while it ran, and the undo of the
    /// script, once it ended, took back with it an edit the player made before it. The script
    /// is still one step of the undo, of the edits it kept, and the edit before it stays.
    #[test]
    fn an_undo_while_a_script_runs_leaves_the_edit_before_it_alone() {
        use crate::world_edit::Origin;
        use shared::world::world_edit::EditOrder;

        let mut desk = Desk::new("posts");
        let agent = desk.start_agent();
        let planks = BlockId::from_name("oak_planks");
        // an edit of the player's before the script
        let before = r#"build([box([6, 0, 8], [6, 2, 8], "oak_planks")]);"#;
        desk.done(agent, json!({ "op": "run_script", "source": before }));
        let earlier = IVec3::new(6, 1, 8);
        assert_eq!(desk.block(earlier), planks);

        let source = r#"
            build([box([0, 0, 8], [0, 2, 8], "oak_planks")]);
            wait(2);
            build([box([3, 0, 8], [3, 2, 8], "oak_planks")]);
        "#;
        let request = json!({ "op": "run_script", "source": source });
        let answer = desk.send(agent, request.clone());
        let (first, second) = (IVec3::new(0, 1, 8), IVec3::new(3, 1, 8));
        for _ in 0..2_000 {
            desk.app.update();
            if desk.block(first) == planks {
                break;
            }
        }
        assert_eq!(desk.block(first), planks, "the script built its first post");
        // the player undoes it, the script waiting
        let mut world_map = desk.app.world_mut().resource_mut::<crate::ServerWorldMap>();
        world_map
            .world_edit
            .order(super::at_work::HOST, EditOrder::Undo, Origin::Tool);
        let ran = desk.wait(answer, &request);
        assert_eq!(ran["ok"], true, "{ran}");
        assert_eq!(desk.block(first), None, "the player's undo took it back");
        assert_eq!(desk.block(second), planks);

        desk.done(agent, json!({ "op": "undo" }));
        assert_eq!(desk.block(second), None, "the script is taken back");
        assert_eq!(
            desk.block(earlier),
            planks,
            "the edit before the script stays"
        );
    }

    /// The bug caught: a script ran where it must not: Claude, who hands the work to agents,
    /// or a source that does not compile, which would fail only after edits.
    #[test]
    fn claude_and_a_wrong_script_are_refused_before_anything_runs() {
        let mut desk = Desk::new("a row of posts");
        let source = r#"build([box([0, 0, 8], [0, 2, 8], "oak_planks")]);"#;
        let refused = desk.call(MAIN_THREAD, json!({ "op": "run_script", "source": source }));
        assert_eq!(refused["ok"], false, "{refused}");
        let agent = desk.start_agent();
        let wrong = desk.call(agent, json!({ "op": "run_script", "source": "for i in {" }));
        assert_eq!(wrong["ok"], false, "{wrong}");
        assert_eq!(desk.block(IVec3::new(0, 1, 8)), None);
    }
}

/// The library of skills (`super::skills`), fed by the scripts of the agents.
mod skills {
    use serde_json::json;

    use super::super::AgentBridge;
    use super::at_work::Desk;

    /// The bugs caught: a script joined the library before its work was checked, a script
    /// checked was not found by its words, or a skill of the library did not run by its name.
    #[test]
    fn a_script_joins_the_library_once_its_work_is_checked_and_runs_again_by_name() {
        let mut desk = Desk::new("a row of posts");
        let agent = desk.start_agent();
        let source = r#"
            for i in 0..params.posts {
                build([box([i * 3, 0, 8], [i * 3, 2, 8], "oak_planks")]);
            }
            params.posts
        "#;
        let run = json!({ "op": "run_script", "source": source, "params": { "posts": 2 },
            "name": "Post row", "description": "a row of wooden posts, params.posts of them" });
        desk.done(agent, run);
        let search = json!({ "op": "skill_search", "text": "row of posts" });
        let found = desk.done(agent, search.clone());
        assert!(
            found["skills"].as_array().unwrap().is_empty(),
            "not checked yet: {found}"
        );
        // its work is checked
        let mut bridge = desk.app.world_mut().resource_mut::<AgentBridge>();
        let kept = bridge.keep_skills(Some(agent), true, "inspector");
        assert_eq!(kept, ["Post row"]);
        let found = desk.done(agent, search);
        assert_eq!(found["skills"][0]["name"], "Post row", "{found}");
        let read = desk.done(agent, json!({ "op": "skill_read", "name": "post row" }));
        assert_eq!(read["source"], source);
        let again = json!({ "op": "run_script", "skill": "Post row", "params": { "posts": 1 } });
        let ran = desk.done(agent, again);
        assert_eq!(ran["result"], 1, "{ran}");
    }

    /// The bug caught: the scripts of work an inspector failed joined the library.
    #[test]
    fn the_scripts_of_work_that_failed_its_check_are_forgotten() {
        let mut desk = Desk::new("a row of posts");
        let agent = desk.start_agent();
        let run = json!({ "op": "run_script", "source": "1", "name": "One",
            "description": "nothing" });
        desk.done(agent, run);
        let mut bridge = desk.app.world_mut().resource_mut::<AgentBridge>();
        assert!(bridge
            .keep_skills(Some(agent), false, "inspector")
            .is_empty());
        assert!(
            bridge
                .keep_skills(Some(agent), true, "inspector")
                .is_empty(),
            "forgotten"
        );
    }
}

/// How long Claude Code waits for the tools of the bridge.
#[cfg(unix)]
mod tool_timeout {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use serde_json::Value;

    use super::at_work::Desk;
    use super::memory::read;

    /// A stand-in for `claude` that writes how long it was told to wait for a tool
    /// (`timeout.log`) and the configuration of its MCP servers (`config.log`), then reads its
    /// messages.
    fn telling_claude(dir: &Path) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let script = dir.join("claude");
        let text = r#"#!/bin/sh
dir=$(dirname "$0")
while [ $# -gt 0 ]; do
  [ "$1" = --mcp-config ] && cp "$2" "$dir/config.partial" && mv "$dir/config.partial" "$dir/config.log"
  shift
done
printf '%s' "$MCP_TOOL_TIMEOUT" > "$dir/timeout.partial" && mv "$dir/timeout.partial" "$dir/timeout.log"
while IFS= read -r line; do :; done
"#;
        std::fs::write(&script, text).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        script
    }

    /// The bug caught: Claude Code gave up on a `run_script` after 60 s, its own default for a
    /// tool of an HTTP server, while the script had minutes to run. The process is told to wait
    /// past the longest a tool of the bridge may take, and so is the configuration of the
    /// bridge, which an agent the player runs reads too.
    #[test]
    fn claude_code_waits_for_a_tool_as_long_as_the_bridge_may_take_to_answer_it() {
        let dir = tempfile::tempdir().unwrap();
        let program = telling_claude(dir.path());
        let mut desk = Desk::open(dir, program, "run a long script");
        desk.until(|desk| {
            !read(desk.folder(), "timeout.log").is_empty()
                && !read(desk.folder(), "config.log").is_empty()
        });
        let longest = [
            Duration::from_secs(super::super::script::MAX_SECONDS),
            super::super::propose::PROPOSAL_WAIT,
            Duration::from_secs_f32(super::super::LONGEST_WAIT),
            super::super::http::ANSWER_TIMEOUT,
        ]
        .into_iter()
        .max()
        .unwrap();
        let told: u64 = read(desk.folder(), "timeout.log").trim().parse().unwrap();
        assert!(Duration::from_millis(told) > longest, "{told} ms");
        let config: Value = serde_json::from_str(&read(desk.folder(), "config.log")).unwrap();
        let servers = config["mcpServers"].as_object().unwrap();
        for (name, server) in servers {
            let timeout = server["timeout"].as_u64().unwrap_or_default();
            assert!(Duration::from_millis(timeout) > longest, "{name}: {server}");
        }
    }
}

/// The pictures the game of the player does not draw, its window hidden: sketched by the server.
#[cfg(unix)]
mod sketches {
    use std::time::Duration;

    use serde_json::{json, Value};

    use super::super::mcp::{IMAGES, JPEG};
    use super::super::{AgentBridge, PICTURE_TIME};
    use super::at_work::Desk;

    /// The answer of `request` of the agent of `desk`, the game of the player drawing nothing:
    /// once the server took it, its time to draw passes at once (its start moved back).
    fn undrawn(desk: &mut Desk, request: Value) -> Value {
        let agent = desk.start_agent();
        let answer = desk.send(agent, request.clone());
        for _ in 0..100 {
            desk.app.update();
            if !desk.app.world().resource::<AgentBridge>().looks.is_empty() {
                break;
            }
        }
        let mut bridge = desk.app.world_mut().resource_mut::<AgentBridge>();
        assert!(!bridge.looks.is_empty(), "the game was asked no picture");
        for look in bridge.looks.values_mut() {
            look.since = look
                .since
                .checked_sub(PICTURE_TIME + Duration::from_secs(1))
                .expect("an instant that far back");
        }
        desk.wait(answer, &request)
    }

    fn is_jpeg(base64: &Value) -> bool {
        use base64::Engine;
        let text = base64.as_str().unwrap_or_default();
        let bytes = base64::engine::general_purpose::STANDARD.decode(text);
        bytes.is_ok_and(|bytes| bytes.starts_with(&[0xff, 0xd8]))
    }

    /// The bug caught: with the window of the game hidden, a `look` waited and failed, and the
    /// agent saw nothing of its work. Past the time the game has to draw it, the server sketches
    /// the picture, and says that it is a sketch.
    #[test]
    fn a_look_the_game_does_not_draw_is_sketched_by_the_server_and_said_so() {
        let mut desk = Desk::new("look at it");
        let answer = undrawn(&mut desk, json!({ "op": "look" }));
        assert_eq!(answer["ok"], true, "{answer}");
        assert_eq!(answer["sketch"], true);
        assert!(answer["note"].as_str().is_some_and(|note| !note.is_empty()));
        let images = answer[IMAGES].as_array().expect("images");
        assert!(
            images.iter().all(|image| is_jpeg(&image[JPEG])),
            "{images:?}"
        );
        assert!(!images.is_empty());
    }

    /// The same bug for `look_box`: each view the game does not draw is sketched, and the box
    /// says so.
    #[test]
    fn a_box_the_game_does_not_draw_is_sketched_from_each_side() {
        let mut desk = Desk::new("look at the box");
        let request = json!({ "op": "look_box", "min": [-4, 0, -4], "max": [4, 6, 4] });
        let answer = undrawn(&mut desk, request);
        assert_eq!(answer["ok"], true, "{answer}");
        assert_eq!(answer["sketch"], true);
        let images = answer[IMAGES].as_array().expect("images");
        let views = answer["views"].as_array().expect("views");
        assert_eq!(images.len(), views.len());
        assert!(
            images.iter().all(|image| is_jpeg(&image[JPEG])),
            "{images:?}"
        );
    }
}

mod invented {
    use serde_json::json;
    use shared::claude::{ClaudeNews, MAIN_THREAD};
    use shared::content::content;

    use super::at_work::Desk;
    use crate::content::ContentFiles;

    /// A grid of one colour, 16 rows of 16.
    fn plain(kind: &str, name: &str) -> serde_json::Value {
        let side = shared::claude::PACK_TEXTURE_SIDE as usize;
        let row = "01".repeat(side / 2);
        json!({ "kind": kind, "name": name, "palette": ["#305070", "#6090c0"], "pixels": vec![row; side] })
    }

    /// The bugs caught: an invention written but never read again, so that the player could not
    /// /give it; its picture never sent to the game; one taken out still in the content.
    #[test]
    fn an_invented_block_can_be_given_after_the_reload_and_taken_out() {
        let mut desk = Desk::new("invent a lamp");
        let pack = desk.folder().join("world").join("claude").join("pack");
        let base = shared::paths::source_assets().join("content/rustcraft");
        desk.app
            .insert_resource(ContentFiles::of_folders(base, Some(pack.clone())));
        let name = "invented_bridge_lamp";
        let ron = format!(
            r#"(blocks: {{"{name}": (like: "stone", light: 12, faces: (all: "InventedBridgeLamp"))}})"#
        );
        let invent = json!({
            "op": "invent", "name": "lamp", "ron": ron,
            "textures": [plain("block", "InventedBridgeLamp")],
        });
        let answer = desk.call(MAIN_THREAD, invent);
        assert_eq!(answer["ok"], true, "{answer}");
        assert!(pack.join("lamp.ron").is_file());
        // the content of the process is shared by the tests that run beside this one, which may
        // install theirs over it: the files are read again until it holds the block
        let mut news = Vec::new();
        let more = desk.until(|desk| {
            news.extend(desk.news());
            let read = content().block_named(name).is_some();
            if !read {
                desk.app
                    .world_mut()
                    .resource_mut::<ContentFiles>()
                    .ask_reload();
            }
            read
        });
        news.extend(more);
        news.extend(desk.news());
        let mut news = news.into_iter();
        let sent = news.any(|news| match news {
            ClaudeNews::Textures(textures) => textures
                .iter()
                .any(|texture| texture.name == "InventedBridgeLamp"),
            _ => false,
        });
        assert!(sent, "the picture is sent to the game");
        let give = json!({ "op": "command", "line": format!("/give {name} 1") });
        let given = desk.call(MAIN_THREAD, give);
        assert_eq!(given["ok"], true, "{given}");

        let taken = desk.call(MAIN_THREAD, json!({ "op": "uninvent", "name": "lamp" }));
        assert_eq!(taken["ok"], true, "{taken}");
        desk.until(|desk| {
            // its number is kept, as a placeholder
            let gone = content()
                .item_named(name)
                .is_none_or(|id| *content().item(id) == shared::content::ItemProps::PLACEHOLDER);
            if !gone {
                desk.app
                    .world_mut()
                    .resource_mut::<ContentFiles>()
                    .ask_reload();
            }
            gone
        });
    }

    /// The bug caught: an invention the loader refuses left its file in the pack, for the next
    /// reload to fail on.
    #[test]
    fn an_invention_that_fails_writes_nothing_in_the_world() {
        let mut desk = Desk::new("invent");
        let pack = desk.folder().join("world").join("claude").join("pack");
        let base = shared::paths::source_assets().join("content/rustcraft");
        desk.app
            .insert_resource(ContentFiles::of_folders(base, Some(pack.clone())));
        let bad = json!({ "op": "invent", "name": "bad", "ron": "(blocks: {\"x_y\": (like: \"nothing_here\")})" });
        let answer = desk.call(MAIN_THREAD, bad);
        assert_eq!(answer["ok"], false, "{answer}");
        assert!(answer.to_string().contains("nothing_here"), "{answer}");
        assert!(!pack.join("bad.ron").exists());
    }
}

mod gestures {
    use std::path::{Path, PathBuf};

    use shared::claude::{ClaudeNews, ClaudeOrder, MAIN_THREAD};

    use super::super::AgentBridge;
    use super::at_work::{Desk, HOST};
    use super::memory::{open, read};

    /// The bug caught: the box the player drew with the wand never reached Claude, which could
    /// not tell what "this" is.
    #[test]
    fn a_selection_is_told_to_claude_with_the_message() {
        let dir = tempfile::tempdir().unwrap();
        let mut desk = open(dir, "hello");
        let (a, b) = ([4, 1, -2], [1, 3, 2]);
        let ask = ClaudeOrder::Ask {
            message: "describe this".into(),
            selection: Some((a, b)),
        };
        desk.app
            .world_mut()
            .resource_mut::<AgentBridge>()
            .orders
            .push((HOST, ask));
        let folder = desk.folder().to_path_buf();
        desk.until(|_| read(&folder, "input.log").contains("describe this"));
        let told = read(&folder, "input.log");
        let line = told
            .lines()
            .find(|line| line.contains("describe this"))
            .unwrap();
        assert!(line.contains("selection"), "{line}");
        // the corners, in order, whichever was drawn first
        assert!(line.contains(r#"\"min\":[1,1,-2]"#), "{line}");
        assert!(line.contains(r#"\"max\":[4,3,2]"#), "{line}");
    }

    /// A stand-in for `claude` in `dir` that answers each message with a sentence and a line of
    /// suggestions.
    fn suggesting_claude(dir: &Path) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let script = dir.join("claude");
        let text = r#"#!/bin/sh
echo '{"type":"system","subtype":"init","session_id":"s-1"}'
while IFS= read -r line; do
  printf '%s\n' '{"type":"assistant","message":{"content":[{"type":"text","text":"A tower, behind you.\n» Add a garden · Light it up"}]}}'
  echo '{"type":"result","is_error":false,"duration_ms":1,"num_turns":1,"result":"done"}'
done
"#;
        std::fs::write(&script, text).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        script
    }

    /// The bug caught: the line of suggestions showed in the chat and the transcript as text,
    /// and never came to the game as buttons.
    #[test]
    fn the_suggestions_of_an_answer_come_as_chips_and_not_as_text() {
        let dir = tempfile::tempdir().unwrap();
        let program = suggesting_claude(dir.path());
        let mut desk = Desk::open(dir, program, "build a tower");
        let chips_of = |news: &[ClaudeNews]| {
            news.iter().find_map(|news| match news {
                ClaudeNews::Chips {
                    thread: MAIN_THREAD,
                    chips,
                } if !chips.is_empty() => Some(chips.clone()),
                _ => None,
            })
        };
        let news = desk.until_news(|news| chips_of(news).is_some());
        assert_eq!(chips_of(&news).unwrap().len(), 2);
        let said = news.iter().any(|news| {
            matches!(news, ClaudeNews::Line { line: shared::claude::ThreadLine::Said(text), .. }
                if text.contains('»'))
        });
        assert!(
            !said,
            "the line of suggestions is no text of the transcript"
        );
    }
}

mod friends {
    use bevy::math::IVec3;
    use bevy_renet::{RenetClient, RenetServer};
    use serde_json::{json, Value};
    use shared::claude::{ClaudeNews, ClaudeOrder, FriendQuota, FriendRight, MAIN_THREAD};
    use shared::messages::ServerToClientMessage;
    use shared::GameServerConfig;

    use super::super::AgentBridge;
    use super::at_work::{feet_block, world, Desk, HOST};
    use super::memory::{open, read};
    use crate::testing::{connect_local, tick_app};
    use crate::ServerWorldMap;

    const FRIEND: u64 = HOST + 1;
    /// The name `connect_local` gives the friend.
    const NAME: &str = "player 2";

    /// The keys of the lines of the language files the server told `client` (`id`) since the
    /// last call.
    fn lang_keys(app: &mut bevy::prelude::App, client: &mut RenetClient, id: u64) -> Vec<String> {
        app.update();
        let mut server = app.world_mut().resource_mut::<RenetServer>();
        for packet in server.get_packets_to_send(id).unwrap() {
            client.process_packet(&packet);
        }
        let mut keys = Vec::new();
        for channel in shared::STC_CHANNELS {
            while let Some(payload) = client.receive_message(channel) {
                if let Ok(ServerToClientMessage::ModLangChat(text)) =
                    shared::payload_to_game_message(&payload)
                {
                    keys.push(text.key);
                }
            }
        }
        keys
    }

    /// The host's world, opened to friends, where Claude works on "hello", and a friend in it.
    fn opened() -> (Desk, RenetClient) {
        let mut desk = open(tempfile::tempdir().unwrap(), "hello");
        let config = desk.app.world().resource::<GameServerConfig>();
        config.solo_host.as_ref().unwrap().set_open(true);
        let friend = connect_local(&mut desk.app, FRIEND);
        (desk, friend)
    }

    fn order(desk: &mut Desk, author: u64, order: ClaudeOrder) {
        let mut bridge = desk.app.world_mut().resource_mut::<AgentBridge>();
        bridge.orders.push((author, order));
        desk.app.update();
    }

    fn give(desk: &mut Desk, right: FriendRight) {
        let quota = FriendQuota::default();
        let name = NAME.to_string();
        order(desk, HOST, ClaudeOrder::Friend { name, right, quota });
    }

    fn friend_asks(desk: &mut Desk, message: &str) {
        let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
        world_map
            .claude_messages
            .push((FRIEND, message.to_string()));
        desk.app.update();
    }

    fn right_of(desk: &Desk) -> FriendRight {
        let bridge = desk.app.world().resource::<AgentBridge>();
        bridge.friends.right_of(NAME)
    }

    fn told(desk: &Desk, what: &str) -> bool {
        read(desk.folder(), "input.log").contains(what)
    }

    fn glass(desk: &mut Desk, thread: u32, x: i32) -> Value {
        let at = feet_block(desk.player()) + IVec3::new(x, 0, 0);
        let build = json!({ "op": "build", "palette": ["glass"], "cells": [at.x, at.y, at.z, 0] });
        desk.call(thread, build)
    }

    /// The bug caught: a dedicated server, whose players are no friends of anyone, started
    /// Claude for one of them.
    #[test]
    fn on_a_dedicated_server_nobody_talks_to_claude() {
        let mut app = tick_app(world(), 1);
        app.world_mut().resource_mut::<GameServerConfig>().is_solo = false;
        let mut player = connect_local(&mut app, HOST);
        app.world_mut()
            .resource_mut::<ServerWorldMap>()
            .claude_messages
            .push((HOST, "build me a tower".into()));
        let keys = lang_keys(&mut app, &mut player, HOST);
        assert!(keys.iter().any(|key| key == "claude.solo_only"), "{keys:?}");
        assert!(!app.world().resource::<AgentBridge>().is_open());
    }

    /// The bugs caught: a friend changed their own right, or one the host gave was not applied
    /// nor shown to the host.
    #[test]
    fn only_the_host_changes_a_right() {
        let (mut desk, _friend) = opened();
        let quota = FriendQuota::default();
        let name = NAME.to_string();
        let right = FriendRight::Build;
        order(
            &mut desk,
            FRIEND,
            ClaudeOrder::Friend { name, right, quota },
        );
        assert_eq!(right_of(&desk), FriendRight::None);
        desk.news();
        give(&mut desk, FriendRight::Read);
        assert_eq!(right_of(&desk), FriendRight::Read);
        let news = desk.news();
        let shown = news.iter().any(|news| match news {
            ClaudeNews::Friends(friends) => friends.iter().any(|friend| {
                friend.name == NAME && friend.right == FriendRight::Read && friend.here
            }),
            _ => false,
        });
        assert!(shown, "{news:?}");
    }

    /// The bugs caught: a friend without a right reached Claude, or one with `read` had it build
    /// or move the host through a message Claude believed.
    #[test]
    fn a_friend_with_read_gets_an_answer_but_no_build() {
        let (mut desk, mut friend) = opened();
        friend_asks(&mut desk, "a tower here");
        let keys = lang_keys(&mut desk.app, &mut friend, FRIEND);
        assert!(
            keys.iter().any(|key| key == "claude.friend_no_right"),
            "{keys:?}"
        );
        assert!(!told(&desk, "a tower here"));

        give(&mut desk, FriendRight::Read);
        friend_asks(&mut desk, "a tower by me, take me to the top");
        desk.until(|desk| told(desk, "[Friend player 2, right read]"));
        let keys = lang_keys(&mut desk.app, &mut friend, FRIEND);
        assert!(
            keys.iter().any(|key| key == "claude.friend_working"),
            "{keys:?}"
        );
        desk.done(MAIN_THREAD, json!({ "op": "here" }));
        let built = glass(&mut desk, MAIN_THREAD, 2);
        assert_eq!(built["ok"], false, "{built}");
        let moved = desk.call(
            MAIN_THREAD,
            json!({ "op": "teleport", "to": "0 20 0", "asked": "take me to the top" }),
        );
        assert_eq!(moved["ok"], false, "{moved}");

        // the host writes: Claude works for them again
        desk.tell(MAIN_THREAD, "now a wall");
        let built = glass(&mut desk, MAIN_THREAD, 2);
        assert_eq!(built["ok"], true, "{built}");
    }

    /// The bug caught: a builder friend had Claude run an operator's command, or the agent
    /// started for them escaped their right.
    #[test]
    fn a_friend_cannot_run_an_administration_command_through_claude() {
        let (mut desk, _friend) = opened();
        give(&mut desk, FriendRight::Build);
        friend_asks(&mut desk, "make me an operator");
        desk.until(|desk| told(desk, "[Friend player 2, right build]"));
        for line in ["/op player 2", "/gamemode creative", "/undo", "/tp 0 20 0"] {
            let ran = desk.call(MAIN_THREAD, json!({ "op": "command", "line": line }));
            assert_eq!(ran["ok"], false, "{line}: {ran}");
        }
        let built = glass(&mut desk, MAIN_THREAD, 2);
        assert_eq!(built["ok"], true, "{built}");
        let agent = desk.start_agent();
        let ran = desk.call(agent, json!({ "op": "command", "line": "/op player 2" }));
        assert_eq!(ran["ok"], false, "{ran}");
        let built = glass(&mut desk, agent, 4);
        assert_eq!(built["ok"], true, "{built}");
        // the right taken back binds the agent at once
        give(&mut desk, FriendRight::Read);
        let built = glass(&mut desk, agent, 5);
        assert_eq!(built["ok"], false, "{built}");
    }

    /// The bug caught: the friend who asked for a proposal accepted it themselves.
    #[test]
    fn a_proposal_asked_by_a_friend_is_chosen_by_the_host_only() {
        let (mut desk, _friend) = opened();
        give(&mut desk, FriendRight::Propose);
        friend_asks(&mut desk, "show me a glass block");
        desk.until(|desk| told(desk, "[Friend player 2, right propose]"));
        let at = feet_block(desk.player()) + IVec3::new(3, 0, 0);
        let built = glass(&mut desk, MAIN_THREAD, 3);
        assert_eq!(built["ok"], false, "{built}");
        let request = json!({ "op": "propose", "variants": [
            { "palette": ["glass"], "cells": [at.x, at.y, at.z, 0] }
        ] });
        let answer = desk.send(MAIN_THREAD, request.clone());
        let id = (0..100)
            .find_map(|_| {
                desk.news().into_iter().find_map(|news| match news {
                    ClaudeNews::Proposal(Some(proposal)) => Some(proposal.id),
                    _ => None,
                })
            })
            .expect("the proposal shown to the host");
        let choose = ClaudeOrder::Choose {
            proposal: id,
            variant: Some(0),
        };
        order(&mut desk, FRIEND, choose.clone());
        for _ in 0..20 {
            desk.app.update();
        }
        assert!(answer.try_recv().is_err(), "the friend chose");
        order(&mut desk, HOST, choose);
        let chosen = desk.wait(answer, &request);
        assert_eq!(chosen["ok"], true, "{chosen}");
    }

    /// The bug caught: a proposal accepted late, where another agent builds since, was told to
    /// its agent as being built, while nothing was.
    #[test]
    fn an_agent_is_told_that_its_proposal_accepted_late_could_not_be_built() {
        let mut desk = open(tempfile::tempdir().unwrap(), "hello");
        let (first, second) = (desk.start_agent(), desk.start_agent());
        let at = feet_block(desk.player()) + IVec3::new(3, 0, 0);
        let request = json!({ "op": "propose", "variants": [
            { "palette": ["oak_planks"], "cells": [at.x, at.y, at.z, 0] }
        ] });
        let answer = desk.send(first, request.clone());
        for _ in 0..5 {
            desk.app.update();
        }
        // the call waited as long as it may
        let mut bridge = desk.app.world_mut().resource_mut::<AgentBridge>();
        let late = std::time::Instant::now() + super::super::propose::PROPOSAL_WAIT;
        bridge.proposals.expire(late);
        let proposal = desk.wait(answer, &request)["proposal"].as_u64().unwrap() as u32;
        let built = glass(&mut desk, second, 3);
        assert_eq!(built["ok"], true, "{built}");
        let variant = Some(0);
        order(&mut desk, HOST, ClaudeOrder::Choose { proposal, variant });
        let news = super::super::propose::CHOICE_NEWS;
        desk.until(|desk| told(desk, news));
        let input = read(desk.folder(), "input.log");
        let line = input.lines().find(|line| line.contains(news)).unwrap();
        assert!(line.contains(&format!("agent {second}")), "{line}");
    }
}

/// The hand of the player in survival plays by the rules of a player (`AgentBridge::plays_fair`):
/// the server refuses Claude what cheats, never the player.
#[cfg(unix)]
mod fair_play {
    use serde_json::json;
    use shared::claude::MAIN_THREAD;
    use shared::players::game_mode::GameMode;
    use shared::world::ItemId;

    use super::at_work::{Desk, HOST};
    use crate::ServerWorldMap;

    /// A solo world in survival, its player too, whose player asked Claude to play.
    fn desk() -> Desk {
        let mut desk = Desk::new("play the game for me");
        let mut world_map = desk.app.world_mut().resource_mut::<ServerWorldMap>();
        world_map.game_mode = GameMode::Survival;
        world_map.players.get_mut(&HOST).unwrap().game_mode = GameMode::Survival;
        desk
    }

    fn diamonds(desk: &Desk) -> u32 {
        let world_map = desk.app.world().resource::<ServerWorldMap>();
        world_map.players[&HOST].inventory.total_of(ItemId::Diamond)
    }

    fn take_hand(desk: &mut Desk) {
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_control", "body": "player", "action": "take_hand" }),
        );
    }

    /// The bug caught: Claude, playing the player in survival, gave it what it wanted with an
    /// operator's command (as it did on the 15/12 with /give crafting_table), or blocked the
    /// player's own commands with its own. Refused to Claude, the same line typed by the player
    /// runs; once the hand is given back, Claude's runs again.
    #[test]
    fn an_operators_command_of_claude_is_refused_while_it_plays_the_player_not_the_players() {
        let mut desk = desk();
        take_hand(&mut desk);
        let give = json!({ "op": "command", "line": "/give diamond 1" });
        let refused = desk.call(MAIN_THREAD, give.clone());
        assert_eq!(refused["ok"], false, "{refused}");
        assert!(
            refused.to_string().contains("give"),
            "it says which: {refused}"
        );
        assert_eq!(diamonds(&desk), 0);

        desk.types("/give diamond 1");
        assert_eq!(diamonds(&desk), 1, "the player's own command runs");
        assert!(
            desk.app
                .world()
                .resource::<super::super::AgentBridge>()
                .bodies
                .piloting(),
            "and does not let go of the hand"
        );

        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_control", "body": "player", "action": "give_back" }),
        );
        desk.done(MAIN_THREAD, give);
        assert_eq!(
            diamonds(&desk),
            2,
            "given back, Claude's command runs again"
        );
    }

    /// The bug caught: the guard read a list of its own rather than the registry, and refused
    /// what any player may run, or let an operator's command through. Every command of the
    /// registry is refused to Claude playing the player exactly when it is an operator's.
    #[test]
    fn the_commands_refused_to_claude_playing_the_player_are_the_operators() {
        let mut desk = desk();
        take_hand(&mut desk);
        let bridge = desk.app.world().resource::<super::super::AgentBridge>();
        for command in shared::commands::COMMANDS {
            let line = format!("/{}", command.name);
            let refused = bridge.command_refusal(Some(MAIN_THREAD), &line, true);
            let open = crate::network::commands::OPEN_COMMANDS.contains(&command.name);
            if open {
                // what is refused to every agent anyway (`/claude`) is no cheat
                let cheat = refused
                    .as_deref()
                    .is_some_and(|why| why.contains("operator"));
                assert!(!cheat, "/{} is open to every player", command.name);
            } else {
                assert!(refused.is_some(), "/{} is an operator's", command.name);
            }
        }
    }

    /// The bug caught: a tool that builds or moves the player from nothing went round the guard
    /// of the commands. Playing the player in survival, Claude may not build nor teleport, but
    /// still reads the world and plays the body.
    #[test]
    fn the_tools_that_make_from_nothing_are_refused_while_claude_plays_the_player() {
        let mut desk = desk();
        take_hand(&mut desk);
        let build = json!({ "op": "build", "palette": ["glass"], "cells": [2, 1, 0, 0] });
        let refused = desk.call(MAIN_THREAD, build);
        assert_eq!(refused["ok"], false, "{refused}");
        let moved = desk.call(
            MAIN_THREAD,
            json!({ "op": "teleport", "to": "0 20 0", "asked": "play the game for me" }),
        );
        assert_eq!(moved["ok"], false, "{moved}");
        desk.done(MAIN_THREAD, json!({ "op": "here" }));
        desk.done(MAIN_THREAD, json!({ "op": "body_state", "body": "player" }));
    }

    /// The bug caught: the player who took their hand back for a moment lost the whole game
    /// Claude played for them ("reprends" started it over, or nothing). Taken back in the middle
    /// of `finish`, the hand taken again by Claude goes on with it.
    #[test]
    fn the_goal_of_the_player_goes_on_when_claude_takes_the_hand_again() {
        use super::super::body::Body;
        let mut desk = desk();
        take_hand(&mut desk);
        desk.done(
            MAIN_THREAD,
            json!({ "op": "body_goal", "body": "player", "finish": true }),
        );
        desk.app
            .world_mut()
            .resource_mut::<super::super::AgentBridge>()
            .orders
            .push((HOST, shared::claude::ClaudeOrder::TakeBack));
        for _ in 0..5 {
            desk.news();
        }
        let bridge = desk.app.world().resource::<super::super::AgentBridge>();
        assert!(!bridge.bodies.piloting(), "the hand taken back");
        assert!(
            !bridge.bodies.brain(Body::Player).is_busy(),
            "and its goal stopped"
        );

        take_hand(&mut desk);
        for _ in 0..5 {
            desk.news();
        }
        let bridge = desk.app.world().resource::<super::super::AgentBridge>();
        let brain = bridge.bodies.brain(Body::Player);
        let going = brain.current_progress().unwrap_or_default();
        assert!(
            going.contains(super::super::brain::goal::finish::NAME),
            "the goal goes on: {going:?}"
        );
    }
}

/// The black box of the threads (`super::blackbox`): each request and what Claude did in it.
#[cfg(unix)]
mod black_box {
    use std::path::{Path, PathBuf};

    use serde_json::Value;
    use shared::claude::{ThreadId, MAIN_THREAD};

    use super::super::blackbox::effects::{AFTER, BEFORE};
    use super::super::blackbox::{BlackBox, REQUESTS_DIR, REQUEST_FILE, SESSION_FILE};
    use super::super::AgentBridge;
    use super::at_work::{feet_block, Desk};

    /// A stand-in for `claude` that tells back each message it reads and, to one that says
    /// "finish", says a word, calls `here`, is answered, and ends its answer with a cost.
    fn talking_claude(dir: &Path) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let script = dir.join("claude");
        let text = r#"#!/bin/sh
echo '{"type":"system","subtype":"init","session_id":"s-1"}'
while IFS= read -r line; do
  printf '%s\n' "$line" | sed 's/^{/{"isReplay":true,/'
  case "$line" in *finish*) ;; *) continue;; esac
  printf '%s\n' '{"type":"assistant","message":{"content":[{"type":"text","text":"On it."},{"type":"tool_use","name":"mcp__rustcraft__here","input":{"why":"to see"}}]}}'
  printf '%s\n' '{"type":"user","message":{"content":[{"type":"tool_result","content":"you stand at 0 1 0"}]}}'
  printf '%s\n' '{"type":"result","is_error":false,"duration_ms":1500,"num_turns":2,"result":"done","total_cost_usd":0.03,"usage":{"input_tokens":7,"cache_read_input_tokens":900,"cache_creation_input_tokens":100,"output_tokens":40}}'
done
"#;
        std::fs::write(&script, text).unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        script
    }

    fn blackbox(desk: &Desk) -> BlackBox {
        desk.app
            .world()
            .resource::<AgentBridge>()
            .blackbox()
            .clone()
    }

    fn lines(file: &Path) -> Vec<Value> {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        text.lines()
            .map(|line| serde_json::from_str(line).expect("a JSON line"))
            .collect()
    }

    fn request_dir(session: &Path, req: u64) -> PathBuf {
        session.join(REQUESTS_DIR).join(format!("{req:04}"))
    }

    fn request(session: &Path, req: u64) -> Value {
        let file = request_dir(session, req).join(REQUEST_FILE);
        serde_json::from_str(&std::fs::read_to_string(file).unwrap_or_default()).unwrap_or_default()
    }

    /// The lines of `claude.jsonl` of the request `req` written by the thread `thread`.
    fn claude_of(session: &Path, req: u64, thread: ThreadId) -> Vec<Value> {
        let file = request_dir(session, req).join("claude.jsonl");
        let all = lines(&file);
        all.into_iter()
            .filter(|line| line["thread"] == thread)
            .collect()
    }

    /// The bugs caught: what Claude read, said and called in a request was not written whole,
    /// under the request's number; an agent it started wrote under no request; the player's
    /// correction was a new request that followed none; the request did not tell its cost.
    #[test]
    fn a_request_writes_what_claude_did_under_its_number_with_its_agents_and_its_correction() {
        let dir = tempfile::tempdir().unwrap();
        let program = talking_claude(dir.path());
        let mut desk = Desk::open(dir, program, "build a tower");
        let blackbox = blackbox(&desk);
        let session = blackbox.session_dir().expect("a session opened");
        let first = u64::from(blackbox.request_of(MAIN_THREAD).expect("a request"));
        desk.until(|_| !claude_of(&session, first, MAIN_THREAD).is_empty());
        let read = claude_of(&session, first, MAIN_THREAD);
        let read = read
            .iter()
            .find(|line| line["ev"] == "read")
            .expect("what it read");
        let read = read["text"].as_str().unwrap();
        assert!(
            read.contains("build a tower") && read.contains("[Game:"),
            "{read}"
        );
        let asked = request(&session, first);
        assert!(asked["context"].as_str().unwrap().contains("[Game:"));
        assert!(asked["prompt"]["fingerprint"].is_string());
        assert_eq!(asked["origin"]["kind"], "player");

        // Claude starts an agent as it works: the agent works on the request
        let agent = desk.start_agent();
        assert_eq!(blackbox.request_of(agent).map(u64::from), Some(first));
        desk.until(|_| !claude_of(&session, first, agent).is_empty());
        let request_first = request(&session, first);
        let threads = request_first["threads"].as_array().unwrap();
        assert!(threads.contains(&Value::from(agent)), "{request_first}");

        // the player corrects it: a new request, which follows it
        desk.tell(MAIN_THREAD, "non, plus haute, finish");
        let second = u64::from(blackbox.request_of(MAIN_THREAD).unwrap());
        assert_ne!(second, first);
        desk.until(|_| request(&session, second)["outcome"] == "succeeded");
        let second_request = request(&session, second);
        assert_eq!(second_request["follows"], first);
        assert!(
            second_request["cost_usd"].as_f64() > Some(0.0),
            "{second_request}"
        );
        assert_eq!(request(&session, first)["outcome"], "corrected");
        let claude = claude_of(&session, second, MAIN_THREAD);
        let of = |ev: &str| claude.iter().find(|line| line["ev"] == ev).cloned();
        assert_eq!(of("called").unwrap()["input"]["why"], "to see");
        let answered = of("answered").unwrap();
        assert_eq!(answered["tool"], "here");
        assert!(answered["text"].as_str().unwrap().contains("0 1 0"));
        assert!(of("text").is_some() && of("ended").is_some());
        // the agent stays on its own request
        assert_eq!(blackbox.request_of(agent).map(u64::from), Some(first));

        // the session closes with the world, telling what writing cost
        let _folder = desk.close();
        let head: Value =
            serde_json::from_str(&std::fs::read_to_string(session.join(SESSION_FILE)).unwrap())
                .unwrap();
        assert!(head["ended_at"].is_string() && head["cost"]["ticks"].as_u64() > Some(0));
        // the agent at work was interrupted by the world closing, not abandoned
        let first = request(&session, first);
        assert_ne!(first["outcome"], "abandoned", "{first}");
        // the old traces are still written
        let traces = _folder.path().join("game/agent/traces");
        assert!(std::fs::read_dir(traces).unwrap().next().is_some());
    }

    /// The lines of `file` of the request `req`.
    fn of(session: &Path, req: u64, file: &str) -> Vec<Value> {
        lines(&request_dir(session, req).join(file))
    }

    /// The bugs caught: a build of Claude told no effect, or not the blocks and the box it laid;
    /// the player's undo of it was not tied to the request that made it; the request had no
    /// pictures of the world before and after.
    #[test]
    fn a_build_tells_what_it_laid_and_an_undo_of_the_player_goes_to_its_request() {
        let dir = tempfile::tempdir().unwrap();
        let program = talking_claude(dir.path());
        let mut desk = Desk::open(dir, program, "a glass block");
        let blackbox = blackbox(&desk);
        let session = blackbox.session_dir().unwrap();
        let req = u64::from(blackbox.request_of(MAIN_THREAD).unwrap());
        let at = feet_block(desk.player()) + bevy::math::IVec3::new(2, 0, 0);
        desk.done(
            MAIN_THREAD,
            serde_json::json!({ "op": "build", "palette": ["glass"], "cells": [at.x, at.y, at.z, 0] }),
        );
        let effect = of(&session, req, "tool.jsonl")
            .into_iter()
            .find(|line| line["ev"] == "effect" && line["tool"] == "build")
            .expect("the effect of the build");
        assert!(effect["laid"].as_u64() > Some(0), "{effect}");
        assert_eq!(effect["bbox"][0], serde_json::json!([at.x, at.y, at.z]));
        assert!(request_dir(&session, req).join(BEFORE).exists());

        desk.types("/undo");
        let undone = |session: &Path| {
            of(session, req, "world.jsonl")
                .into_iter()
                .any(|line| line["ev"] == "edit_undone" && line["by"] == "player")
        };
        desk.until(|_| undone(&session));
        // the next message ends the request: the world after it is drawn
        desk.tell(MAIN_THREAD, "thanks, finish");
        desk.until(|_| request_dir(&session, req).join(AFTER).exists());
    }
}
