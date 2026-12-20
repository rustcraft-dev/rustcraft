//! The way from the account page to the web admin without a second password.
//!
//! The account page (`rustcraft.dev/account/`, [`crate::account_web`]) and the web admin
//! (`hub.rustcraft.dev/admin/`) are two origins with two cookies of the hub,
//! [`crate::account_web::ACCOUNT_COOKIE`] and [`crate::sessions::ADMIN_COOKIE`]: the account's
//! session says nothing to the admin's. So the account page asks the hub for a ticket
//! (`POST /v1/account/admin-ticket`, for a session of an account with the `admin` or the
//! `moderator` role), then posts it as a form to the admin's host ([`redeem`],
//! `POST /v1/admin/handoff`), which takes the browser there: the hub sets the admin's cookie on
//! that host, for the role the account holds at that moment, and sends it on to `/admin/`.
//!
//! A ticket is 32 random bytes of which the hub keeps the SHA-256 in memory only. It is taken
//! once, within [`TICKET_SECS`], and an account holds one at a time. It travels in the body of a
//! POST, never in an address: no history, no log of the proxy keeps it.

use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use axum::{
    extract::{rejection::FormRejection, State},
    http::{
        header::{CACHE_CONTROL, LOCATION, REFERRER_POLICY, SET_COOKIE},
        HeaderMap, HeaderValue, StatusCode,
    },
    response::{IntoResponse, Response},
    Form,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use rand::{rand_core::UnwrapErr, rngs::SysRng, Rng};
use rustcraft_protocol::api::ErrorCode;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::{cookie, origin};
use crate::{
    admin::Actor,
    audit,
    error::AppError,
    sessions::{self, admin_cookie, token_hash, Token, ADMIN_LIFETIME_HOURS},
    web::WebOrigins,
    AppState,
};

/// How long a ticket may be taken after it was given, in seconds.
pub const TICKET_SECS: u64 = 60;

/// Where the browser goes once logged in, and where it goes when the ticket is refused (the
/// admin's login page, told why).
const ADMIN_HOME: &str = "/admin/";
const EXPIRED: &str = "/admin/login?handoff=expired";
const REFUSED: &str = "/admin/login?handoff=refused";

/// The tickets given and not taken yet, by the SHA-256 of their bytes.
#[derive(Default)]
pub struct AdminTickets(Mutex<HashMap<[u8; 32], Ticket>>);

struct Ticket {
    account: Uuid,
    expires: Instant,
}

impl AdminTickets {
    /// A new ticket of `account`, base64url: the one it held before, if any, is no longer good.
    pub fn issue(&self, account: Uuid, now: Instant) -> Token {
        let mut bytes = [0u8; 32];
        UnwrapErr(SysRng).fill_bytes(&mut bytes);
        let mut tickets = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        tickets.retain(|_, ticket| ticket.account != account && ticket.expires > now);
        tickets.insert(
            token_hash(&bytes),
            Ticket {
                account,
                expires: now + Duration::from_secs(TICKET_SECS),
            },
        );
        Token(URL_SAFE_NO_PAD.encode(bytes))
    }

    /// The account of `ticket`, which is taken: none when it is unknown, already taken, or
    /// expired.
    pub fn redeem(&self, ticket: &str, now: Instant) -> Option<Uuid> {
        let bytes = URL_SAFE_NO_PAD
            .decode(ticket.trim())
            .ok()
            .and_then(|bytes| <[u8; 32]>::try_from(bytes).ok())?;
        let taken = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .remove(&token_hash(&bytes))?;
        (taken.expires > now).then_some(taken.account)
    }

    /// Forgets the expired tickets.
    pub fn prune(&self, now: Instant) {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .retain(|_, ticket| ticket.expires > now);
    }
}

/// `POST /v1/admin/handoff`, the form the account page posts.
#[derive(Deserialize)]
pub(super) struct HandoffForm {
    ticket: String,
}

/// Whether the form may come from where the browser says it comes from: a page of the hub's own
/// origin or of the site's (`--web-origins`, the account page's), never another site.
fn handoff_allowed(own: &str, web: &WebOrigins, headers: &HeaderMap) -> bool {
    // A browser sends the origin of every POST: a form without one is not a browser's.
    let Some(given) = headers.get("origin") else {
        return false;
    };
    if !given.as_bytes().eq_ignore_ascii_case(own.as_bytes()) && !web.allows(given.as_bytes()) {
        return false;
    }
    match headers.get("sec-fetch-site") {
        Some(site) => matches!(site.as_bytes(), b"same-origin" | b"same-site" | b"none"),
        None => true,
    }
}

fn see_other(to: &'static str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(LOCATION, HeaderValue::from_static(to));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    headers
}

/// Takes the ticket and, for an active account that still holds the `admin` or the `moderator`
/// role, opens a session of the web admin as its login does, then sends the browser to
/// `/admin/`. A ticket refused sends it to the login page. Outside [`super::guard`], which a form
/// of another origin cannot pass: [`handoff_allowed`] checks the origin instead, and the ticket
/// is the proof.
pub(super) async fn redeem(
    State(state): State<AppState>,
    headers: HeaderMap,
    form: Result<Form<HandoffForm>, FormRejection>,
) -> Result<Response, AppError> {
    if !handoff_allowed(&origin(&state.public_url), &state.web_origins, &headers) {
        return Err(AppError::new(
            ErrorCode::Forbidden,
            "This request comes from another site.",
        ));
    }
    let account = form
        .ok()
        .and_then(|Form(form)| state.admin_tickets.redeem(&form.ticket, Instant::now()));
    let Some(account) = account else {
        return Ok((StatusCode::SEE_OTHER, see_other(EXPIRED)).into_response());
    };
    let mut tx = state.db.begin().await?;
    let staff: Option<String> = sqlx::query_scalar(
        "SELECT a.username::text FROM accounts a \
         WHERE a.id = $1 AND a.status = 'active' \
             AND EXISTS (SELECT 1 FROM account_roles r \
                 WHERE r.account_id = a.id AND r.role IN ('admin', 'moderator'))",
    )
    .bind(account)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(username) = staff else {
        audit::record(
            &mut tx,
            audit::SELF,
            "admin_login_refused",
            Some(account),
            json!({"via": "account"}),
        )
        .await?;
        tx.commit().await?;
        return Ok((StatusCode::SEE_OTHER, see_other(REFUSED)).into_response());
    };
    // the session the browser held before, if any, ends: a login always starts a new one
    if let Some(old) = admin_cookie(&headers) {
        if let Some((id, name)) = sessions::delete_admin(&mut tx, &old).await? {
            Actor::web(id, &name)
                .record(&mut tx, "admin_logout", Some(id), json!({"replaced": true}))
                .await?;
        }
    }
    let token = sessions::create_admin(&mut tx, account).await?;
    Actor::web(account, &username)
        .record(
            &mut tx,
            "admin_login",
            Some(account),
            json!({"via": "account"}),
        )
        .await?;
    tx.commit().await?;
    let mut response = see_other(ADMIN_HOME);
    response.insert(
        SET_COOKIE,
        cookie(&token.0, i64::from(ADMIN_LIFETIME_HOURS) * 3600),
    );
    Ok((StatusCode::SEE_OTHER, response).into_response())
}

/// Where the account page posts a ticket: `/v1/admin/handoff` on the admin's host.
pub fn handoff_url(admin_url: &str) -> String {
    format!("{}/v1/admin/handoff", origin(admin_url))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ticket_is_taken_once() {
        let tickets = AdminTickets::default();
        let account = Uuid::new_v4();
        let now = Instant::now();
        let ticket = tickets.issue(account, now);
        assert_eq!(tickets.redeem(&ticket.0, now), Some(account));
        assert_eq!(tickets.redeem(&ticket.0, now), None, "a ticket replayed");
    }

    #[test]
    fn an_expired_ticket_is_refused() {
        let tickets = AdminTickets::default();
        let now = Instant::now();
        let ticket = tickets.issue(Uuid::new_v4(), now);
        let late = now + Duration::from_secs(TICKET_SECS);
        assert_eq!(tickets.redeem(&ticket.0, late), None);
    }

    #[test]
    fn a_new_ticket_ends_the_one_the_account_held() {
        let tickets = AdminTickets::default();
        let (alex, sam) = (Uuid::new_v4(), Uuid::new_v4());
        let now = Instant::now();
        let first = tickets.issue(alex, now);
        let other = tickets.issue(sam, now);
        let second = tickets.issue(alex, now);
        assert_eq!(tickets.redeem(&first.0, now), None);
        assert_eq!(tickets.redeem(&second.0, now), Some(alex));
        // another account's ticket is left alone
        assert_eq!(tickets.redeem(&other.0, now), Some(sam));
    }

    #[test]
    fn a_made_up_ticket_is_refused() {
        let tickets = AdminTickets::default();
        let now = Instant::now();
        tickets.issue(Uuid::new_v4(), now);
        for wrong in ["", "x", &URL_SAFE_NO_PAD.encode([0u8; 32]), "%%%"] {
            assert_eq!(tickets.redeem(wrong, now), None, "{wrong:?}");
        }
    }

    #[test]
    fn pruning_forgets_the_expired_tickets_only() {
        let tickets = AdminTickets::default();
        let now = Instant::now();
        let old = tickets.issue(Uuid::new_v4(), now);
        let later = now + Duration::from_secs(TICKET_SECS / 2);
        let fresh = tickets.issue(Uuid::new_v4(), later);
        tickets.prune(now + Duration::from_secs(TICKET_SECS));
        let map = tickets.0.lock().unwrap();
        assert_eq!(map.len(), 1);
        drop(map);
        assert!(tickets.redeem(&fresh.0, later).is_some());
        assert!(tickets.redeem(&old.0, later).is_none());
    }

    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for (name, value) in pairs {
            headers.insert(*name, HeaderValue::from_static(value));
        }
        headers
    }

    #[test]
    fn only_the_account_page_and_the_hub_post_a_ticket() {
        let own = "https://hub.example";
        let web = WebOrigins::parse(["https://account.example"]).unwrap();
        let allowed = |pairs| handoff_allowed(own, &web, &headers(pairs));
        assert!(allowed(&[
            ("origin", "https://account.example"),
            ("sec-fetch-site", "same-site")
        ]));
        assert!(allowed(&[("origin", "https://hub.example")]));
        assert!(!allowed(&[]), "no origin");
        assert!(!allowed(&[("origin", "https://evil.example")]));
        assert!(!allowed(&[
            ("origin", "https://account.example"),
            ("sec-fetch-site", "cross-site")
        ]));
    }

    #[test]
    fn the_ticket_goes_to_the_admin_s_host() {
        assert_eq!(
            handoff_url("https://admin.example/admin/"),
            "https://admin.example/v1/admin/handoff"
        );
    }
}
