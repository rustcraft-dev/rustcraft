//! The accounts of another hub (`--accounts-from`): the test server, `test.rustcraft.dev`, takes
//! those of the official one, `hub.rustcraft.dev`, and makes none of its own. A player logs in on
//! the official hub, and shows the same session token to both.
//!
//! A token this hub does not know is asked of the other one (`GET /v1/me`): when it answers with
//! an account, this hub keeps a copy of it (its id, its name, its roles: the admins of the test
//! server are those of the official one) and a session of that token, and serves it as its own.
//! A session so made is asked again after [`RECHECK`]: one the other hub ended (a log out, a
//! suspension) ends here too. While the other hub does not answer, the sessions already made
//! still serve, and an unknown token is refused.
//!
//! The routes that make accounts or sessions (sign up, log in, recovery, password, deletion)
//! answer with a redirection to the other hub ([`redirect`]), the path and query kept: 308, so
//! that a client sends the same request there.

use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use axum::{
    extract::{Request, State},
    http::{header::LOCATION, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rustcraft_protocol::api::ErrorCode;
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    error::AppError,
    sessions::{token_hash, GameVersion, Session, SESSION_DAYS},
    AppState,
};

/// How long a session taken from the other hub serves before it is asked again.
pub const RECHECK: Duration = Duration::from_secs(10 * 60);
/// How long the other hub may take to answer.
const TIMEOUT: Duration = Duration::from_secs(5);
/// The device name of the sessions taken from the other hub.
const DEVICE: &str = "upstream";

/// The routes that make accounts or sessions, all of their methods: the other hub's.
const REDIRECTED: [&str; 7] = [
    "/v1/accounts",
    "/v1/sessions",
    "/v1/recovery",
    "/v1/me/password",
    "/v1/account/session",
    "/v1/account/signup",
    "/v1/account/me",
];

/// The hub whose accounts this one takes.
pub struct Upstream {
    url: String,
    client: reqwest::Client,
    /// When each session taken from it was last asked, by the hash of its token.
    checked: Mutex<HashMap<[u8; 32], Instant>>,
}

/// What the other hub says of a token.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Its account.
    Account(Account),
    /// No session of its, or a suspended account.
    Refused,
    /// It did not answer, or not as a hub does.
    Unreachable,
}

/// An account as `GET /v1/me` gives it, of what this hub keeps.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Account {
    pub id: Uuid,
    pub username: String,
    #[serde(default)]
    pub roles: Vec<String>,
}

impl Upstream {
    /// `url`: the other hub, `https://hub.rustcraft.dev`.
    pub fn new(url: &str) -> anyhow::Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .user_agent(concat!("rustcraft-hub/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(Self {
            url: url.trim_end_matches('/').to_owned(),
            client,
            checked: Mutex::new(HashMap::new()),
        })
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    /// Asks the other hub whose `token` is.
    pub async fn verdict(&self, token: &str) -> Verdict {
        let response = self
            .client
            .get(format!("{}/v1/me", self.url))
            .bearer_auth(token)
            .send()
            .await;
        let response = match response {
            Ok(response) => response,
            Err(error) => {
                tracing::warn!(%error, "the hub of the accounts does not answer");
                return Verdict::Unreachable;
            }
        };
        match response.status() {
            StatusCode::OK => match response.json::<Account>().await {
                Ok(account) => Verdict::Account(account),
                Err(error) => {
                    tracing::warn!(%error, "the hub of the accounts answered no account");
                    Verdict::Unreachable
                }
            },
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Verdict::Refused,
            status => {
                tracing::warn!(%status, "the hub of the accounts failed");
                Verdict::Unreachable
            }
        }
    }

    fn fresh(&self, hash: &[u8; 32]) -> bool {
        self.checked
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(hash)
            .is_some_and(|at| at.elapsed() < RECHECK)
    }

    fn mark(&self, hash: [u8; 32], checked: bool) {
        let mut map = self
            .checked
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if checked {
            // the map holds the sessions of a while: those not used since are dropped
            if map.len() > 10_000 {
                map.retain(|_, at| at.elapsed() < RECHECK);
            }
            map.insert(hash, Instant::now());
        } else {
            map.remove(&hash);
        }
    }

