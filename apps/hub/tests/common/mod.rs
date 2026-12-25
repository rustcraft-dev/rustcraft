//! A router over a fresh database, dropped with the `TestHub` when the test passes. A failing
//! test leaves it behind (the Cranelift dev build runs no cleanup on a panic), and the next run
//! drops it.

// Each test file uses some of the helpers only.
#![allow(dead_code)]

pub mod seed;

use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, OnceLock,
    },
    time::Instant,
};

use axum::{
    body::Body,
    extract::ConnectInfo,
    http::{header, Request, Response},
    Router,
};
use ed25519_dalek::SigningKey;
use http_body_util::BodyExt;
use rustcraft_agent_protocol::{RealmState, Request as AgentRequest, Response as AgentResponse};
use rustcraft_hub::{
    admin,
    config::RoleArg,
    gateway::{Gateway, Targets},
    github::GitHub,
    migrate, network,
    realms::{
        agent::{AgentFuture, RealmAgent},
        monitor::{self, Timings},
        probe::{Status, StatusFuture, StatusProbe},
        Hosting,
    },
    router,
    update::Updates,
    web::WebOrigins,
    AppState,
};
use rustcraft_protocol::{
    relay::{Packet, PacketKind},
    telemetry::Registered,
};
use serde_json::{json, Value};
use sqlx::{
    postgres::{PgConnectOptions, PgPoolOptions},
    Connection, PgConnection,
};
use time::OffsetDateTime;
use tokio::sync::Notify;
use tower::ServiceExt;
use uuid::Uuid;

/// The host the test hub gives for its worlds.
pub const REALM_HOST: &str = "play.example";
/// The relay's address of [`TestHub::start_with_relay`].
pub const RELAY_PUBLIC: &str = "relay.example:24000";
/// The game port of slot 0 of the test hub.
pub const BASE_PORT: u16 = 25000;
/// The slots of the test hub, and how many worlds it runs at once.
pub const SLOTS: u16 = 4;
pub const MAX_RUNNING: u16 = 3;

/// The password and the address of the accounts the helpers sign up.
pub const PASSWORD: &str = "correct horse battery staple";
pub const PEER: &str = "203.0.113.1:4000";

/// An agent that keeps the containers in a map and records the requests.
#[derive(Default)]
pub struct FakeAgent {
    pub requests: Mutex<Vec<AgentRequest>>,
    pub containers: Mutex<HashMap<Uuid, RealmState>>,
    /// The answer to every `start`, instead of starting.
    pub start_answer: Mutex<Option<AgentResponse>>,
    /// The answer to every `stop`, instead of stopping.
    pub stop_answer: Mutex<Option<AgentResponse>>,
    /// When set, the next `status` notifies the first and waits for the second before it
    /// reads the containers.
    pub status_gate: Mutex<Option<(Arc<Notify>, Arc<Notify>)>>,
}

impl FakeAgent {
    pub fn requests(&self) -> Vec<AgentRequest> {
        self.requests.lock().unwrap().clone()
    }

    pub fn container(&self, realm: Uuid) -> RealmState {
        let containers = self.containers.lock().unwrap();
        containers
            .get(&realm)
            .copied()
            .unwrap_or(RealmState::Absent)
    }

    pub fn set_container(&self, realm: Uuid, state: RealmState) {
        self.containers.lock().unwrap().insert(realm, state);
    }
}

