//! The web admin's Ship pages and the actions it asks for: who may read and ask, what the
//! update folder tells of the auto-update and of the machine's services, the requests left for
//! the machine's executor, and the refusals.

mod common;

use std::{net::SocketAddr, path::Path, sync::Arc};

use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{header, Request as HttpRequest, Response},
};
use common::TestHub;
use http_body_util::BodyExt;
use rustcraft_hub::{admin, config::RoleArg, router, update::Updates};
use serde_json::{json, Value};
use tower::ServiceExt;

const PASSWORD: &str = "correct horse battery staple";
const PEER: &str = "203.0.113.1:4000";

async fn body(response: Response<Body>) -> Value {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

async fn call(
    hub: &TestHub,
    method: &str,
    path: &str,
    cookie: Option<&str>,
    json: Option<Value>,
) -> Response<Body> {
    let mut request = HttpRequest::builder()
        .method(method)
        .uri(path)
        .header("x-rustcraft-admin", "1");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let mut request = match json {
        Some(json) => request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json.to_string())),
        None => request.body(Body::empty()),
    }
    .unwrap();
    request
        .extensions_mut()
        .insert(ConnectInfo(PEER.parse::<SocketAddr>().unwrap()));
    hub.app.clone().oneshot(request).await.unwrap()
}

/// The `Cookie` header of a session of the web admin, as an admin or a moderator.
async fn staff(hub: &TestHub, username: &str, role: RoleArg) -> String {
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
    admin::grant(&hub.state.db, username, role, None)
        .await
        .unwrap();
    let response = call(
        hub,
        "POST",
        "/v1/admin/session",
        None,
        Some(json!({"username": username, "password": PASSWORD})),
    )
    .await;
    assert_eq!(response.status(), 200);
    let set_cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    set_cookie.split(';').next().unwrap().to_owned()
}

/// A folder of the test, removed with it.
struct Dir(std::path::PathBuf);

