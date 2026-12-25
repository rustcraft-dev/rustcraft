//! The needs of a body: hunger, health, a tool wearing out, torches, the night coming, a full
//! inventory. Each need, once raised, gives a sub-goal to put at the head of the queue of
//! skills (a meal, a spare tool, torches, a shelter, a sort of the inventory), and stays raised
//! until the body is well past the threshold that raised it: hysteresis, so that a body at the
//! edge of hungry does not drop its task and take it back at every tick.
//!
//! The thresholds are the doctrine's to tune; `Thresholds::default` holds sensible ones. What a
//! food, a tool, a torch is comes from the data (`food_value`, `tool`, a block that gives
//! light), never from a list.

use std::collections::BTreeSet;

use shared::players::game_mode::{GameMode, MAX_HEALTH};
use shared::players::hunger::MAX_FOOD;
use shared::players::Player;
use shared::world::{hostiles::is_night, ItemId, ItemType};
use shared::{DAY_DURATION_IN_TICKS, MAX_INVENTORY_SLOTS};

/// When each need is raised, and when it is let go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thresholds {
    /// The body eats at this food or less...
    pub hungry: u8,
    /// ...until it has this much.
    pub fed: u8,
    /// The body looks after its health at this health or less...
    pub hurt: u32,
    /// ...until it has this much.
    pub healed: u32,
    /// A tool with this share of its life left or less wants a spare...
    pub worn: f32,
    /// ...until the body holds one with more than this share.
    pub fresh: f32,
    /// The body makes torches when it holds this many or fewer, underground...
    pub few_torches: u32,
    /// ...up to this many.
    pub torches: u32,
    /// The night is coming this many ticks before it falls.
    pub dusk_ticks: u64,
    /// The inventory is full with this many free slots or fewer...
    pub full_slots: u32,
    /// ...until it has this many.
    pub free_slots: u32,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self {
            hungry: MAX_FOOD * 3 / 5,
            fed: MAX_FOOD - 2,
            hurt: MAX_HEALTH / 2,
            healed: MAX_HEALTH * 4 / 5,
            worn: 0.1,
            fresh: 0.5,
            few_torches: 2,
            torches: 16,
            dusk_ticks: DAY_DURATION_IN_TICKS / 20,
            full_slots: 1,
            free_slots: 6,
        }
    }
}

/// What a body sees of itself and of the world for its needs, at a tick.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub game_mode: GameMode,
    pub food: u8,
    pub health: u32,
    /// The items held, with the share of its life left for those that wear.
    pub held: Vec<(ItemId, u32, Option<f32>)>,
    /// The slots of the inventory left empty.
    pub free_slots: u32,
    /// The tick of the world.
    pub now: u64,
    /// Whether the body is under a roof (underground, in a house or a niche).
    pub sheltered: bool,
    /// Whether the body is underground, where torches are needed.
    pub underground: bool,
}

impl Snapshot {
    /// The snapshot of `player` at tick `now`.
    pub fn of(player: &Player, now: u64, sheltered: bool, underground: bool) -> Self {
        let held = (0..MAX_INVENTORY_SLOTS)
            .filter_map(|slot| player.inventory.inner.get(&slot))
            .map(|stack| {
                let left = match (stack.item_type.wear(), stack.item_id.durability()) {
                    (Some(wear), Some(durability)) if durability > 0 => {
                        Some(1.0 - wear as f32 / durability as f32)
                    }
                    _ => None,
                };
                (stack.item_id, stack.nb, left)
            })
            .collect();
        let used = (0..MAX_INVENTORY_SLOTS)
            .filter(|slot| player.inventory.inner.contains_key(slot))
            .count() as u32;
        Self {
            game_mode: player.game_mode,
            food: player.food,
            health: player.health,
            held,
            free_slots: MAX_INVENTORY_SLOTS - used,
            now,
            sheltered,
            underground,
        }
    }

    fn count(&self, item: ItemId) -> u32 {
        self.held
            .iter()
            .filter(|(held, ..)| *held == item)
            .map(|(_, nb, _)| nb)
            .sum()
    }

