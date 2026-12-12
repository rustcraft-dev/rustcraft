//! Explore a cave, simply: from where the body stands, it walks to the farthest open cell it can
//! reach that it has not been near yet, again and again, and turns back to where it came in
//! once its health falls under a threshold or it has walked enough. What it sees on the way
//! (ores, lava, water) goes to the memory of the bodies as they watch (`BodyMind`), not here.

use std::collections::{HashSet, VecDeque};

use bevy::math::{IVec3, Vec3};

use super::{centre, feet_cell, go_orders, idle, is_open, is_solid, Ticks, ACROSS};
use crate::agent::brain::skill::{Skill, SkillCtx, Step};

/// How far the search for the next cell goes, in cells walked, and how many it looks at.
const REACH: i32 = 16;
const MOST_CELLS: usize = 4_000;
/// How near the body must come to a cell for it to count as seen.
const SEEN: i32 = 3;
/// How long a body walks to one cell before it gives it up, in ticks.
const WALK_TICKS: u32 = 20 * 20;

/// Explores the cave around the body, `legs` walks at most, back at the entry once its health
/// is `retreat` or less.
pub struct ExploreCave {
    legs: usize,
    retreat: u32,
    entry: Option<IVec3>,
    seen: HashSet<IVec3>,
    next: Option<IVec3>,
    walked: usize,
    ticks: Ticks,
    returning: bool,
}

impl ExploreCave {
    pub fn new(legs: usize, retreat: u32) -> Self {
        Self {
            legs,
            retreat,
            entry: None,
            seen: HashSet::new(),
            next: None,
            walked: 0,
            ticks: Ticks::default(),
            returning: false,
        }
    }

    /// The farthest cell a body can stand in, reached from `from` by open cells, not seen.
    fn farthest(&self, ctx: &SkillCtx, from: IVec3) -> Option<IVec3> {
        let chunks = &ctx.world_map.chunks;
        let stands = |cell: IVec3| {
            is_open(chunks, cell)
                && is_open(chunks, cell + IVec3::Y)
                && is_solid(chunks, cell - IVec3::Y)
        };
        let mut queue = VecDeque::from([(from, 0)]);
        let mut visited = HashSet::from([from]);
        let mut best: Option<(i32, IVec3)> = None;
        while let Some((cell, steps)) = queue.pop_front() {
            if visited.len() > MOST_CELLS {
                break;
            }
            let new = !self
                .seen
                .iter()
                .any(|seen| (*seen - cell).abs().max_element() <= SEEN);
            if new && best.is_none_or(|(far, _)| steps > far) {
                best = Some((steps, cell));
            }
            if steps >= REACH {
                continue;
            }
            for side in ACROSS {
                // a step across, up one, or down one
                for rise in [IVec3::ZERO, IVec3::Y, IVec3::NEG_Y] {
                    let next = cell + side + rise;
                    if stands(next) && visited.insert(next) {
                        queue.push_back((next, steps + 1));
                    }
                }
            }
        }
        best.filter(|(steps, _)| *steps > SEEN)
            .map(|(_, cell)| cell)
    }
}

impl Skill for ExploreCave {
    fn name(&self) -> String {
        "explore cave".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        let Some(player) = ctx.player() else {
            return Step::Failed("the body is not in the world".to_string());
        };
        if player.is_dead() {
            return Step::Failed("the body died".to_string());
        }
        let here = feet_cell(player);
        let entry = *self.entry.get_or_insert(here);
        self.seen.insert(here);
        if player.health <= self.retreat || self.walked >= self.legs {
            self.returning = true;
        }
        if self.returning {
            if (here - entry).abs().max_element() <= 1 || self.ticks.tick() > WALK_TICKS * 2 {
                return Step::Done;
            }
            return Step::Orders(go_orders(centre(entry) - Vec3::Y * 0.5, None));
        }
        if let Some(next) = self.next {
            let there = (here - next).abs().max_element() <= 1;
            if !there && self.ticks.tick() <= WALK_TICKS {
                return Step::Orders(go_orders(centre(next) - Vec3::Y * 0.5, None));
            }
            self.seen.insert(next);
            self.next = None;
            self.walked += 1;
        }
        self.ticks.reset();
        match self.farthest(ctx, here) {
            Some(next) => {
                self.next = Some(next);
                idle()
            }
            None => {
                self.returning = true;
                idle()
            }
        }
    }

    fn progress(&self) -> String {
        match self.returning {
            true => "exploring a cave: going back out".to_string(),
            false => format!("exploring a cave ({}/{})", self.walked, self.legs),
        }
    }
}
