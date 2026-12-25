//! The web admin's Ship pages and the actions it asks for: who may read and ask, what the
//! update folder tells of the auto-update and of the machine's services, the requests left for
//! the machine's executor, and the refusals.

mod common;

use std::{path::Path, sync::Arc, time::Duration};

use axum::{body::Body, http::Response};
use common::{admin_request as call, body_or_null as body, staff_cookie as staff, TestHub};
use rustcraft_hub::{actions, config::RoleArg, router, update::Updates};
use serde_json::{json, Value};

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
    assert!(actions::watch_once(&hub.state, dir.path()).await.unwrap());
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

/// An action asked for, whose executor wrote `result`, `age` after it was asked.
async fn followed(result: Value, age: Duration) -> Value {
    let (hub, dir) = hub_with_updates().await;
    let admin = staff(&hub, "boss", RoleArg::Admin).await;
    let asked = json!({"kind": "timer.run", "target": "backup"});
    let id = body(ask(&hub, &admin, asked).await).await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    sqlx::query("UPDATE admin_actions SET at = now() - make_interval(secs => $1)")
        .bind(age.as_secs_f64())
        .execute(&hub.state.db)
        .await
        .unwrap();
    std::fs::create_dir_all(dir.path().join("actions")).unwrap();
    std::fs::write(
        dir.path().join(format!("actions/{id}.json")),
        result.to_string(),
    )
    .unwrap();
    actions::watch_once(&hub.state, dir.path()).await.unwrap();
    let path = "/v1/admin/machine/services";
    body(call(&hub, "GET", path, Some(&admin), None).await).await["actions"][0].clone()
}

#[tokio::test]
async fn an_action_whose_executor_died_in_the_middle_ends_failed() {
    let running = json!({"state": "running", "line": "building the site"});
    let young = followed(running.clone(), Duration::ZERO).await;
    assert_eq!(young["state"], "running");
    let left = followed(running, actions::STALE_AFTER + Duration::from_secs(60)).await;
    assert_eq!(left["state"], "failed");
    assert!(left["finished_at"].is_i64());
}

#[tokio::test]
async fn an_action_that_ended_while_the_hub_was_down_keeps_its_own_end() {
    let ended = 1_800_000_000;
    let done = json!({"state": "done", "line": "done", "finished_at": ended});
    let action = followed(done, Duration::from_secs(3600)).await;
    assert_eq!(action["finished_at"], ended);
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
    assert_eq!(
        ask(&hub, &admin, json!({"kind": "autoupdate.pause"}))
            .await
            .status(),
        404
    );
}
