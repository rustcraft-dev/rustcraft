//! The Reach page against a database: the collectors' numbers kept once however often they
//! run, a source refused without stopping the others, the sign-ins, the downloads of the Forge
//! and the launches counted, and the admin's reads.

mod common;

use std::{net::SocketAddr, sync::Arc};

use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{header, Request, Response, StatusCode},
    routing::get,
    Json, Router,
};
use common::TestHub;
use ed25519_dalek::{Signer, SigningKey};
use http_body_util::BodyExt;
use rustcraft_hub::{
    admin,
    config::RoleArg,
    reach::{self, github, hub, parse_day, Endpoints, Reach, Row, Tokens},
    router,
    ship::{forge::Forge, Ship},
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use time::{Duration, OffsetDateTime};
use tower::ServiceExt;

const PASSWORD: &str = "correct horse battery staple";
const PEER: &str = "203.0.113.1:4000";

/// The JSON of an answer that must be a success: its status and text otherwise.
async fn body(response: Response<Body>) -> Value {
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    assert!(
        status.is_success(),
        "{status}: {}",
        String::from_utf8_lossy(&bytes)
    );
    serde_json::from_slice(&bytes).unwrap()
}

async fn value(db: &sqlx::PgPool, source: &str, metric: &str, key: &str) -> Option<i64> {
    sqlx::query_scalar(
        "SELECT sum(value)::bigint FROM reach_daily WHERE source = $1 AND metric = $2 AND key = $3",
    )
    .bind(source)
    .bind(metric)
    .bind(key)
    .fetch_one(db)
    .await
    .unwrap()
}

async fn rows(db: &sqlx::PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM reach_daily")
        .fetch_one(db)
        .await
        .unwrap()
}

fn fixtures() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/reach/fixtures")
}

fn fixture(name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(fixtures().join(name)).unwrap()).unwrap()
}

/// Serves `app` on a port of this machine; its address.
async fn serve(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{address}")
}

#[tokio::test]
async fn writing_the_numbers_of_a_day_twice_changes_nothing() {
    let hub = TestHub::start().await;
    let db = &hub.state.db;
    let day = parse_day("2026-12-17").unwrap();
    let first = [
        Row::new(day, "views", "", 10),
        Row::new(day, "referrer_views", "Google", 5),
    ];
    reach::store(db, "github_traffic", &first).await.unwrap();
    reach::store(db, "github_traffic", &first).await.unwrap();
    assert_eq!(rows(db).await, first.len() as i64);
    assert_eq!(value(db, "github_traffic", "views", "").await, Some(10));
    // a later read of the same day replaces its number
    reach::store(db, "github_traffic", &[Row::new(day, "views", "", 12)])
        .await
        .unwrap();
    assert_eq!(value(db, "github_traffic", "views", "").await, Some(12));
    // a count of the hub's own tables never goes down
    reach::store_max(db, "hub", &[Row::new(day, "players", "", 7)])
        .await
        .unwrap();
    reach::store_max(db, "hub", &[Row::new(day, "players", "", 3)])
        .await
        .unwrap();
    assert_eq!(value(db, "hub", "players", "").await, Some(7));
    // a counter adds one each time
    reach::count(db, day, "forge", "download", "stable/linux-x86_64/0.29")
        .await
        .unwrap();
    reach::count(db, day, "forge", "download", "stable/linux-x86_64/0.29")
        .await
        .unwrap();
    assert_eq!(
        value(db, "forge", "download", "stable/linux-x86_64/0.29").await,
        Some(2)
    );
}

#[tokio::test]
async fn the_saved_traffic_is_imported_once_however_often_it_is_run() {
    let hub = TestHub::start().await;
    let db = &hub.state.db;
    let root = std::env::temp_dir().join(format!("hub-reach-{}", uuid::Uuid::new_v4()));
    let day = root.join("2026-12-17");
    std::fs::create_dir_all(&day).unwrap();
    for name in ["traffic_views.json", "traffic_popular_referrers.json"] {
        std::fs::copy(fixtures().join(name), day.join(name)).unwrap();
    }
    reach::import::run(db, &root).await.unwrap();
    let once = rows(db).await;
    assert!(once > 0);
    reach::import::run(db, &root).await.unwrap();
    assert_eq!(rows(db).await, once);
    let views = fixture("traffic_views.json");
    assert_eq!(
        sqlx::query_scalar::<_, Option<i64>>(
            "SELECT sum(value)::bigint FROM reach_daily WHERE metric = 'views'"
        )
        .fetch_one(db)
        .await
        .unwrap(),
        views["count"].as_i64()
    );
    std::fs::remove_dir_all(root).unwrap();
}