impl Dir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("hub-ship-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(path.join("request")).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A test hub with an update folder of its own.
async fn hub_with_updates() -> (TestHub, Dir) {
    let mut hub = TestHub::start().await;
    let dir = Dir::new();
    hub.state.updates = Some(Arc::new(Updates::new(dir.path().to_owned())));
    hub.app = router(hub.state.clone());
    (hub, dir)
}

#[tokio::test]
async fn the_ship_pages_are_an_admins_only() {
    let hub = TestHub::start().await;
    let moderator = staff(&hub, "mira", RoleArg::Moderator).await;
    let admin = staff(&hub, "boss", RoleArg::Admin).await;
    for path in [
        "/v1/admin/ship",
        "/v1/admin/forge",
        "/v1/admin/machine/services",
    ] {
        assert_eq!(
            call(&hub, "GET", path, None, None).await.status(),
            401,
            "{path}"
        );
        assert_eq!(
            call(&hub, "GET", path, Some(&moderator), None)
                .await
                .status(),
            403,
            "{path}"
        );
        assert_eq!(
            call(&hub, "GET", path, Some(&admin), None).await.status(),
            200,
            "{path}"
        );
    }
    let response = call(
        &hub,
        "POST",
        "/v1/admin/requests",
        Some(&moderator),
        Some(json!({"kind": "autoupdate.pause"})),
    )
    .await;
    assert_eq!(response.status(), 403);
}

#[tokio::test]
async fn without_github_nor_the_forge_the_pipeline_still_shows_the_machine() {
    let hub = TestHub::start().await;
    let admin = staff(&hub, "boss", RoleArg::Admin).await;
    let page = body(call(&hub, "GET", "/v1/admin/ship", Some(&admin), None).await).await;
    assert_eq!(page["main"], Value::Null);
    assert_eq!(page["check"], Value::Null);
    assert_eq!(page["forge"]["reachable"], false);
    assert!(page["vps"]["commit"].is_string());
    assert!(page["vps"]["protocol"].as_u64().unwrap() > 0);
    // no update folder: nothing to say of the auto-update
    assert_eq!(page["vps"]["autoupdate"], Value::Null);
    assert!(page["players"]["online"].is_i64());
    assert_eq!(page["commits"], json!([]));
}

#[tokio::test]
async fn the_pipeline_reads_the_autoupdate_and_the_forge_from_the_update_folder() {
    let (hub, dir) = hub_with_updates().await;
    let admin = staff(&hub, "boss", RoleArg::Admin).await;
    std::fs::write(
        dir.path().join("autoupdate.log"),
        "2026-12-15T08:00:00+00:00\tidle\tadf98445\tnothing changed\n\
         2026-12-15T08:43:59+00:00\tci-red\tad5217b6\tCheck failed: deploy-ok: failure\n",
    )
    .unwrap();
    std::fs::write(dir.path().join("autoupdate.paused"), "").unwrap();
    std::fs::write(
        dir.path().join("services.json"),
        json!({"at": 1, "forge": {"bytes": 2048, "blobs": 3, "disk_free": 99,
               "gc": {"last_run_at": 5, "last_freed": 7, "next_at": 9}}})
        .to_string(),
    )
    .unwrap();
    let page = body(call(&hub, "GET", "/v1/admin/ship", Some(&admin), None).await).await;
    let autoupdate = &page["vps"]["autoupdate"];
    assert_eq!(autoupdate["paused"], true);
    assert_eq!(autoupdate["last"]["verdict"], "ci-red");
    assert_eq!(autoupdate["last"]["sha"], "ad5217b6");
    assert_eq!(page["forge"]["blobs"], 3);
    assert!(page["needs_you"]
        .as_array()
        .unwrap()
        .iter()
        .any(|ask| ask["kind"] == "paused"));
    let forge = body(call(&hub, "GET", "/v1/admin/forge", Some(&admin), None).await).await;
    assert_eq!(forge["storage"]["bytes"], 2048);
    assert_eq!(forge["gc"]["last_freed"], 7);
    assert_eq!(forge["releases"], json!([]));
    // GitHub is not asked in the tests: what it would tell is null, not made up
    for part in ["next", "runs", "nightly"] {
        assert_eq!(forge[part], Value::Null, "{part}");
    }
}

async fn ask(hub: &TestHub, cookie: &str, ask: Value) -> Response<Body> {
    call(hub, "POST", "/v1/admin/requests", Some(cookie), Some(ask)).await
}

#[tokio::test]
async fn an_action_of_the_machine_is_left_for_its_executor_audited_and_followed() {
    let (hub, dir) = hub_with_updates().await;
    let admin = staff(&hub, "boss", RoleArg::Admin).await;
    let response = ask(
        &hub,
        &admin,
        json!({"kind": "timer.run", "target": "backup"}),
    )
    .await;
    assert_eq!(response.status(), 202);
    let id = body(response).await["id"].as_str().unwrap().to_owned();
    assert!(id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit()));
    // the request names the entries of the lists, and the admin
    let request: Value = serde_json::from_slice(
        &std::fs::read(dir.path().join(format!("request/action-{id}.json"))).unwrap(),
    )
    .unwrap();
    assert_eq!(request["kind"], "timer.run");
    assert_eq!(request["target"], "backup");
    assert_eq!(request["by"], "boss");
    let (action, details): (String, Value) =
        sqlx::query_as("SELECT action, details FROM audit_log ORDER BY id DESC LIMIT 1")
            .fetch_one(&hub.state.db)
            .await
            .unwrap();
    assert_eq!(action, "admin_action_requested");
    assert_eq!(details["id"], id.as_str());
    // one of its family at a time
    let busy = ask(
        &hub,
        &admin,
        json!({"kind": "timer.pause", "target": "codebase"}),
    )
    .await;
    assert_eq!(busy.status(), 409);
    let services = body(
        call(
            &hub,
            "GET",
            "/v1/admin/machine/services",
            Some(&admin),
            None,
        )
        .await,
    )
    .await;
    assert_eq!(services["actions"][0]["id"], id.as_str());
    assert_eq!(services["actions"][0]["state"], "queued");
    // the executor ends it
    std::fs::create_dir_all(dir.path().join("actions")).unwrap();
    std::fs::write(
        dir.path().join(format!("actions/{id}.json")),
        json!({"id": id, "state": "done", "line": "started rustcraft-backup.service"}).to_string(),
    )
    .unwrap();
    assert!(rustcraft_hub::actions::watch_once(&hub.state, dir.path())
        .await
        .unwrap());
    let services = body(
        call(
            &hub,
            "GET",
            "/v1/admin/machine/services",
            Some(&admin),
            None,
        )
        .await,
    )
    .await;
    assert_eq!(services["actions"][0]["state"], "done");
    assert!(services["actions"][0]["finished_at"].is_i64());
    assert_eq!(
        ask(
            &hub,
            &admin,
            json!({"kind": "timer.pause", "target": "codebase"})
        )
        .await
        .status(),
        202
    );
}

