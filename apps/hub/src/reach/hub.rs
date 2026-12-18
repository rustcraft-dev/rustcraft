//! The hub's own side of the Reach page: the accounts made each day, the accounts seen each day
//! (`signins_daily`: a game session made or used, kept [`SIGNINS_DAYS`]) and who comes back
//! after their first day.

use sqlx::{PgConnection, PgPool};
use time::{Date, Duration, OffsetDateTime};
use uuid::Uuid;

use super::{store_max, Outcome, Row, HUB};

/// How long `signins_daily` keeps a day.
pub const SIGNINS_DAYS: i64 = 400;
/// The days the collector writes again at each run: it runs every 6 hours, so a few days are
/// enough for a hub stopped a while.
const RECENT_DAYS: i64 = 8;

/// Notes that `account` was seen today: a game session made or used. One row a day at most.
pub async fn record_signin(conn: &mut PgConnection, account: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO signins_daily (day, account) VALUES ((now() AT TIME ZONE 'UTC')::date, $1) \
         ON CONFLICT DO NOTHING",
    )
    .bind(account)
    .execute(conn)
    .await?;
    Ok(())
}

/// Forgets the days of `signins_daily` older than [`SIGNINS_DAYS`] before `today`.
pub async fn purge_signins(db: &PgPool, today: Date) -> Result<u64, sqlx::Error> {
    let done = sqlx::query("DELETE FROM signins_daily WHERE day < $1")
        .bind(today - Duration::days(SIGNINS_DAYS))
        .execute(db)
        .await?;
    Ok(done.rows_affected())
}

/// Keeps for good the accounts made and the accounts seen on each of the last days, so that
/// they outlive the purge of `signins_daily`.
pub async fn collect(db: &PgPool, now: OffsetDateTime) -> Outcome {
    let since = now.date() - Duration::days(RECENT_DAYS - 1);
    match recent_rows(db, since).await {
        Ok(rows) => match store_max(db, HUB, &rows).await {
            Ok(()) => Outcome::Ok,
            Err(error) => Outcome::Error(format!("the database: {error}")),
        },
        Err(error) => Outcome::Error(format!("the database: {error}")),
    }
}

async fn recent_rows(db: &PgPool, since: Date) -> Result<Vec<Row>, sqlx::Error> {
    let made: Vec<(Date, i64)> = sqlx::query_as(
        "SELECT (created_at AT TIME ZONE 'UTC')::date AS day, count(*) FROM accounts \
         WHERE created_at >= $1::date::timestamp AT TIME ZONE 'UTC' GROUP BY 1",
    )
    .bind(since)
    .fetch_all(db)
    .await?;
    let seen: Vec<(Date, i64)> =
        sqlx::query_as("SELECT day, count(*) FROM signins_daily WHERE day >= $1 GROUP BY day")
            .bind(since)
            .fetch_all(db)
            .await?;
    Ok(made
        .into_iter()
        .map(|(day, accounts)| Row::new(day, "new_accounts", "", accounts))
        .chain(
            seen.into_iter()
                .map(|(day, players)| Row::new(day, "players", "", players)),
        )
        .collect())
}

/// The first day `signins_daily` holds, none while it is empty.
pub async fn signins_since(db: &PgPool) -> Result<Option<Date>, sqlx::Error> {
    sqlx::query_scalar("SELECT min(day) FROM signins_daily")
        .fetch_one(db)
        .await
}

/// The accounts made from `from` to `to` (both included): the day each was made, and the last
/// day it was seen after it.
pub async fn cohort(
    db: &PgPool,
    from: Date,
    to: Date,
) -> Result<Vec<(Date, Option<Date>)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT (a.created_at AT TIME ZONE 'UTC')::date AS made, \
             (SELECT max(s.day) FROM signins_daily s WHERE s.account = a.id) AS last \
         FROM accounts a \
         WHERE a.created_at >= $1::date::timestamp AT TIME ZONE 'UTC' \
             AND a.created_at < ($2::date + 1)::timestamp AT TIME ZONE 'UTC'",
    )
    .bind(from)
    .bind(to)
    .fetch_all(db)
    .await
}

