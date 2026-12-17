//! Alchemy (`shared::world::alchemy`): fill glass vials at a source of water, and distil them in
//! an alembic. A filled vial stacks to one, and the alembic holds one in its output, so it
//! distils one vial at a time: the vial in, one ingredient, wait, the vial out, and again. The
//! alembic is found near the body or laid by it, and picked up after, as a furnace.

use bevy::math::{IVec3, Vec3};
use shared::players::inventory::{
    InventoryAction, FURNACE_FUEL_SLOT, FURNACE_INPUT_SLOT, FURNACE_OUTPUT_SLOT,
};
use shared::world::alchemy::DISTILL_TICKS;
use shared::world::liquid::is_source;
use shared::world::{BlockId, ItemId};

use super::craft::{get_station, load, pick_up, Station, StationSearch, STATION_TICKS};
use super::{
    block_at, centre, count, feet_cell, go_orders, hold, idle, in_reach, is_solid, seen_blocks,
    slot_of, walk_near, ActionGate, Hold, Ticks,
};
use crate::agent::brain::horizon;
use crate::agent::brain::skill::{Skill, SkillCtx, Step};
use crate::bots::BotOrders;

/// How far around the body it looks for a source of water, in blocks.
const WATER_SIGHT: i32 = 20;
/// How far it walks to look again when it sees none, in blocks.
const WANDER: f32 = 24.0;
/// How long it walks so before it looks again, in ticks.
const WANDER_TICKS: u32 = 20 * 20;
/// How fast it is taken to walk to water it saw far off, in blocks a second.
const WALK_SPEED: f32 = 3.0;
/// How many times it looks before it gives up.
const MOST_LOOKS: u32 = 8;
/// How long it tries to fill one vial once it sees the water, in ticks.
const FILL_TICKS: u32 = 20 * 30;

/// How long the button of use is held, then let go, in ticks: a press the pilot plays, and a
/// release before the next (an item used asks the button let go).
const HELD_TICKS: u32 = 8;
const RELEASED_TICKS: u32 = 4;

/// Whether the button of use is held at this tick of `press`.
pub(super) fn pressed(press: &mut Ticks) -> bool {
    let at = press.tick();
    if at >= HELD_TICKS + RELEASED_TICKS {
        press.reset();
    }
    at <= HELD_TICKS
}

/// Fills `count` empty glass vials at a source of water.
pub struct Fill {
    count: u32,
    before: Option<u32>,
    water: Option<IVec3>,
    looks: u32,
    wander_to: Option<Vec3>,
    wander_ticks: u32,
    ticks: Ticks,
    gate: ActionGate,
    /// The button of use, held a while then let go: the vial is filled on a press.
    press: Ticks,
}

impl Fill {
    pub fn new(count: u32) -> Self {
        Self {
            count,
            before: None,
            water: None,
            looks: 0,
            wander_to: None,
            wander_ticks: WANDER_TICKS,
            ticks: Ticks::default(),
            gate: ActionGate::default(),
            press: Ticks::default(),
        }
    }
}

/// Whether `cell` holds a source of water, which fills a vial.
fn is_water_source(chunks: &shared::world::ChunkMap, cell: IVec3) -> bool {
    chunks
        .get_block(cell)
        .is_some_and(|block| block.id == BlockId::Water && is_source(block))
}

/// A cell to stand in beside the water of `water`, on solid ground and clear of rock.
fn shore_of(chunks: &shared::world::ChunkMap, water: IVec3) -> Option<IVec3> {
    [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z]
        .into_iter()
        .flat_map(|step| [water + step, water + step + IVec3::Y])
        .find(|cell| {
            is_solid(chunks, *cell - IVec3::Y)
                && block_at(chunks, *cell).is_none()
                && block_at(chunks, *cell + IVec3::Y).is_none()
        })
}

