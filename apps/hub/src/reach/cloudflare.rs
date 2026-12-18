//! Cloudflare's side of the Reach page: the visitors of rustcraft.dev and their countries, day
//! by day, from the GraphQL Analytics API of the zone (`httpRequests1dGroups`). It needs a token
//! with Zone Analytics Read (`--cloudflare-token-file`); a token without it gets an `authz`
//! error, which leaves the source blocked with Cloudflare's reason. The query only reads.

use serde::Deserialize;
use serde_json::json;
use sqlx::PgPool;
use time::{Date, Duration, OffsetDateTime};

use super::{parse_day, store, Fetch, Outcome, Reach, Row, CLOUDFLARE};

pub const NO_TOKEN: &str = "no token (--cloudflare-token-file)";
/// The days read at each run, today included.
const DAYS: i64 = 30;

const QUERY: &str = "query Reach($zone: String!, $since: Date!, $until: Date!) { \
    viewer { zones(filter: { zoneTag: $zone }) { \
        httpRequests1dGroups(limit: 100, filter: { date_geq: $since, date_leq: $until }) { \
            dimensions { date } \
            uniq { uniques } \
            sum { requests pageViews countryMap { clientCountryName requests } } \
        } } } }";

/// The visitors of the last [`DAYS`], at `now`.
pub async fn collect(db: &PgPool, reach: &Reach, now: OffsetDateTime) -> Outcome {
    let Some(api) = reach.endpoints.cloudflare.as_ref() else {
        return Outcome::Error("offline".into());
    };
    let Some(token) = reach.tokens.cloudflare.as_ref() else {
        return Outcome::Blocked(NO_TOKEN.into());
    };
    if !valid_zone(&reach.cloudflare_zone) {
        return Outcome::Blocked("the zone is not an id (--cloudflare-zone)".into());
    }
    let until = now.date();
    let since = until - Duration::days(DAYS - 1);
    let request = reach
        .client
        .post(format!("{api}/graphql"))
        .bearer_auth(token)
        .json(&json!({
            "query": QUERY,
            "variables": {
                "zone": reach.cloudflare_zone,
                "since": since.to_string(),
                "until": until.to_string(),
            }
        }));
    let answer: serde_json::Value = match reach.json(request).await {
        Ok(answer) => answer,
        Err(fetch @ Fetch::Refused(..)) => {
            return fetch.outcome(|status, message| match status {
                401 | 403 => Some(if message.is_empty() {
                    "Cloudflare refuses the token (--cloudflare-token-file)".to_owned()
                } else {
                    format!("Cloudflare refuses the token: {message}")
                }),
                _ => None,
            })
        }
        Err(fetch) => return fetch.outcome(|_, _| None),
    };
    let rows = match parse(&answer) {
        Ok(rows) => rows,
        Err(outcome) => return outcome,
    };
    match store(db, CLOUDFLARE, &rows).await {
        Ok(()) => Outcome::Ok,
        Err(error) => Outcome::Error(format!("the database: {error}")),
    }
}

