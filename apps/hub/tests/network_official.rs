//! The Official server page of the web admin: the queue and the waits of the players for their
//! round, putting the lobby to sleep at once, and who woke or slept it.

mod common;

use common::{answer, new_account, realm_call, staff_cookie as new_staff, TestHub, PEER};
use rustcraft_agent_protocol::{Request, Response};
use rustcraft_hub::{config::RoleArg, network::waits};
use serde_json::{json, Value};
use time::OffsetDateTime;
use uuid::Uuid;

async fn admin_call(
    hub: &TestHub,
    method: &str,
    path: &str,
    cookie: &str,
    json: Option<Value>,
) -> (u16, Value) {
    common::admin_call(hub, method, path, Some(cookie), json).await
}

/// The realms of `kind` the agent was asked to start, without repeats.
fn started(hub: &TestHub, game: Option<&str>) -> Vec<Uuid> {
    let mut ids = Vec::new();
    for request in hub.agent.requests() {
        if let Request::Start { realm, game: g, .. } = request {
            if g.as_deref() == game && !ids.contains(&realm) {
                ids.push(realm);
            }
        }
    }
    ids
}

/// A lobby that runs with `players`, started by the network status of a player.
async fn running_lobby(hub: &TestHub, players: u32) -> Uuid {
    let (_, session) = new_account(hub, "Lobbyist").await;
    hub.send("GET", "/v1/network", PEER, Some(&session), None)
        .await;
    let lobby = started(hub, None)[0];
    answer(hub, lobby, players).await;
    lobby
}

#[tokio::test]
async fn the_queue_shows_who_waits_and_the_waits_make_an_average_by_game() {
    let hub = TestHub::start_with(|hosting| hosting.network_max_running = 3).await;
    let admin = new_staff(&hub, "Ada", RoleArg::Admin).await;
    let moderator = new_staff(&hub, "Moe", RoleArg::Moderator).await;
    let (alex, _) = new_account(&hub, "Alex").await;
    let lobby = running_lobby(&hub, 1).await;
    let queue = json!({"account": alex, "game": "floor"});
    let (status, _) = realm_call(
        &hub,
        "POST",
        "/v1/network/queue",
        lobby,
        Some(queue.clone()),
    )
    .await;
    assert_eq!(status, 202);
    let floor = started(&hub, Some("floor"))[0];
    answer(&hub, floor, 0).await;
    assert_eq!(
        realm_call(&hub, "POST", "/v1/network/queue", lobby, Some(queue))
            .await
            .0,
        200
    );

    let (status, overview) =
        admin_call(&hub, "GET", "/v1/admin/network/overview", &admin, None).await;
    assert_eq!(status, 200, "{overview}");
    let waiting = &overview["queue"]["waiting"];
    assert_eq!(waiting.as_array().unwrap().len(), 1, "{waiting}");
    assert_eq!(waiting[0]["instance"], json!(floor));
    assert_eq!(waiting[0]["game"], "floor");
    assert_eq!(waiting[0]["players"], 1);
    assert!(waiting[0]["min_players"].as_u64().unwrap() >= 1);
    assert!(waiting[0]["since"].as_i64().is_some());
    assert_eq!(overview["queue"]["longest_today"], Value::Null);
    // a moderator reads it too
    let (status, seen) =
        admin_call(&hub, "GET", "/v1/admin/network/overview", &moderator, None).await;
    assert_eq!(status, 200);
    assert_eq!(seen["queue"], overview["queue"]);

    // the round begins: the player waited 90 s
    sqlx::query("UPDATE realms SET queued_at = ARRAY[now() - interval '90 seconds'] WHERE id = $1")
        .bind(floor)
        .execute(&hub.state.db)
        .await
        .unwrap();
    let playing = json!({"phase": "playing", "players": 2});
    assert_eq!(
        realm_call(&hub, "PUT", "/v1/network/phase", floor, Some(playing))
            .await
            .0,
        204
    );
    let (_, overview) = admin_call(&hub, "GET", "/v1/admin/network/overview", &admin, None).await;
    assert_eq!(overview["queue"]["waiting"], json!([]));
    let longest = &overview["queue"]["longest_today"];
    assert_eq!(longest["game"], "floor");
    assert!(
        (90..=95).contains(&longest["secs"].as_i64().unwrap()),
        "{longest}"
    );
    let game = overview["games"]
        .as_array()
        .unwrap()
        .iter()
        .find(|game| game["id"] == "floor")
        .unwrap();
    assert!((90.0..=95.0).contains(&game["avg_wait_secs"].as_f64().unwrap()));
    assert_eq!(game["waits_week"], 1);
    let other = overview["games"]
        .as_array()
        .unwrap()
        .iter()
        .find(|game| game["id"] == "course")
        .unwrap();
    assert_eq!(other["avg_wait_secs"], Value::Null);
    // the list is emptied: a second round counts nothing twice
    let empty: Vec<OffsetDateTime> =
        sqlx::query_scalar("SELECT unnest(queued_at) FROM realms WHERE id = $1")
            .bind(floor)
            .fetch_all(&hub.state.db)
            .await
            .unwrap();
    assert!(empty.is_empty());

    // kept 30 days, without an account
    sqlx::query("INSERT INTO network_waits (game, wait_secs, at) VALUES ('floor', 5, now() - interval '31 days')")
        .execute(&hub.state.db)
        .await
        .unwrap();
    let mut conn = hub.state.db.acquire().await.unwrap();
    assert_eq!(
        waits::purge(&mut conn, OffsetDateTime::now_utc())
            .await
            .unwrap(),
        1
    );
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns WHERE table_name = 'network_waits'",
    )
    .fetch_all(&hub.state.db)
    .await
    .unwrap();
    assert!(
        !columns.iter().any(|c| c.contains("account")),
        "{columns:?}"
    );
}