impl RealmAgent for FakeAgent {
    fn call(&self, request: AgentRequest) -> AgentFuture<'_> {
        self.requests.lock().unwrap().push(request.clone());
        if let AgentRequest::Status { realm } = request {
            if let Some((reached, release)) = self.status_gate.lock().unwrap().take() {
                return Box::pin(async move {
                    reached.notify_one();
                    release.notified().await;
                    Ok(AgentResponse::Status {
                        state: self.container(realm),
                    })
                });
            }
        }
        let mut containers = self.containers.lock().unwrap();
        let response = match request {
            AgentRequest::Start { realm, .. } => match self.start_answer.lock().unwrap().clone() {
                Some(answer) => answer,
                None => {
                    containers.insert(realm, RealmState::Running);
                    AgentResponse::Done
                }
            },
            AgentRequest::Stop { realm } => match self.stop_answer.lock().unwrap().clone() {
                Some(answer) => answer,
                None => {
                    containers.remove(&realm);
                    AgentResponse::Done
                }
            },
            AgentRequest::Archive { realm } => {
                containers.remove(&realm);
                AgentResponse::Done
            }
            AgentRequest::Status { realm } => AgentResponse::Status {
                state: containers
                    .get(&realm)
                    .copied()
                    .unwrap_or(RealmState::Absent),
            },
            AgentRequest::Purge => AgentResponse::Purged {
                volumes: Vec::new(),
            },
        };
        Box::pin(async move { Ok(response) })
    }
}

/// Worlds that answer on their status port, with their players, by status port.
#[derive(Default)]
pub struct FakeProbe {
    pub players: Mutex<HashMap<u16, u32>>,
}

impl FakeProbe {
    /// Makes the world of `slot` answer with `players`, or stop answering.
    pub fn answer(&self, slot: u16, players: Option<u32>) {
        let port = BASE_PORT + 2 * slot + 1;
        let mut answers = self.players.lock().unwrap();
        match players {
            Some(players) => answers.insert(port, players),
            None => answers.remove(&port),
        };
    }
}

impl StatusProbe for FakeProbe {
    fn status(&self, port: u16) -> StatusFuture<'_> {
        let players = self.players.lock().unwrap().get(&port).copied();
        let status = players.map(|players| Status {
            players,
            protocol: None,
        });
        Box::pin(async move { status })
    }
}

pub struct TestHub {
    pub app: Router,
    pub state: AppState,
    pub agent: Arc<FakeAgent>,
    pub probe: Arc<FakeProbe>,
    admin_options: PgConnectOptions,
    database: String,
}

impl TestHub {
    /// Clones a migrated template database on `HUB_TEST_DATABASE_URL` and builds the router.
    /// The database is dropped with the `TestHub`. The first one of a process
    /// also drops the databases that earlier, failed runs left.
    pub async fn start() -> Self {
        Self::start_with(|_| {}).await
    }

    /// As [`TestHub::start`], with the hosting `configure` changes, such as the network's budget
    /// or its catalogue.
    pub async fn start_with(configure: impl FnOnce(&mut Hosting)) -> Self {
        Self::start_full(configure, Default::default()).await
    }

    /// As [`TestHub::start`], with a relay announced at [`RELAY_PUBLIC`] and its UDP socket
    /// not bound: the tests drive its sessions with `state.relay.with_sessions`.
    pub async fn start_with_relay() -> Self {
        let relay = rustcraft_hub::hosting::Relay::new(Some(rustcraft_hub::hosting::RelayConfig {
            public: RELAY_PUBLIC.into(),
            max_sessions: 50,
        }));
        Self::start_full(|_| {}, Arc::new(relay)).await
    }