    /// The most nourishing food held.
    fn best_food(&self) -> Option<ItemId> {
        self.held
            .iter()
            .filter_map(|(item, ..)| Some((*item, feeds(*item)?)))
            .max_by_key(|(_, food)| *food)
            .map(|(item, _)| item)
    }

    /// The torches held: the items that lay a block giving light.
    pub fn torches(&self) -> u32 {
        self.held
            .iter()
            .filter(|(item, ..)| gives_light(*item))
            .map(|(_, nb, _)| nb)
            .sum()
    }

    /// Whether the night falls within `ticks`, or has fallen.
    fn dusk(&self, ticks: u64) -> bool {
        is_night(self.now) || is_night(self.now + ticks)
    }
}

/// Whether `item` lays a block that gives light: a torch, a lantern.
pub fn gives_light(item: ItemId) -> bool {
    matches!(item.get_default_type(), ItemType::Block(block) if block.light_emission() > 0)
}

/// What a body needs, the most pressing first in `NeedKind`'s order.
#[derive(Debug, Clone, PartialEq)]
pub enum Need {
    /// Eat this food, held.
    Eat(ItemId),
    /// Get food: none is held.
    GetFood,
    /// Health is low: eat or keep away until it comes back.
    Heal,
    /// Get under a roof for the night.
    Shelter,
    /// Make a spare of this tool, worn out, which no other tool held replaces.
    SpareTool(ItemId),
    /// Make torches, up to this many held.
    Torches(u32),
    /// Free slots of the inventory: drop or store what the doctrine does not keep.
    SortInventory,
}

/// The kinds of needs, the most pressing first: what the hysteresis keeps track of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NeedKind {
    Hunger,
    Health,
    Night,
    Tool,
    Light,
    Room,
    /// The chests of a village, looted on the way.
    Loot,
    /// What a body takes down with it: sticks for its spare tools.
    Kit,
}

impl Need {
    pub fn kind(&self) -> NeedKind {
        match self {
            Need::Eat(_) | Need::GetFood => NeedKind::Hunger,
            Need::Heal => NeedKind::Health,
            Need::Shelter => NeedKind::Night,
            Need::SpareTool(_) => NeedKind::Tool,
            Need::Torches(_) => NeedKind::Light,
            Need::SortInventory => NeedKind::Room,
        }
    }

    /// The need as a short line, for the quest card and the events.
    pub fn describe(&self) -> String {
        match self {
            Need::Eat(food) => format!("eat {}", food.name()),
            Need::GetFood => "find food".to_string(),
            Need::Heal => "heal".to_string(),
            Need::Shelter => "shelter for the night".to_string(),
            Need::SpareTool(tool) => format!("make a spare {}", tool.name()),
            Need::Torches(count) => format!("make torches, up to {count}"),
            Need::SortInventory => "free the inventory".to_string(),
        }
    }
}

/// The needs raised, kept from one tick to the next for the hysteresis.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Needs {
    raised: BTreeSet<NeedKind>,
}

impl Needs {
    /// Whether the need of `kind` is raised.
    pub fn is_raised(&self, kind: NeedKind) -> bool {
        self.raised.contains(&kind)
    }

    /// Lets go a need, once its sub-goal is done or given up, until it is raised again.
    pub fn settle(&mut self, kind: NeedKind) {
        self.raised.remove(&kind);
    }

