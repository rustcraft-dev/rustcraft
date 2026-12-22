//! Whom a bot of the room shoots (`gameplay`): a foe it sees, nothing of the room between them,
//! the nearest first; and a frozen one about to thaw, whom it waits for with its bow drawn.

use crate::{cell, Cell, DRAW_TICKS};

/// How much nearer a foe about to thaw seems, in blocks: it comes back weaponless a moment.
const PRESS: f32 = 8.0;

/// A foe as a bot sees it: its middle, and the ticks before it thaws (0: not frozen).
#[derive(Clone, Copy, Debug)]
pub struct Foe {
    pub at: [f32; 3],
    pub thaws_in: u64,
}

/// Whether nothing of the room (its cover, its core) stands on the line from `from` to `to`.
pub fn sees(from: [f32; 3], to: [f32; 3]) -> bool {
    let d: [f32; 3] = std::array::from_fn(|k| to[k] - from[k]);
    let length = d.iter().map(|v| v * v).sum::<f32>().sqrt();
    let steps = (length / 0.25).ceil().max(1.0) as i32;
    (0..=steps).all(|i| {
        let t = i as f32 / steps as f32;
        let [x, y, z] = std::array::from_fn(|k| (from[k] + d[k] * t).floor() as i32);
        cell(x, y, z) == Cell::Air
    })
}

/// The index in `foes` of the one a bot at `from` draws at, `press` (0 to 1) being how much it
/// looks for those coming back: none while no foe worth an arrow is in sight.
pub fn prey(from: [f32; 3], foes: &[Foe], press: f32) -> Option<usize> {
    let far = |foe: &Foe| {
        let d: [f32; 3] = std::array::from_fn(|k| foe.at[k] - from[k]);
        let length = d.iter().map(|v| v * v).sum::<f32>().sqrt();
        length - PRESS * press * f32::from(u8::from(foe.thaws_in > 0))
    };
    foes.iter()
        .enumerate()
        .filter(|(_, foe)| foe.thaws_in <= DRAW_TICKS && sees(from, foe.at))
        .min_by(|a, b| far(a.1).total_cmp(&far(b.1)))
        .map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CENTRE, HALF};

    /// Beside the core, `dx` along x and `dz` along z from the middle of the room.
    fn at(dx: f32, dz: f32) -> [f32; 3] {
        [CENTRE[0] + dx, CENTRE[1], CENTRE[2] + dz]
    }

    #[test]
    fn a_bot_shoots_no_foe_hidden_behind_the_core() {
        let bot = at(-6.0, 0.0);
        let hidden = Foe {
            at: at(6.0, 0.0),
            thaws_in: 0,
        };
        let seen = Foe {
            at: at(-6.0, HALF as f32 - 2.0),
            thaws_in: 0,
        };
        assert!(!sees(bot, hidden.at) && sees(bot, seen.at));
        assert_eq!(prey(bot, &[hidden], 1.0), None);
        // farther, but in sight
        assert_eq!(prey(bot, &[hidden, seen], 1.0), Some(1));
    }

    #[test]
    fn a_bot_waits_for_a_foe_about_to_thaw_not_for_one_just_frozen() {
        let bot = at(-6.0, 0.0);
        let near = |thaws_in| Foe {
            at: at(-6.0, 8.0),
            thaws_in,
        };
        let free = Foe {
            at: at(-6.0, -6.0),
            thaws_in: 0,
        };
        assert_eq!(prey(bot, &[near(DRAW_TICKS + 1), free], 1.0), Some(1));
        assert_eq!(prey(bot, &[near(DRAW_TICKS), free], 1.0), Some(0));
        // one who does not think of it takes the nearest
        assert_eq!(prey(bot, &[near(DRAW_TICKS), free], 0.0), Some(1));
    }
}
