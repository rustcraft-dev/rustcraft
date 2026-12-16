//! The progression of the players of the official network, all of it counted here from what the
//! game instances report, so that no client can make it up: the experience of each round, which
//! makes the Braise level ([`rustcraft_protocol::progression`]). Nothing of it is bought: the
//! shards of the rounds buy only looks.
//!
//! A round ([`credit_round`]) gives experience for taking part, for its placement among several
//! players, for a finish and for a win ([`round_xp`]). A Game Night ([`credit_night`]) gives its
//! own when its podium shows.

use std::collections::HashMap;

use rustcraft_protocol::api::{GameResult, RoundProgress, XpLine};
use sqlx::PgConnection;
use uuid::Uuid;

/// The experience of a round: for taking part, for the placement (the first of several gets it
/// all, the last none, those between a share), for finishing a race, and for a win.
pub const PARTICIPATION_XP: u32 = 20;
pub const PLACEMENT_XP: u32 = 20;
pub const FINISH_XP: u32 = 10;
pub const WIN_XP: u32 = 30;
/// The experience of a Game Night for each player of its standings, and the more of its winner.
pub const NIGHT_XP: u32 = 75;
pub const NIGHT_WIN_XP: u32 = 75;

/// The experience of `lines`, all together.
fn total_xp(lines: &[XpLine]) -> u32 {
    lines.iter().map(|line| line.xp).sum()
}

fn line(reason: &str, xp: u32) -> XpLine {
    XpLine {
        reason: reason.to_string(),
        xp,
    }
}

/// The experience of `result` in a round of `players` players, by reason.
pub fn round_xp(result: &GameResult, players: usize) -> Vec<XpLine> {
    let mut lines = vec![line("progress.xp.participation", PARTICIPATION_XP)];
    if players >= 2 {
        let behind = players.saturating_sub(result.placement as usize) as u32;
        let xp = PLACEMENT_XP * behind / (players as u32 - 1);
        if xp > 0 {
            lines.push(line("progress.xp.placement", xp.min(PLACEMENT_XP)));
        }
    }
    if result.time_ms.is_some() {
        lines.push(line("progress.xp.finish", FINISH_XP));
    }
    if result.won {
        lines.push(line("progress.xp.win", WIN_XP));
    }
    lines
}

/// Adds `xp` to the experience of `account`: its experience after.
async fn add_xp(db: &mut PgConnection, account: Uuid, xp: u32) -> Result<u64, sqlx::Error> {
    let total: i64 = sqlx::query_scalar(
        "INSERT INTO network_profiles (account_id, xp) VALUES ($1, $2) \
         ON CONFLICT (account_id) DO UPDATE SET xp = network_profiles.xp + EXCLUDED.xp, \
             updated_at = now() \
         RETURNING xp",
    )
    .bind(account)
    .bind(i64::from(xp))
    .fetch_one(db)
    .await?;
    Ok(u64::try_from(total).unwrap_or(0))
}

/// Counts the experience of the round `run` (`results`, of the accounts the hub knows, already
/// written; the profiles already counted the round): how each player progressed, by account.
pub async fn credit_round(
    db: &mut PgConnection,
    run: &[u8],
    results: &[&GameResult],
) -> Result<HashMap<Uuid, RoundProgress>, sqlx::Error> {
    let mut gains = HashMap::new();
    for result in results {
        let xp_lines = round_xp(result, results.len());
        let xp = total_xp(&xp_lines);
        let after = add_xp(&mut *db, result.account, xp).await?;
        sqlx::query("UPDATE network_results SET xp = $3 WHERE run = $1 AND account_id = $2")
            .bind(run)
            .bind(result.account)
            .bind(i32::try_from(xp).unwrap_or(i32::MAX))
            .execute(&mut *db)
            .await?;
        gains.insert(
            result.account,
            RoundProgress {
                xp_before: after.saturating_sub(u64::from(xp)),
                xp_after: after,
                xp_lines,
            },
        );
    }
    Ok(gains)
}

/// What a Game Night gave one of its players.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NightGain {
    pub account: Uuid,
    pub xp: u32,
}

/// Counts the Game Night of `players` whose podium shows, won by `winner`: each played it, and
/// gets [`NIGHT_XP`] (and its winner [`NIGHT_WIN_XP`] more).
pub async fn credit_night(
    db: &mut PgConnection,
    players: &[Uuid],
    winner: Option<Uuid>,
) -> Result<Vec<NightGain>, sqlx::Error> {
    let mut gains = Vec::new();
    for &account in players {
        let won = winner == Some(account);
        let xp = NIGHT_XP + if won { NIGHT_WIN_XP } else { 0 };
        sqlx::query(
            "INSERT INTO network_profiles (account_id, xp, nights_played, nights_won) \
             VALUES ($1, $2, 1, $3::int) \
             ON CONFLICT (account_id) DO UPDATE SET \
                 xp = network_profiles.xp + EXCLUDED.xp, \
                 nights_played = network_profiles.nights_played + 1, \
                 nights_won = network_profiles.nights_won + EXCLUDED.nights_won, \
                 updated_at = now()",
        )
        .bind(account)
        .bind(i64::from(xp))
        .bind(won)
        .execute(&mut *db)
        .await?;
        gains.push(NightGain { account, xp });
    }
    Ok(gains)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(placement: u32, won: bool, time_ms: Option<u64>) -> GameResult {
        GameResult {
            account: Uuid::nil(),
            placement,
            won,
            score: 0,
            time_ms,
            stats: Default::default(),
            skin: None,
        }
    }

    #[test]
    fn a_round_gives_xp_for_taking_part_its_placement_a_finish_and_a_win() {
        // the winner of a duel: all of it but the finish
        let winner = total_xp(&round_xp(&result(1, true, None), 2));
        assert_eq!(winner, PARTICIPATION_XP + PLACEMENT_XP + WIN_XP);
        // the second of a duel: taking part only
        let second = round_xp(&result(2, false, None), 2);
        assert_eq!(
            second,
            [line("progress.xp.participation", PARTICIPATION_XP)]
        );
        // the second of five gets more than the last, less than the first
        let of_five = |placement| total_xp(&round_xp(&result(placement, false, None), 5));
        assert!(of_five(1) > of_five(2) && of_five(2) > of_five(5));
        assert_eq!(of_five(5), PARTICIPATION_XP);
        // alone, a race finished: no placement, nor a win of a practice
        let alone = total_xp(&round_xp(&result(1, false, Some(9_000)), 1));
        assert_eq!(alone, PARTICIPATION_XP + FINISH_XP);
    }
}