    async fn start_full(
        configure: impl FnOnce(&mut Hosting),
        relay: Arc<rustcraft_hub::hosting::Relay>,
    ) -> Self {
        let url = std::env::var("HUB_TEST_DATABASE_URL")
            .expect("HUB_TEST_DATABASE_URL is not set: run apps/hub/scripts/test-db.sh start");
        let admin_options: PgConnectOptions = url.parse().unwrap();
        let process = format!("hub_test_{}_", std::process::id());
        let database = format!("{process}{}", uuid::Uuid::new_v4().simple());
        let mut admin = PgConnection::connect_with(&admin_options).await.unwrap();
        static CLEANED: AtomicBool = AtomicBool::new(false);
        if !CLEANED.swap(true, Ordering::SeqCst) {
            drop_stale_databases(&mut admin, &process).await;
        }
        let template = migrated_template(&mut admin, &admin_options).await;
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "CREATE DATABASE {database} TEMPLATE {template}"
        )))
        .execute(&mut admin)
        .await
        .unwrap();
        let db = PgPoolOptions::new()
            .max_connections(2)
            .connect_with(admin_options.clone().database(&database))
            .await
            .unwrap();
        let agent = Arc::new(FakeAgent::default());
        let probe = Arc::new(FakeProbe::default());
        let mut realms = Hosting::new(
            agent.clone(),
            probe.clone(),
            REALM_HOST.into(),
            BASE_PORT,
            SLOTS,
            MAX_RUNNING,
        )
        .unwrap();
        // a request for a place answers at once that an instance starts: the tests of the wait
        // set their own
        realms.place_wait = std::time::Duration::ZERO;
        configure(&mut realms);
        // the gateway reaches the worlds on this machine
        let web_origins = Arc::new(WebOrigins::default());
        let gateway = Arc::new(Gateway::new(
            web_origins.clone(),
            Targets::default().with_worlds(
                &realms.host,
                "127.0.0.1",
                realms.base_port,
                realms.slots,
            ),
            Default::default(),
        ));
        let state = AppState {
            db,
            name: "Test hub".into(),
            public_url: "https://hub.example".into(),
            admin_url: "https://admin.hub.example/admin/".into(),
            admin_tickets: Default::default(),
            signing_key: Arc::new(SigningKey::from_bytes(&rand::random())),
            ip_secret: Arc::from(vec![7u8; 32]),
            trusted_ranges: Arc::from([]),
            trusted_proxies: Arc::from([
                "127.0.0.1/32".parse().unwrap(),
                "::1/128".parse().unwrap(),
            ]),
            hasher: Default::default(),
            logins: Default::default(),
            admin_logins: Default::default(),
            signups: Default::default(),
            certificates: Default::default(),
            friends: Default::default(),
            realms: Arc::new(realms),
            admin_ui: None,
            updates: None,
            live: Default::default(),
            status: Default::default(),
            // never GitHub: the tests run offline
            github: Arc::new(GitHub::offline()),
            ship: Arc::new(rustcraft_hub::ship::Ship::new(None)),
            relay,
            // no probe: the machine says it is not installed
            probe: Default::default(),
            // the snapshots in a folder of this test's own, removed with it
            telemetry: Arc::new(rustcraft_hub::telemetry::Telemetry::new(Some(
                std::env::temp_dir().join(format!("{database}-telemetry")),
            ))),
            habitants: Default::default(),
            web_origins,
            gateway,
            // the worlds in a folder of this test's own
            cloud: Arc::new(rustcraft_hub::cloud::Cloud::new(Some(
                std::env::temp_dir().join(format!("{database}-cloud")),
            ))),
            upstream: None,
            // never an API: the tests run offline
            reach: Default::default(),
        };
        Self {
            app: router(state.clone()),
            state,
            agent,
            probe,
            admin_options,
            database,
        }
    }

    /// Keeps the database as `name` (dropping an older one of that name) and the snapshots in
    /// their folder, instead of dropping them: to serve them with a hub run by hand.
    pub async fn keep_as(self, name: &str) -> std::path::PathBuf {
        let dir = self.state.telemetry.dir.clone().unwrap();
        self.state.db.close().await;
        let mut admin = PgConnection::connect_with(&self.admin_options)
            .await
            .unwrap();
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "DROP DATABASE IF EXISTS {name} WITH (FORCE)"
        )))
        .execute(&mut admin)
        .await
        .unwrap();
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "ALTER DATABASE {} RENAME TO {name}",
            self.database
        )))
        .execute(&mut admin)
        .await
        .unwrap();
        std::mem::forget(self);
        dir
    }

    pub async fn get(&self, path: &str) -> Response<Body> {
        let request = Request::get(path).body(Body::empty()).unwrap();
        self.app.clone().oneshot(request).await.unwrap()
    }

    /// A GET with this `Authorization` header.
    pub async fn get_with(&self, path: &str, authorization: &str) -> Response<Body> {
        let request = Request::get(path)
            .header(header::AUTHORIZATION, authorization)
            .body(Body::empty())
            .unwrap();
        self.app.clone().oneshot(request).await.unwrap()
    }

    /// A request from the TCP peer `peer` (such as `"203.0.113.1:4000"`), with a JSON body and a
    /// bearer token when given.
    pub async fn send(
        &self,
        method: &str,
        path: &str,
        peer: &str,
        token: Option<&str>,
        body: Option<serde_json::Value>,
    ) -> Response<Body> {
        let mut request = Request::builder().method(method).uri(path);
        if let Some(token) = token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let mut request = match body {
            Some(body) => request
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())),
            None => request.body(Body::empty()),
        }
        .unwrap();
        request
            .extensions_mut()
            .insert(ConnectInfo(peer.parse::<SocketAddr>().unwrap()));
        self.app.clone().oneshot(request).await.unwrap()
    }
}

