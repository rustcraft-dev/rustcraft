//! The Hall of Records of the official network (Le Hall des Records).
//!
//! The Hall shows a statue of the holder of the record of each game, wearing the skin it wore in
//! its last round (`network_profiles.skin`). The
//! record of a game is its shortest time, or else its best score, or else the most wins, read
//! from `network_stats`.

use std::collections::HashMap;

use rustcraft_protocol::api::{HallFigure, HallRecord, HallView, RecordValue};
use sqlx::PgConnection;
use uuid::Uuid;

/// A holder of a record: its game, account, name, skin and record.
type HolderRow = (String, Uuid, String, Option<String>, i64);

/// The Hall: the record of each game of `games` that has one, in their order.
pub async fn hall(db: &mut PgConnection, games: &[String]) -> Result<HallView, sqlx::Error> {
    // the first of each game, by the order given: the record, then the account for a tie
    let holders = |value: &str, order: &str, kept: &str| {
        format!(
            "SELECT DISTINCT ON (s.game) s.game, s.account_id, a.display_name, p.skin, {value} \
             FROM network_stats s \
             JOIN accounts a ON a.id = s.account_id AND a.status = 'active' \
             LEFT JOIN network_profiles p ON p.account_id = s.account_id \
             WHERE s.game = ANY($1) AND {kept} \
             ORDER BY s.game, {value} {order}, s.account_id"
        )
    };
    let mut records: HashMap<String, HallRecord> = HashMap::new();
    let kinds = [
        ("s.best_time_ms", "ASC", "s.best_time_ms IS NOT NULL"),
        ("s.best_score", "DESC", "s.best_score > 0"),
        ("s.wins::bigint", "DESC", "s.wins > 0"),
    ];
    for (kind, (value, order, kept)) in kinds.into_iter().enumerate() {
        let rows: Vec<HolderRow> = sqlx::query_as(sqlx::AssertSqlSafe(holders(value, order, kept)))
            .bind(games)
            .fetch_all(&mut *db)
            .await?;
        for (game, account, name, skin, value) in rows {
            let value = match kind {
                0 => RecordValue::Time(u64::try_from(value).unwrap_or(0)),
                1 => RecordValue::Score(value),
                _ => RecordValue::Wins(u32::try_from(value).unwrap_or(0)),
            };
            records.entry(game.clone()).or_insert(HallRecord {
                game,
                holder: HallFigure {
                    account,
                    name,
                    skin,
                },
                value,
            });
        }
    }
    Ok(HallView {
        records: games
            .iter()
            .filter_map(|game| records.remove(game))
            .collect(),
    })
}

/// A best of `network_stats` an admin takes out of the Hall, when a record is suspect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Best {
    Time,
    Score,
}

/// Takes the best `best` of `account` in `game` out of `network_stats`, in `conn`, and for a
/// time the account's ghosts on the game's courses: the Hall then shows the next best (or the
/// next kind of record), and a later round of the account sets its best again. The value taken
/// and the ghosts thrown away; none when the account has no such best.
pub async fn remove_best(
    conn: &mut PgConnection,
    game: &str,
    account: Uuid,
    best: Best,
) -> Result<Option<(i64, u64)>, sqlx::Error> {
    let column = match best {
        Best::Time => "best_time_ms",
        Best::Score => "best_score",
    };
    let value: Option<i64> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT {column} FROM network_stats \
         WHERE account_id = $1 AND game = $2 AND {column} IS NOT NULL FOR UPDATE"
    )))
    .bind(account)
    .bind(game)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(value) = value else {
        return Ok(None);
    };
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE network_stats SET {column} = NULL WHERE account_id = $1 AND game = $2"
    )))
    .bind(account)
    .bind(game)
    .execute(&mut *conn)
    .await?;
    let ghosts = match best {
        Best::Time => sqlx::query("DELETE FROM network_ghosts WHERE game = $1 AND account_id = $2")
            .bind(game)
            .bind(account)
            .execute(&mut *conn)
            .await?
            .rows_affected(),
        Best::Score => 0,
    };
    Ok(Some((value, ghosts)))
}
