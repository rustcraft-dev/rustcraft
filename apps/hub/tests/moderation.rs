//! The moderation of the official network: mutes in the realms' config, the players' reports,
//! and the web admin's Network page.

mod common;

use common::{
    admin_call, muted_in_config, new_account, new_admin, realm_call, running_lobby, TestHub,
    BASE_PORT, PEER,
};
use rustcraft_hub::network::{self, moderation::REPORTS_PER_HOUR};
use serde_json::json;
use uuid::Uuid;

/// The last audit row: (actor, action, account).
async fn last_audit(hub: &TestHub) -> (String, String, Option<Uuid>) {
    sqlx::query_as("SELECT actor, action, account_id FROM audit_log ORDER BY id DESC LIMIT 1")
        .fetch_one(&hub.state.db)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_muted_account_is_in_the_config_of_the_network_s_realms_until_unmuted() {
    let hub = TestHub::start().await;
    let (_, cookie) = new_admin(&hub, "Ada").await;
    let (sam, _) = new_account(&hub, "Sam").await;
    let lobby = running_lobby(&hub, 1).await;
    assert_eq!(muted_in_config(&hub, lobby).await, json!([]));

    // Muted by name, with a reason
    let (status, _) = admin_call(
        &hub,
        "PUT",
        "/v1/admin/network/mutes/sam",
        Some(&cookie),
        Some(json!({"reason": "  spam  "})),
    )
    .await;
    assert_eq!(status, 204);
    assert_eq!(muted_in_config(&hub, lobby).await, json!([sam]));
    assert_eq!(
        last_audit(&hub).await,
        (
            "admin:Ada".to_owned(),
            "network_muted".to_owned(),
            Some(sam)
        )
    );
    let (_, list) = admin_call(
        &hub,
        "GET",
        "/v1/admin/moderation/inbox",
        Some(&cookie),
        None,
    )
    .await;
    let mutes = list["mutes"].as_array().unwrap();
    assert_eq!(mutes.len(), 1);
    assert_eq!(mutes[0]["account"], json!({"id": sam, "username": "Sam"}));
    assert_eq!(mutes[0]["reason"], "spam");
    assert_eq!(mutes[0]["muted_by"], "admin:Ada");

    // Twice is refused, as is an account that does not exist, and a reason too long
    let path = format!("/v1/admin/network/mutes/{sam}");
    let (status, _) = admin_call(&hub, "PUT", &path, Some(&cookie), Some(json!({}))).await;
    assert_eq!(status, 400);
    let (status, _) = admin_call(
        &hub,
        "PUT",
        "/v1/admin/network/mutes/nobody",
        Some(&cookie),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, 404);
    new_account(&hub, "Lee").await;
    let (status, _) = admin_call(
        &hub,
        "PUT",
        "/v1/admin/network/mutes/Lee",
        Some(&cookie),
        Some(json!({"reason": "x".repeat(201)})),
    )
    .await;
    assert_eq!(status, 400);

    // Without a session, nothing
    let (status, _) = admin_call(&hub, "GET", "/v1/admin/moderation/inbox", None, None).await;
    assert_eq!(status, 401);

    // Unmuted, the config lists nobody again
    let (status, _) = admin_call(&hub, "DELETE", &path, Some(&cookie), None).await;
    assert_eq!(status, 204);
    assert_eq!(muted_in_config(&hub, lobby).await, json!([]));
    assert_eq!(last_audit(&hub).await.1, "network_unmuted");
    let (status, _) = admin_call(&hub, "DELETE", &path, Some(&cookie), None).await;
    assert_eq!(status, 404);
}

#[tokio::test]
async fn a_network_server_writes_reports_that_the_admins_read_and_resolve() {
    let hub = TestHub::start().await;
    let (_, cookie) = new_admin(&hub, "Ada").await;
    let (alex, alex_session) = new_account(&hub, "Alex").await;
    let (sam, _) = new_account(&hub, "Sam").await;
    let lobby = running_lobby(&hub, 2).await;
    let report = |reason: &str| json!({"reporter": alex, "reported": sam, "reason": reason});

    let (status, _) = realm_call(
        &hub,
        "POST",
        "/v1/network/reports",
        lobby,
        Some(report("  insults in the chat ")),
    )
    .await;
    assert_eq!(status, 201);

    // Refused: no reason, a reason too long, oneself, an unknown account
    for wrong in [
        report("   "),
        report(&"x".repeat(201)),
        json!({"reporter": alex, "reported": alex, "reason": "me"}),
    ] {
        let (status, _) = realm_call(
            &hub,
            "POST",
            "/v1/network/reports",
            lobby,
            Some(wrong.clone()),
        )
        .await;
        assert_eq!(status, 400, "{wrong}");
    }
    let unknown = json!({"reporter": alex, "reported": Uuid::new_v4(), "reason": "who"});
    let (status, _) = realm_call(&hub, "POST", "/v1/network/reports", lobby, Some(unknown)).await;
    assert_eq!(status, 404);
    // Only a server of the network reports, with its token: not a game session
    let response = hub
        .send(
            "POST",
            "/v1/network/reports",
            PEER,
            Some(&alex_session),
            Some(report("again")),
        )
        .await;
    assert_eq!(response.status(), 401);

    // The admins read it, with the names and the place
    let (status, page) = admin_call(
        &hub,
        "GET",
        "/v1/admin/moderation/inbox",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(page["cases"].as_array().unwrap().len(), 1);
    let reports = page["cases"][0]["reports"].as_array().unwrap();
    assert_eq!(reports.len(), 1);
    let first = &reports[0];
    assert_eq!(first["reporter"], json!({"id": alex, "username": "Alex"}));
    assert_eq!(first["reported"], json!({"id": sam, "username": "Sam"}));
    assert_eq!(first["reason"], "insults in the chat");
    assert_eq!(first["place"], "lobby");
    assert_eq!(first["realm_id"], json!(lobby));
    assert_eq!(first["reported_muted"], false);
    assert!(first["resolved_at"].is_null());

    // Resolved, it leaves the open ones but stays in the file
    let resolve = format!("/v1/admin/moderation/players/{sam}/resolve");
    let (status, _) = admin_call(&hub, "POST", &resolve, Some(&cookie), None).await;
    assert_eq!(status, 200);
    assert_eq!(
        last_audit(&hub).await,
        (
            "admin:Ada".to_owned(),
            "network_reports_resolved".to_owned(),
            Some(sam)
        )
    );
    let (_, open) = admin_call(
        &hub,
        "GET",
        "/v1/admin/moderation/inbox",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(open["cases"], json!([]));
    let (_, file) = admin_call(
        &hub,
        "GET",
        &format!("/v1/admin/accounts/{sam}/file"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(file["reports_received"][0]["resolved_by"], "admin:Ada");
    let (status, _) = admin_call(&hub, "POST", &resolve, Some(&cookie), None).await;
    assert_eq!(status, 404);

    // A reporter sends a few an hour at most
    for _ in 1..REPORTS_PER_HOUR {
        let (status, _) = realm_call(
            &hub,
            "POST",
            "/v1/network/reports",
            lobby,
            Some(report("more")),
        )
        .await;
        assert_eq!(status, 201);
    }
    let (status, refusal) = realm_call(
        &hub,
        "POST",
        "/v1/network/reports",
        lobby,
        Some(report("more")),
    )
    .await;
    assert_eq!(
        (status, refusal["error"].as_str()),
        (429, Some("rate_limited"))
    );
}

#[tokio::test]
async fn the_network_page_lists_the_instances_apart_from_the_hosted_worlds() {
    let hub = TestHub::start().await;
    let (_, cookie) = new_admin(&hub, "Ada").await;
    let lobby = running_lobby(&hub, 3).await;
    let (game, _) = network::start_instance(&hub.state, Some("floor"))
        .await
        .unwrap();

    let (status, page) = admin_call(&hub, "GET", "/v1/admin/network", Some(&cookie), None).await;
    assert_eq!(status, 200);
    let instances = page["instances"].as_array().unwrap();
    assert_eq!(instances.len(), 2);
    assert_eq!(instances[0]["id"], json!(lobby));
    assert_eq!(instances[0]["kind"], "lobby");
    assert_eq!(instances[0]["state"], "running");
    assert_eq!(instances[0]["players"], 3);
    assert_eq!(instances[0]["port"], BASE_PORT);
    assert_eq!(instances[1]["id"], json!(game));
    assert_eq!(instances[1]["kind"], "game");
    assert_eq!(instances[1]["game"], "floor");
    assert_eq!(instances[1]["state"], "starting");
    assert_eq!(page["running"], 2);
    assert_eq!(page["max_running"], hub.state.realms.network_max_running);

    // They are not hosted worlds: not on the Worlds page, nor in their budget
    let (_, worlds) = admin_call(&hub, "GET", "/v1/admin/realms", Some(&cookie), None).await;
    assert_eq!(worlds["realms"], json!([]));
    let (_, overview) = admin_call(&hub, "GET", "/v1/admin/overview", Some(&cookie), None).await;
    assert_eq!(overview["running"], 0);
    assert_eq!(overview["network_running"], 2);
    assert_eq!(overview["realms"]["running"], 0);

    // An admin stops one as a world
    let (status, _) = admin_call(
        &hub,
        "POST",
        &format!("/v1/admin/realms/{lobby}/stop"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, 202);
    assert_eq!(last_audit(&hub).await.1, "realm_stopped");
}
