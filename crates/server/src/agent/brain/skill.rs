//! A skill: one task a body plays over the ticks (go somewhere, break a block, fell a tree,
//! craft, build a plan...), by giving the pilot of the bots its orders tick after tick. A skill
//! keeps where it is in its task, so that a body can put it on hold (an instinct, a need, a new
//! order put in front) and give it back later: it picks up where it was.

use shared::messages::PlayerId;
use shared::players::inventory::InventoryAction;

use std::cell::RefCell;

use super::super::blackbox::{Note, Src};
use super::memory::WorldMemory;
use crate::bots::BotOrders;
use crate::world::data::ServerWorldMap;

/// What a skill sees of the world at a tick.
pub struct SkillCtx<'a> {
    pub world_map: &'a ServerWorldMap,
    /// The player the body is.
    pub id: PlayerId,
    /// What the bodies of Claude have seen of the world.
    pub memory: &'a WorldMemory,
    /// The tick of the world.
    pub now: u64,
    /// The lie of the land the world is generated from, to see the land far off
    /// (`super::horizon`): none in a world made by hand.
    pub horizon: Option<&'a shared::world::TerrainNoises>,
    /// Where what the skill decides is noted for the black box (`super::super::blackbox`): none
    /// out of a world with bodies of Claude.
    pub notes: Option<&'a RefCell<Vec<Note>>>,
}

impl SkillCtx<'_> {
    /// Notes the line `ev` of `src` for the black box, if it is kept.
    pub fn note(&self, src: Src, ev: &'static str, fields: serde_json::Value) {
        if let Some(notes) = self.notes {
            notes.borrow_mut().push((src, ev, fields));
        }
    }

    /// The player the body is: a skill is played only while its body is in the world.
    pub fn player(&self) -> &shared::players::Player {
        &self.world_map.players[&self.id]
    }
}

/// What a skill does at a tick.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// What the pilot does this tick.
    Orders(BotOrders),
    /// Inventory actions to send (crafting, moving stacks), then go on.
    Actions(Vec<InventoryAction>),
    /// An offer of the villager `mob` taken, as the screen of a trade takes it (the body
    /// stands within the reach of a trade); then go on.
    Trade {
        mob: shared::world::MobId,
        offer: u8,
    },
    /// The task is done.
    Done,
    /// The task cannot be done, and why.
    Failed(String),
}

/// One task of a body, played over the ticks.
pub trait Skill: Send + Sync {
    fn name(&self) -> String;
    /// One tick. Must be resumable: called again after an interruption, it picks up where it was.
    fn tick(&mut self, ctx: &SkillCtx) -> Step;
    /// A short line for the quest card and the events ("mining iron 3/5").
    fn progress(&self) -> String;
    /// Told it is given back the turn after its body died and came back: it starts again the
    /// count of the time its gesture under way may take (the way back is long).
    fn resumed(&mut self) {}

    /// Whether the skill leads the fight itself (the boss's): the instincts then leave the body
    /// to it, without retreating up a pillar or eating in its stead.
    fn leads_the_fight(&self) -> bool {
        false
    }
    /// Whether it is tidying up after its work is done (a station laid being picked back up):
    /// let finish even once the goal it served is reached.
    fn tidying(&self) -> bool {
        false
    }
    /// The blocks it still lays, in order, for the ghost of a plan in the game: none but for a
    /// build.
    fn remaining_cells(&self) -> Vec<(bevy::math::IVec3, shared::world::BlockId)> {
        Vec::new()
    }
    /// What of the task is saved with the world, to take it up again when the body comes back:
    /// none for a gesture, which is not worth keeping.
    fn saved(&self) -> Option<super::saved::SavedTask> {
        None
    }
}
