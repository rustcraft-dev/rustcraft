//! The Workshop of the official network (L'Atelier): the cosmetics of
//! [`rustcraft_protocol::cosmetics`], bought with shards or earned by a level, and what each
//! account wears, one of each kind. Only the bought ones are stored (`network_cosmetics`, with
//! those the trophies of before earned, given for nothing when they were removed): those earned
//! follow from the experience, so that a player has them as soon as it earned them. What a
//! player wears (`network_equipped`) comes to the servers with the presence of their players
//! (`parties::presence`), for the others to see.
//!
//! An action that cannot be done (too few shards, a cosmetic not owned) is not an error: the
//! answer is the Workshop as it is, with the reason (`workshop.refused.*`, keys of the language
//! files), which the player is told.

use std::collections::{HashMap, HashSet};

use rustcraft_protocol::{
    api::{ErrorCode, WorkshopAction, WorkshopView},
    cosmetics::{cosmetic_of, CosmeticKind, Looks, Unlock, COSMETICS},
    progression::level_of,
};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::AppError;

/// The ids of the cosmetics `account` owns, in the order of the catalogue: those it bought, and
/// those its `level` earned it. A cosmetic bought that the catalogue no longer has is left out.
pub fn owned(bought: &HashSet<String>, level: u32) -> Vec<String> {
    COSMETICS
        .iter()
        .filter(|cosmetic| match cosmetic.unlock {
            Unlock::Shards(_) => bought.contains(cosmetic.id),
            Unlock::Level(at) => level >= at,
        })
        .map(|cosmetic| cosmetic.id.to_string())
        .collect()
}

/// The kind a row of `network_equipped` dresses, when its cosmetic is one of the catalogue, of
/// that kind: rows of cosmetics or kinds removed since are kept in the database and ignored.
pub fn worn(kind: &str, cosmetic: &str) -> Option<CosmeticKind> {
    let kind = CosmeticKind::parse(kind)?;
    cosmetic_of(cosmetic)
        .filter(|known| known.kind == kind)
        .map(|_| kind)
}

/// The shards and the experience of `account`.
async fn totals(db: &mut PgConnection, account: Uuid) -> Result<(u64, u64), sqlx::Error> {
    let (coins, xp): (i64, i64) =
        sqlx::query_as("SELECT coins, xp FROM network_profiles WHERE account_id = $1")
            .bind(account)
            .fetch_optional(&mut *db)
            .await?
            .unwrap_or_default();
    Ok((
        u64::try_from(coins).unwrap_or(0),
        u64::try_from(xp).unwrap_or(0),
    ))
}

/// The cosmetics `account` owns now.
pub async fn owned_by(
    db: &mut PgConnection,
    account: Uuid,
    xp: u64,
) -> Result<Vec<String>, sqlx::Error> {
    let bought: HashSet<String> =
        sqlx::query_scalar("SELECT cosmetic FROM network_cosmetics WHERE account_id = $1")
            .bind(account)
            .fetch_all(&mut *db)
            .await?
            .into_iter()
            .collect();
    Ok(owned(&bought, level_of(xp)))
}

/// What each account of `accounts` wears; those that wear nothing are left out. A row of a
/// cosmetic the catalogue no longer has, or of a kind there is no more, is not worn.
pub async fn looks(
    db: &mut PgConnection,
    accounts: &[Uuid],
) -> Result<HashMap<Uuid, Looks>, sqlx::Error> {
    let rows: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT account_id, kind, cosmetic FROM network_equipped WHERE account_id = ANY($1)",
    )
    .bind(accounts)
    .fetch_all(db)
    .await?;
    let mut looks: HashMap<Uuid, Looks> = HashMap::new();
    for (account, kind, cosmetic) in rows {
        if let Some(kind) = worn(&kind, &cosmetic) {
            looks.entry(account).or_default().set(kind, Some(cosmetic));
        }
    }
    Ok(looks)
}

/// The Workshop as `account` sees it.
async fn view(db: &mut PgConnection, account: Uuid) -> Result<WorkshopView, sqlx::Error> {
    let (coins, xp) = totals(&mut *db, account).await?;
    let owned = owned_by(&mut *db, account, xp).await?;
    let looks = looks(&mut *db, &[account])
        .await?
        .remove(&account)
        .unwrap_or_default();
    Ok(WorkshopView {
        coins,
        owned,
        looks,
        refused: None,
    })
}

