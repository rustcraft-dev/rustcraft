//! Follow the depths compass to the lair of the Ember Mother. The compass points at the middle
//! of the ground of the lair, which the server knows as its boss does (`mob::boss::Boss::lair`):
//! the body reads it there, as its player reads the needle. It walks with its legs (they dig the
//! rock, climb, and keep off the lava) over the door of the lair, goes down a staircase to the
//! height of its ground, and walks to the door: a few blocks outside its walls, where it does
//! not wake her yet. Where the legs get on no more (a rock too long to break for them, the
//! gloomrock of the depths), it digs a corridor of its own toward the door, two cells high,
//! never opening onto a liquid.

use bevy::math::{IVec3, Vec3};
use shared::world::lair::{heart, REACH};
use shared::world::ItemId;

use super::stairs::Staircase;
use super::{
    block_at, break_orders, centre, count, feet_cell, go_orders, idle, is_solid, opens_onto_danger,
    tool_for, Ticks,
};
use crate::agent::brain::skill::{Skill, SkillCtx, Step};

/// How far outside the walls of the lair the door is, across, in blocks.
pub const DOOR: f32 = 4.0;
/// How far from the door the body may stand and be at it, across and up.
const AT_DOOR: f32 = 3.0;
/// How far from the middle of the lair, across, the body goes down to the height of its ground:
/// a staircase goes across as much as down, and must not come down into the lair.
const DOWN_FROM: f32 = REACH as f32 + DOOR + 24.0;
/// How long it walks without coming nearer before it digs its own way, and before it says it is
/// stuck, in ticks.
const DIG_AFTER_TICKS: u32 = 20 * 10;
const NO_NEARER_TICKS: u32 = 20 * 120;

/// Where the door of the lair around `centre` is, for a body at `from`: on its side, on the
/// ground of the lair, outside its walls.
pub fn door(centre: IVec3, from: Vec3) -> Vec3 {
    let middle = heart(centre);
    let across = (from - middle).with_y(0.0);
    let toward = if across.length_squared() > 1e-3 {
        across.normalize()
    } else {
        Vec3::X
    };
    middle + toward * (REACH as f32 + DOOR)
}

/// Whether a body at `feet` stands at the door of the lair around `centre`, or in it: at the
/// height of its ground, at most a few blocks outside its walls.
pub fn at_door(centre: IVec3, feet: Vec3) -> bool {
    let middle = heart(centre);
    let across = (feet - middle).with_y(0.0).length();
    across <= REACH as f32 + DOOR + AT_DOOR && (feet.y - middle.y).abs() <= AT_DOOR
}

/// Walks to the door of the lair, the depths compass held.
pub struct ToTheLair {
    /// The nearest it came, across, and the ticks since it came nearer.
    nearest: f32,
    ticks: Ticks,
    waited: Ticks,
    /// The staircase down to the height of the door, under way.
    down: Option<Staircase>,
    /// Whether it digs its own corridor.
    digging: bool,
}

impl ToTheLair {
    pub fn new() -> Self {
        Self {
            nearest: f32::INFINITY,
            ticks: Ticks::default(),
            waited: Ticks::default(),
            down: None,
            digging: false,
        }
    }
}

impl Default for ToTheLair {
    fn default() -> Self {
        Self::new()
    }
}

/// How long a body waits for the server to know the lair before it calls the compass spinning,
/// in ticks: the boss learns it at the first tick of the world.
const SPIN_TICKS: u32 = 40;

/// The middle of the ground of the lair the compass of a body points at, if it holds one and the
/// world has a lair; none yet while `waited` is short.
pub fn compass_points(ctx: &SkillCtx, waited: &mut Ticks) -> Result<Option<IVec3>, String> {
    let player = ctx.player().ok_or("the body is not in the world")?;
    if count(player, ItemId::DepthsCompass) == 0 {
        return Err("no depths compass held to follow".to_string());
    }
    match ctx.world_map.boss.lair() {
        Some(centre) => Ok(Some(centre)),
        None if waited.tick() <= SPIN_TICKS => Ok(None),
        None => Err("the depths compass spins: this world has no lair".to_string()),
    }
}