/// A GitHub that shows its stars and releases and refuses its traffic, as to a token without
/// Administration read.
async fn github_without_traffic() -> String {
    let stars = fixture("stargazers.json");
    let releases = fixture("releases.json");
    let refused = || async {
        (
            StatusCode::FORBIDDEN,
            Json(json!({"message": "Resource not accessible by personal access token"})),
        )
    };
    serve(
        Router::new()
            .route(
                "/repos/rustcraft-dev/rustcraft",
                get(|| async { Json(json!({"stargazers_count": 4})) }),
            )
            .route(
                "/repos/rustcraft-dev/rustcraft/stargazers",
                get(move || async move { Json(stars) }),
            )
            .route(
                "/repos/rustcraft-dev/rustcraft/releases",
                get(move || async move { Json(releases) }),
            )
            .route(
                "/repos/rustcraft-dev/rustcraft/traffic/{*rest}",
                get(refused),
            ),
    )
    .await
}

#[tokio::test]
async fn traffic_refused_leaves_the_stars_and_releases_read() {
    let hub = TestHub::start().await;
    let db = &hub.state.db;
    let api = github_without_traffic().await;
    let reach = Reach::new(
        Endpoints {
            github: Some(api),
            ..Default::default()
        },
        Tokens {
            github: Some("a-token-of-the-test".into()),
            ..Default::default()
        },
        reach::DEFAULT_DISCORD_GUILD.into(),
        reach::DEFAULT_CLOUDFLARE_ZONE.into(),
    );
    let now = OffsetDateTime::now_utc();
    let outcomes = reach::run_once(db, &reach, now).await;
    let of = |source: &str| {
        outcomes
            .iter()
            .find(|(s, _)| *s == source)
            .unwrap()
            .1
            .clone()
    };
    assert_eq!(of(reach::GITHUB), reach::Outcome::Ok);
    assert_eq!(
        of(reach::GITHUB_TRAFFIC),
        reach::Outcome::Blocked(github::NO_ADMINISTRATION.into())
    );
    // the sources without a token are blocked, the hub's own table read
    assert_eq!(of(reach::DISCORD).status(), "error"); // offline in this test
    assert_eq!(of(reach::HUB), reach::Outcome::Ok);
    let stars = fixture("stargazers.json");
    assert_eq!(
        value(db, "github", "stars", "").await,
        Some(stars.as_array().unwrap().len() as i64)
    );
    assert!(value(
        db,
        "github",
        "release_downloads",
        "v0.28/rustcraft-linux-x86_64.tar.gz"
    )
    .await
    .is_some());
    // run again: nothing doubles
    let once = rows(db).await;
    reach::run_once(db, &reach, now).await;
    assert_eq!(rows(db).await, once);
    let state: (String, Option<String>) =
        sqlx::query_as("SELECT status, reason FROM reach_sources WHERE source = 'github_traffic'")
            .fetch_one(db)
            .await
            .unwrap();
    assert_eq!(state.0, "blocked");
    assert_eq!(state.1.as_deref(), Some(github::NO_ADMINISTRATION));
}

/// A new account: its game token.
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
async fn an_account_is_seen_once_a_day_however_often_it_plays() {
    let hub = TestHub::start().await;
    let db = &hub.state.db;
    let token = sign_up(&hub, "Wanderer").await;
    for _ in 0..3 {
        let response = hub.get_with("/v1/me", &format!("Bearer {token}")).await;
        assert_eq!(response.status(), 200);
    }
    let seen: i64 = sqlx::query_scalar("SELECT count(*) FROM signins_daily")
        .fetch_one(db)
        .await
        .unwrap();
    assert_eq!(seen, 1);
    // a day beyond the purge's goes, a recent one stays
    let today = OffsetDateTime::now_utc().date();
    sqlx::query("UPDATE signins_daily SET day = $1")
        .bind(today - Duration::days(hub::SIGNINS_DAYS + 1))
        .execute(db)
        .await
        .unwrap();
    assert_eq!(hub::purge_signins(db, today).await.unwrap(), 1);
}