/// Whether `zone` is a zone's id: 32 hex digits.
fn valid_zone(zone: &str) -> bool {
    zone.len() == 32 && zone.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The rows of an answer of the GraphQL API, or what to make of its errors: blocked when one
/// says the token may not read the zone (`authz`), else an error.
pub fn parse(answer: &serde_json::Value) -> Result<Vec<Row>, Outcome> {
    if let Some(errors) = answer["errors"]
        .as_array()
        .filter(|errors| !errors.is_empty())
    {
        let message = |error: &serde_json::Value| {
            error["message"]
                .as_str()
                .unwrap_or("an error")
                .chars()
                .take(200)
                .collect::<String>()
        };
        if let Some(authz) = errors.iter().find(|error| {
            error["extensions"]["code"].as_str() == Some("authz")
                || error["message"]
                    .as_str()
                    .is_some_and(|text| text.contains("not authorized"))
        }) {
            return Err(Outcome::Blocked(format!(
                "the token lacks Zone Analytics Read: {}",
                message(authz)
            )));
        }
        return Err(Outcome::Error(message(&errors[0])));
    }
    let zones = answer["data"]["viewer"]["zones"]
        .as_array()
        .ok_or_else(|| Outcome::Error("an answer of another shape".into()))?;
    let Some(zone) = zones.first() else {
        return Err(Outcome::Blocked(
            "the token does not see the zone (--cloudflare-zone)".into(),
        ));
    };
    let groups: Vec<GroupJson> = serde_json::from_value(zone["httpRequests1dGroups"].clone())
        .map_err(|error| Outcome::Error(format!("an answer of another shape: {error}")))?;
    let mut rows = Vec::new();
    for group in groups {
        let Some(day) = parse_day(&group.dimensions.date) else {
            continue;
        };
        rows.extend(group_rows(&group, day));
    }
    Ok(rows)
}

fn group_rows(group: &GroupJson, day: Date) -> Vec<Row> {
    let mut rows = vec![
        Row::new(day, "visitors", "", group.uniq.uniques),
        Row::new(day, "requests", "", group.sum.requests),
        Row::new(day, "page_views", "", group.sum.page_views),
    ];
    rows.extend(
        group
            .sum
            .country_map
            .iter()
            .filter(|country| !country.client_country_name.is_empty())
            .map(|country| {
                Row::new(
                    day,
                    "country_requests",
                    country.client_country_name.clone(),
                    country.requests,
                )
            }),
    );
    rows
}

#[derive(Deserialize)]
struct GroupJson {
    dimensions: DimensionsJson,
    uniq: UniqJson,
    sum: SumJson,
}

#[derive(Deserialize)]
struct DimensionsJson {
    date: String,
}

#[derive(Deserialize)]
struct UniqJson {
    uniques: i64,
}

#[derive(Deserialize)]
struct SumJson {
    requests: i64,
    #[serde(rename = "pageViews", default)]
    page_views: i64,
    #[serde(rename = "countryMap", default)]
    country_map: Vec<CountryJson>,
}

#[derive(Deserialize)]
struct CountryJson {
    #[serde(rename = "clientCountryName")]
    client_country_name: String,
    requests: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reach::{Endpoints, Tokens};

    fn fixture(name: &str) -> serde_json::Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/reach/fixtures")
            .join(name);
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    }

    #[test]
    fn the_visitors_and_countries_of_each_day_are_read() {
        let answer = fixture("cloudflare_ok.json");
        let groups = answer["data"]["viewer"]["zones"][0]["httpRequests1dGroups"]
            .as_array()
            .unwrap();
        let rows = parse(&answer).unwrap();
        for group in groups {
            let day = parse_day(group["dimensions"]["date"].as_str().unwrap()).unwrap();
            assert!(rows.iter().any(|row| row.day == day
                && row.metric == "visitors"
                && Some(row.value) == group["uniq"]["uniques"].as_i64()));
            let countries = group["sum"]["countryMap"].as_array().unwrap();
            let of_day: Vec<_> = rows
                .iter()
                .filter(|row| row.day == day && row.metric == "country_requests")
                .collect();
            assert_eq!(of_day.len(), countries.len());
        }
    }

    #[test]
    fn a_token_without_the_right_is_blocked_with_cloudflares_reason() {
        let answer = fixture("cloudflare_authz.json");
        let Err(Outcome::Blocked(reason)) = parse(&answer) else {
            panic!("an authz error blocks the source");
        };
        assert!(reason.contains(answer["errors"][0]["message"].as_str().unwrap()));
        let other = json!({"data": null, "errors": [{"message": "a timeout"}]});
        assert!(matches!(parse(&other), Err(Outcome::Error(_))));
        let none = json!({"data": {"viewer": {"zones": []}}, "errors": null});
        assert!(matches!(parse(&none), Err(Outcome::Blocked(_))));
    }

    #[test]
    fn only_a_zone_id_is_sent() {
        assert!(valid_zone(crate::reach::DEFAULT_CLOUDFLARE_ZONE));
        assert!(!valid_zone("rustcraft.dev"));
    }

    #[tokio::test]
    async fn without_a_token_cloudflare_is_blocked_and_nothing_panics() {
        let reach = Reach::new(
            Endpoints {
                cloudflare: Some("http://127.0.0.1:9".into()),
                ..Default::default()
            },
            Tokens::default(),
            String::new(),
            crate::reach::DEFAULT_CLOUDFLARE_ZONE.into(),
        );
        let db = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://nobody@127.0.0.1:9/none")
            .unwrap();
        let outcome = collect(&db, &reach, OffsetDateTime::now_utc()).await;
        assert_eq!(outcome, Outcome::Blocked(NO_TOKEN.into()));
    }
}
