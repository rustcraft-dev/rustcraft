//! What the hub counts by itself for the Reach page: the downloads of the Forge through
//! `GET /get/<channel>/<platform>`, which answers with a redirect to the file, and the
//! launcher's first launches and updates (`POST /v1/reach/launch`). A number of the day each,
//! nothing else: no id, no address (the limit per address holds a keyed hash of it, in memory,
//! for [`crate::ratelimit::REACH_WINDOW`]).

use std::time::Instant;

use axum::{
    extract::{Path, State},
    http::{
        header::{CACHE_CONTROL, LOCATION, USER_AGENT},
        HeaderMap, HeaderValue, Method, StatusCode,
    },
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use rustcraft_protocol::api::ErrorCode;
use serde::Deserialize;
use time::OffsetDateTime;

use super::{count, FORGE, LAUNCHER};
use crate::{
    error::AppError,
    ratelimit::{ip_key, ClientIp},
    routes::ApiJson,
    ship::forge::CHANNELS,
    AppState,
};

/// The longest version a launcher tells.
pub const MAX_VERSION: usize = 32;
/// The longest platform's key.
pub const MAX_PLATFORM: usize = 48;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/get/{channel}/{platform}", get(download))
        .route("/v1/reach/launch", post(launch))
}

fn not_found(message: &str) -> AppError {
    AppError::new(ErrorCode::NotFound, message)
}

fn unavailable() -> AppError {
    AppError::new(
        ErrorCode::Internal,
        "The Forge does not answer: download from https://dl.rustcraft.dev.",
    )
    .with_status(StatusCode::SERVICE_UNAVAILABLE)
}

/// Whether `platform` may be a key of a manifest: lower case letters, digits, `-` and `_`.
pub fn valid_platform(platform: &str) -> bool {
    (1..=MAX_PLATFORM).contains(&platform.len())
        && platform
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// Whether `version` is a short version: letters, digits, `.`, `-` and `+`.
pub fn valid_version(version: &str) -> bool {
    (1..=MAX_VERSION).contains(&version.len())
        && version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+'))
}

/// Whether the request comes from a robot that says so, which follows links without
/// downloading anything for a player: read to leave it out, never kept.
fn robot(headers: &HeaderMap) -> bool {
    let Some(agent) = headers
        .get(USER_AGENT)
        .and_then(|value| value.to_str().ok())
    else {
        return false;
    };
    let agent = agent.to_ascii_lowercase();
    ["bot", "crawl", "spider", "slurp", "preview"]
        .iter()
        .any(|word| agent.contains(word))
}

/// `GET /get/<channel>/<platform>`: one download of the channel's current release, and a
/// redirect to its file on the Forge.
async fn download(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    method: Method,
    headers: HeaderMap,
    Path((channel, platform)): Path<(String, String)>,
) -> Result<Response, AppError> {
    if !CHANNELS.contains(&channel.as_str()) {
        return Err(not_found("There is no such channel."));
    }
    if !valid_platform(&platform) {
        return Err(not_found("There is no such platform."));
    }
    let (view, _) = state.ship.forge().await;
    if !view.reachable {
        return Err(unavailable());
    }
    let Some(listed) = view.channel(&channel) else {
        return Err(not_found("The Forge has no such channel yet."));
    };
    if !listed.signed {
        tracing::warn!(channel, "reach: the channel's signature does not hold");
        return Err(unavailable());
    }
    let Some(version) = listed.version.clone() else {
        return Err(not_found("The channel has no release yet."));
    };
    let Some(url) = state.ship.forge.link(&version, &platform).await else {
        return Err(not_found(
            "The current release has no file for this platform.",
        ));
    };
    let location = HeaderValue::from_str(&url).map_err(|_| unavailable())?;
    if method == Method::GET
        && !robot(&headers)
        && state
            .reach
            .limits
            .download(ip_key(&state.ip_secret, ip), Instant::now())
    {
        let key = format!("{channel}/{platform}/{version}");
        let today = OffsetDateTime::now_utc().date();
        // a download that cannot be counted is a download still
        if let Err(error) = count(&state.db, today, FORGE, "download", &key).await {
            tracing::warn!(%error, "reach: a download was not counted");
        }
    }
    Ok((
        StatusCode::FOUND,
        [
            (LOCATION, location),
            (CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
    )
        .into_response())
}

/// What the launcher tells of a launch.
#[derive(Debug, Deserialize)]
pub struct LaunchRequest {
    /// `first` after an install, `update` after an update of itself.
    pub kind: String,
    pub version: String,
    pub platform: String,
}

impl LaunchRequest {
    /// The key it is counted under, when it holds only what may be counted.
    pub fn key(&self) -> Option<String> {
        (matches!(self.kind.as_str(), "first" | "update")
            && valid_version(&self.version)
            && valid_platform(&self.platform))
        .then(|| format!("{}/{}/{}", self.kind, self.platform, self.version))
    }
}

/// `POST /v1/reach/launch`: counts a launch of the launcher, by day.
async fn launch(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    ApiJson(request): ApiJson<LaunchRequest>,
) -> Result<StatusCode, AppError> {
    let Some(key) = request.key() else {
        return Err(AppError::new(
            ErrorCode::InvalidRequest,
            "kind is first or update; version and platform are short keys.",
        ));
    };
    if !state
        .reach
        .limits
        .launch(ip_key(&state.ip_secret, ip), Instant::now())
    {
        return Err(AppError::new(ErrorCode::RateLimited, "Too many launches.")
            .retry_after(crate::ratelimit::REACH_WINDOW.as_secs()));
    }
    count(
        &state.db,
        OffsetDateTime::now_utc().date(),
        LAUNCHER,
        "launch",
        &key,
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(kind: &str, version: &str, platform: &str) -> LaunchRequest {
        LaunchRequest {
            kind: kind.into(),
            version: version.into(),
            platform: platform.into(),
        }
    }

    #[test]
    fn a_launch_is_counted_only_with_bounded_values() {
        let good = request("first", "0.30", "linux-x86_64");
        let key = good.key().unwrap();
        assert!(key.contains("first") && key.contains("0.30") && key.contains("linux-x86_64"));
        assert!(
            request("update", "0.30.0-nightly.20261215", "windows-x86_64")
                .key()
                .is_some()
        );
        for wrong in [
            request("install", "0.30", "linux-x86_64"),
            request("first", "", "linux-x86_64"),
            request("first", &"9".repeat(MAX_VERSION + 1), "linux-x86_64"),
            request("first", "0.30 <script>", "linux-x86_64"),
            request("first", "0.30", "Linux"),
            request("first", "0.30", "linux/../x"),
            request("first", "0.30", &"a".repeat(MAX_PLATFORM + 1)),
        ] {
            assert_eq!(wrong.key(), None, "{wrong:?}");
        }
    }

    #[test]
    fn a_robot_that_says_so_is_left_out() {
        let mut headers = HeaderMap::new();
        assert!(!robot(&headers));
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static("Mozilla/5.0 (X11; Linux x86_64)"),
        );
        assert!(!robot(&headers));
        headers.insert(USER_AGENT, HeaderValue::from_static("Googlebot/2.1"));
        assert!(robot(&headers));
    }
}
