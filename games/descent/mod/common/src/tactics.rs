//! What the bots of The Descent weigh: the powers of the guardians and when to step away from
//! them, where to stand so that a guardian turns its back on the players, whether to go and
//! bring a fallen partner back, and when the ember hearts matter more than the fight. Points
//! are `[x, z]` in the coordinates of the room.

use crate::{ROOM_SIZE, THRESHOLD_Z, TICKS_PER_SECOND};

/// The power of a guardian that strikes everyone near it at once: how far, and the ticks between
/// two of them. A person counts them after the first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Power {
    pub reach: f32,
    pub every: u64,
}

/// The power of the guardian of the kind `guardian` to step away from: the Thornwarden's thorns
/// and the Sentinel's eruption. None for the Hollow King, who steps behind those who keep away.
pub fn power(guardian: &str) -> Option<Power> {
    let (reach, every) = match guardian {
        "thornwarden" => (6.0, 140),
        "obsidian_sentinel" => (5.0, 160),
        _ => return None,
    };
    Some(Power { reach, every })
}

/// The ticks a bot keeps away past the time it expects the power: the guardian holds it until
/// someone is near.
const PATIENCE: u64 = TICKS_PER_SECOND;

/// Whether a bot keeps out of the reach of the power at `now`: it was seen once and is expected
/// at `ready` (none before the first), the bot leaving `early` ticks before.
pub fn keeps_away(ready: Option<u64>, now: u64, early: u64) -> bool {
    ready.is_some_and(|ready| now + early >= ready && now < ready + PATIENCE)
}

/// The arena a bot stays in, a block off its walls.
fn in_arena([x, z]: [f32; 2]) -> [f32; 2] {
    [
        x.clamp(2.0, ROOM_SIZE[0] as f32 - 2.0),
        z.clamp(2.0, THRESHOLD_Z as f32 - 1.0),
    ]
}

/// The way from `from` to `to`, of length 1; none when they are one point.
fn toward(from: [f32; 2], to: [f32; 2]) -> Option<[f32; 2]> {
    let [dx, dz] = [to[0] - from[0], to[1] - from[1]];
    let far = dx.hypot(dz);
    (far > 0.05).then_some([dx / far, dz / far])
}

/// Where a bot at `me` stands to strike the guardian, `reach` from it: on the side away from the
/// players at `players`, so that it turns its back on them; from where it comes with none about.
pub fn draw_away(guardian: [f32; 2], me: [f32; 2], players: &[[f32; 2]], reach: f32) -> [f32; 2] {
    let n = players.len().max(1) as f32;
    let middle = players
        .iter()
        .fold([0.0, 0.0], |[x, z], p| [x + p[0] / n, z + p[1] / n]);
    let way = (!players.is_empty())
        .then(|| toward(middle, guardian))
        .flatten()
        .or_else(|| toward(guardian, me))
        .unwrap_or([0.0, 1.0]);
    let at = |way: [f32; 2]| [guardian[0] + way[0] * reach, guardian[1] + way[1] * reach];
    // round it, not through it: by its side first when it stands between
    if let Some(mine) = toward(guardian, me) {
        if mine[0] * way[0] + mine[1] * way[1] < -0.3 {
            let side = [-way[1], way[0]];
            let sign = (mine[0] * side[0] + mine[1] * side[1] >= 0.0) as i32 * 2 - 1;
            return in_arena(at(side.map(|v| v * sign as f32)));
        }
    }
    in_arena(at(way))
}

/// Where a bot at `me` goes to be out of the reach `reach` of the guardian.
pub fn out_of(guardian: [f32; 2], me: [f32; 2], reach: f32) -> [f32; 2] {
    let way = toward(guardian, me).unwrap_or([0.0, 1.0]);
    let away = reach + 1.5;
    let at = in_arena([guardian[0] + way[0] * away, guardian[1] + way[1] * away]);
    if (at[0] - guardian[0]).hypot(at[1] - guardian[1]) > reach {
        return at;
    }
    // its back to a wall: the open side, toward the hall
    let side = if guardian[0] > ROOM_SIZE[0] as f32 / 2.0 {
        -1.0
    } else {
        1.0
    };
    in_arena([guardian[0] + side * away, guardian[1] + 2.0])
}

/// The mob a bot goes for among those it sees, each whether it is the guardian and how far: the
/// guardian, else the nearest. Its index.
pub fn prey(seen: impl Iterator<Item = (bool, f32)>) -> Option<usize> {
    seen.enumerate()
        .min_by(|(_, a), (_, b)| b.0.cmp(&a.0).then(a.1.total_cmp(&b.1)))
        .map(|(index, _)| index)
}

