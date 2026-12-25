use bevy_ecs::resource::Resource;
use serde::{Deserialize, Serialize};
use std::fmt::Debug;

use super::{ItemId, ItemType};

#[derive(Resource, Clone, Copy, Serialize, Deserialize, Default)]
pub struct WorldSeed(pub u32);

#[derive(Debug, Clone, Serialize, Deserialize, Copy, Default, PartialEq)]
pub struct ItemStack {
    pub item_id: ItemId,
    pub item_type: ItemType,
    pub nb: u32,
}

impl ItemStack {
    /// `nb` of `item_id`, of its default type.
    pub fn new(item_id: ItemId, nb: u32) -> Self {
        Self {
            item_id,
            item_type: item_id.get_default_type(),
            nb,
        }
    }

    /// Whether the items of `other` go on this stack, but for its room: the same item, of the
    /// same type, which one of the two would lose, such as where a crate of cargo goes.
    pub fn stacks_with(&self, other: &ItemStack) -> bool {
        self.item_id == other.item_id && self.item_type == other.item_type
    }
}

/// `nb` of the item `item_id`, of its default type.
pub fn stack(item_id: ItemId, nb: u32) -> ItemStack {
    ItemStack {
        item_id,
        item_type: item_id.get_default_type(),
        nb,
    }
}

/// Global trait for all numerical enums serving as unique IDs for certain
/// types of elements in the game. Example : ItemId, BlockId...
/// Used in texture atlases and such
pub trait GameElementId: std::hash::Hash + Eq + PartialEq + Copy + Clone + Default + Debug {}