#[tokio::test]
async fn a_launch_is_counted_by_day_and_a_wrong_one_refused() {
    let hub = TestHub::start().await;
    let db = &hub.state.db;
    let launch = |body: Value| hub.send("POST", "/v1/reach/launch", PEER, None, Some(body));
    let good = json!({"kind": "first", "version": "0.30", "platform": "linux-x86_64"});
    assert_eq!(launch(good.clone()).await.status(), 204);
    assert_eq!(launch(good).await.status(), 204);
    assert_eq!(
        value(db, "launcher", "launch", "first/linux-x86_64/0.30").await,
        Some(2)
    );
    for wrong in [
        json!({"kind": "crash", "version": "0.30", "platform": "linux-x86_64"}),
        json!({"kind": "first", "version": "x".repeat(100), "platform": "linux-x86_64"}),
        json!({"kind": "first", "version": "0.30", "platform": "../etc"}),
        json!({"kind": "first"}),
    ] {
        assert_eq!(launch(wrong.clone()).await.status(), 400, "{wrong}");
    }
    // one address is not counted without end
    let mut limited = false;
    for _ in 0..rustcraft_hub::ratelimit::REACH_LAUNCHES + 1 {
        let body = json!({"kind": "update", "version": "0.31", "platform": "linux-x86_64"});
        if launch(body).await.status() == 429 {
            limited = true;
        }
    }
    assert!(limited);
    let counted = value(db, "launcher", "launch", "update/linux-x86_64/0.31")
        .await
        .unwrap();
    assert!(counted < rustcraft_hub::ratelimit::REACH_LAUNCHES as i64 + 1);
}

/// A Forge whose manifests `key` signs, with a stable release of a game's archive, a launcher's
/// file and an installer; its address and the release's version.
async fn forge(key: &SigningKey) -> (String, &'static str) {
    const VERSION: &str = "0.29.0";
    let sha = "ab".repeat(32);
    let blob =
        |name: &str| json!({"name": name, "sha256": sha, "size": 10, "encoding": "identity"});
    let release = json!({
        "schema": 1, "kind": "release", "version": VERSION, "channel": "stable",
        "commit": "3dd695b1c2e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8", "built_at": "2026-12-15T01:12:09Z",
        "platforms": {"linux-x86_64": {"archive": blob("rustcraft-linux-x86_64.tar.gz"), "files": []}},
        "launcher": {"version": "0.9",
            "files": {"linux-x86_64-appimage": blob("rustcraft-launcher-linux-x86_64.AppImage")},
            "installers": {"windows-x86_64": blob("rustcraft-launcher-windows-x86_64-setup.exe")}}
    });
    let channel = json!({"schema": 1, "kind": "channel", "channel": "stable",
        "releases": [{"version": VERSION}], "withdrawn": []});
    let signed = |path: &str, value: &Value| {
        let bytes = serde_json::to_vec(value).unwrap();
        let message = format!(
            "rustcraft-forge-manifest\n{path}\n{}\n",
            hex::encode(Sha256::digest(&bytes))
        );
        let signature = format!("{}\n", hex::encode(key.sign(message.as_bytes()).to_bytes()));
        (bytes, signature)
    };
    let (channel, channel_sig) = signed("channels/stable.json", &channel);
    let release_path = format!("releases/{VERSION}.json");
    let (release, release_sig) = signed(&release_path, &release);
    let app = Router::new()
        .route(
            "/v1/channels/stable.json",
            get(move || async move { channel }),
        )
        .route(
            "/v1/channels/stable.json.sig",
            get(move || async move { channel_sig }),
        )
        .route(
            &format!("/v1/{release_path}"),
            get(move || async move { release }),
        )
        .route(
            &format!("/v1/{release_path}.sig"),
            get(move || async move { release_sig }),
        );
    (serve(app).await, VERSION)
}

async fn get_from(app: &Router, path: &str) -> Response<Body> {
    let mut request = Request::get(path).body(Body::empty()).unwrap();
    request
        .extensions_mut()
        .insert(ConnectInfo(PEER.parse::<SocketAddr>().unwrap()));
    app.clone().oneshot(request).await.unwrap()
}

