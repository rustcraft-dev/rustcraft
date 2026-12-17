//! Shelter for the night, go home, and store what the body does not keep. A shelter is a niche
//! closed around the body with blocks it holds (its four sides at the feet and the head, and a
//! roof), where it waits for the day; then it opens its way out again. A roof cannot be laid
//! over open ground (no face to lay it against is seen from under it), so a body under the sky
//! first goes down a short staircase into the ground. Going home
//! walks to the base the memory knows, or to a player. Storing puts in the chest nearest to the
//! body what the doctrine does not keep.

use bevy::math::{IVec3, Vec3};
use shared::messages::PlayerId;
use shared::players::inventory::{chest_slots, second_half_slots, InventoryAction};
use shared::world::{ItemId, ItemType};
use shared::MAX_INVENTORY_SLOTS;

use super::stairs::Staircase;
use super::{
    block_at, break_orders, centre, feet, feet_cell, filler, go_orders, hold, idle, in_reach,
    is_solid, place_orders, station_near, tool_for, walk_near, ActionGate, Hold, Ticks, ACROSS,
};
use crate::agent::brain::memory::MemoryKind;
use crate::agent::brain::needs::gives_light;
use crate::agent::brain::skill::{Skill, SkillCtx, Step};
use crate::bots::BotOrders;

/// How long a body tries to lay one block of its shelter before it gives up, in ticks.
const LAY_TICKS: u32 = 20 * 5;
/// How long a body walks home before it gives up, in ticks.
const HOME_TICKS: u32 = 20 * 120;
/// How near to home it must come, in blocks.
const HOME_REACH: f32 = 2.5;
/// How far around the body it looks for a chest, in blocks.
const CHEST_SIGHT: i32 = 8;

/// Where a shelter is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShelterPhase {
    Dig,
    Build,
    Wait,
    Open,
}

/// Closes a niche around the body and waits in it for `ticks`, then opens a way out.
pub struct Shelter {
    ticks: u32,
    phase: ShelterPhase,
    /// The cells the body laid a block in.
    laid: Vec<IVec3>,
    /// The cell under way, and the ticks spent on it.
    cell: Option<(IVec3, Ticks)>,
    waited: Ticks,
    gate: ActionGate,
    /// The staircase into the ground, for a body under the sky, and the ticks it has dug.
    stairs: Option<Staircase>,
    digging: Ticks,
    /// The ticks spent digging and building, in all.
    building: Ticks,
}

/// How deep a body under the sky digs for its shelter, and for how long at most, in ticks.
const SHELTER_DEPTH: i32 = 3;
const DIG_TICKS: u32 = 20 * 30;
/// How long a body tries to get to a bed and lie in it, in ticks, and how often it clicks on it.
const SLEEP_TICKS: u32 = 20 * 45;
const LIE_EVERY: u32 = 20;
/// How long it digs and builds in all before it gives the shelter up, in ticks.
const BUILD_TICKS: u32 = 20 * 60;

impl Shelter {
    pub fn new(ticks: u32) -> Self {
        Self {
            ticks,
            stairs: None,
            digging: Ticks::default(),
            building: Ticks::default(),
            phase: ShelterPhase::Dig,
            laid: Vec::new(),
            cell: None,
            waited: Ticks::default(),
            gate: ActionGate::default(),
        }
    }

    /// The cells of the walls and the roof around `here`, in the order they are laid: each one
    /// against a block laid or standing before it.
    fn walls(here: IVec3) -> Vec<IVec3> {
        let mut cells: Vec<IVec3> = ACROSS.iter().map(|side| here + *side).collect();
        cells.extend(ACROSS.iter().map(|side| here + *side + IVec3::Y));
        cells.push(here + IVec3::Y * 2);
        cells
    }
}

