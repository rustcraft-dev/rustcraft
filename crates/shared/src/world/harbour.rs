//! The harbour offices and their contracts (`docs/rfcs/ship-modules.md`, Trades of the sea). A
//! harbour office (`BlockId::TradePost`) is a chest the world keeps a register of. Each day
//! (`trade::market_day`), each office puts the crates of its contracts in its chest: cargo crates
//! (`ItemId::CargoCrate`, `ItemType::Cargo`) bound for another office at least `SHORTEST_ROUTE`
//! away, the same for every player and every visit that day. A player takes them aboard, sails
//! them there and puts them in that office's chest, which pays for them in coins, in that chest:
//! the farther, the more. A crate put in any other office stays there unpaid, and the crates left
//! in the office they were taken at are taken back at the next day's.

use std::collections::BTreeMap;

use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

use crate::vehicles::cargo;
use crate::world::logistics::into_container;
use crate::world::{BlockId, ChunkMap, Container, ItemId, ItemStack, ItemType};

/// How far apart two offices must be, along x and z, for a contract between them.
pub const SHORTEST_ROUTE: f32 = 256.0;
/// How many contracts an office offers a day, and the most crates in one.
pub const CONTRACTS_A_DAY: u64 = 3;
pub const MOST_CRATES: u32 = 6;
/// How many blocks of the route earn a crate one coin more, and the most a crate earns.
pub const BLOCKS_PER_COIN: f32 = 160.0;
pub const MOST_PAY: u32 = 16;

/// A contract of the day: so many crates to carry to the office at `to`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contract {
    pub to: IVec3,
    pub crates: u32,
}

/// The distance along x and z between two offices.
pub fn route(from: IVec3, to: IVec3) -> f32 {
    (to - from).as_vec3().with_y(0.0).length()
}

/// The coins a crate taken at `from` earns at `to`.
pub fn pay(from: IVec3, to: IVec3) -> u32 {
    (1 + (route(from, to) / BLOCKS_PER_COIN) as u32).min(MOST_PAY)
}

/// `count` crates taken at `from` for `to`.
pub fn crates(from: IVec3, to: IVec3, count: u32) -> ItemStack {
    ItemStack {
        item_id: ItemId::CargoCrate,
        item_type: ItemType::Cargo { from, to },
        nb: count,
    }
}

/// Where a crate goes: its office of departure and of destination, none for anything else.
pub fn route_of(stack: &ItemStack) -> Option<(IVec3, IVec3)> {
    match (stack.item_id, stack.item_type) {
        (ItemId::CargoCrate, ItemType::Cargo { from, to }) => Some((from, to)),
        _ => None,
    }
}

/// A number spread over all its bits.
fn mix(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^ (x >> 33)
}

/// What a delivery earned at an office: the crates taken in, and the coins paid for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Delivery {
    pub crates: u32,
    pub coins: u32,
}

/// The register of the harbour offices of a world, and the day each last put its contracts out.
/// Saved with the world.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Harbours {
    /// Each office, by its cell, and the day it last stocked its contracts, plus one: 0 for never.
    posts: BTreeMap<[i32; 3], u64>,
}

impl Harbours {
    /// Puts the office at `at` in the register, if it is not there. The offices far enough from
    /// it put out their contracts again at their next look (`step`), so that a new route is
    /// offered the day it opens.
    pub fn register(&mut self, at: IVec3) {
        if self.posts.contains_key(&at.to_array()) {
            return;
        }
        for (post, stocked) in self.posts.iter_mut() {
            if route(IVec3::from_array(*post), at) >= SHORTEST_ROUTE {
                *stocked = 0;
            }
        }
        self.posts.insert(at.to_array(), 0);
    }

    /// Takes the office at `at` out of the register.
    pub fn forget(&mut self, at: IVec3) {
        self.posts.remove(&at.to_array());
    }

    /// Whether the register holds no office.
    pub fn is_empty(&self) -> bool {
        self.posts.is_empty()
    }