    /// The needs of the body seen in `snapshot`, the most pressing first: a need is raised when
    /// its value crosses its threshold, and kept until the value is past the other one.
    pub fn check(&mut self, snapshot: &Snapshot, thresholds: &Thresholds) -> Vec<Need> {
        if snapshot.game_mode == GameMode::Creative {
            self.raised.clear();
            return Vec::new();
        }
        let mut needs = Vec::new();

        let hungry = self.hold(
            NeedKind::Hunger,
            snapshot.food <= thresholds.hungry,
            snapshot.food >= thresholds.fed,
        );
        if hungry {
            needs.push(match snapshot.best_food() {
                Some(food) => Need::Eat(food),
                None => Need::GetFood,
            });
        }

        if self.hold(
            NeedKind::Health,
            snapshot.health <= thresholds.hurt,
            snapshot.health >= thresholds.healed,
        ) {
            needs.push(Need::Heal);
        }

        let dusk = snapshot.dusk(thresholds.dusk_ticks);
        if self.hold(
            NeedKind::Night,
            dusk && !snapshot.sheltered,
            !dusk || snapshot.sheltered,
        ) {
            needs.push(Need::Shelter);
        }

        let worn = worn_out(snapshot, thresholds.worn);
        let replaced = worn.is_none_or(|tool| has_spare(snapshot, tool, thresholds.fresh));
        if self.hold(NeedKind::Tool, worn.is_some() && !replaced, replaced) {
            // the tool stays named while the need holds, even once it broke
            if let Some(tool) = worn {
                needs.push(Need::SpareTool(tool));
            }
        }

        let torches = snapshot.torches();
        if self.hold(
            NeedKind::Light,
            snapshot.underground && torches <= thresholds.few_torches,
            torches >= thresholds.torches || !snapshot.underground,
        ) {
            needs.push(Need::Torches(thresholds.torches));
        }

        if self.hold(
            NeedKind::Room,
            snapshot.free_slots <= thresholds.full_slots,
            snapshot.free_slots >= thresholds.free_slots,
        ) {
            needs.push(Need::SortInventory);
        }

        needs.sort_by_key(Need::kind);
        needs
    }

    /// Raises the need of `kind` when `raise`, lets it go when `release`, and says whether it
    /// is raised.
    fn hold(&mut self, kind: NeedKind, raise: bool, release: bool) -> bool {
        if release && !raise {
            self.raised.remove(&kind);
        } else if raise {
            self.raised.insert(kind);
        }
        self.raised.contains(&kind)
    }
}