impl Skill for Shelter {
    fn name(&self) -> String {
        "shelter".to_string()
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
        let here = feet_cell(player);
        // a niche that will not close (water flowing in, nothing to lay) is given up: the
        // night is lived through awake, the instincts on watch
        if matches!(self.phase, ShelterPhase::Dig | ShelterPhase::Build)
            && self.building.tick() > BUILD_TICKS
        {
            return Step::Failed("no shelter could be made here".to_string());
        }
        match self.phase {
            ShelterPhase::Dig => {
                // a staircase that will not go down (water, lava, a cave under it): the walls
                // go up where the body stands
                if self.stairs.is_some() && self.digging.tick() > DIG_TICKS {
                    self.stairs = None;
                    self.phase = ShelterPhase::Build;
                    return idle();
                }
                if let Some(stairs) = &mut self.stairs {
                    return match stairs.tick(ctx) {
                        Step::Failed(_) => {
                            self.stairs = None;
                            self.phase = ShelterPhase::Build;
                            idle()
                        }
                        Step::Done => {
                            self.stairs = None;
                            self.phase = ShelterPhase::Build;
                            idle()
                        }
                        step => step,
                    };
                }
                // under a roof already: close the sides only
                let roofed =
                    (2..=SHELTER_DEPTH + 2).any(|up| is_solid(chunks, here + IVec3::Y * up));
                if roofed {
                    self.phase = ShelterPhase::Build;
                } else {
                    self.stairs = Some(Staircase::new(here.y - SHELTER_DEPTH));
                }
                idle()
            }
            ShelterPhase::Build => {
                let open = Self::walls(here)
                    .into_iter()
                    .find(|cell| !is_solid(chunks, *cell));
                let Some(cell) = open else {
                    self.phase = ShelterPhase::Wait;
                    return idle();
                };
                let Some(slot) = filler(player) else {
                    return Step::Failed("no block held to close a shelter with".to_string());
                };
                let ticks = match &mut self.cell {
                    Some((at, ticks)) if *at == cell => ticks,
                    _ => {
                        if let Some((at, _)) = self.cell {
                            if is_solid(chunks, at) {
                                self.laid.push(at);
                            }
                        }
                        self.cell = Some((cell, Ticks::default()));
                        &mut self.cell.as_mut().expect("just set").1
                    }
                };
                if ticks.tick() > LAY_TICKS {
                    return Step::Failed(format!(
                        "the shelter could not be closed at {} {} {}",
                        cell.x, cell.y, cell.z
                    ));
                }
                match hold(slot) {
                    Hold::Slot(slot) => Step::Orders(place_orders(player, cell, slot)),
                    Hold::Bring(action) => {
                        self.gate.sent();
                        Step::Actions(vec![action])
                    }
                }
            }
            ShelterPhase::Wait => {
                if let Some((at, _)) = self.cell.take() {
                    if is_solid(chunks, at) {
                        self.laid.push(at);
                    }
                }
                if self.waited.tick() >= self.ticks {
                    self.phase = ShelterPhase::Open;
                }
                idle()
            }
            ShelterPhase::Open => {
                // the sides it laid at the feet and the head, the roof kept
                let roof = here + IVec3::Y * 2;
                let Some(cell) = self
                    .laid
                    .iter()
                    .copied()
                    .filter(|cell| *cell != roof && cell.y >= here.y)
                    .find(|cell| block_at(chunks, *cell).is_some())
                else {
                    return Step::Done;
                };
                let Some(block) = block_at(chunks, cell) else {
                    return idle();
                };
                let slot = tool_for(player, block).ok().flatten();
                Step::Orders(break_orders(player, cell, slot))
            }
        }
    }

    fn progress(&self) -> String {
        match self.phase {
            ShelterPhase::Dig => "sheltering: digging into the ground".to_string(),
            ShelterPhase::Build => "sheltering: closing a niche".to_string(),
            ShelterPhase::Wait => format!(
                "sheltering: waiting ({}s left)",
                self.ticks.saturating_sub(self.waited.0) / 20
            ),
            ShelterPhase::Open => "sheltering: opening the way out".to_string(),
        }
    }
}

/// Where a body goes home to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Home {
    /// The base the memory knows, nearest to the body.
    Base,
    /// A player.
    Player(PlayerId),
}

/// Walks home.
pub struct GoHome {
    home: Home,
    ticks: Ticks,
}

impl GoHome {
    pub fn new(home: Home) -> Self {
        Self {
            home,
            ticks: Ticks::default(),
        }
    }
}

impl Skill for GoHome {
    fn name(&self) -> String {
        "go home".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        let Some(player) = ctx.player() else {
            return Step::Failed("the body is not in the world".to_string());
        };
        if player.is_dead() {
            return Step::Failed("the body died".to_string());
        }
        let to = match self.home {
            Home::Base => ctx
                .memory
                .nearest(MemoryKind::Base, feet_cell(player))
                .map(|base| centre(base.pos()) - Vec3::Y * 0.5),
            Home::Player(id) => ctx.world_map.players.get(&id).map(feet),
        };
        let Some(to) = to else {
            return Step::Failed(match self.home {
                Home::Base => "no base is known: set one first".to_string(),
                Home::Player(_) => "the player is not in the world".to_string(),
            });
        };
        if feet(player).distance(to) <= HOME_REACH {
            return Step::Done;
        }
        if self.ticks.tick() > HOME_TICKS {
            return Step::Failed("the body did not get home in time".to_string());
        }
        Step::Orders(go_orders(to, None))
    }

