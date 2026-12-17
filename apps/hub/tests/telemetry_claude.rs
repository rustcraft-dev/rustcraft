//! The Claude reports (docs/reference/architecture/telemetry.md, "Claude reports"): the consent
//! of the account, what is stored, what goes with the account, the installation and the time,
//! and what the admin reads of them.

mod common;

use std::net::SocketAddr;

use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{header, Request, Response},
};
use base64::{engine::general_purpose::STANDARD, Engine};
use common::TestHub;
use http_body_util::BodyExt;
use rustcraft_hub::{admin, config::RoleArg, telemetry};
use rustcraft_protocol::telemetry::{gzip, Registered, TELEMETRY_HEADER};
use serde_json::{json, Value};
use time::OffsetDateTime;
use tower::ServiceExt;
use uuid::Uuid;

const PASSWORD: &str = "correct horse battery staple";
const PEER: &str = "203.0.113.1:4000";
const SITE: &str = "https://rustcraft.dev";

async fn bytes(response: Response<Body>) -> Vec<u8> {
    response
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes()
        .to_vec()
}

async fn body(response: Response<Body>) -> Value {
    serde_json::from_slice(&bytes(response).await).unwrap()
}

async fn raw(
    hub: &TestHub,
    method: &str,
    path: &str,
    headers: &[(&str, String)],
    bytes: Vec<u8>,
) -> Response<Body> {
    let mut request = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        request = request.header(*name, value);
    }
    let mut request = request.body(Body::from(bytes)).unwrap();
    request
        .extensions_mut()
        .insert(ConnectInfo(PEER.parse::<SocketAddr>().unwrap()));
    hub.app.clone().oneshot(request).await.unwrap()
}

async fn register(hub: &TestHub) -> Registered {
    let response = raw(hub, "POST", "/v1/telemetry/installations", &[], Vec::new()).await;
    assert_eq!(response.status(), 201);
    serde_json::from_value(body(response).await).unwrap()
}

async fn new_account(hub: &TestHub, username: &str) -> (Uuid, String) {
    let response = hub
        .send(
            "POST",
            "/v1/accounts",
            PEER,
            None,
            Some(json!({"username": username, "password": PASSWORD})),
        )
        .await;
    assert_eq!(response.status(), 201);
    let body = body(response).await;
    (
        body["account"]["id"].as_str().unwrap().parse().unwrap(),
        body["session"].as_str().unwrap().to_owned(),
    )
}

/// The account page's cookie of `username`.
async fn account_cookie(hub: &TestHub, username: &str) -> String {
    let response = raw(
        hub,
        "POST",
        "/v1/account/session",
        &[
            ("origin", SITE.into()),
            ("content-type", "application/json".into()),
            ("x-rustcraft-account", "1".into()),
        ],
        json!({"username": username, "password": PASSWORD})
            .to_string()
            .into_bytes(),
    )
    .await;
    assert_eq!(response.status(), 200);
    let set_cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    set_cookie.split(';').next().unwrap().to_owned()
}

/// Turns the account's Claude reports on or off on the account page.
async fn switch(hub: &TestHub, cookie: &str, on: bool) {
    let response = raw(
        hub,
        "PUT",
        "/v1/account/claude-reports",
        &[
            ("origin", SITE.into()),
            ("cookie", cookie.into()),
            ("x-rustcraft-account", "1".into()),
            ("content-type", "application/json".into()),
        ],
        json!({ "on": on }).to_string().into_bytes(),
    )
    .await;
    assert_eq!(response.status(), 204);
}

/// A new account with `role`, logged in to the web admin: its `Cookie` header.
async fn staff_cookie(hub: &TestHub, username: &str, role: RoleArg) -> String {
    new_account(hub, username).await;
    admin::grant(&hub.state.db, username, role, None)
        .await
        .unwrap();
    let response = raw(
        hub,
        "POST",
        "/v1/admin/session",
        &[
            ("x-rustcraft-admin", "1".into()),
            ("content-type", "application/json".into()),
        ],
        json!({"username": username, "password": PASSWORD})
            .to_string()
            .into_bytes(),
    )
    .await;
    assert_eq!(response.status(), 200);
    let set_cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    set_cookie.split(';').next().unwrap().to_owned()
}

