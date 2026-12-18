//! Discord's side of the Reach page: the members of rustcraft's server and those online
//! (`GET /guilds/<id>?with_counts=true`), and the uses of each invite (`GET
//! /guilds/<id>/invites`, which needs the bot to hold Manage Server). GET only: the hub never
//! writes to Discord.

use serde::Deserialize;
use sqlx::PgPool;
use time::{Date, OffsetDateTime};

use super::{store, Fetched, Outcome, Reach, Row, DISCORD};

pub const NO_TOKEN: &str = "no token (--discord-token-file)";

impl Reach {
    async fn discord<T: for<'de> Deserialize<'de>>(&self, path: &str) -> Option<Fetched<T>> {
        let api = self.endpoints.discord.as_ref()?;
        let token = self.tokens.discord.as_ref()?;
        let request = self
            .client
            .get(format!("{api}/guilds/{}{path}", self.discord_guild))
            .header("authorization", format!("Bot {token}"));
        Some(self.json(request).await)
    }
}

/// The counts of the server and its invites, at `now`.
pub async fn collect(db: &PgPool, reach: &Reach, now: OffsetDateTime) -> Outcome {
    if reach.endpoints.discord.is_none() {
        return Outcome::Error("offline".into());
    }
    if reach.tokens.discord.is_none() {
        return Outcome::Blocked(NO_TOKEN.into());
    }
    if !valid_guild(&reach.discord_guild) {
        return Outcome::Blocked("the server's id is not a number (--discord-guild)".into());
    }
    let today = now.date();
    let refused = |status: u16, _: &str| match status {
        401 => Some("Discord refuses the token (--discord-token-file)".to_owned()),
        403 | 404 => Some("the bot is not in the server (--discord-guild)".to_owned()),
        _ => None,
    };
    let guild = match reach.discord::<GuildJson>("?with_counts=true").await {
        Some(Ok(guild)) => guild,
        Some(Err(fetch)) => return fetch.outcome(refused),
        None => return Outcome::Blocked(NO_TOKEN.into()),
    };
    let mut rows = guild_rows(&guild, today);
    let mut outcome = Outcome::Ok;
    match reach.discord::<Vec<InviteJson>>("/invites").await {
        Some(Ok(invites)) => rows.extend(invite_rows(&invites, today)),
        Some(Err(fetch)) => {
            // the counts stay; the reason says what is missing
            outcome = match fetch.outcome(|status, _| {
                (status == 403).then(|| "invites: the bot lacks Manage Server".to_owned())
            }) {
                Outcome::Blocked(reason) => Outcome::Blocked(reason),
                other => {
                    Outcome::Error(format!("invites: {}", other.reason().unwrap_or("unknown")))
                }
            };
        }
        None => {}
    }
    if let Err(error) = store(db, DISCORD, &rows).await {
        return Outcome::Error(format!("the database: {error}"));
    }
    outcome
}

/// Whether `guild` is an id of Discord: a number, as it names one in a path.
fn valid_guild(guild: &str) -> bool {
    (1..=24).contains(&guild.len()) && guild.bytes().all(|b| b.is_ascii_digit())
}

pub fn guild_rows(guild: &GuildJson, day: Date) -> Vec<Row> {
    let mut rows = Vec::new();
    if let Some(members) = guild.approximate_member_count {
        rows.push(Row::new(day, "members", "", members));
    }
    if let Some(online) = guild.approximate_presence_count {
        rows.push(Row::new(day, "online", "", online));
    }
    rows
}

pub fn invite_rows(invites: &[InviteJson], day: Date) -> Vec<Row> {
    invites
        .iter()
        .filter(|invite| !invite.code.is_empty())
        .map(|invite| Row::new(day, "invite_uses", invite.code.clone(), invite.uses))
        .collect()
}

#[derive(Deserialize)]
pub struct GuildJson {
    #[serde(default)]
    approximate_member_count: Option<i64>,
    #[serde(default)]
    approximate_presence_count: Option<i64>,
}

#[derive(Deserialize)]
pub struct InviteJson {
    code: String,
    #[serde(default)]
    uses: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reach::{parse_day, Endpoints, Tokens};

    fn fixture(name: &str) -> Vec<u8> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/reach/fixtures")
            .join(name);
        std::fs::read(path).unwrap()
    }

    #[test]
    fn the_counts_of_the_server_are_read() {
        let bytes = fixture("discord_guild.json");
        let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let guild: GuildJson = serde_json::from_slice(&bytes).unwrap();
        let day = parse_day("2026-12-18").unwrap();
        let rows = guild_rows(&guild, day);
        let of = |metric: &str| {
            rows.iter()
                .find(|row| row.metric == metric)
                .map(|row| row.value)
        };
        assert_eq!(of("members"), value["approximate_member_count"].as_i64());
        assert_eq!(of("online"), value["approximate_presence_count"].as_i64());
        // a guild read without the counts gives none, rather than zeros
        let bare: GuildJson = serde_json::from_str(r#"{"id": "1", "name": "x"}"#).unwrap();
        assert!(guild_rows(&bare, day).is_empty());
    }

    #[test]
    fn each_invite_keeps_its_uses_under_its_code() {
        let bytes = fixture("discord_invites.json");
        let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let invites: Vec<InviteJson> = serde_json::from_slice(&bytes).unwrap();
        let rows = invite_rows(&invites, parse_day("2026-12-18").unwrap());
        assert_eq!(rows.len(), value.as_array().unwrap().len());
        for invite in value.as_array().unwrap() {
            assert!(rows
                .iter()
                .any(|row| row.key == invite["code"].as_str().unwrap()
                    && row.value == invite["uses"].as_i64().unwrap()));
        }
    }

    #[test]
    fn only_a_numeric_id_names_the_server() {
        assert!(valid_guild(crate::reach::DEFAULT_DISCORD_GUILD));
        assert!(!valid_guild("../users/@me"));
        assert!(!valid_guild(""));
    }

    #[tokio::test]
    async fn without_a_token_discord_is_blocked_and_nothing_panics() {
        let reach = Reach::new(
            Endpoints {
                discord: Some("http://127.0.0.1:9".into()),
                ..Default::default()
            },
            Tokens::default(),
            crate::reach::DEFAULT_DISCORD_GUILD.into(),
            String::new(),
        );
        let db = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://nobody@127.0.0.1:9/none")
            .unwrap();
        let outcome = collect(&db, &reach, OffsetDateTime::now_utc()).await;
        assert_eq!(outcome, Outcome::Blocked(NO_TOKEN.into()));
    }
}