    fn progress(&self) -> String {
        match self.home {
            Home::Base => "going back to the base".to_string(),
            Home::Player(_) => "going back to the player".to_string(),
        }
    }
}

/// What a body keeps on itself by default when it stores: its tools and weapons, its food, its
/// torches, its stations and a stack of blocks to build with.
pub fn kept_by_default(item: ItemId) -> bool {
    item.tool().is_some()
        || item.attack_damage() > 1
        || item.food_value().is_some()
        || gives_light(item)
        || item == ItemId::CraftingTable
        || item == ItemId::Furnace
}

/// Stores in the chest nearest to the body what `keep` does not keep.
pub struct Store {
    keep: Box<dyn Fn(ItemId) -> bool + Send + Sync>,
    chest: Option<IVec3>,
    sent: bool,
    ticks: Ticks,
    gate: ActionGate,
}

impl Store {
    pub fn new(keep: impl Fn(ItemId) -> bool + Send + Sync + 'static) -> Self {
        Self {
            keep: Box::new(keep),
            chest: None,
            sent: false,
            ticks: Ticks::default(),
            gate: ActionGate::default(),
        }
    }
}

impl Skill for Store {
    fn name(&self) -> String {
        "store".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        let Some(player) = ctx.player() else {
            return Step::Failed("the body is not in the world".to_string());
        };
        if !self.gate.ready(ctx) {
            return idle();
        }
        if self.sent {
            return Step::Done;
        }
        let here = feet_cell(player);
        if self.chest.is_none() {
            self.chest = ctx
                .memory
                .near(Some(MemoryKind::Chest), here, CHEST_SIGHT as f32 * 4.0)
                .into_iter()
                .map(|thing| thing.pos())
                .find(|pos| block_at(&ctx.world_map.chunks, *pos).is_some_and(|b| b.is_container()))
                .or_else(|| station_near(ctx, |block| block.is_container(), CHEST_SIGHT));
        }
        let Some(chest) = self.chest else {
            // no chest: the rock and earth dug out are thrown away, one stack of them kept to
            // build with
            let junk = junk_slots(player, &self.keep);
            if junk.is_empty() {
                return Step::Failed("no chest is known near the body".to_string());
            }
            self.sent = true;
            self.gate.sent();
            return Step::Actions(
                junk.into_iter()
                    .map(|slot| InventoryAction::DropSlot { slot, all: true })
                    .collect(),
            );
        };
        if !in_reach(player, chest) {
            if self.ticks.tick() > HOME_TICKS {
                return Step::Failed("the chest is out of reach".to_string());
            }
            return Step::Orders(go_orders(
                walk_near(player, chest).unwrap_or(player.position),
                None,
            ));
        }
        let mut actions = vec![InventoryAction::OpenChest(chest)];
        actions.extend(
            (0..MAX_INVENTORY_SLOTS)
                .filter(|slot| {
                    player
                        .inventory
                        .inner
                        .get(slot)
                        .is_some_and(|stack| !(self.keep)(stack.item_id))
                })
                .map(InventoryAction::QuickMoveSlot),
        );
        actions.push(InventoryAction::Close);
        self.sent = true;
        self.gate.sent();
        Step::Actions(actions)
    }

    fn progress(&self) -> String {
        "storing in a chest".to_string()
    }
}

/// The slots of the inventory holding rock or earth dug out (natural blocks that are no ore),
/// that `keep` does not keep, but for the largest stack of them.
pub(super) fn junk_slots(
    player: &shared::players::Player,
    keep: &dyn Fn(ItemId) -> bool,
) -> Vec<u32> {
    let mut junk: Vec<(u32, u32)> = (0..MAX_INVENTORY_SLOTS)
        .filter_map(|slot| player.inventory.inner.get(&slot).map(|stack| (slot, stack)))
        .filter(|(_, stack)| !keep(stack.item_id))
        .filter(|(_, stack)| match stack.item_id.get_default_type() {
            ItemType::Block(block) => {
                crate::bots::legs::is_natural(block)
                    && !block.picked_item().is_some_and(|item| {
                        item.category() == shared::world::items::ItemCategory::Ores
                    })
            }
            _ => false,
        })
        .map(|(slot, stack)| (slot, stack.nb))
        .collect();
    junk.sort_by_key(|(slot, nb)| (std::cmp::Reverse(*nb), *slot));
    junk.into_iter().skip(1).map(|(slot, _)| slot).collect()
}

