//! GitHub's side of the Reach page: the stars with their dates and the downloads of the
//! releases (public, read with the token when there is one), and the traffic of the repository
//! (views, clones, referrers, paths), which needs a token with Administration: read.

use std::collections::BTreeMap;

use serde::Deserialize;
use sqlx::PgPool;
use time::{Date, OffsetDateTime};

use super::{day_of, store, Fetch, Fetched, Outcome, Reach, Row, GITHUB, GITHUB_TRAFFIC};
use crate::github::REPOSITORY;

/// The most pages of 100 stargazers read: past them the stars of before are left as they were.
const MAX_STAR_PAGES: u32 = 100;
/// The most pages of 100 releases read.
const MAX_RELEASE_PAGES: u32 = 5;

/// Why the traffic is closed to the hub's token.
pub const NO_ADMINISTRATION: &str = "the token lacks Administration read";
pub const NO_TOKEN: &str = "no token (--github-token-file)";

impl Reach {
    fn github(&self, path: &str) -> Option<reqwest::RequestBuilder> {
        let api = self.endpoints.github.as_ref()?;
        let request = self
            .client
            .get(format!("{api}/repos/{REPOSITORY}{path}"))
            .header("accept", "application/vnd.github+json")
            .header("x-github-api-version", "2022-11-28");
        Some(match &self.tokens.github {
            Some(token) => request.bearer_auth(token),
            None => request,
        })
    }

    async fn github_json<T: for<'de> Deserialize<'de>>(&self, path: &str) -> Fetched<T> {
        let Some(request) = self.github(path) else {
            return Err(Fetch::Silent);
        };
        self.json(request).await
    }

    /// As [`Reach::github_json`], with the dates of the stars.
    async fn stargazers(&self, page: u32) -> Fetched<Vec<StarJson>> {
        let Some(request) = self.github(&format!("/stargazers?per_page=100&page={page}")) else {
            return Err(Fetch::Silent);
        };
        self.json(request.header("accept", "application/vnd.github.star+json"))
            .await
    }
}

/// The stars and the releases, at `now`.
pub async fn collect(db: &PgPool, reach: &Reach, now: OffsetDateTime) -> Outcome {
    if reach.endpoints.github.is_none() {
        return Outcome::Error("offline".into());
    }
    let today = now.date();
    let mut outcome = Outcome::Ok;
    let mut fail = |fetch: Fetch| {
        let found = fetch.outcome(|status, _| {
            (status == 401).then(|| "GitHub refuses the token (--github-token-file)".into())
        });
        if outcome == Outcome::Ok {
            outcome = found;
        }
    };
    let mut total = None;
    match reach.github_json::<RepoJson>("").await {
        Ok(repo) => {
            total = Some(repo.stargazers_count);
            let rows = [Row::new(today, "stars_total", "", repo.stargazers_count)];
            if let Err(error) = store(db, GITHUB, &rows).await {
                return Outcome::Error(format!("the database: {error}"));
            }
        }
        Err(fetch) => fail(fetch),
    }
    match all_stars(reach).await {
        Ok((stars, whole)) => {
            if let Err(error) = store_stars(db, &stars, whole).await {
                return Outcome::Error(format!("the database: {error}"));
            }
        }
        // GitHub lists the stargazers to a signed-in user only, and refuses a fine-grained token
        // (the hub's): the day's new stars are then what the total gained over those kept
        Err(Fetch::Refused(401 | 403, _)) => {
            if let Some(total) = total {
                if let Err(error) = stars_from_total(db, today, total).await {
                    return Outcome::Error(format!("the database: {error}"));
                }
            }
        }
        Err(fetch) => fail(fetch),
    }
    let mut releases = Vec::new();
    for page in 1..=MAX_RELEASE_PAGES {
        match reach
            .github_json::<Vec<ReleaseJson>>(&format!("/releases?per_page=100&page={page}"))
            .await
        {
            Ok(read) => {
                let last = read.len() < 100;
                releases.extend(read);
                if last {
                    break;
                }
            }
            Err(fetch) => {
                fail(fetch);
                break;
            }
        }
    }
    if let Err(error) = store(db, GITHUB, &release_rows(&releases, today)).await {
        return Outcome::Error(format!("the database: {error}"));
    }
    outcome
}