/// What a bot knows of a partner fallen.
#[derive(Clone, Copy, Debug)]
pub struct Fallen {
    /// Whether no player is left standing: only the bots can bring one back.
    pub all_players: bool,
    /// The distance from the brazier of the nearest mob, and whether the guardian fights.
    pub nearest_foe: f32,
    pub fight: bool,
    /// Those on their feet, the bot aside.
    pub others: usize,
}

/// How near the brazier a mob forbids to stand on it.
const DANGER: f32 = 6.0;

/// Whether a bot goes to the brazier: at once with every player down, else once no mob is near
/// it, and never leaving a fight to nobody.
pub fn revives(fallen: &Fallen) -> bool {
    fallen.all_players || (fallen.nearest_foe > DANGER && (!fallen.fight || fallen.others > 0))
}

/// Whether the ember is short enough for a bot to go for a heart: the more careful the sooner.
pub fn wants_heart(ember_ticks: u64, caution: f32) -> bool {
    let secs = (ember_ticks / TICKS_PER_SECOND) as f32;
    secs < 60.0 + 60.0 * caution
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BOSS, LEVEL_DEFS};

    const KING: [f32; 2] = [BOSS[0] as f32, BOSS[2] as f32];

    fn far(a: [f32; 2], b: [f32; 2]) -> f32 {
        (a[0] - b[0]).hypot(a[1] - b[1])
    }

    #[test]
    fn a_guardian_drawn_away_stands_between_the_bot_and_the_players() {
        let players = [[KING[0], KING[1] + 4.0], [KING[0] + 1.0, KING[1] + 5.0]];
        // walked to, step after step, never through the guardian
        let mut me = [KING[0], KING[1] + 6.0];
        for _ in 0..200 {
            let to = draw_away(KING, me, &players, 2.0);
            if let Some(way) = toward(me, to) {
                let step = 0.2f32.min(far(me, to));
                me = [me[0] + way[0] * step, me[1] + way[1] * step];
            }
            assert!(far(me, KING) > 1.0, "through it at {me:?}");
        }
        assert!(far(me, players[0]) > far(KING, players[0]), "{me:?}");
        // alone, it stays on its side
        let alone = draw_away(KING, [KING[0], KING[1] + 6.0], &[], 2.0);
        assert!(alone[1] > KING[1]);
    }

    #[test]
    fn the_guardian_is_struck_first_then_the_nearest_mob() {
        assert_eq!(prey([(false, 3.0), (true, 6.0)].into_iter()), Some(1));
        assert_eq!(prey([(false, 5.0), (false, 2.0)].into_iter()), Some(1));
        assert_eq!(prey(std::iter::empty()), None);
    }

    #[test]
    fn it_steps_out_of_the_reach_of_a_power_wherever_it_stands() {
        for def in &LEVEL_DEFS {
            let Some(power) = power(def.guardian) else {
                continue;
            };
            for gx in 4..=16 {
                for gz in 4..=12 {
                    for (dx, dz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (0.0, 0.0)] {
                        let guardian = [gx as f32, gz as f32];
                        let me = [guardian[0] + dx, guardian[1] + dz];
                        let at = out_of(guardian, me, power.reach);
                        assert!(
                            far(at, guardian) > power.reach,
                            "{guardian:?} {me:?}: {at:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn it_keeps_away_only_about_the_time_of_the_power() {
        assert!(!keeps_away(None, 0, 10), "never seen yet");
        assert!(!keeps_away(Some(200), 100, 10));
        assert!(keeps_away(Some(200), 195, 10));
        assert!(
            !keeps_away(Some(200), 200 + 10 * PATIENCE, 10),
            "not for ever"
        );
    }

    #[test]
    fn a_partner_is_brought_back_once_the_way_is_clear() {
        let clear = Fallen {
            all_players: false,
            nearest_foe: 20.0,
            fight: false,
            others: 1,
        };
        assert!(revives(&clear));
        let mobbed = Fallen {
            nearest_foe: 1.0,
            ..clear
        };
        assert!(!revives(&mobbed));
        assert!(revives(&Fallen {
            all_players: true,
            ..mobbed
        }));
        assert!(!revives(&Fallen {
            fight: true,
            others: 0,
            ..clear
        }));
    }
}
