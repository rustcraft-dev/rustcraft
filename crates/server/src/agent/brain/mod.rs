//! The brain of a body: what lets a body Claude plays (the player whose hand it holds, the Claude
//! player, the body of an agent) play a whole game by itself while Claude only decides now and
//! then. Four layers, from the slowest to the fastest:
//!
//! - Claude gives an intent, a goal or a plan, and hears of what happens through events.
//! - The planner unrolls a goal into skills, from the content of the game (recipes, smelting,
//!   tools), and plans again when the world changes.
//! - The skills ([`skill::Skill`]) play one task each over the ticks (fell a tree, craft, smelt,
//!   build a plan...), each with its own rules of safety, and can be paused and resumed.
//! - The instincts, weighed at each tick, put the queue of skills on hold to survive, defend or
//!   get ready, and give it back where it was.
//!
//! What the body has seen of the world ([`memory::WorldMemory`]) is shared by the bodies of
//! Claude in a world and saved with it.

#[cfg(test)]
mod arena;
pub mod build;
pub mod events;
pub mod goal;
pub mod horizon;
pub mod instincts;
pub mod memory;
pub mod needs;
pub mod planner;
pub mod saved;
pub mod skill;
pub mod skills;
pub mod tasks;

pub use events::BodyEvent;
pub use tasks::Brain;