#[tokio::test]
async fn an_admin_puts_the_lobby_to_sleep_asking_first_when_players_are_in() {
    let hub = TestHub::start().await;
    let admin = new_staff(&hub, "Ada", RoleArg::Admin).await;
    let moderator = new_staff(&hub, "Moe", RoleArg::Moderator).await;
    let lobby = running_lobby(&hub, 2).await;

    let sleep = |force: bool| json!({"force": force});
    assert_eq!(
        admin_call(
            &hub,
            "POST",
            "/v1/admin/network/lobby/sleep",
            &moderator,
            Some(sleep(true))
        )
        .await
        .0,
        403
    );
    let (status, refused) = admin_call(
        &hub,
        "POST",
        "/v1/admin/network/lobby/sleep",
        &admin,
        Some(sleep(false)),
    )
    .await;
    assert_eq!(status, 400);
    assert!(
        refused["message"].as_str().unwrap().contains("2 players"),
        "{refused}"
    );
    let lobby_state = || async {
        sqlx::query_scalar::<_, String>("SELECT state FROM realms WHERE id = $1")
            .bind(lobby)
            .fetch_one(&hub.state.db)
            .await
            .unwrap()
    };
    assert_eq!(lobby_state().await, "running");

    let (status, slept) = admin_call(
        &hub,
        "POST",
        "/v1/admin/network/lobby/sleep",
        &admin,
        Some(sleep(true)),
    )
    .await;
    assert_eq!(status, 200, "{slept}");
    assert_eq!(slept, json!({"stopped": 1, "players": 2}));
    assert_eq!(lobby_state().await, "stopped");
    assert!(hub
        .agent
        .requests()
        .iter()
        .any(|r| matches!(r, Request::Stop { realm } if *realm == lobby)));
    let audit: Vec<(String, Value)> =
        sqlx::query_as("SELECT actor, details FROM audit_log WHERE action = 'network_lobby_slept'")
            .fetch_all(&hub.state.db)
            .await
            .unwrap();
    assert_eq!(audit.len(), 1);
    assert_eq!(audit[0].0, "admin:Ada");
    assert_eq!(audit[0].1["realm_ids"], json!([lobby.to_string()]));
    assert_eq!(audit[0].1["players"], 2);

    let (_, overview) = admin_call(&hub, "GET", "/v1/admin/network/overview", &admin, None).await;
    assert_eq!(overview["lobby"]["state"], "asleep");
    assert_eq!(overview["lobby"]["slept_by"], "admin:Ada");
    assert_eq!(overview["lobby"]["idle_stopped_after"], Value::Null);

    // nothing more to put to sleep: nothing audited
    let (status, again) = admin_call(
        &hub,
        "POST",
        "/v1/admin/network/lobby/sleep",
        &admin,
        Some(sleep(false)),
    )
    .await;
    assert_eq!((status, again), (200, json!({"stopped": 0, "players": 0})));
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM audit_log WHERE action = 'network_lobby_slept'")
            .fetch_one(&hub.state.db)
            .await
            .unwrap();
    assert_eq!(count, 1);

    // woken by an admin, the page says by whom
    let (status, _) = admin_call(&hub, "POST", "/v1/admin/network/lobby/wake", &admin, None).await;
    assert_eq!(status, 200);
    let (_, overview) = admin_call(&hub, "GET", "/v1/admin/network/overview", &admin, None).await;
    assert_eq!(overview["lobby"]["state"], "starting");
    assert_eq!(overview["lobby"]["woken_by"], "admin:Ada");
    assert_eq!(overview["lobby"]["slept_by"], Value::Null);
    assert!(overview["peak_today"].as_u64().is_some());

    // the slots: no probe, no memory
    let (status, network) = admin_call(&hub, "GET", "/v1/admin/network", &admin, None).await;
    assert_eq!(status, 200);
    assert_eq!(network["memory"], json!({}));
}