#[tokio::test]
async fn a_download_is_counted_and_sent_to_its_file_on_the_forge() {
    let hub = TestHub::start().await;
    let key = SigningKey::from_bytes(&rand::random());
    let (url, version) = forge(&key).await;
    let mut state = hub.state.clone();
    state.ship = Arc::new(Ship::with_forge(Forge::with_key(
        Some(url.clone()),
        key.verifying_key(),
    )));
    let app = router(state);
    for (platform, file) in [
        ("linux-x86_64", "rustcraft-linux-x86_64.tar.gz"),
        (
            "launcher-linux-x86_64-appimage",
            "rustcraft-launcher-linux-x86_64.AppImage",
        ),
        (
            "installer-windows-x86_64",
            "rustcraft-launcher-windows-x86_64-setup.exe",
        ),
    ] {
        let response = get_from(&app, &format!("/get/stable/{platform}")).await;
        assert_eq!(response.status(), 302, "{platform}");
        let location = response.headers()[header::LOCATION].to_str().unwrap();
        assert!(
            location.starts_with(&url) && location.ends_with(file),
            "{location}"
        );
        assert_eq!(
            value(
                &hub.state.db,
                "forge",
                "download",
                &format!("stable/{platform}/{version}")
            )
            .await,
            Some(1)
        );
    }
    // a platform the release lacks, a channel the Forge lacks or that does not exist
    for path in [
        "/get/stable/plan9-mips",
        "/get/nightly/linux-x86_64",
        "/get/beta/linux-x86_64",
    ] {
        assert_eq!(get_from(&app, path).await.status(), 404, "{path}");
    }
    // a Forge whose signature does not hold sends nobody anywhere
    let mut forged = hub.state.clone();
    forged.ship = Arc::new(Ship::with_forge(Forge::with_key(
        Some(url),
        SigningKey::from_bytes(&rand::random()).verifying_key(),
    )));
    let response = get_from(&router(forged), "/get/stable/linux-x86_64").await;
    assert_eq!(response.status(), 503);
    // the hub of the tests reads no Forge at all
    assert_eq!(
        get_from(&hub.app, "/get/stable/linux-x86_64")
            .await
            .status(),
        503
    );
}

/// A new account with `role`, logged in to the web admin: its `Cookie` header.
async fn staff_cookie(hub: &TestHub, username: &str, role: RoleArg) -> String {
    sign_up(hub, username).await;
    admin::grant(&hub.state.db, username, role, None)
        .await
        .unwrap();
    let mut login = Request::post("/v1/admin/session")
        .header("x-rustcraft-admin", "1")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"username": username, "password": PASSWORD}).to_string(),
        ))
        .unwrap();
    login
        .extensions_mut()
        .insert(ConnectInfo(PEER.parse::<SocketAddr>().unwrap()));
    let response = hub.app.clone().oneshot(login).await.unwrap();
    assert_eq!(response.status(), 200);
    let set_cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    set_cookie.split(';').next().unwrap().to_owned()
}

async fn admin_get(hub: &TestHub, path: &str, cookie: Option<&str>) -> Response<Body> {
    let mut request = Request::get(path);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let mut request = request.body(Body::empty()).unwrap();
    request
        .extensions_mut()
        .insert(ConnectInfo(PEER.parse::<SocketAddr>().unwrap()));
    hub.app.clone().oneshot(request).await.unwrap()
}