/// Every star's day; whether they are all there (no page left unread).
async fn all_stars(reach: &Reach) -> Fetched<(Vec<Date>, bool)> {
    let mut days = Vec::new();
    for page in 1..=MAX_STAR_PAGES {
        let read = reach.stargazers(page).await?;
        let last = read.len() < 100;
        days.extend(read.iter().filter_map(|star| day_of(&star.starred_at)));
        if last {
            return Ok((days, true));
        }
    }
    Ok((days, false))
}

/// The new stars of each day, from the day of every star.
pub fn star_rows(days: &[Date]) -> Vec<Row> {
    let mut by_day: BTreeMap<Date, i64> = BTreeMap::new();
    for day in days {
        *by_day.entry(*day).or_default() += 1;
    }
    by_day
        .into_iter()
        .map(|(day, stars)| Row::new(day, "stars", "", stars))
        .collect()
}

/// Writes the stars of each day. Read whole, they replace those kept, so that a star taken back
/// leaves its day; else they only add to them.
async fn store_stars(db: &PgPool, days: &[Date], whole: bool) -> Result<(), sqlx::Error> {
    let rows = star_rows(days);
    if whole {
        let kept: Vec<Date> = rows.iter().map(|row| row.day).collect();
        sqlx::query(
            "DELETE FROM reach_daily WHERE source = $1 AND metric = 'stars' \
             AND NOT (day = ANY($2))",
        )
        .bind(GITHUB)
        .bind(&kept)
        .execute(db)
        .await?;
    }
    store(db, GITHUB, &rows).await
}

/// Writes as `today`'s new stars what `total` has more than the stars of the days before (fewer:
/// stars taken back). With none kept before, every star is counted on `today`: the days of the
/// stars before are poured in once from a list read by a person signed in (README, Reach).
async fn stars_from_total(db: &PgPool, today: Date, total: i64) -> Result<(), sqlx::Error> {
    let before: i64 = sqlx::query_scalar(
        "SELECT COALESCE(sum(value), 0)::bigint FROM reach_daily \
         WHERE source = $1 AND metric = 'stars' AND day < $2",
    )
    .bind(GITHUB)
    .bind(today)
    .fetch_one(db)
    .await?;
    store(db, GITHUB, &[Row::new(today, "stars", "", total - before)]).await
}

/// The total downloads of each file of the releases, on `day`.
pub fn release_rows(releases: &[ReleaseJson], day: Date) -> Vec<Row> {
    releases
        .iter()
        .flat_map(|release| {
            release.assets.iter().map(move |asset| {
                Row::new(
                    day,
                    "release_downloads",
                    format!("{}/{}", release.tag_name, asset.name),
                    asset.download_count,
                )
            })
        })
        .collect()
}

/// The traffic of the repository, at `now`.
pub async fn collect_traffic(db: &PgPool, reach: &Reach, now: OffsetDateTime) -> Outcome {
    if reach.endpoints.github.is_none() {
        return Outcome::Error("offline".into());
    }
    if reach.tokens.github.is_none() {
        return Outcome::Blocked(NO_TOKEN.into());
    }
    let today = now.date();
    let blocked = |status: u16, _: &str| match status {
        401 => Some("GitHub refuses the token (--github-token-file)".to_owned()),
        403 | 404 => Some(NO_ADMINISTRATION.to_owned()),
        _ => None,
    };
    let mut rows = Vec::new();
    for (path, kind) in [
        ("/traffic/views", Traffic::Views),
        ("/traffic/clones", Traffic::Clones),
        ("/traffic/popular/referrers", Traffic::Referrers),
        ("/traffic/popular/paths", Traffic::Paths),
    ] {
        match reach.github_json::<serde_json::Value>(path).await {
            Ok(value) => match parse_traffic(kind, &value, today) {
                Some(found) => rows.extend(found),
                None => return Outcome::Error(format!("{path}: an answer of another shape")),
            },
            Err(fetch) => return fetch.outcome(blocked),
        }
    }
    match store(db, GITHUB_TRAFFIC, &rows).await {
        Ok(()) => Outcome::Ok,
        Err(error) => Outcome::Error(format!("the database: {error}")),
    }
}