/// What the game knows of the account, `GET /v1/me`.
async fn me(hub: &TestHub, session: &str) -> Value {
    let response = raw(
        hub,
        "GET",
        "/v1/me",
        &[("authorization", format!("Bearer {session}"))],
        Vec::new(),
    )
    .await;
    assert_eq!(response.status(), 200);
    body(response).await
}

fn jpeg() -> String {
    STANDARD.encode([0xFF, 0xD8, 0xFF, 0xE0, 0, 16, b'J', b'F', b'I', b'F'])
}

/// A report of request `n` of `session`, as the contract writes it.
fn report(session: Uuid, n: i64, consent: &str) -> Value {
    let now = OffsetDateTime::now_utc().unix_timestamp() * 1000;
    json!({
        "schema": 1,
        "consent": consent,
        "session": {
            "id": session,
            "started_at_ms": now - 600_000,
            "build": {"version": "0.30", "commit": "aa5e3d6fa", "dirty": false, "profile": "release"},
            "platform": "linux",
            "seed": 2640073401u64,
            "mode": "survival",
            "difficulty": "normal",
            "models": {"main": "opus"},
        },
        "request": {
            "n": n,
            "follows": null,
            "thread": 0,
            "origin": "player",
            "kind": "build",
            "message": "build me a small house here",
            "language": "en",
            "context": "[Game: {\"hour\": 7.5}]",
            "outcome": "succeeded",
            "started_at_ms": now - 60_000,
            "duration_ms": 41_000,
            "cost_usd": 0.3,
            "turns": 4,
            "model": "opus",
            "prompt": "v31 3f2a",
            "signals": [],
            "record": {"origin": "player"},
        },
        "claude": [
            {"t_ms": 10, "src": "claude", "ev": "called", "tool": "build"},
            {"t_ms": 900, "src": "claude", "ev": "answered", "tool": "build", "ok": true, "ms": 890},
        ],
        "timeline": [{"t_ms": 900, "src": "tool", "ev": "effect", "laid": 412}],
        "effects": [{"t_ms": 900, "src": "tool", "ev": "effect", "laid": 412}],
        "incidents": [],
        "images": [{"kind": "before", "jpeg": jpeg()}, {"kind": "after", "jpeg": jpeg()}],
    })
}

async fn send(
    hub: &TestHub,
    installation: &Registered,
    session: Option<&str>,
    report: &Value,
) -> Response<Body> {
    let mut headers = vec![
        (
            TELEMETRY_HEADER,
            format!("{}:{}", installation.id, installation.key),
        ),
        (header::CONTENT_ENCODING.as_str(), "gzip".to_owned()),
        (header::CONTENT_TYPE.as_str(), "application/json".to_owned()),
    ];
    if let Some(session) = session {
        headers.push((header::AUTHORIZATION.as_str(), format!("Bearer {session}")));
    }
    let bytes = gzip(&serde_json::to_vec(report).unwrap());
    raw(hub, "POST", "/v1/telemetry/claude", &headers, bytes).await
}

async fn stored(hub: &TestHub) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM claude_requests")
        .fetch_one(&hub.state.db)
        .await
        .unwrap()
}

async fn admin_get(hub: &TestHub, path: &str, cookie: &str) -> Response<Body> {
    raw(
        hub,
        "GET",
        path,
        &[("cookie", cookie.to_owned())],
        Vec::new(),
    )
    .await
}

async fn admin_json(hub: &TestHub, path: &str, cookie: &str) -> Value {
    let response = admin_get(hub, path, cookie).await;
    assert_eq!(response.status(), 200, "{path}");
    body(response).await
}