/// The most worn tool held with at most `worn` of its life left.
fn worn_out(snapshot: &Snapshot, worn: f32) -> Option<ItemId> {
    snapshot
        .held
        .iter()
        .filter(|(item, ..)| item.tool().is_some())
        .filter_map(|(item, _, left)| left.filter(|left| *left <= worn).map(|left| (*item, left)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(item, _)| item)
}

/// Whether another tool held does the work of `tool`: of its kind, of its level or better, with
/// more than `fresh` of its life left.
fn has_spare(snapshot: &Snapshot, tool: ItemId, fresh: f32) -> bool {
    let Some(worn) = tool.tool() else {
        return true;
    };
    snapshot.held.iter().any(|(item, _, left)| {
        item.tool().is_some_and(|other| {
            other.kind == worn.kind
                && other.tier.mining_level() >= worn.tier.mining_level()
                && left.is_some_and(|left| left > fresh)
        })
    }) || snapshot.count(tool) > 1
        && snapshot
            .held
            .iter()
            .any(|(item, _, left)| *item == tool && left.is_some_and(|left| left > fresh))
}

/// How much `item` feeds the body, none when it is no food or one whose effect harms: what the
/// instincts eat and what counts as food held are the same.
pub(super) fn feeds(item: ItemId) -> Option<u8> {
    let harms = item
        .food_effect()
        .is_some_and(|(kind, ..)| !kind.is_beneficial());
    let (food, _) = item.food_value()?;
    (!harms).then_some(food)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A body in survival at full health and food, in daylight, under the sky, with nothing.
    fn calm() -> Snapshot {
        // the middle of the day: the night is the first half of the cycle
        let noon = DAY_DURATION_IN_TICKS * 3 / 4;
        Snapshot {
            game_mode: GameMode::Survival,
            food: MAX_FOOD,
            health: MAX_HEALTH,
            held: Vec::new(),
            free_slots: MAX_INVENTORY_SLOTS,
            now: noon,
            sheltered: false,
            underground: false,
        }
    }

    fn food() -> ItemId {
        ItemId::all()
            .find(|item| item.food_value().is_some())
            .expect("the content has a food")
    }

    fn a_tool() -> ItemId {
        ItemId::all()
            .find(|item| item.tool().is_some() && item.durability().is_some_and(|d| d > 0))
            .expect("the content has a tool that wears")
    }

    /// The bug caught: a food held that the body counts on but never eats, and starves beside.
    #[test]
    fn a_body_eats_whatever_food_it_counts_on() {
        for item in ItemId::all().filter(|item| item.food_value().is_some()) {
            let mut player = Player::default();
            player
                .inventory
                .add_item_to_inventory(shared::world::ItemStack {
                    item_id: item,
                    item_type: item.get_default_type(),
                    nb: 1,
                });
            let mut snapshot = calm();
            snapshot.held = vec![(item, 1, None)];
            let eaten = super::super::instincts::food_slot(&player).is_some();
            assert_eq!(eaten, snapshot.best_food().is_some(), "{item:?}");
            let harms = (item.food_effect()).is_some_and(|(kind, ..)| !kind.is_beneficial());
            assert_eq!(eaten, !harms, "{item:?}");
        }
    }

    #[test]
    fn a_calm_body_needs_nothing() {
        assert!(Needs::default()
            .check(&calm(), &Thresholds::default())
            .is_empty());
    }

    #[test]
    fn hunger_is_held_until_fed_and_does_not_flicker_at_its_threshold() {
        let thresholds = Thresholds::default();
        let mut needs = Needs::default();
        let mut body = calm();
        body.held.push((food(), 4, None));
        body.food = thresholds.hungry;
        assert_eq!(needs.check(&body, &thresholds), vec![Need::Eat(food())]);
        // one point over the threshold: still hungry, the meal goes on
        body.food = thresholds.hungry + 1;
        assert!(needs.check(&body, &thresholds).contains(&Need::Eat(food())));
        body.food = thresholds.fed;
        assert!(needs.check(&body, &thresholds).is_empty());
        // and once fed, one point under the fed mark raises nothing
        body.food = thresholds.fed - 1;
        assert!(needs.check(&body, &thresholds).is_empty());
    }

    #[test]
    fn a_hungry_body_without_food_goes_to_find_some() {
        let thresholds = Thresholds::default();
        let mut body = calm();
        body.food = 0;
        assert_eq!(
            Needs::default().check(&body, &thresholds),
            vec![Need::GetFood]
        );
    }

    #[test]
    fn the_most_pressing_need_comes_first() {
        let thresholds = Thresholds::default();
        let mut body = calm();
        body.food = 0;
        body.health = 1;
        body.free_slots = 0;
        let needs = Needs::default().check(&body, &thresholds);
        let kinds: Vec<NeedKind> = needs.iter().map(Need::kind).collect();
        let mut sorted = kinds.clone();
        sorted.sort();
        assert_eq!(kinds, sorted);
        assert_eq!(kinds.first(), Some(&NeedKind::Hunger));
        assert!(kinds.contains(&NeedKind::Room));
    }

    #[test]
    fn a_worn_tool_wants_a_spare_until_a_fresh_one_is_held() {
        let thresholds = Thresholds::default();
        let mut needs = Needs::default();
        let mut body = calm();
        let tool = a_tool();
        body.held.push((tool, 1, Some(thresholds.worn / 2.0)));
        assert_eq!(needs.check(&body, &thresholds), vec![Need::SpareTool(tool)]);
        body.held.push((tool, 1, Some(1.0)));
        assert!(needs.check(&body, &thresholds).is_empty());
    }

    #[test]
    fn the_coming_night_sends_a_body_under_the_sky_to_shelter_but_not_one_under_a_roof() {
        let thresholds = Thresholds::default();
        let mut body = calm();
        // just before sunset, which starts the cycle
        body.now = DAY_DURATION_IN_TICKS * 2 - thresholds.dusk_ticks / 2;
        let mut needs = Needs::default();
        assert_eq!(needs.check(&body, &thresholds), vec![Need::Shelter]);
        body.sheltered = true;
        assert!(needs.check(&body, &thresholds).is_empty());
    }

    #[test]
    fn torches_are_needed_underground_only() {
        let thresholds = Thresholds::default();
        let mut body = calm();
        assert!(Needs::default().check(&body, &thresholds).is_empty());
        body.underground = true;
        body.sheltered = true;
        assert!(matches!(
            Needs::default().check(&body, &thresholds).as_slice(),
            [Need::Torches(_)]
        ));
    }

    #[test]
    fn in_creative_nothing_is_needed() {
        let mut body = calm();
        body.game_mode = GameMode::Creative;
        body.food = 0;
        body.health = 1;
        assert!(Needs::default()
            .check(&body, &Thresholds::default())
            .is_empty());
    }
}