/// One of the four answers of GitHub's traffic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Traffic {
    Views,
    Clones,
    Referrers,
    Paths,
}

impl Traffic {
    /// The kind of a file saved by hand (`traffic_views.json`), by its name.
    pub fn of_file(name: &str) -> Option<Self> {
        match name {
            "traffic_views.json" => Some(Self::Views),
            "traffic_clones.json" => Some(Self::Clones),
            "traffic_popular_referrers.json" => Some(Self::Referrers),
            "traffic_popular_paths.json" => Some(Self::Paths),
            _ => None,
        }
    }
}

/// The rows of an answer of GitHub's traffic: views and clones by their own day, referrers and
/// paths (the 14 last days taken together) on `read_on`, the day they were read. None when the
/// answer is not of that shape.
pub fn parse_traffic(kind: Traffic, value: &serde_json::Value, read_on: Date) -> Option<Vec<Row>> {
    match kind {
        Traffic::Views | Traffic::Clones => {
            let (list, count, uniques) = match kind {
                Traffic::Views => ("views", "views", "view_uniques"),
                _ => ("clones", "clones", "clone_uniques"),
            };
            let days: Vec<DayJson> = serde_json::from_value(value.get(list)?.clone()).ok()?;
            Some(
                days.iter()
                    .filter_map(|day| Some((day_of(&day.timestamp)?, day)))
                    .flat_map(|(on, day)| {
                        [
                            Row::new(on, count, "", day.count),
                            Row::new(on, uniques, "", day.uniques),
                        ]
                    })
                    .collect(),
            )
        }
        Traffic::Referrers | Traffic::Paths => {
            let (field, count, uniques) = match kind {
                Traffic::Referrers => ("referrer", "referrer_views", "referrer_uniques"),
                _ => ("path", "path_views", "path_uniques"),
            };
            let items = value.as_array()?;
            let mut rows = Vec::new();
            for item in items {
                let name = item.get(field)?.as_str()?;
                let views = item.get("count")?.as_i64()?;
                let unique = item.get("uniques")?.as_i64()?;
                rows.push(Row::new(read_on, count, name, views));
                rows.push(Row::new(read_on, uniques, name, unique));
            }
            Some(rows)
        }
    }
}

#[derive(Deserialize)]
struct RepoJson {
    stargazers_count: i64,
}

#[derive(Deserialize)]
struct StarJson {
    starred_at: String,
}

#[derive(Deserialize)]
pub struct ReleaseJson {
    tag_name: String,
    #[serde(default)]
    assets: Vec<AssetJson>,
}

#[derive(Deserialize)]
struct AssetJson {
    name: String,
    download_count: i64,
}

#[derive(Deserialize)]
struct DayJson {
    timestamp: String,
    count: i64,
    uniques: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reach::parse_day;

