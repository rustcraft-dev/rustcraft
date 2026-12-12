//! What the bodies of Claude have seen of a world: the ores, chests, lava, water and mouths of
//! caves near them, the base, where a body died and what fell there. Honest: a body remembers
//! only what it saw (in survival, never through walls). Shared by every body of Claude in a world
//! and saved with it.

use std::collections::HashMap;

use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

/// The kinds of things a body remembers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryKind {
    /// A block of ore (its block's name in `what`).
    Ore,
    /// A chest or another container.
    Chest,
    Lava,
    Water,
    /// The mouth of a cave: open air under the ground, reached from where the body was.
    Cave,
    /// The base of the bodies: where they come back to.
    Base,
    /// Where a body died, and what it dropped there (in `what`).
    Death,
}

impl MemoryKind {
    /// The name of the kind, as the tools write it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Ore => "ore",
            Self::Chest => "chest",
            Self::Lava => "lava",
            Self::Water => "water",
            Self::Cave => "cave",
            Self::Base => "base",
            Self::Death => "death",
        }
    }
}

/// One thing remembered.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Remembered {
    pub kind: MemoryKind,
    /// Where it is.
    pub pos: [i32; 3],
    /// What it is: the name of a block, what was dropped, a note.
    pub what: String,
    /// The tick of the world when it was last seen.
    pub seen_at: u64,
}

impl Remembered {
    pub fn pos(&self) -> IVec3 {
        IVec3::from_array(self.pos)
    }
}

/// What the bodies of Claude have seen of a world, by place and kind.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldMemory {
    things: HashMap<String, Remembered>,
}

/// The key of a thing: one per place and kind.
fn key(kind: MemoryKind, pos: IVec3) -> String {
    format!("{} {} {} {}", kind.name(), pos.x, pos.y, pos.z)
}

impl WorldMemory {
    /// Remembers `what` of `kind` at `pos`, seen at tick `now`, in place of what was there.
    pub fn remember(&mut self, kind: MemoryKind, pos: IVec3, what: impl Into<String>, now: u64) {
        let thing = Remembered {
            kind,
            pos: pos.to_array(),
            what: what.into(),
            seen_at: now,
        };
        self.things.insert(key(kind, pos), thing);
    }

    /// Forgets the thing of `kind` at `pos` (an ore mined, lava gone).
    pub fn forget(&mut self, kind: MemoryKind, pos: IVec3) -> Option<Remembered> {
        self.things.remove(&key(kind, pos))
    }

    /// Everything remembered.
    pub fn iter(&self) -> impl Iterator<Item = &Remembered> {
        self.things.values()
    }

    /// The things of `kind` (every kind if none) within `within` blocks of `from`, the nearest
    /// first.
    pub fn near(&self, kind: Option<MemoryKind>, from: IVec3, within: f32) -> Vec<&Remembered> {
        let mut found: Vec<(f32, &Remembered)> = self
            .things
            .values()
            .filter(|thing| kind.is_none_or(|kind| thing.kind == kind))
            .map(|thing| (thing.pos().as_vec3().distance(from.as_vec3()), thing))
            .filter(|(distance, _)| *distance <= within)
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found.into_iter().map(|(_, thing)| thing).collect()
    }

    /// The nearest thing of `kind` to `from`, if any.
    pub fn nearest(&self, kind: MemoryKind, from: IVec3) -> Option<&Remembered> {
        self.near(Some(kind), from, f32::INFINITY)
            .into_iter()
            .next()
    }

    pub fn len(&self) -> usize {
        self.things.len()
    }

    pub fn is_empty(&self) -> bool {
        self.things.is_empty()
    }
}