#[tokio::test]
async fn a_report_goes_only_with_an_account_and_its_consent() {
    let hub = TestHub::start().await;
    let installation = register(&hub).await;
    let (_, session) = new_account(&hub, "Alex").await;
    let cookie = account_cookie(&hub, "Alex").await;
    let first = report(Uuid::new_v4(), 1, "account");

    // logged out, nothing is taken
    assert_eq!(send(&hub, &installation, None, &first).await.status(), 403);
    // the account's switch is off until turned on
    assert_eq!(me(&hub, &session).await["claude_reports"], false);
    let response = send(&hub, &installation, Some(&session), &first).await;
    assert_eq!(response.status(), 403);
    assert_eq!(stored(&hub).await, 0);

    // turned on on the account page: told to the game, and taken
    switch(&hub, &cookie, true).await;
    assert_eq!(me(&hub, &session).await["claude_reports"], true);
    let response = send(&hub, &installation, Some(&session), &first).await;
    assert_eq!(response.status(), 200);
    assert_eq!(stored(&hub).await, 1);

    // turned off again: a game on "My account" is refused, one turned on in the game is not
    switch(&hub, &cookie, false).await;
    let followed = report(Uuid::new_v4(), 1, "account");
    let response = send(&hub, &installation, Some(&session), &followed).await;
    assert_eq!(response.status(), 403);
    let chosen = report(Uuid::new_v4(), 1, "on");
    let response = send(&hub, &installation, Some(&session), &chosen).await;
    assert_eq!(response.status(), 200);

    // each change of consent is in the audit log
    let changes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit_log WHERE action IN ('claude_reports_set', 'claude_reports_sent')",
    )
    .fetch_one(&hub.state.db)
    .await
    .unwrap();
    assert!(changes >= 3, "{changes}");
    // the performance switch is apart
    assert_eq!(me(&hub, &session).await["telemetry"], false);
}

#[tokio::test]
async fn a_report_sent_again_replaces_itself_and_keeps_what_was_filtered_out() {
    let hub = TestHub::start().await;
    let installation = register(&hub).await;
    let (_, session) = new_account(&hub, "Alex").await;
    let cookie = account_cookie(&hub, "Alex").await;
    switch(&hub, &cookie, true).await;
    let id = Uuid::new_v4();
    let mut sent = report(id, 1, "account");
    sent["request"]["origin"] = json!("friend");
    sent["request"]["message"] = json!("my secret words sk-ant-api03-SECRET");
    sent["claude"][0]["text"] = json!("the key sk-ant-api03-SECRET\u{0}");
    for _ in 0..2 {
        let response = send(&hub, &installation, Some(&session), &sent).await;
        assert_eq!(response.status(), 200);
    }
    assert_eq!(stored(&hub).await, 1, "the same request, sent twice");
    let (message, kept): (String, Value) =
        sqlx::query_as("SELECT message, report FROM claude_requests")
            .fetch_one(&hub.state.db)
            .await
            .unwrap();
    assert_eq!(message, telemetry::claude::FRIEND_MESSAGE);
    assert!(!kept.to_string().contains("SECRET"), "{kept}");

    // another installation cannot write into this session
    let other = register(&hub).await;
    let response = send(&hub, &other, Some(&session), &sent).await;
    assert_eq!(response.status(), 400);

    // malformed reports are refused
    for broken in [
        json!({"schema": 99}),
        {
            let mut bad = report(id, 2, "account");
            bad["images"] = json!([{"kind": "before", "jpeg": STANDARD.encode(b"\x89PNG")}]);
            bad
        },
        {
            let mut bad = report(id, 3, "account");
            bad["images"] =
                json!([{"kind": "before", "jpeg": jpeg()}, {"kind": "before", "jpeg": jpeg()}]);
            bad
        },
        {
            let mut bad = report(id, 4, "maybe");
            bad["consent"] = json!("maybe");
            bad
        },
    ] {
        let response = send(&hub, &installation, Some(&session), &broken).await;
        assert_eq!(response.status(), 400, "{broken}");
    }
    assert_eq!(stored(&hub).await, 1);
}