#[tokio::test]
async fn an_action_off_the_lists_or_unconfirmed_is_refused_and_nothing_is_written() {
    let (hub, dir) = hub_with_updates().await;
    let admin = staff(&hub, "boss", RoleArg::Admin).await;
    for refused in [
        json!({"kind": "shell", "target": "reboot"}),
        json!({"kind": "timer.run", "target": "ssh"}),
        json!({"kind": "timer.run", "target": "backup; reboot"}),
        json!({"kind": "container.restart", "target": "hub", "confirm": "restart"}),
        json!({"kind": "container.restart", "target": "realm-agent"}),
        json!({"kind": "container.restart", "target": "realm-agent", "confirm": "yes"}),
        json!({"kind": "forge.gc", "target": "run"}),
        json!({"kind": "cache.purge", "target": "example.com/", "confirm": "purge"}),
        json!({"kind": "autoupdate.pause", "extra": 1}),
        // only a release takes params, and only its own
        json!({"kind": "autoupdate.pause", "params": {"summary": "x"}}),
        json!({"kind": "timer.run", "target": "backup", "params": {"rm": "-rf"}}),
    ] {
        let response = ask(&hub, &admin, refused.clone()).await;
        assert!(
            [400, 422].contains(&response.status().as_u16()),
            "{refused}: {}",
            response.status()
        );
    }
    assert_eq!(
        std::fs::read_dir(dir.path().join("request"))
            .unwrap()
            .count(),
        0
    );
    // a dry run of the collector needs no word
    assert_eq!(
        ask(
            &hub,
            &admin,
            json!({"kind": "forge.gc", "target": "dry-run"})
        )
        .await
        .status(),
        202
    );
}

#[tokio::test]
async fn without_a_github_token_or_an_update_folder_the_actions_say_so() {
    let hub = TestHub::start().await;
    let admin = staff(&hub, "boss", RoleArg::Admin).await;
    for github in [
        json!({"kind": "nightly.start"}),
        json!({"kind": "check.rerun", "target": "42"}),
        json!({"kind": "nightly.pause"}),
        json!({"kind": "release.start", "target": "0.30", "confirm": "v0.30",
               "params": {"nightly": "0.30.0-nightly.20261216", "summary": "A summary."}}),
        json!({"kind": "forge.restore", "target": "0.29.0", "confirm": "restore"}),
    ] {
        assert_eq!(
            ask(&hub, &admin, github.clone()).await.status(),
            503,
            "{github}"
        );
    }
    // an admin of before New release is told what replaced promote, whatever the token
    let promote = ask(
        &hub,
        &admin,
        json!({"kind": "forge.promote", "target": "0.30.0-nightly.20261215", "confirm": "promote"}),
    )
    .await;
    assert_eq!(promote.status(), 400);
    assert!(body(promote).await["message"]
        .as_str()
        .unwrap()
        .contains("release.start"));
    assert_eq!(
        ask(&hub, &admin, json!({"kind": "autoupdate.pause"}))
            .await
            .status(),
        404
    );
}