pub async fn bytes(response: Response<Body>) -> Vec<u8> {
    let body = response.into_body().collect().await.unwrap();
    body.to_bytes().to_vec()
}

/// The JSON of an answer, which must be some.
pub async fn body(response: Response<Body>) -> Value {
    serde_json::from_slice(&bytes(response).await).unwrap()
}

/// The JSON of an answer, null when it is none.
pub async fn body_or_null(response: Response<Body>) -> Value {
    serde_json::from_slice(&bytes(response).await).unwrap_or(Value::Null)
}

/// Signs up and returns the body of the answer.
pub async fn sign_up(hub: &TestHub, username: &str) -> Value {
    let account = json!({"username": username, "password": PASSWORD});
    let response = hub
        .send("POST", "/v1/accounts", PEER, None, Some(account))
        .await;
    assert_eq!(response.status(), 201);
    body(response).await
}

/// Signs up and returns the account id and the game session.
pub async fn new_account(hub: &TestHub, username: &str) -> (Uuid, String) {
    let answer = sign_up(hub, username).await;
    (
        answer["account"]["id"].as_str().unwrap().parse().unwrap(),
        answer["session"].as_str().unwrap().to_owned(),
    )
}

/// Signs up and returns the account id.
pub async fn new_id(hub: &TestHub, username: &str) -> Uuid {
    new_account(hub, username).await.0
}

/// Signs up and returns the game session.
pub async fn new_session(hub: &TestHub, username: &str) -> String {
    new_account(hub, username).await.1
}

/// A request from [`PEER`] to `app`.
async fn from_peer(app: &Router, mut request: Request<Body>) -> Response<Body> {
    request
        .extensions_mut()
        .insert(ConnectInfo(PEER.parse::<SocketAddr>().unwrap()));
    app.clone().oneshot(request).await.unwrap()
}

/// A request from [`PEER`] with these headers and this raw body.
pub async fn raw(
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
    from_peer(&hub.app, request.body(Body::from(bytes)).unwrap()).await
}

/// A new installation of the telemetry.
pub async fn register(hub: &TestHub) -> Registered {
    let response = raw(hub, "POST", "/v1/telemetry/installations", &[], Vec::new()).await;
    assert_eq!(response.status(), 201);
    serde_json::from_value(body(response).await).unwrap()
}

/// A request as the web admin sends it: with `x-rustcraft-admin: 1`, the cookie when given, and
/// the extra headers.
pub async fn admin_request_with(
    app: &Router,
    method: &str,
    path: &str,
    cookie: Option<&str>,
    headers: &[(&str, &str)],
    json: Option<Value>,
) -> Response<Body> {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header("x-rustcraft-admin", "1");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let request = match json {
        Some(json) => request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json.to_string())),
        None => request.body(Body::empty()),
    };
    from_peer(app, request.unwrap()).await
}