#[tokio::test]
async fn the_reach_page_is_an_admins_and_invents_no_number() {
    let hub = TestHub::start().await;
    let moderator = staff_cookie(&hub, "Moddy", RoleArg::Moderator).await;
    for path in ["/v1/admin/reach/summary", "/v1/admin/reach/details"] {
        assert_eq!(admin_get(&hub, path, None).await.status(), 401, "{path}");
        assert_eq!(
            admin_get(&hub, path, Some(&moderator)).await.status(),
            403,
            "{path}"
        );
    }
    let cookie = staff_cookie(&hub, "Boss", RoleArg::Admin).await;
    assert_eq!(
        admin_get(&hub, "/v1/admin/reach/summary?days=7", Some(&cookie))
            .await
            .status(),
        400
    );
    // nothing collected: every source but the hub's accounts says why it has no number
    let summary =
        body(admin_get(&hub, "/v1/admin/reach/summary?days=90", Some(&cookie)).await).await;
    assert_eq!(summary["daily"].as_array().unwrap().len(), 90); // hygiene: the 90 days the request asked for, not content
    for kpi in summary["week"]["kpis"].as_array().unwrap() {
        if kpi["value"].is_null() {
            assert_ne!(kpi["status"], "ok", "{kpi}");
        } else {
            assert_eq!(kpi["status"], "ok", "{kpi}");
        }
    }
    let site = summary["week"]["kpis"]
        .as_array()
        .unwrap()
        .iter()
        .find(|kpi| kpi["id"] == "site_visitors")
        .unwrap();
    assert!(site["value"].is_null());
    assert!(summary["daily"]
        .as_array()
        .unwrap()
        .iter()
        .all(|day| day["site_visitors"].is_null() && day["new_accounts"].is_number()));
    // the accounts made today (the two of staff) are counted on their day
    let today = &summary["daily"].as_array().unwrap().last().unwrap();
    assert!(today["new_accounts"].as_i64().unwrap() >= 2);
    let sources: Vec<&str> = summary["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|source| source["source"].as_str().unwrap())
        .collect();
    for wanted in [
        "github",
        "github_traffic",
        "discord",
        "cloudflare",
        "forge",
        "launcher",
        "hub",
    ] {
        assert!(sources.contains(&wanted), "{wanted}");
    }

    // once numbers are there, they show
    let db = &hub.state.db;
    let now = OffsetDateTime::now_utc();
    let yesterday = now.date() - Duration::days(1);
    reach::store(
        db,
        "github_traffic",
        &[Row::new(yesterday, "view_uniques", "", 9)],
    )
    .await
    .unwrap();
    reach::store(
        db,
        "github_traffic",
        &[Row::new(yesterday, "referrer_views", "Google", 4)],
    )
    .await
    .unwrap();
    reach::count(
        db,
        yesterday,
        "forge",
        "download",
        "stable/linux-x86_64/0.29",
    )
    .await
    .unwrap();
    let summary = body(admin_get(&hub, "/v1/admin/reach/summary", Some(&cookie)).await).await;
    let kpi = |id: &str| {
        summary["week"]["kpis"]
            .as_array()
            .unwrap()
            .iter()
            .find(|kpi| kpi["id"] == id)
            .unwrap()
            .clone()
    };
    assert_eq!(kpi("github_visitors")["value"], 9.0);
    assert_eq!(kpi("downloads")["value"], 1.0);
    let details = body(admin_get(&hub, "/v1/admin/reach/details", Some(&cookie)).await).await;
    assert_eq!(details["traffic_day"], yesterday.to_string());
    assert_eq!(details["referrers"][0]["referrer"], "Google");
    assert_eq!(
        details["downloads_by"]["platform"][0]["key"],
        "linux-x86_64"
    );
    assert!(details["retention"]
        .as_array()
        .unwrap()
        .iter()
        .all(|week| week["week"].is_string()));
}

/// A GitHub that refuses the list of its stargazers to the token, as it does to a fine-grained
/// one, and shows the rest.
async fn github_without_stargazers(total: i64) -> String {
    let releases = fixture("releases.json");
    serve(
        Router::new()
            .route(
                "/repos/rustcraft-dev/rustcraft",
                get(move || async move { Json(json!({"stargazers_count": total})) }),
            )
            .route(
                "/repos/rustcraft-dev/rustcraft/stargazers",
                get(|| async {
                    (
                        StatusCode::FORBIDDEN,
                        Json(
                            json!({"message": "Resource not accessible by personal access token"}),
                        ),
                    )
                }),
            )
            .route(
                "/repos/rustcraft-dev/rustcraft/releases",
                get(move || async move { Json(releases) }),
            ),
    )
    .await
}

#[tokio::test]
async fn stargazers_refused_count_the_new_stars_from_the_total() {
    let hub = TestHub::start().await;
    let db = &hub.state.db;
    let now = OffsetDateTime::now_utc();
    let today = now.date();
    // stars kept from before, as a list read once by hand leaves them
    let kept = [Row::new(today - Duration::days(3), "stars", "", 2)];
    reach::store(db, reach::GITHUB, &kept).await.unwrap();
    let reach_with = |api: String| {
        Reach::new(
            Endpoints {
                github: Some(api),
                ..Default::default()
            },
            Tokens {
                github: Some("a-token-of-the-test".into()),
                ..Default::default()
            },
            reach::DEFAULT_DISCORD_GUILD.into(),
            reach::DEFAULT_CLOUDFLARE_ZONE.into(),
        )
    };
    let total = 5;
    let reach = reach_with(github_without_stargazers(total).await);
    let outcomes = reach::run_once(db, &reach, now).await;
    let github = outcomes.iter().find(|(s, _)| *s == reach::GITHUB).unwrap();
    assert_eq!(github.1, reach::Outcome::Ok);
    // the days add up to the total, and a second run the same day doubles nothing
    assert_eq!(value(db, "github", "stars", "").await, Some(total));
    reach::run_once(db, &reach, now).await;
    assert_eq!(value(db, "github", "stars", "").await, Some(total));
    // a star taken back the same day lowers the day, never the days before
    let reach = reach_with(github_without_stargazers(total - 1).await);
    reach::run_once(db, &reach, now).await;
    assert_eq!(value(db, "github", "stars", "").await, Some(total - 1));
}
