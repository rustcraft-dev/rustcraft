//! A test server takes the accounts of the official hub (`--accounts-from`, src/upstream.rs).

mod common;

use std::sync::Arc;

use axum::{body::Body, http::Response};
use common::TestHub;
use http_body_util::BodyExt;
use rustcraft_hub::{admin, config::RoleArg, router, upstream::Upstream};
use serde_json::{json, Value};

const PASSWORD: &str = "correct horse battery staple";
const PEER: &str = "203.0.113.1:4000";

async fn body(response: Response<Body>) -> Value {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

/// The official hub, served on a port of its own, and a test hub that takes its accounts.
async fn official_and_test() -> (TestHub, TestHub) {
    let official = TestHub::start().await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let app = official.app.clone();
    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        .unwrap();
    });
    let mut test = TestHub::start().await;
    test.state.upstream = Some(Arc::new(Upstream::new(&url).unwrap()));
    test.app = router(test.state.clone());
    (official, test)
}

async fn sign_up(hub: &TestHub, username: &str) -> String {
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
    body(response).await["session"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn a_token_of_the_official_hub_opens_a_session_on_the_test_server_with_its_roles() {
    let (official, test) = official_and_test().await;
    let token = sign_up(&official, "boss").await;
    admin::grant(&official.state.db, "boss", RoleArg::Admin, None)
        .await
        .unwrap();

    let me = test.send("GET", "/v1/me", PEER, Some(&token), None).await;
    assert_eq!(me.status(), 200);
    let me = body(me).await;
    assert_eq!(me["username"], "boss");
    let official_me = body(
        official
            .send("GET", "/v1/me", PEER, Some(&token), None)
            .await,
    )
    .await;
    assert_eq!(me["id"], official_me["id"]);
    assert_eq!(me["roles"], official_me["roles"]);

    // a token the official hub does not know (another hub's) opens nothing
    let unknown = sign_up(&TestHub::start().await, "nobody").await;
    let refused = test.send("GET", "/v1/me", PEER, Some(&unknown), None).await;
    assert_eq!(refused.status(), 401);
}

#[tokio::test]
async fn the_test_server_sends_sign_ups_and_logins_to_the_official_hub() {
    let (_official, test) = official_and_test().await;
    for (method, path) in [
        ("POST", "/v1/accounts"),
        ("POST", "/v1/sessions"),
        ("DELETE", "/v1/me"),
    ] {
        let response = test
            .send(
                method,
                path,
                PEER,
                None,
                Some(json!({"username": "x", "password": PASSWORD})),
            )
            .await;
        assert_eq!(response.status(), 308, "{method} {path}");
        let location = response.headers()["location"].to_str().unwrap();
        assert!(location.ends_with(path), "{location}");
    }
    let accounts: i64 = sqlx::query_scalar("SELECT count(*) FROM accounts")
        .fetch_one(&test.state.db)
        .await
        .unwrap();
    assert_eq!(accounts, 0);
}