    /// The offices of the register, in order.
    pub fn posts(&self) -> impl Iterator<Item = IVec3> + '_ {
        self.posts.keys().map(|at| IVec3::from_array(*at))
    }

    /// The contracts the office at `at` offers on the day `day`: to the offices of the register
    /// at least `SHORTEST_ROUTE` away, chosen by the office and the day alone. None with no
    /// office so far.
    pub fn contracts(&self, at: IVec3, day: u64) -> Vec<Contract> {
        let far: Vec<IVec3> = self
            .posts()
            .filter(|to| route(at, *to) >= SHORTEST_ROUTE)
            .collect();
        if far.is_empty() {
            return Vec::new();
        }
        let seed = mix(at.x as u64 ^ (at.y as u64) << 21 ^ (at.z as u64) << 42 ^ mix(day));
        (0..CONTRACTS_A_DAY)
            .map(|k| {
                let roll = mix(seed ^ k);
                Contract {
                    to: far[(roll % far.len() as u64) as usize],
                    crates: 1 + ((roll >> 32) % u64::from(MOST_CRATES)) as u32,
                }
            })
            .collect()
    }

    /// One look at every office of the register in the loaded chunks of `world` on the day
    /// `day`: one whose block is gone leaves the register; each pays for the crates put in its
    /// chest for it (`deliver`) and, once a day, takes back what is left of yesterday's contracts
    /// and puts out today's (`restock`). Returns what each paid for.
    pub fn step(&mut self, world: &mut ChunkMap, day: u64) -> Vec<(IVec3, Delivery)> {
        let mut paid = Vec::new();
        let posts: Vec<IVec3> = self.posts().collect();
        for at in posts {
            let Some(block) = world.get_block(at) else {
                // not loaded: it waits
                if world
                    .chunk(crate::world::global_block_to_chunk_pos(&at))
                    .is_some()
                {
                    self.forget(at);
                }
                continue;
            };
            if block.id != BlockId::TradePost {
                self.forget(at);
                continue;
            }
            let Some(contents) = world.container(at) else {
                if self.posts.get(&at.to_array()) != Some(&(day + 1)) {
                    self.restock(world, at, day);
                }
                continue;
            };
            let delivered = contents
                .stacks()
                .any(|stack| route_of(&stack).is_some_and(|(_, to)| to == at));
            if delivered {
                let delivery = deliver(world, at);
                if delivery.crates > 0 {
                    paid.push((at, delivery));
                }
            }
            if self.posts.get(&at.to_array()) != Some(&(day + 1)) {
                self.restock(world, at, day);
            }
        }
        paid
    }

    /// Takes back the crates of the office at `at` left in its chest, and puts out those of its
    /// contracts of `day`, as many as its chest has room for.
    pub fn restock(&mut self, world: &mut ChunkMap, at: IVec3, day: u64) {
        self.posts.insert(at.to_array(), day + 1);
        let contracts = self.contracts(at, day);
        let Some(contents) = cargo::contents_mut(world, at) else {
            return;
        };
        take_back(contents, at);
        for contract in contracts {
            into_container(world, at, crates(at, contract.to, contract.crates));
        }
    }
}

/// Takes out of `contents` the crates taken at `at`: contracts not carried.
fn take_back(contents: &mut Container, at: IVec3) {
    for slot in contents.slots.iter_mut() {
        if slot
            .as_ref()
            .and_then(route_of)
            .is_some_and(|(from, _)| from == at)
        {
            *slot = None;
        }
    }
}