#[tokio::test]
async fn the_reports_go_with_the_installation_the_account_and_their_time() {
    let hub = TestHub::start().await;
    let (_, session) = new_account(&hub, "Alex").await;
    let cookie = account_cookie(&hub, "Alex").await;
    switch(&hub, &cookie, true).await;

    // erasing the installation erases what it sent
    let installation = register(&hub).await;
    send(
        &hub,
        &installation,
        Some(&session),
        &report(Uuid::new_v4(), 1, "account"),
    )
    .await;
    assert_eq!(stored(&hub).await, 1);
    let response = raw(
        &hub,
        "DELETE",
        &format!("/v1/telemetry/installations/{}", installation.id),
        &[(
            TELEMETRY_HEADER,
            format!("{}:{}", installation.id, installation.key),
        )],
        Vec::new(),
    )
    .await;
    assert_eq!(response.status(), 204);
    assert_eq!(stored(&hub).await, 0);
    let images: i64 = sqlx::query_scalar("SELECT count(*) FROM claude_images")
        .fetch_one(&hub.state.db)
        .await
        .unwrap();
    assert_eq!(images, 0);

    // they are kept their time, then go
    let installation = register(&hub).await;
    send(
        &hub,
        &installation,
        Some(&session),
        &report(Uuid::new_v4(), 1, "account"),
    )
    .await;
    let soon = OffsetDateTime::now_utc() + time::Duration::days(1);
    telemetry::run_retention(&hub.state.db, None, soon)
        .await
        .unwrap();
    assert_eq!(stored(&hub).await, 1);
    let later =
        OffsetDateTime::now_utc() + time::Duration::days(telemetry::claude::CLAUDE_DAYS + 1);
    telemetry::run_retention(&hub.state.db, None, later)
        .await
        .unwrap();
    assert_eq!(stored(&hub).await, 0);
    let sessions: i64 = sqlx::query_scalar("SELECT count(*) FROM claude_sessions")
        .fetch_one(&hub.state.db)
        .await
        .unwrap();
    assert_eq!(sessions, 0);

    // deleting the account deletes them
    send(
        &hub,
        &installation,
        Some(&session),
        &report(Uuid::new_v4(), 1, "account"),
    )
    .await;
    assert_eq!(stored(&hub).await, 1);
    let response = hub
        .send(
            "DELETE",
            "/v1/me",
            PEER,
            Some(&session),
            Some(json!({"password": PASSWORD})),
        )
        .await;
    assert_eq!(response.status(), 204);
    assert_eq!(stored(&hub).await, 0);
}