pub async fn admin_request(
    hub: &TestHub,
    method: &str,
    path: &str,
    cookie: Option<&str>,
    json: Option<Value>,
) -> Response<Body> {
    admin_request_with(&hub.app, method, path, cookie, &[], json).await
}

/// [`admin_request`]: its status and body.
pub async fn admin_call(
    hub: &TestHub,
    method: &str,
    path: &str,
    cookie: Option<&str>,
    json: Option<Value>,
) -> (u16, Value) {
    let response = admin_request(hub, method, path, cookie, json).await;
    (response.status().as_u16(), body_or_null(response).await)
}

/// A read of the web admin, which needs no `x-rustcraft-admin`.
pub async fn admin_get(hub: &TestHub, path: &str, cookie: Option<&str>) -> Response<Body> {
    let mut request = Request::get(path);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    from_peer(&hub.app, request.body(Body::empty()).unwrap()).await
}

/// The JSON of [`admin_get`], which must be a success.
pub async fn admin_json(hub: &TestHub, path: &str, cookie: &str) -> Value {
    let response = admin_get(hub, path, Some(cookie)).await;
    assert_eq!(response.status(), 200, "{path}");
    body(response).await
}

/// Logs `username` in to the web admin: the `Cookie` header to send.
pub async fn admin_log_in(hub: &TestHub, username: &str) -> String {
    let login = json!({"username": username, "password": PASSWORD});
    let response = admin_request(hub, "POST", "/v1/admin/session", None, Some(login)).await;
    assert_eq!(response.status(), 200);
    let set_cookie = response.headers()[header::SET_COOKIE].to_str().unwrap();
    set_cookie.split(';').next().unwrap().to_owned()
}

/// A new account of `role`, logged in to the web admin: its id and the `Cookie` header to send.
pub async fn new_staff(hub: &TestHub, username: &str, role: RoleArg) -> (Uuid, String) {
    let id = new_id(hub, username).await;
    admin::grant(&hub.state.db, username, role, None)
        .await
        .unwrap();
    (id, admin_log_in(hub, username).await)
}

/// The `Cookie` header of [`new_staff`].
pub async fn staff_cookie(hub: &TestHub, username: &str, role: RoleArg) -> String {
    new_staff(hub, username, role).await.1
}

pub async fn new_admin(hub: &TestHub, username: &str) -> (Uuid, String) {
    new_staff(hub, username, RoleArg::Admin).await
}

/// The realm token the agent was given at the last start of `realm`.
pub fn token_of(hub: &TestHub, realm: Uuid) -> String {
    hub.agent
        .requests()
        .into_iter()
        .rev()
        .find_map(|request| match request {
            AgentRequest::Start {
                realm: id, token, ..
            } if id == realm => Some(token),
            _ => None,
        })
        .expect("the realm was started")
}

pub async fn slot_of(hub: &TestHub, realm: Uuid) -> i16 {
    sqlx::query_scalar("SELECT slot FROM realms WHERE id = $1")
        .bind(realm)
        .fetch_one(&hub.state.db)
        .await
        .unwrap()
}

/// Makes `realm` answer with `players`, and the monitor see it.
pub async fn answer(hub: &TestHub, realm: Uuid, players: u32) {
    let slot = slot_of(hub, realm).await;
    hub.probe.answer(slot as u16, Some(players));
    let now = OffsetDateTime::now_utc();
    monitor::check_starting(&hub.state, &Timings::default(), now)
        .await
        .unwrap();
    monitor::check_running(&hub.state, &Timings::default(), now)
        .await
        .unwrap();
}