    fn fixture(name: &str) -> serde_json::Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/reach/fixtures")
            .join(name);
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    }

    fn total(rows: &[Row], metric: &str) -> i64 {
        rows.iter()
            .filter(|row| row.metric == metric)
            .map(|row| row.value)
            .sum()
    }

    #[test]
    fn the_views_are_kept_by_their_own_day() {
        let value = fixture("traffic_views.json");
        let read_on = parse_day("2026-12-17").unwrap();
        let rows = parse_traffic(Traffic::Views, &value, read_on).unwrap();
        let days = value["views"].as_array().unwrap();
        // one row of views and one of uniques per day GitHub gave, each on its day
        assert_eq!(rows.len(), 2 * days.len());
        assert_eq!(total(&rows, "views"), value["count"].as_i64().unwrap());
        for day in days {
            let on = day_of(day["timestamp"].as_str().unwrap()).unwrap();
            assert!(rows.iter().any(|row| row.day == on
                && row.metric == "view_uniques"
                && row.value == day["uniques"].as_i64().unwrap()));
        }
        assert!(rows
            .iter()
            .all(|row| row.key.is_empty() && row.day <= read_on));
    }

    #[test]
    fn the_referrers_are_kept_on_the_day_they_were_read() {
        let value = fixture("traffic_popular_referrers.json");
        let read_on = parse_day("2026-12-17").unwrap();
        let rows = parse_traffic(Traffic::Referrers, &value, read_on).unwrap();
        let items = value.as_array().unwrap();
        assert_eq!(rows.len(), 2 * items.len());
        assert!(rows
            .iter()
            .all(|row| row.day == read_on && !row.key.is_empty()));
        let first = &items[0];
        assert!(rows.iter().any(|row| row.metric == "referrer_views"
            && row.key == first["referrer"].as_str().unwrap()
            && row.value == first["count"].as_i64().unwrap()));
    }

    #[test]
    fn an_answer_of_another_shape_is_refused() {
        let day = parse_day("2026-12-17").unwrap();
        let views = fixture("traffic_views.json");
        assert!(parse_traffic(Traffic::Referrers, &views, day).is_none());
        assert!(parse_traffic(Traffic::Clones, &views, day).is_none());
        assert!(parse_traffic(Traffic::Views, &serde_json::json!({"message": "x"}), day).is_none());
    }

    #[test]
    fn the_stars_of_a_day_are_counted_together() {
        let stars: Vec<StarJson> = serde_json::from_value(fixture("stargazers.json")).unwrap();
        let days: Vec<Date> = stars.iter().filter_map(|s| day_of(&s.starred_at)).collect();
        assert_eq!(days.len(), stars.len());
        let rows = star_rows(&days);
        assert_eq!(total(&rows, "stars"), stars.len() as i64);
        // one row per day, sorted, none empty
        assert!(rows.windows(2).all(|pair| pair[0].day < pair[1].day));
        assert!(rows.iter().all(|row| row.value > 0));
    }

    #[test]
    fn each_file_of_a_release_keeps_its_total() {
        let releases: Vec<ReleaseJson> = serde_json::from_value(fixture("releases.json")).unwrap();
        let day = parse_day("2026-12-18").unwrap();
        let rows = release_rows(&releases, day);
        let assets: usize = releases.iter().map(|release| release.assets.len()).sum();
        assert_eq!(rows.len(), assets);
        let keys: std::collections::BTreeSet<_> = rows.iter().map(|row| &row.key).collect();
        assert_eq!(keys.len(), rows.len(), "a key per file of each release");
        assert!(rows
            .iter()
            .all(|row| row.key.contains('/') && row.day == day));
    }

    #[tokio::test]
    async fn without_a_token_the_traffic_is_blocked_and_nothing_panics() {
        let reach = Reach::new(
            super::super::Endpoints {
                // never reached: refused before any request
                github: Some("http://127.0.0.1:9".into()),
                ..Default::default()
            },
            Default::default(),
            String::new(),
            String::new(),
        );
        // no database is needed to refuse: a pool that connects lazily, never used
        let db = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://nobody@127.0.0.1:9/none")
            .unwrap();
        let outcome = collect_traffic(&db, &reach, OffsetDateTime::now_utc()).await;
        assert_eq!(outcome, Outcome::Blocked(NO_TOKEN.into()));
    }
}