/// Why `action` of `account` cannot be done, a key of the language files; none when it was done.
async fn act(
    db: &mut PgConnection,
    account: Uuid,
    action: &WorkshopAction,
) -> Result<Option<&'static str>, AppError> {
    let unknown = || AppError::new(ErrorCode::NotFound, "No cosmetic has that id.");
    match action {
        WorkshopAction::View => Ok(None),
        WorkshopAction::Buy { cosmetic } => {
            let cosmetic = cosmetic_of(cosmetic).ok_or_else(unknown)?;
            let Unlock::Shards(price) = cosmetic.unlock else {
                return Ok(Some("workshop.refused.earned"));
            };
            let (_, xp) = totals(&mut *db, account).await?;
            if owned_by(&mut *db, account, xp)
                .await?
                .iter()
                .any(|id| id == cosmetic.id)
            {
                return Ok(Some("workshop.refused.owned"));
            }
            // the shards are taken only when there are enough, whatever else runs meanwhile
            let paid = sqlx::query(
                "UPDATE network_profiles SET coins = coins - $2, updated_at = now() \
                 WHERE account_id = $1 AND coins >= $2",
            )
            .bind(account)
            .bind(i64::from(price))
            .execute(&mut *db)
            .await?;
            if paid.rows_affected() == 0 {
                return Ok(Some("workshop.refused.shards"));
            }
            sqlx::query(
                "INSERT INTO network_cosmetics (account_id, cosmetic, price) VALUES ($1, $2, $3)",
            )
            .bind(account)
            .bind(cosmetic.id)
            .bind(price as i32)
            .execute(&mut *db)
            .await?;
            Ok(None)
        }
        WorkshopAction::Equip { cosmetic } => {
            let cosmetic = cosmetic_of(cosmetic).ok_or_else(unknown)?;
            let (_, xp) = totals(&mut *db, account).await?;
            if !owned_by(&mut *db, account, xp)
                .await?
                .iter()
                .any(|id| id == cosmetic.id)
            {
                return Ok(Some("workshop.refused.locked"));
            }
            sqlx::query(
                "INSERT INTO network_equipped (account_id, kind, cosmetic) VALUES ($1, $2, $3) \
                 ON CONFLICT (account_id, kind) DO UPDATE SET cosmetic = EXCLUDED.cosmetic",
            )
            .bind(account)
            .bind(cosmetic.kind.name())
            .bind(cosmetic.id)
            .execute(&mut *db)
            .await?;
            Ok(None)
        }
        WorkshopAction::Unequip { kind } => {
            sqlx::query("DELETE FROM network_equipped WHERE account_id = $1 AND kind = $2")
                .bind(account)
                .bind(kind.name())
                .execute(&mut *db)
                .await?;
            Ok(None)
        }
    }
}

/// Does `action` for `account`, in one transaction, and answers the Workshop as it sees it after.
pub async fn workshop(
    db: &PgPool,
    account: Uuid,
    action: &WorkshopAction,
) -> Result<WorkshopView, AppError> {
    let mut tx = db.begin().await?;
    let known: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM accounts WHERE id = $1)")
        .bind(account)
        .fetch_one(&mut *tx)
        .await?;
    if !known {
        return Err(AppError::new(
            ErrorCode::NotFound,
            "No account has that id.",
        ));
    }
    let refused = act(&mut tx, account, action).await?;
    let view = view(&mut tx, account).await?;
    tx.commit().await?;
    Ok(WorkshopView {
        refused: refused.map(str::to_string),
        ..view
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cosmetic_removed_from_the_catalogue_is_neither_owned_nor_worn() {
        let gone = "trail_of_a_removed_season";
        assert!(cosmetic_of(gone).is_none());
        let bought: HashSet<String> = [gone.to_string()].into();
        assert!(owned(&bought, 1).is_empty());
        assert_eq!(worn("trail", gone), None);
        // a kind removed, or a row whose cosmetic is of another kind
        let known = COSMETICS[0];
        let other = CosmeticKind::ALL
            .into_iter()
            .find(|kind| *kind != known.kind)
            .unwrap();
        assert_eq!(worn("plume", known.id), None);
        assert_eq!(worn(other.name(), known.id), None);
        assert_eq!(worn(known.kind.name(), known.id), Some(known.kind));
    }

    #[test]
    fn a_player_owns_what_it_bought_and_what_its_level_earned() {
        let sold = COSMETICS
            .iter()
            .find(|c| matches!(c.unlock, Unlock::Shards(_)))
            .unwrap();
        let (at, earned) = COSMETICS
            .iter()
            .find_map(|c| match c.unlock {
                Unlock::Level(at) => Some((at, c)),
                _ => None,
            })
            .unwrap();
        let bought: HashSet<String> = [sold.id.to_string()].into();
        assert!(owned(&HashSet::new(), 1).iter().all(|id| id != sold.id));
        let below = owned(&bought, at - 1);
        assert!(below.iter().any(|id| id == sold.id));
        assert!(below.iter().all(|id| id != earned.id));
        assert!(owned(&HashSet::new(), at).iter().any(|id| id == earned.id));
    }
}