/// Of `accounts` (the day each was made, and the last day it was seen), those seen again
/// `after` days or more after their day, and their share in percent (one decimal). None when
/// there is no account, when the step is not reached yet by every one of them at `today`, or
/// when `signins_daily` (begun on `since`) did not cover it: never a made-up share.
pub fn returned(
    accounts: &[(Date, Option<Date>)],
    after: i64,
    today: Date,
    since: Option<Date>,
) -> Option<(i64, f64)> {
    let since = since?;
    if accounts.is_empty() {
        return None;
    }
    let mut back = 0;
    for (made, last) in accounts {
        let step = *made + Duration::days(after);
        if step > today || step < since {
            return None;
        }
        if last.is_some_and(|last| last >= step) {
            back += 1;
        }
    }
    let share = (back as f64 * 1000.0 / accounts.len() as f64).round() / 10.0;
    Some((back, share))
}

/// As [`returned`], counting so far: the accounts seen again `after` days or more after their
/// day, whether or not every one could be yet. None before `signins_daily` began.
pub fn returned_so_far(
    accounts: &[(Date, Option<Date>)],
    after: i64,
    since: Option<Date>,
) -> Option<i64> {
    since?;
    Some(
        accounts
            .iter()
            .filter(|(made, last)| last.is_some_and(|last| last >= *made + Duration::days(after)))
            .count() as i64,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reach::parse_day;

    fn day(text: &str) -> Date {
        parse_day(text).unwrap()
    }

    #[test]
    fn an_account_counts_as_back_from_the_step_on() {
        let made = day("2026-12-01");
        let accounts = [
            (made, Some(day("2026-12-02"))),
            (made, Some(day("2026-12-09"))),
            (made, None),
            (made, Some(made)),
        ];
        let today = day("2026-12-31");
        let since = Some(day("2026-11-01"));
        let (d1, d1_share) = returned(&accounts, 1, today, since).unwrap();
        let (d7, d7_share) = returned(&accounts, 7, today, since).unwrap();
        // more come back after a day than after a week, and none counts on its own day
        assert!(d1 > d7 && d7 > 0);
        assert!(d1_share > d7_share);
        assert!(d1 < accounts.len() as i64);
        assert!((0.0..=100.0).contains(&d1_share));
    }

    #[test]
    fn a_step_not_reached_or_not_covered_has_no_share() {
        let made = day("2026-12-10");
        let accounts = [(made, Some(day("2026-12-11")))];
        let since = Some(day("2026-12-01"));
        // a week has not gone by yet
        assert_eq!(returned(&accounts, 7, day("2026-12-12"), since), None);
        assert!(returned(&accounts, 1, day("2026-12-12"), since).is_some());
        // the sign-ins began after the step: nothing is known of it
        assert_eq!(
            returned(&accounts, 1, day("2026-12-31"), Some(day("2026-12-20"))),
            None
        );
        // no sign-in kept at all, or no account
        assert_eq!(returned(&accounts, 1, day("2026-12-31"), None), None);
        assert_eq!(returned(&[], 1, day("2026-12-31"), since), None);
        assert_eq!(returned_so_far(&accounts, 1, None), None);
    }

    #[test]
    fn counting_so_far_never_counts_more_than_the_accounts() {
        let made = day("2026-12-10");
        let accounts = [(made, Some(day("2026-12-11"))), (made, None)];
        let since = Some(made);
        let d1 = returned_so_far(&accounts, 1, since).unwrap();
        let d7 = returned_so_far(&accounts, 7, since).unwrap();
        assert!(d7 <= d1 && d1 <= accounts.len() as i64);
    }
}