impl Skill for Fill {
    fn name(&self) -> String {
        "fill".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        let Some(player) = ctx.player() else {
            return Step::Failed("the body is not in the world".to_string());
        };
        if player.is_dead() {
            return Step::Failed("the body died".to_string());
        }
        if !self.gate.ready(ctx) {
            return idle();
        }
        let filled = count(player, ItemId::WaterVial);
        let before = *self.before.get_or_insert(filled);
        if filled >= before + self.count {
            return Step::Done;
        }
        let Some(vial) = slot_of(player, |item| item == ItemId::GlassVial, |_| 0) else {
            return Step::Failed("no empty glass vial held".to_string());
        };
        let chunks = &ctx.world_map.chunks;
        if self
            .water
            .is_some_and(|water| !is_water_source(chunks, water))
        {
            self.water = None;
        }
        let Some(water) = self.water else {
            // walking off to look elsewhere
            if let Some(to) = self.wander_to {
                if self.ticks.tick() < self.wander_ticks && player.position.distance(to) > 2.0 {
                    return Step::Orders(go_orders(to, None));
                }
                self.wander_to = None;
            }
            let from = feet_cell(player);
            self.water = seen_blocks(chunks, from, WATER_SIGHT, |block| block == BlockId::Water)
                .into_iter()
                .find(|cell| is_water_source(chunks, *cell));
            if self.water.is_none() {
                self.looks += 1;
                if self.looks > MOST_LOOKS {
                    return Step::Failed(format!(
                        "no source of water found within {WATER_SIGHT} blocks, looked {MOST_LOOKS} times"
                    ));
                }
                // the water it sees on the horizon first, then a quarter turn each time, further
                // each time
                let far = (self.looks == 1)
                    .then(|| {
                        horizon::nearest(chunks, ctx.horizon, from, WATER_SIGHT, |column| {
                            column.water
                        })
                    })
                    .flatten();
                self.wander_to = Some(match far {
                    Some(cell) => centre(cell),
                    None => {
                        let turn = self.looks as f32 * std::f32::consts::FRAC_PI_2;
                        let reach = WANDER * (1.0 + self.looks as f32 / 2.0);
                        player.position + Vec3::new(turn.cos(), 0.0, turn.sin()) * reach
                    }
                });
                self.wander_ticks = self.wander_to.map_or(WANDER_TICKS, |to| {
                    (to.distance(player.position) / WALK_SPEED * 20.0) as u32 + WANDER_TICKS
                });
            }
            self.ticks.reset();
            return idle();
        };
        if self.ticks.tick() > FILL_TICKS * self.count {
            return Step::Failed("the vials could not be filled at the water".to_string());
        }
        let slot = match hold(vial) {
            Hold::Slot(slot) => slot,
            Hold::Bring(action) => {
                self.gate.sent();
                return Step::Actions(vec![action]);
            }
        };
        if !in_reach(player, water) {
            let to = shore_of(chunks, water)
                .map(|cell| centre(cell) - Vec3::Y * 0.5)
                .or_else(|| walk_near(player, water))
                .unwrap_or(player.position);
            return Step::Orders(go_orders(to, Some(slot)));
        }
        Step::Orders(BotOrders {
            // the top of the water, open to the air: its middle, in a floor, lies past the edge
            // of the block beside it
            look_at: Some(centre(water) + Vec3::Y * 0.45),
            use_item: pressed(&mut self.press),
            slot: Some(slot),
            ..Default::default()
        })
    }

    fn progress(&self) -> String {
        match self.water {
            Some(_) => format!("filling {} vials with water", self.count),
            None => format!("filling {} vials: looking for water", self.count),
        }
    }
}

/// Where a distilling is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DistilPhase {
    Station,
    Load,
    Wait,
    Unload,
    Check,
    Empty,
    PickUp,
}

/// Distils `count` vials of `vial`, one `ingredient` each, into `output` in an alembic, burning
/// `fuel_count` of `fuel` over them all.
pub struct Distil {
    vial: ItemId,
    ingredient: ItemId,
    output: ItemId,
    count: u32,
    fuel: ItemId,
    fuel_count: u32,
    phase: DistilPhase,
    station: Option<Station>,
    search: StationSearch,
    /// The vials distilled, and the output held before the one under way.
    made: u32,
    before: u32,
    fueled: bool,
    ticks: Ticks,
    gate: ActionGate,
}

impl Distil {
    pub fn new(
        vial: ItemId,
        ingredient: ItemId,
        output: ItemId,
        count: u32,
        fuel: ItemId,
        fuel_count: u32,
    ) -> Self {
        Self {
            vial,
            ingredient,
            output,
            count,
            fuel,
            fuel_count,
            phase: DistilPhase::Station,
            station: None,
            search: StationSearch::default(),
            made: 0,
            before: 0,
            fueled: false,
            ticks: Ticks::default(),
            gate: ActionGate::default(),
        }
    }