#[tokio::test]
async fn the_habitants_page_lists_who_runs_where_and_an_admin_sets_them() {
    let hub = TestHub::start_with(|hosting| hosting.network_max_running = 3).await;
    let admin = new_staff(&hub, "Ada", RoleArg::Admin).await;
    let moderator = new_staff(&hub, "Moe", RoleArg::Moderator).await;
    let (alex, alex_session) = new_account(&hub, "Alex").await;
    let lobby = running_lobby(&hub, 1).await;
    let queue = json!({"account": alex, "game": "floor"});
    realm_call(&hub, "POST", "/v1/network/queue", lobby, Some(queue)).await;
    let floor = started(&hub, Some("floor"))[0];
    answer(&hub, floor, 1).await;

    // nothing reported: on, a factor of 1, none running
    let (status, page) = admin_call(&hub, "GET", "/v1/admin/habitants", &moderator, None).await;
    assert_eq!(status, 200, "{page}");
    assert_eq!(page["enabled"], true);
    assert_eq!(page["population_factor"], 1.0);
    assert_eq!(page["running"], json!([]));
    assert_eq!(page["population"], rustcraft_habitants::population().len());

    // the servers report theirs; a player asks one to be friends
    let persona = &rustcraft_habitants::population()[2];
    let report = |ids: &[u32]| json!({ "habitants": ids });
    realm_call(
        &hub,
        "PUT",
        "/v1/network/habitants",
        lobby,
        Some(report(&[persona.id])),
    )
    .await;
    realm_call(
        &hub,
        "PUT",
        "/v1/network/habitants",
        floor,
        Some(report(&[9, 10])),
    )
    .await;
    let asked = hub
        .send(
            "POST",
            "/v1/friends/requests",
            PEER,
            Some(&alex_session),
            Some(json!({"name": persona.name})),
        )
        .await;
    assert_eq!(asked.status(), 200);
    let (_, page) = admin_call(&hub, "GET", "/v1/admin/habitants", &admin, None).await;
    let running = page["running"].as_array().unwrap();
    assert_eq!(running.len(), 3, "{page}");
    let first = &running[0];
    assert_eq!(first["kind"], "game");
    assert_eq!(first["game"], "floor");
    let lobby_one = running.iter().find(|item| item["kind"] == "lobby").unwrap();
    assert_eq!(lobby_one["name"], persona.name.as_str());
    assert_eq!(lobby_one["archetype"], persona.archetype.id());
    assert_eq!(lobby_one["realm"], json!(lobby));
    assert_eq!(lobby_one["friend_requests"], 1);
    assert!(lobby_one["since"].as_i64().unwrap() > 0);
    assert_eq!(page["friend_requests"], 1);
    // the official page counts them apart from the players
    let (_, overview) = admin_call(&hub, "GET", "/v1/admin/network/overview", &admin, None).await;
    assert_eq!(overview["habitants"], 3);
    let game = overview["games"]
        .as_array()
        .unwrap()
        .iter()
        .find(|game| game["id"] == "floor")
        .unwrap();
    assert_eq!(
        (game["players"].as_u64(), game["habitants"].as_u64()),
        (Some(1), Some(2))
    );

    // an admin alone sets them, within bounds
    let settings = json!({"enabled": false, "population_factor": 0.5});
    let (status, _) = admin_call(
        &hub,
        "PUT",
        "/v1/admin/habitants/settings",
        &moderator,
        Some(settings.clone()),
    )
    .await;
    assert_eq!(status, 403);
    let (status, _) = admin_call(
        &hub,
        "PUT",
        "/v1/admin/habitants/settings",
        &admin,
        Some(json!({"enabled": true, "population_factor": 3.5})),
    )
    .await;
    assert_eq!(status, 400);
    let (status, page) = admin_call(
        &hub,
        "PUT",
        "/v1/admin/habitants/settings",
        &admin,
        Some(settings),
    )
    .await;
    assert_eq!(status, 200, "{page}");
    assert_eq!(
        (
            page["enabled"].as_bool(),
            page["population_factor"].as_f64()
        ),
        (Some(false), Some(0.5))
    );
    let audited: Vec<Value> =
        sqlx::query_scalar("SELECT details FROM audit_log WHERE action = 'habitants_set'")
            .fetch_all(&hub.state.db)
            .await
            .unwrap();
    assert_eq!(audited.len(), 1);
    assert_eq!(
        (&audited[0]["enabled"], &audited[0]["population_factor"]),
        (&json!(false), &json!(0.5))
    );
    // the servers learn it at their next report
    let (_, policy) = realm_call(
        &hub,
        "PUT",
        "/v1/network/habitants",
        floor,
        Some(report(&[])),
    )
    .await;
    assert_eq!(policy["enabled"], false);
    assert_eq!(policy["population_factor"], 0.5);
    assert_eq!(policy["excluded"], json!([persona.id]));
}

#[tokio::test]
async fn a_lobby_the_agent_fails_to_stop_is_audited_all_the_same() {
    let hub = TestHub::start().await;
    let admin = new_staff(&hub, "Ada", RoleArg::Admin).await;
    let lobby = running_lobby(&hub, 1).await;
    *hub.agent.stop_answer.lock().unwrap() = Some(Response::Failed {
        error: "no answer".into(),
    });
    let (status, _) = admin_call(
        &hub,
        "POST",
        "/v1/admin/network/lobby/sleep",
        &admin,
        Some(json!({"force": true})),
    )
    .await;
    assert_eq!(status, 500);
    let audit: Vec<(String, Value)> =
        sqlx::query_as("SELECT actor, details FROM audit_log WHERE action = 'network_lobby_slept'")
            .fetch_all(&hub.state.db)
            .await
            .unwrap();
    assert_eq!(audit.len(), 1);
    assert_eq!(audit[0].0, "admin:Ada");
    assert_eq!(audit[0].1["realm_ids"], json!([lobby.to_string()]));
}
