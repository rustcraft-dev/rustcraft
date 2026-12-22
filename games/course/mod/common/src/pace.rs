//! How a bot of The Maze runs by its place in the race: it dares more when a gate is about to
//! shut it out, and takes care when it leads.

/// The places of a race, as a runner feels them.
#[derive(Clone, Copy, Debug)]
pub struct Standing {
    /// Its place, 1 for the first, among `runners`.
    pub place: usize,
    pub runners: usize,
    /// Whether it has yet to pass the next gate, and the places left there; none without one.
    pub gate: Option<usize>,
}

/// How pressed a runner is, from -1 (it leads, nothing to win by a risk) to 1 (the next gate
/// shuts before it).
pub fn pressure(s: &Standing) -> f32 {
    if s.runners < 2 {
        return 0.0;
    }
    match s.gate {
        // as many before it on the way to the gate as places left: out if nothing changes
        Some(left) if left <= 1 => 1.0,
        _ => {
            let back = (s.place.max(1) - 1) as f32 / (s.runners - 1) as f32;
            back * 1.4 - 0.7
        }
    }
}

/// The ticks a runner stands on a platform before its next jump: its own, from its `rhythm` (0
/// to 1), longer for a slow `hand` (0 to 1), longer still when it leads and shorter when pressed.
pub fn rest(rhythm: f32, hand: f32, pressure: f32) -> u64 {
    let own = 2.0 + 10.0 * rhythm + 10.0 * (1.0 - hand);
    (own * (1.0 - 0.7 * pressure)).max(0.0) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(place: usize, gate: Option<usize>) -> f32 {
        pressure(&Standing {
            place,
            runners: 6,
            gate,
        })
    }

    #[test]
    fn the_last_are_pressed_and_the_first_take_care() {
        assert!(at(1, None) < 0.0 && at(6, None) > 0.0);
        assert!(at(4, Some(1)) > at(4, Some(3)), "a gate about to shut");
        let alone = Standing {
            place: 1,
            runners: 1,
            gate: None,
        };
        assert_eq!(pressure(&alone), 0.0);
    }

    #[test]
    fn two_runners_never_keep_the_same_pace() {
        assert!(rest(1.0, 0.5, 0.0) > rest(0.0, 0.5, 0.0));
        assert!(rest(0.5, 0.0, 0.0) > rest(0.5, 1.0, 0.0));
        assert!(rest(0.5, 0.5, -0.7) > rest(0.5, 0.5, 1.0));
    }
}
