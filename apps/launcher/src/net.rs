//! The HTTP client every request of the launcher goes through.

use std::{sync::OnceLock, time::Duration};

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;

pub fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        let config = ureq::Agent::config_builder()
            .user_agent(format!("rustcraft-launcher/{}", crate::selfupdate::VERSION))
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_recv_response(Some(Duration::from_secs(20)))
            // A stalled download fails instead of hanging; a slow one goes on
            .timeout_per_read(Some(Duration::from_secs(30)))
            .build();
        ureq::Agent::new_with_config(config)
    })
}

/// The text at `url`, or the file it names when it is not an HTTP address (tests, mirrors).
pub fn get_text(url: &str) -> Result<String> {
    Ok(String::from_utf8(get_bytes(url, 16 * 1024 * 1024)?)?)
}

/// The bytes at `url` (at most `limit`), or the file it names when it is not an HTTP address.
pub fn get_bytes(url: &str, limit: u64) -> Result<Vec<u8>> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Ok(std::fs::read(url.trim_start_matches("file://"))?);
    }
    Ok(agent()
        .get(url)
        .call()?
        .body_mut()
        .with_config()
        .limit(limit)
        .read_to_vec()?)
}