/// Takes everything out of the chest at `chest`: a chest of a village, its loot the body's.
pub struct Loot {
    chest: IVec3,
    sent: bool,
    ticks: Ticks,
    gate: ActionGate,
}

impl Loot {
    pub fn new(chest: IVec3) -> Self {
        Self {
            chest,
            sent: false,
            ticks: Ticks::default(),
            gate: ActionGate::default(),
        }
    }
}

impl Skill for Loot {
    fn name(&self) -> String {
        "loot".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        let Some(player) = ctx.player() else {
            return Step::Failed("the body is not in the world".to_string());
        };
        if !self.gate.ready(ctx) {
            return idle();
        }
        if self.sent {
            return Step::Done;
        }
        if !block_at(&ctx.world_map.chunks, self.chest).is_some_and(|block| block.is_container()) {
            return Step::Failed("the chest is gone".to_string());
        }
        if !in_reach(player, self.chest) {
            if self.ticks.tick() > HOME_TICKS {
                return Step::Failed("the chest is out of reach".to_string());
            }
            return Step::Orders(go_orders(
                walk_near(player, self.chest).unwrap_or(player.position),
                None,
            ));
        }
        let mut actions = vec![InventoryAction::OpenChest(self.chest)];
        actions.extend(
            chest_slots()
                .chain(second_half_slots())
                .map(InventoryAction::QuickMoveSlot),
        );
        actions.push(InventoryAction::Close);
        self.sent = true;
        self.gate.sent();
        Step::Actions(actions)
    }

    fn progress(&self) -> String {
        format!(
            "looting the chest at {} {} {}",
            self.chest.x, self.chest.y, self.chest.z
        )
    }
}

/// Sleeps the night in the bed at `bed`: walks to it, lies down, and waits to wake; a bed it
/// cannot reach or lie in leaves it to a shelter for the night instead.
pub struct Sleep {
    bed: IVec3,
    night: u32,
    ticks: Ticks,
    lying: Ticks,
    slept: bool,
    fallback: Option<Shelter>,
}

impl Sleep {
    /// The bed at `bed`, for a night of `night` ticks at most.
    pub fn new(bed: IVec3, night: u32) -> Self {
        Self {
            bed,
            night,
            ticks: Ticks::default(),
            lying: Ticks::default(),
            slept: false,
            fallback: None,
        }
    }
}

impl Skill for Sleep {
    fn name(&self) -> String {
        "sleep".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        if let Some(shelter) = &mut self.fallback {
            return shelter.tick(ctx);
        }
        let Some(player) = ctx.player() else {
            return Step::Failed("the body is not in the world".to_string());
        };
        if player.is_dead() {
            return Step::Failed("the body died".to_string());
        }
        if player.sleeping.is_some() {
            self.slept = true;
            return idle();
        }
        // woken: the night is over
        if self.slept {
            return Step::Done;
        }
        let bed = block_at(&ctx.world_map.chunks, self.bed);
        let tried = self.ticks.tick();
        if !bed.is_some_and(|bed| bed.is_bedroll()) || tried > SLEEP_TICKS {
            self.fallback = Some(Shelter::new(self.night.saturating_sub(tried)));
            return idle();
        }
        if !in_reach(player, self.bed) {
            return Step::Orders(go_orders(
                walk_near(player, self.bed).unwrap_or(player.position),
                None,
            ));
        }
        // in reach: a right click on it, again now and then until it lies down
        let click = self.lying.tick() % LIE_EVERY < LIE_EVERY / 2;
        Step::Orders(BotOrders {
            look_at: Some(centre(self.bed)),
            use_item: click,
            ..Default::default()
        })
    }

    fn progress(&self) -> String {
        if self.fallback.is_some() {
            return "no bed to lie in: sheltering".to_string();
        }
        if self.slept {
            "sleeping".to_string()
        } else {
            format!(
                "going to bed at {} {} {}",
                self.bed.x, self.bed.y, self.bed.z
            )
        }
    }
}