#[tokio::test]
async fn the_admin_reads_the_requests_their_tools_and_incidents() {
    let hub = TestHub::start().await;
    let installation = register(&hub).await;
    let (_, session) = new_account(&hub, "Alex").await;
    let cookie = account_cookie(&hub, "Alex").await;
    switch(&hub, &cookie, true).await;
    let world = Uuid::new_v4();

    // one that went well, one that went wrong with a body stuck, one that failed its tool
    send(
        &hub,
        &installation,
        Some(&session),
        &report(world, 1, "account"),
    )
    .await;
    let mut stuck = report(world, 2, "account");
    stuck["request"]["kind"] = json!("play");
    stuck["request"]["outcome"] = json!("abandoned");
    stuck["request"]["message"] = json!("take my player and finish the game");
    stuck["request"]["signals"] = json!(["hand_taken", "body_stuck"]);
    stuck["incidents"] = json!([
        {"type": "stuck", "goal": "torches", "reason": "vertical shaft", "summary": "coal under the feet"},
        {"type": "stuck", "goal": "torches", "reason": "vertical shaft"},
    ]);
    stuck["images"] = json!([]);
    send(&hub, &installation, Some(&session), &stuck).await;
    let mut failing = report(world, 3, "account");
    failing["request"]["kind"] = json!("script");
    failing["request"]["message"] = json!("sort my chests with a script");
    failing["request"]["outcome"] = json!("failed");
    failing["request"]["signals"] = json!(["repeated_error"]);
    failing["claude"] = json!([
        {"ev": "answered", "tool": "run_script", "ok": false, "ms": 340, "why": "unknown function"},
        {"ev": "answered", "tool": "run_script", "ok": false, "ms": 300, "why": "unknown function"},
    ]);
    send(&hub, &installation, Some(&session), &failing).await;

    let moderator = staff_cookie(&hub, "Moddy", RoleArg::Moderator).await;
    let admin = staff_cookie(&hub, "Boss", RoleArg::Admin).await;
    for path in [
        "/v1/admin/claude/overview",
        "/v1/admin/claude/requests",
        "/v1/admin/claude/requests/1",
        "/v1/admin/claude/requests/1/text",
        "/v1/admin/claude/requests/1/images/before",
        "/v1/admin/claude/tools",
        "/v1/admin/claude/incidents",
        "/v1/admin/claude/digest",
        "/v1/admin/telemetry/senders",
    ] {
        assert_eq!(admin_get(&hub, path, "").await.status(), 401, "{path}");
        let refused = admin_get(&hub, path, &moderator).await;
        assert_eq!(refused.status(), 403, "{path}");
    }

    let overview = admin_json(&hub, "/v1/admin/claude/overview", &admin).await;
    let requests = overview["requests"].as_u64().unwrap();
    assert_eq!(requests, 3);
    assert_eq!(overview["with_signals"], 2);
    let well = overview["went_well"].as_f64().unwrap();
    assert!(well > 0. && well < 1., "{well}");
    let signals = overview["signals"].as_array().unwrap();
    assert!(signals.iter().any(|s| s["signal"] == "body_stuck"));

    // the filters
    let plays = admin_json(&hub, "/v1/admin/claude/requests?kind=play", &admin).await;
    let plays = plays["requests"].as_array().unwrap();
    assert!(!plays.is_empty() && plays.iter().all(|r| r["kind"] == "play"));
    let signalled = admin_json(&hub, "/v1/admin/claude/requests?signals=true", &admin).await;
    let signalled = signalled["requests"].as_array().unwrap();
    assert!(signalled
        .iter()
        .all(|r| !r["signals"].as_array().unwrap().is_empty()));
    assert!(signalled.len() < requests as usize);

    // the tool that failed comes first, marked
    let tools = admin_json(&hub, "/v1/admin/claude/tools", &admin).await;
    let first = &tools["tools"][0];
    assert_eq!(first["tool"], "run_script");
    assert_eq!(first["failing"], true);
    assert_eq!(first["top_failure"], "unknown function");

    // the incidents of the same goal and reason are one
    let incidents = admin_json(&hub, "/v1/admin/claude/incidents", &admin).await;
    let incidents = incidents["incidents"].as_array().unwrap();
    assert_eq!(incidents.len(), 1);
    assert_eq!(incidents[0]["times"], 2);
    assert_eq!(incidents[0]["players"], 1);

    // a request whole, its images, its text
    let id = plays[0]["id"].as_i64().unwrap();
    let whole = admin_json(&hub, &format!("/v1/admin/claude/requests/{id}"), &admin).await;
    assert_eq!(whole["session"]["seed"], "2640073401");
    assert!(whole["case"].as_str().unwrap().contains("2640073401"));
    let well_id = admin_json(&hub, "/v1/admin/claude/requests?kind=build", &admin).await;
    let well_id = well_id["requests"][0]["id"].as_i64().unwrap();
    let picture = admin_get(
        &hub,
        &format!("/v1/admin/claude/requests/{well_id}/images/after"),
        &admin,
    )
    .await;
    assert_eq!(picture.status(), 200);
    assert_eq!(picture.headers()[header::CONTENT_TYPE], "image/jpeg");
    assert!(bytes(picture).await.starts_with(&[0xFF, 0xD8, 0xFF]));
    let missing = admin_get(&hub, "/v1/admin/claude/requests/999999", &admin).await;
    assert_eq!(missing.status(), 404);

    // the digest puts what went wrong first
    let digest = admin_get(&hub, "/v1/admin/claude/digest", &admin).await;
    assert_eq!(digest.status(), 200);
    let digest = String::from_utf8(bytes(digest).await).unwrap();
    let wrong = digest.find("take my player").unwrap();
    assert!(wrong < digest.find("## Tools").unwrap(), "{digest}");
    assert!(!digest.contains("build me a small house"), "{digest}");

    // who sends what
    let senders = admin_json(&hub, "/v1/admin/telemetry/senders", &admin).await;
    let alex = senders["senders"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["player"] == "Alex")
        .unwrap()
        .clone();
    assert_eq!(alex["claude"]["state"], "account_on");
    assert_eq!(alex["performance"]["state"], "account_off");
    assert!(alex["claude"]["bytes"].as_i64().unwrap() > 0);
}