/// Pays for the crates for the office at `at` of `world` put in its chest: they leave it, and
/// their coins go in. A stack whose coins find no room stays.
pub fn deliver(world: &mut ChunkMap, at: IVec3) -> Delivery {
    let mut delivery = Delivery::default();
    let Some(contents) = world.container(at) else {
        return delivery;
    };
    let for_here: Vec<(usize, ItemStack)> = contents
        .slots
        .iter()
        .enumerate()
        .filter_map(|(slot, stack)| Some((slot, (*stack)?)))
        .filter(|(_, stack)| route_of(stack).is_some_and(|(_, to)| to == at))
        .collect();
    for (slot, stack) in for_here {
        let Some((from, _)) = route_of(&stack) else {
            continue;
        };
        let coins = pay(from, at) * stack.nb;
        let Some(contents) = world.container_mut(at) else {
            break;
        };
        contents.slots[slot] = None;
        let coin = ItemStack {
            item_id: ItemId::Coin,
            item_type: ItemId::Coin.get_default_type(),
            nb: coins,
        };
        let mut left = Some(coin);
        while let Some(rest) = left {
            let max = ItemId::Coin.get_max_stack().max(1);
            let part = ItemStack {
                nb: rest.nb.min(max),
                ..rest
            };
            let over = rest.nb - part.nb;
            match into_container(world, at, part) {
                None if over > 0 => left = Some(ItemStack { nb: over, ..rest }),
                None => left = None,
                Some(unplaced) => {
                    // no room for the rest of its pay: the coins paid go back, the crates stay
                    let placed = coins - over - unplaced.nb;
                    take_coins(world, at, placed);
                    if let Some(contents) = world.container_mut(at) {
                        contents.slots[slot] = Some(stack);
                    }
                    return delivery;
                }
            }
        }
        delivery.crates += stack.nb;
        delivery.coins += coins;
    }
    delivery
}