    /// The session of `token`: this hub's, or one taken from the other hub (see the module).
    pub async fn session(
        &self,
        db: &PgPool,
        token: &str,
        game: Option<GameVersion>,
    ) -> Result<Session, AppError> {
        let Some(hash) = URL_SAFE_NO_PAD
            .decode(token.trim())
            .ok()
            .and_then(|bytes| <[u8; 32]>::try_from(bytes).ok())
            .map(|token| token_hash(&token))
        else {
            return Session::from_token(db, token, game).await;
        };
        match Session::from_token(db, token, game.clone()).await {
            Ok(session) => {
                if self.fresh(&hash) {
                    return Ok(session);
                }
                match self.verdict(token.trim()).await {
                    Verdict::Account(account) => {
                        keep_account(db, &account).await?;
                        self.mark(hash, true);
                        Ok(session)
                    }
                    Verdict::Refused => {
                        self.mark(hash, false);
                        sqlx::query(
                            "DELETE FROM sessions WHERE token_hash = $1 AND device_name = $2",
                        )
                        .bind(&hash[..])
                        .bind(DEVICE)
                        .execute(db)
                        .await?;
                        Err(AppError::new(ErrorCode::Unauthorized, "Log in first."))
                    }
                    // the other hub is down: what it said last holds
                    Verdict::Unreachable => Ok(session),
                }
            }
            Err(error) if error.code == ErrorCode::Unauthorized => {
                let Verdict::Account(account) = self.verdict(token.trim()).await else {
                    return Err(error);
                };
                keep_account(db, &account).await?;
                sqlx::query(
                    "INSERT INTO sessions (id, account_id, token_hash, device_name, expires_at) \
                     VALUES ($1, $2, $3, $4, now() + make_interval(days => $5)) \
                     ON CONFLICT (token_hash) DO NOTHING",
                )
                .bind(Uuid::new_v4())
                .bind(account.id)
                .bind(&hash[..])
                .bind(DEVICE)
                .bind(SESSION_DAYS)
                .execute(db)
                .await?;
                self.mark(hash, true);
                Session::from_token(db, token, game).await
            }
            Err(error) => Err(error),
        }
    }
}

/// Writes this hub's copy of `account`: its name, and its roles as the other hub gives them.
pub async fn keep_account(db: &PgPool, account: &Account) -> Result<(), AppError> {
    let mut tx = db.begin().await?;
    // a name the other hub gave to another account since: the older copy steps aside
    sqlx::query(
        "UPDATE accounts SET username = username || '-' || left(id::text, 8) \
         WHERE username = $1 AND id <> $2",
    )
    .bind(&account.username)
    .bind(account.id)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO accounts (id, username, display_name) VALUES ($1, $2, $2) \
         ON CONFLICT (id) DO UPDATE SET username = EXCLUDED.username, \
             display_name = EXCLUDED.display_name",
    )
    .bind(account.id)
    .bind(&account.username)
    .execute(&mut *tx)
    .await?;
    let roles: Vec<&str> = account
        .roles
        .iter()
        .map(String::as_str)
        .filter(|role| ["admin", "host"].contains(role))
        .collect();
    sqlx::query("DELETE FROM account_roles WHERE account_id = $1 AND NOT (role = ANY($2))")
        .bind(account.id)
        .bind(&roles)
        .execute(&mut *tx)
        .await?;
    for role in roles {
        sqlx::query(
            "INSERT INTO account_roles (account_id, role) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        )
        .bind(account.id)
        .bind(role)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Whether `method path` makes accounts or sessions: the other hub's.
pub fn redirected(method: &Method, path: &str) -> bool {
    REDIRECTED.contains(&path) || (path == "/v1/me" && method == Method::DELETE)
}

/// The middleware that sends the routes of [`redirected`] to the other hub, where there is one.
pub async fn redirect(State(state): State<AppState>, request: Request, next: Next) -> Response {
    if let Some(upstream) = &state.upstream {
        if redirected(request.method(), request.uri().path()) {
            let path = request
                .uri()
                .path_and_query()
                .map_or("/", |path| path.as_str());
            let to = format!("{}{path}", upstream.url());
            return (StatusCode::PERMANENT_REDIRECT, [(LOCATION, to)]).into_response();
        }
    }
    next.run(request).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_routes_that_make_accounts_or_sessions_go_to_the_other_hub() {
        for path in REDIRECTED {
            assert!(redirected(&Method::POST, path), "{path}");
        }
        assert!(redirected(&Method::DELETE, "/v1/me"));
        assert!(!redirected(&Method::GET, "/v1/me"));
        assert!(!redirected(&Method::POST, "/v1/realms"));
        assert!(!redirected(&Method::GET, "/v1/status"));
    }
}
