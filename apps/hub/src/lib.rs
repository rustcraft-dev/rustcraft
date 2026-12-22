//! The rustcraft hub: accounts, device certificates, hosted worlds and the official network.

pub mod account_web;
pub mod accounts;
pub mod actions;
pub mod admin;
pub mod admin_web;
pub mod audit;
pub mod certificates;
pub mod cloud;
pub mod config;
pub mod deployments;
pub mod error;
pub mod feed;
pub mod friends;
pub mod gateway;
pub mod github;
pub mod habitants;
pub mod hosting;
pub mod live;
pub mod machine;
pub mod maintenance;
pub mod metrics;
pub mod network;
pub mod packs;
pub mod password;
pub mod presence;
pub mod ratelimit;
pub mod reach;
pub mod realms;
pub mod routes;
pub mod services;
pub mod sessions;
pub mod ship;
pub mod status;
pub mod telemetry;
pub mod update;
pub mod upstream;
pub mod web;

use std::{sync::Arc, time::Duration};

use ed25519_dalek::SigningKey;
use ipnet::IpNet;
use sqlx::{postgres::PgPoolOptions, PgPool};

use password::Hasher;
use ratelimit::{AdminLoginLimiter, CertificateLimiter, FriendLimiter, LoginLimiter, SignupGate};
pub use routes::router;

/// The commit the hub was built from: `RUSTCRAFT_HUB_COMMIT` at build time, which the Dockerfile
/// sets, or `unknown`.
pub const HUB_COMMIT: &str = match option_env!("RUSTCRAFT_HUB_COMMIT") {
    Some(commit) if !commit.is_empty() => commit,
    _ => "unknown",
};

/// The id of the signing key in certificates; there is one key for now.
pub const SIGNING_KEY_ID: u8 = 1;

/// What the routes share.
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub name: Arc<str>,
    pub public_url: Arc<str>,
    /// Where the web admin is opened (`--admin-url`), its trailing `/` kept.
    pub admin_url: Arc<str>,
    /// The tickets that take the staff from the account page to the web admin.
    pub admin_tickets: Arc<admin_web::ticket::AdminTickets>,
    pub signing_key: Arc<SigningKey>,
    /// Keys the sign-up address hashes.
    pub ip_secret: Arc<[u8]>,
    /// Sign-ups from these ranges have a higher limit.
    pub trusted_ranges: Arc<[IpNet]>,
    /// Peers whose `X-Forwarded-For` is believed: the reverse proxy.
    pub trusted_proxies: Arc<[IpNet]>,
    pub hasher: Hasher,
    pub logins: Arc<LoginLimiter>,
    /// Failed logins to the web admin per username, on top of `logins`.
    pub admin_logins: Arc<AdminLoginLimiter>,
    pub signups: Arc<SignupGate>,
    pub certificates: Arc<CertificateLimiter>,
    /// The friend requests and invites to play each account sends (`crate::friends`).
    pub friends: Arc<FriendLimiter>,
    pub realms: Arc<realms::Hosting>,
    /// The built web admin, served under `/admin/` when `--admin-dir` is given.
    pub admin_ui: Option<Arc<admin_web::files::AdminUi>>,
    /// The folder shared with the machine's updater, when `--update-dir` is given.
    pub updates: Option<Arc<update::Updates>>,
    /// The live feed of the web admin's pages: [`AppState::notify`].
    pub live: Arc<live::Live>,
    /// `GET /v1/status`: who may read it, and its cache.
    pub status: Arc<status::PublicStatus>,
    /// The repository on GitHub, for the Pulse.
    pub github: Arc<github::GitHub>,
    /// What the web admin's Ship pages read: the chain from `main` to the players, the Forge.
    pub ship: Arc<ship::Ship>,
    /// The relay of worlds opened from solo to friends (`/v1/hosting`).
    pub relay: Arc<hosting::Relay>,
    /// The probe of the machine, when `--probe-socket` is given.
    pub probe: Arc<machine::Probe>,
    /// The performance telemetry: its snapshots' folder and its limits.
    pub telemetry: Arc<telemetry::Telemetry>,
    /// The habitants each server of the network runs, as they reported them.
    pub habitants: Arc<habitants::Habitants>,
    /// The catalog of the packs the games may download (`/api/packs`).
    pub packs: Arc<packs::PackRegistry>,
    /// The origins of the pages of the browser game (`--web-origins`): they may call the game's
    /// routes (CORS) and open the gateway.
    pub web_origins: Arc<web::WebOrigins>,
    /// The gateway of the browser game to the game servers (`/v1/gateway`).
    pub gateway: Arc<gateway::Gateway>,
    /// The worlds the accounts keep on the hub (`/v1/cloud`), in `--cloud-dir`.
    pub cloud: Arc<cloud::Cloud>,
    /// The hub whose accounts this one takes (`--accounts-from`): the test server's.
    pub upstream: Option<Arc<upstream::Upstream>>,
    /// Where the players come from: the collectors of the Reach page and the limits of its
    /// counters (`crate::reach`).
    pub reach: Arc<reach::Reach>,
}

impl AppState {
    /// The commit the machine runs: that of the updater's last update or rollback (`built`),
    /// which the hub's own ([`HUB_COMMIT`]) may be older than, as an update that changes none
    /// of the hub's files leaves the hub running (`ops/systemd/rustcraft-update.sh`); the hub's own
    /// without an updater, or before its first update.
    pub fn deployed_commit(&self) -> String {
        self.updates
            .as_deref()
            .and_then(update::Updates::built)
            .unwrap_or_else(|| HUB_COMMIT.to_owned())
    }
}

/// Connects to the database and applies the migrations.
pub async fn connect(database_url: &str) -> anyhow::Result<PgPool> {
    let db = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(database_url)
        .await?;
    migrate(&db).await?;
    Ok(db)
}

/// Applies the migrations of `apps/hub/migrations`. Those of a newer hub, which a rollback leaves
/// in the database, are accepted: a migration keeps the hub before it working (README.md,
/// "Updates from the game"). The image says so to the updater (`hub-newer-schema`, Dockerfile).
pub async fn migrate(db: &PgPool) -> anyhow::Result<()> {
    let mut migrator = sqlx::migrate!("./migrations");
    migrator.set_ignore_missing(true);
    migrator.run(db).await?;
    Ok(())
}