    /// The orders that bring the body in reach of the alembic, if it is out of reach; a failure
    /// once it has tried too long.
    fn approach(&mut self, player: &shared::players::Player, at: IVec3) -> Option<Step> {
        if in_reach(player, at) {
            return None;
        }
        if self.ticks.tick() > STATION_TICKS {
            return Some(Step::Failed("the alembic is out of reach".to_string()));
        }
        Some(Step::Orders(go_orders(
            walk_near(player, at).unwrap_or(player.position),
            None,
        )))
    }
}

impl Skill for Distil {
    fn name(&self) -> String {
        "distil".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        let Some(player) = ctx.player() else {
            return Step::Failed("the body is not in the world".to_string());
        };
        if player.is_dead() {
            return Step::Failed("the body died".to_string());
        }
        if !self.gate.ready(ctx) {
            return idle();
        }
        let chunks = &ctx.world_map.chunks;
        match self.phase {
            DistilPhase::Station => {
                match get_station(
                    ctx,
                    &mut self.gate,
                    &mut self.search,
                    // an alembic with nothing in it
                    |block, at| {
                        block == BlockId::Alembic
                            && chunks.furnace(at).is_none_or(|alembic| {
                                alembic.input.is_none() && alembic.output.is_none()
                            })
                    },
                    ItemId::Alembic,
                ) {
                    Ok(station) => {
                        self.station = Some(station);
                        self.phase = DistilPhase::Load;
                        self.ticks.reset();
                        idle()
                    }
                    Err(step) => step,
                }
            }
            DistilPhase::Load => {
                let Some(station) = self.station else {
                    return Step::Failed("no alembic".to_string());
                };
                if let Some(step) = self.approach(player, station.at) {
                    return step;
                }
                let Some(vial) = slot_of(player, |item| item == self.vial, |_| 0) else {
                    return Step::Failed(format!("no {} held", self.vial.name()));
                };
                if count(player, self.ingredient) == 0 {
                    return Step::Failed(format!("no {} held", self.ingredient.name()));
                }
                let mut actions = vec![
                    InventoryAction::OpenFurnace(station.at),
                    InventoryAction::QuickMoveSlot(vial),
                ];
                actions.extend(load(player, self.ingredient, 1, FURNACE_INPUT_SLOT));
                if !self.fueled {
                    let fuel = self.fuel_count.min(count(player, self.fuel));
                    if fuel == 0 {
                        return Step::Failed(format!("no {} held", self.fuel.name()));
                    }
                    actions.extend(load(player, self.fuel, fuel, FURNACE_FUEL_SLOT));
                    self.fueled = true;
                }
                actions.push(InventoryAction::Close);
                self.before = count(player, self.output);
                self.phase = DistilPhase::Wait;
                self.ticks.reset();
                self.gate.sent();
                Step::Actions(actions)
            }
            DistilPhase::Wait => {
                let Some(station) = self.station else {
                    return Step::Failed("no alembic".to_string());
                };
                let alembic = chunks.furnace(station.at);
                let done = alembic
                    .and_then(|alembic| alembic.output)
                    .is_some_and(|out| out.item_id == self.output);
                let stalled = alembic.is_none_or(|alembic| {
                    alembic.input.is_none() || (!alembic.is_lit() && alembic.fuel.is_none())
                });
                let late = self.ticks.tick() > u32::from(DISTILL_TICKS) * 3;
                if done || stalled || late {
                    self.phase = DistilPhase::Unload;
                    self.ticks.reset();
                }
                idle()
            }
            DistilPhase::Unload => {
                let Some(station) = self.station else {
                    return Step::Failed("no alembic".to_string());
                };
                if let Some(step) = self.approach(player, station.at) {
                    return step;
                }
                self.phase = DistilPhase::Check;
                self.gate.sent();
                Step::Actions(vec![
                    InventoryAction::OpenFurnace(station.at),
                    InventoryAction::QuickMoveSlot(FURNACE_OUTPUT_SLOT),
                    InventoryAction::QuickMoveSlot(FURNACE_INPUT_SLOT),
                    InventoryAction::Close,
                ])
            }
            DistilPhase::Check => {
                if count(player, self.output) <= self.before {
                    return Step::Failed(format!(
                        "the alembic made no {}: out of fuel, or {} does not distil {}",
                        self.output.name(),
                        self.ingredient.name(),
                        self.vial.name()
                    ));
                }
                self.made += 1;
                self.phase = if self.made >= self.count {
                    DistilPhase::Empty
                } else {
                    DistilPhase::Load
                };
                self.ticks.reset();
                idle()
            }
            DistilPhase::Empty => {
                let Some(station) = self.station else {
                    return Step::Failed("no alembic".to_string());
                };
                if let Some(step) = self.approach(player, station.at) {
                    return step;
                }
                // the fuel left goes back to the body, the alembic with it
                self.phase = DistilPhase::PickUp;
                self.ticks.reset();
                self.gate.sent();
                Step::Actions(vec![
                    InventoryAction::OpenFurnace(station.at),
                    InventoryAction::QuickMoveSlot(FURNACE_FUEL_SLOT),
                    InventoryAction::Close,
                ])
            }
            DistilPhase::PickUp => match self
                .station
                .and_then(|station| pick_up(ctx, station, &mut self.ticks))
            {
                Some(step) => step,
                None => Step::Done,
            },
        }
    }