/// The orders that dig one cell of a corridor from the body toward `to`, along the axis it is the
/// farthest off on (the other if that way opens onto a liquid), or walk into it once open; none
/// when every way is shut.
fn dig_toward(ctx: &SkillCtx, player: &shared::players::Player, to: Vec3) -> Option<Step> {
    let chunks = &ctx.world_map.chunks;
    let at = feet_cell(player);
    let off = to - super::feet(player);
    let along_x = IVec3::new(off.x.signum() as i32, 0, 0);
    let along_z = IVec3::new(0, 0, off.z.signum() as i32);
    let ways = if off.x.abs() >= off.z.abs() {
        [along_x, along_z]
    } else {
        [along_z, along_x]
    };
    for way in ways.into_iter().filter(|way| *way != IVec3::ZERO) {
        let cells = [at + way, at + way + IVec3::Y];
        if cells.iter().any(|cell| opens_onto_danger(chunks, *cell)) {
            continue;
        }
        if let Some(cell) = cells.into_iter().find(|cell| is_solid(chunks, *cell)) {
            let block = block_at(chunks, cell)?;
            let slot = tool_for(player, block).ok()?;
            return Some(Step::Orders(break_orders(player, cell, slot)));
        }
        // open: a floor to step on, or a block laid there
        if !is_solid(chunks, at + way - IVec3::Y) {
            continue;
        }
        return Some(Step::Orders(go_orders(
            centre(at + way) - Vec3::Y * 0.5,
            None,
        )));
    }
    None
}

impl Skill for ToTheLair {
    fn name(&self) -> String {
        "to the lair".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        let Some(player) = ctx.player() else {
            return Step::Failed("the body is not in the world".to_string());
        };
        if player.is_dead() {
            return Step::Failed("the body died".to_string());
        }
        let centre = match compass_points(ctx, &mut self.waited) {
            Ok(Some(centre)) => centre,
            Ok(None) => return idle(),
            Err(why) => return Step::Failed(why),
        };
        let feet = super::feet(player);
        if at_door(centre, feet) {
            return Step::Done;
        }
        let door = door(centre, feet);
        let across = (door - feet).with_y(0.0).length();
        // far enough off, or under way down: the staircase to the height of the ground
        let high = feet.y > door.y + AT_DOOR;
        let off = (feet - heart(centre)).with_y(0.0).length();
        if self.down.is_some() || (high && off >= DOWN_FROM) {
            let staircase = self
                .down
                .get_or_insert_with(|| Staircase::new(door.y.floor() as i32));
            match staircase.tick(ctx) {
                Step::Done => self.down = None,
                Step::Failed(why) => {
                    return Step::Failed(format!("no way down to the lair: {why}"));
                }
                step => return step,
            }
        }
        let left = across + (door.y - feet.y).abs();
        if left + 1.0 < self.nearest {
            self.nearest = left;
            self.ticks.reset();
        } else if self.ticks.tick() > DIG_AFTER_TICKS && !high {
            // the legs get on no more: its own corridor, to the door
            self.digging = true;
        }
        if self.digging && self.ticks.0 <= NO_NEARER_TICKS {
            if let Some(step) = dig_toward(ctx, player, door) {
                return step;
            }
            self.digging = false;
        }
        if self.ticks.0 > NO_NEARER_TICKS {
            return Step::Failed(format!(
                "no nearer the lair in {} s, {:.0} blocks from its door, at {}",
                NO_NEARER_TICKS / 20,
                left,
                feet_cell(player)
            ));
        }
        if !left.is_finite() {
            return idle();
        }
        // high and near: away from the lair at its own height first, down is the staircase's
        let to = if high {
            let middle = heart(centre);
            let out = (feet - middle).with_y(0.0).normalize_or(Vec3::X);
            (middle + out * (DOWN_FROM + 4.0)).with_y(feet.y)
        } else {
            door
        };
        Step::Orders(go_orders(to, None))
    }

    fn progress(&self) -> String {
        if let Some(down) = &self.down {
            return format!("following the compass: {}", down.progress());
        }
        if self.digging {
            return format!(
                "following the compass: digging, {:.0} blocks to the lair",
                self.nearest
            );
        }
        if self.nearest.is_finite() {
            format!(
                "following the compass: {:.0} blocks to the lair",
                self.nearest
            )
        } else {
            "following the compass to the lair".to_string()
        }
    }
}