/// Takes `count` coins out of the chest at `at` of `world`, from its last slots.
fn take_coins(world: &mut ChunkMap, at: IVec3, mut count: u32) {
    let Some(contents) = world.container_mut(at) else {
        return;
    };
    for slot in contents.slots.iter_mut().rev() {
        let Some(stack) = slot.as_mut().filter(|stack| stack.item_id == ItemId::Coin) else {
            continue;
        };
        let taken = stack.nb.min(count);
        stack.nb -= taken;
        count -= taken;
        if stack.nb == 0 {
            *slot = None;
        }
        if count == 0 {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{BlockData, BlockDirection};

    /// Three offices on a line: two near each other at the origin and `SHORTEST_ROUTE` along x,
    /// and one far, twice as far.
    fn coast() -> (ChunkMap, Harbours, [IVec3; 3]) {
        let route = SHORTEST_ROUTE as i32;
        let mut world = ChunkMap::with_loaded_region(
            IVec3::new(-16, 0, -16),
            IVec3::new(2 * route + 31, 15, 31),
        );
        let posts = [
            IVec3::new(2, 1, 3),
            IVec3::new(2 + route + 5, 1, -4),
            IVec3::new(2 + 2 * route + 9, 1, 11),
        ];
        let mut harbours = Harbours::default();
        for at in posts {
            world.set_block(
                at,
                BlockData::new(BlockId::TradePost, BlockDirection::Front),
            );
            harbours.register(at);
        }
        (world, harbours, posts)
    }

    fn count(world: &ChunkMap, at: IVec3, item: ItemId) -> u32 {
        world.container(at).map_or(0, |contents| {
            contents
                .stacks()
                .filter(|stack| stack.item_id == item)
                .map(|stack| stack.nb)
                .sum()
        })
    }

    /// Takes the crates out of the office at `at`: those it offers, all to one office.
    fn take_crates(world: &mut ChunkMap, at: IVec3) -> Vec<ItemStack> {
        let contents = world.container_mut(at).unwrap();
        let taken: Vec<ItemStack> = contents
            .slots
            .iter_mut()
            .filter(|slot| slot.is_some_and(|stack| stack.item_id == ItemId::CargoCrate))
            .filter_map(Option::take)
            .collect();
        taken
    }

    /// The bugs caught: an office that pays for crates bound elsewhere, that does not pay for
    /// its own, or that takes them without paying.
    #[test]
    fn crates_pay_at_the_office_they_go_to_and_not_at_another() {
        let (mut world, mut harbours, [home, near, far]) = coast();
        let day = 4;
        harbours.step(&mut world, day);
        let offered = take_crates(&mut world, home);
        assert!(!offered.is_empty(), "the office offers its contracts");
        for stack in &offered {
            let (from, to) = route_of(stack).expect("a crate goes somewhere");
            assert_eq!(from, home);
            assert!(route(from, to) >= SHORTEST_ROUTE, "far enough");
        }
        // every crate to the wrong office: none paid, none taken
        let (right, wrong) = if route_of(&offered[0]).unwrap().1 == near {
            (near, far)
        } else {
            (far, near)
        };
        let bound: Vec<ItemStack> = offered
            .iter()
            .copied()
            .filter(|stack| route_of(stack).unwrap().1 == right)
            .collect();
        let crates: u32 = bound.iter().map(|stack| stack.nb).sum();
        for stack in &bound {
            into_container(&mut world, wrong, *stack);
        }
        let paid = harbours.step(&mut world, day);
        assert!(paid.iter().all(|(at, _)| *at != wrong), "{paid:?}");
        assert_eq!(count(&world, wrong, ItemId::Coin), 0);
        let left = take_crates(&mut world, wrong);
        let at_wrong: u32 = left
            .iter()
            .filter(|stack| route_of(stack).unwrap().0 == home)
            .map(|stack| stack.nb)
            .sum();
        assert_eq!(at_wrong, crates, "the crates stay where they were put");
        // to the right one: paid, and gone
        for stack in &bound {
            into_container(&mut world, right, *stack);
        }
        let paid = harbours.step(&mut world, day);
        let delivery = paid
            .iter()
            .find(|(at, _)| *at == right)
            .map(|(_, delivery)| *delivery)
            .expect("the office it goes to pays");
        assert_eq!(delivery.crates, crates);
        assert!(count(&world, right, ItemId::Coin) >= crates);
        let still =
            world.container(right).unwrap().stacks().any(|stack| {
                route_of(&stack).is_some_and(|(from, to)| from == home && to == right)
            });
        assert!(!still, "the crates delivered are gone");
    }

    /// The bug caught: a route that pays less the farther it goes, or contracts that change
    /// from a visit to the next on the same day.
    #[test]
    fn a_longer_route_pays_more_and_the_contracts_of_a_day_hold_all_day() {
        let (_, harbours, [home, near, far]) = coast();
        assert!(pay(home, far) > pay(home, near));
        assert_eq!(harbours.contracts(home, 9), harbours.contracts(home, 9));
        let mut alone = Harbours::default();
        alone.register(home);
        alone.register(home + IVec3::X * 10);
        assert!(alone.contracts(home, 9).is_empty(), "no office far enough");
    }

    /// The bug caught: an office that offers nothing until the next day when a second one opens
    /// far enough away, the first route of a world waiting a day for nothing.
    #[test]
    fn an_office_offers_a_route_the_day_a_far_office_opens() {
        let (mut world, _, [home, near, _]) = coast();
        let mut harbours = Harbours::default();
        harbours.register(home);
        harbours.step(&mut world, 3);
        assert_eq!(count(&world, home, ItemId::CargoCrate), 0, "alone, nothing");
        harbours.register(near);
        harbours.step(&mut world, 3);
        assert!(count(&world, home, ItemId::CargoCrate) > 0, "the new route");
        assert!(count(&world, near, ItemId::CargoCrate) > 0);
    }

    /// The bug caught: the crates of yesterday left at their office, which would pile up there
    /// day after day; or an office whose block is gone kept in the register.
    #[test]
    fn an_office_takes_back_its_untaken_crates_each_day_and_a_broken_one_leaves_the_register() {
        let (mut world, mut harbours, [home, ..]) = coast();
        harbours.step(&mut world, 1);
        let first = count(&world, home, ItemId::CargoCrate);
        for day in 2..6 {
            harbours.step(&mut world, day);
            let offered: u32 = harbours
                .contracts(home, day)
                .iter()
                .map(|contract| contract.crates)
                .sum();
            assert_eq!(
                count(&world, home, ItemId::CargoCrate),
                offered,
                "day {day}"
            );
        }
        assert!(first > 0);
        world.remove_block(home);
        harbours.step(&mut world, 6);
        assert!(harbours.posts().all(|at| at != home));
    }
}