    fn progress(&self) -> String {
        match self.phase {
            DistilPhase::Station => format!("distilling {}: an alembic", self.output.name()),
            _ => format!(
                "distilling {} {}/{}",
                self.output.name(),
                self.made,
                self.count
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use shared::world::alchemy::RECIPES;
    use shared::world::{BlockData, BlockDirection};

    use super::super::tests::{give, map, play, stone_pickaxe, world, End};
    use super::*;

    /// The recipe of the alembic that makes `item`: the vial and the ingredient.
    fn recipe_of(item: ItemId) -> (ItemId, ItemId) {
        RECIPES
            .iter()
            .find(|(_, _, made)| *made == item)
            .map(|(vial, with, _)| (*vial, *with))
            .expect("a recipe makes it")
    }

    /// A fuel of the content and what one of it distils, at most.
    fn a_fuel() -> ItemId {
        shared::content::content()
            .crafting
            .fuels
            .first()
            .map(|(fuel, _)| *fuel)
            .expect("a fuel")
    }

    /// The bug caught: a body that holds an empty vial by a pond and never fills it, or an
    /// alembic that is loaded with a stack it cannot distil, or left with the potion in it.
    /// From an empty vial, water, the ingredients of the base and of the potion of fire
    /// resistance, and fuel: the vial filled, distilled twice, the potion held, the alembic
    /// taken back.
    #[test]
    fn an_empty_vial_by_a_pond_ends_a_potion_of_fire_resistance_in_hand() {
        let water = IVec3::new(4, 0, 0);
        let (mut app, id) = world(|chunks| {
            chunks.set_block(water, BlockData::new(BlockId::Water, BlockDirection::Front));
        });
        let potion = ItemId::FireResistancePotion;
        let (base, ingredient) = recipe_of(potion);
        let (water_vial, base_ingredient) = recipe_of(base);
        let fuel = a_fuel();
        give(&mut app, id, ItemId::GlassVial, 1);
        give(&mut app, id, base_ingredient, 1);
        give(&mut app, id, ingredient, 1);
        give(&mut app, id, ItemId::Alembic, 1);
        give(&mut app, id, fuel, 8);
        give(&mut app, id, stone_pickaxe(), 1);

        let mut fill = Fill::new(1);
        let end = play(&mut app, id, &mut fill, 20 * 60, |_| {});
        assert_eq!(end, End::Done, "{}", fill.progress());
        assert_eq!(
            count(&map(&app).players[&id], water_vial),
            1,
            "no vial of water"
        );

        for (vial, with, made) in [
            (water_vial, base_ingredient, base),
            (base, ingredient, potion),
        ] {
            let mut distil = Distil::new(vial, with, made, 1, fuel, 2);
            let end = play(&mut app, id, &mut distil, 20 * 120, |_| {});
            assert_eq!(end, End::Done, "{}", distil.progress());
            assert_eq!(
                count(&map(&app).players[&id], made),
                1,
                "no {}",
                made.name()
            );
        }
        let player = &map(&app).players[&id];
        assert_eq!(
            count(player, ItemId::Alembic),
            1,
            "the alembic was left behind"
        );
    }

    /// The bug caught: a body that waits for good at a dry place. With no water anywhere, the
    /// filling says so and gives up.
    #[test]
    fn a_vial_with_no_water_anywhere_is_given_up_and_said() {
        let (mut app, id) = world(|_| {});
        give(&mut app, id, ItemId::GlassVial, 1);
        let mut fill = Fill::new(1);
        let end = play(&mut app, id, &mut fill, 20 * 60 * 10, |_| {});
        assert!(matches!(end, End::Failed(_)), "{end:?}");
    }
}