/// A call of a realm's server, with the realm token of `realm`: its status and body.
pub async fn realm_call(
    hub: &TestHub,
    method: &str,
    path: &str,
    realm: Uuid,
    json: Option<Value>,
) -> (u16, Value) {
    let request = Request::builder().method(method).uri(path).header(
        header::AUTHORIZATION,
        format!("Realm {}", token_of(hub, realm)),
    );
    let request = match json {
        Some(json) => request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json.to_string())),
        None => request.body(Body::empty()),
    };
    let response = hub.app.clone().oneshot(request.unwrap()).await.unwrap();
    (response.status().as_u16(), body_or_null(response).await)
}

/// Starts a lobby and makes it run with `players`.
pub async fn running_lobby(hub: &TestHub, players: u32) -> Uuid {
    let (lobby, _) = network::start_instance(&hub.state, None).await.unwrap();
    answer(hub, lobby, players).await;
    lobby
}

/// The server of `realm` told the hub that `account` is on it.
pub async fn on_network(hub: &TestHub, account: Uuid, realm: Uuid) {
    sqlx::query(
        "INSERT INTO network_presence (account_id, realm_id, seen_at) VALUES ($1, $2, now()) \
         ON CONFLICT (account_id) DO UPDATE SET realm_id = $2, seen_at = now()",
    )
    .bind(account)
    .bind(realm)
    .execute(&hub.state.db)
    .await
    .unwrap();
}

/// Where the packets of the relay come from.
fn addr(port: u16) -> SocketAddr {
    SocketAddr::from(([203, 0, 113, 9], port))
}

/// `host` invites friends, and each of `guests` came (sent a packet).
pub fn invite(hub: &TestHub, host: Uuid, guests: &[Uuid]) {
    let relay = &hub.state.relay;
    let now = Instant::now();
    let (code, host_token) = relay
        .with_sessions(|s| {
            s.open(
                host,
                &mut rand::rand_core::UnwrapErr(rand::rngs::SysRng),
                now,
                &mut Vec::new(),
            )
        })
        .unwrap();
    let hello = Packet::control(host_token, PacketKind::Hello)
        .encode()
        .unwrap();
    relay.with_sessions(|s| s.route(addr(1000), &hello, now));
    for (n, &guest) in guests.iter().enumerate() {
        let token = relay
            .with_sessions(|s| {
                s.join(
                    &code,
                    guest,
                    &mut rand::rand_core::UnwrapErr(rand::rngs::SysRng),
                    now,
                )
            })
            .unwrap();
        let data = Packet::data(token, &[1, 2, 3]).encode().unwrap();
        let out = relay.with_sessions(|s| s.route(addr(2000 + n as u16), &data, now));
        assert_eq!(out.len(), 1, "forwarded to the host");
    }
}

/// A folder of the test, removed with it.
pub struct Dir(pub PathBuf);

impl Dir {
    pub fn new(prefix: &str) -> Self {
        // short: a socket's path has 108 bytes at most
        let id = Uuid::new_v4().simple().to_string();
        let path = std::env::temp_dir().join(format!("{prefix}-{}", &id[..12]));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A test hub with an update folder of its own, its `request/` made as the machine makes it.
pub async fn hub_with_updates() -> (TestHub, Dir) {
    let mut hub = TestHub::start().await;
    let dir = Dir::new("hub-update");
    std::fs::create_dir(dir.path().join("request")).unwrap();
    hub.state.updates = Some(Arc::new(Updates::new(dir.path().to_owned())));
    hub.app = router(hub.state.clone());
    (hub, dir)
}

/// The players muted in the config the server of `realm` reads.
pub async fn muted_in_config(hub: &TestHub, realm: Uuid) -> Value {
    let path = format!("/v1/realms/{realm}/config");
    let (status, config) = realm_call(hub, "GET", &path, realm, None).await;
    assert_eq!(status, 200);
    config.get("muted").cloned().unwrap_or(json!([]))
}

/// A template is shared by test binaries with identical migrations. Different revisions
/// can test against the same Postgres without copying each other's schema.
async fn migrated_template(admin: &mut PgConnection, options: &PgConnectOptions) -> &'static str {
    static TEMPLATE: OnceLock<(i64, String)> = OnceLock::new();
    let (key, name) = TEMPLATE.get_or_init(|| {
        let mut hash = DefaultHasher::new();
        options.get_username().hash(&mut hash);
        for migration in sqlx::migrate!("./migrations").iter() {
            migration.version.hash(&mut hash);
            migration.checksum.hash(&mut hash);
        }
        let hash = hash.finish();
        (hash as i64, format!("hub_template_{hash:016x}"))
    });

    let ready = "SELECT NOT datallowconn FROM pg_database WHERE datname::text = $1";
    if sqlx::query_scalar::<_, bool>(ready)
        .bind(name)
        .fetch_optional(&mut *admin)
        .await
        .unwrap()
        == Some(true)
    {
        return name;
    }

    // CREATE DATABASE needs its own transaction. The session lock covers creation, migration
    // and publication. If the builder dies, the next holder discards the incomplete template.
    sqlx::query("SELECT pg_advisory_lock($1)")
        .bind(key)
        .execute(&mut *admin)
        .await
        .unwrap();
    let prepared = sqlx::query_scalar::<_, bool>(ready)
        .bind(name)
        .fetch_optional(&mut *admin)
        .await
        .unwrap();
    if prepared != Some(true) {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "DROP DATABASE IF EXISTS {name} WITH (FORCE)"
        )))
        .execute(&mut *admin)
        .await
        .unwrap();
        sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE {name}")))
            .execute(&mut *admin)
            .await
            .unwrap();
        let db = PgPoolOptions::new()
            .max_connections(1)
            .connect_with(options.clone().database(name))
            .await
            .unwrap();
        migrate(&db).await.unwrap();
        db.close().await;
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "ALTER DATABASE {name} ALLOW_CONNECTIONS false"
        )))
        .execute(&mut *admin)
        .await
        .unwrap();
    }
    sqlx::query("SELECT pg_advisory_unlock($1)")
        .bind(key)
        .execute(&mut *admin)
        .await
        .unwrap();

    name
}

/// Drops the test databases of other processes that nobody is connected to.
async fn drop_stale_databases(admin: &mut PgConnection, ours: &str) {
    let stale: Vec<String> = sqlx::query_scalar(
        "SELECT datname::text FROM pg_database d \
         WHERE starts_with(datname, 'hub_test_') AND NOT starts_with(datname, $1) \
         AND NOT EXISTS (SELECT 1 FROM pg_stat_activity a WHERE a.datname = d.datname)",
    )
    .bind(ours)
    .fetch_all(&mut *admin)
    .await
    .unwrap();
    for database in stale {
        // Another run may have connected to it since: then it stays.
        let _ = sqlx::query(sqlx::AssertSqlSafe(format!(
            "DROP DATABASE IF EXISTS \"{database}\""
        )))
        .execute(&mut *admin)
        .await;
    }
}

impl Drop for TestHub {
    fn drop(&mut self) {
        let dirs = [&self.state.telemetry.dir, &self.state.cloud.dir];
        for dir in dirs.into_iter().flatten() {
            let _ = std::fs::remove_dir_all(dir);
        }
        let options = self.admin_options.clone();
        let sql = format!("DROP DATABASE IF EXISTS {} WITH (FORCE)", self.database);
        // A thread of its own, because a test's runtime cannot block on this.
        let _ = std::thread::spawn(move || {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap()
                .block_on(async {
                    let mut admin = PgConnection::connect_with(&options).await.unwrap();
                    sqlx::query(sqlx::AssertSqlSafe(sql))
                        .execute(&mut admin)
                        .await
                        .unwrap();
                })
        })
        .join();
    }
}
