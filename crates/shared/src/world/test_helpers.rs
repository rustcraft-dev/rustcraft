//! Fixtures for tests that need a world, for the tests of this crate and of the crates that use
//! it. Compiled in every build (`world/mod.rs` says why).

use bevy::math::IVec3;

use crate::world::solar::{round_test_system, PlanetClock};
use crate::world::{
    global_block_to_chunk_pos, BlockData, BlockDirection, BlockId, Bodies, Chunk, ChunkMap,
    FaceDirection, Portal, PortalColor, Vault, SEA_LEVEL,
};

/// The tops of the floors of `ChunkMap::earth_and_moon`.
#[derive(Clone, Copy, Debug)]
pub struct EarthAndMoonFloors {
    pub earth: i32,
    pub moon: i32,
}

impl ChunkMap {
    /// A map in which every chunk touched by the blocks `min..=max` (global positions) is
    /// loaded and empty.
    pub fn with_loaded_region(min: IVec3, max: IVec3) -> Self {
        let mut map = Self::default();
        map.load_region(min, max);
        map
    }

    /// Loads every chunk touched by the blocks `min..=max` (global positions), empty.
    pub fn load_region(&mut self, min: IVec3, max: IVec3) {
        let (chunk_min, chunk_max) = (
            global_block_to_chunk_pos(&min),
            global_block_to_chunk_pos(&max),
        );
        for x in chunk_min.x..=chunk_max.x {
            for y in chunk_min.y..=chunk_max.y {
                for z in chunk_min.z..=chunk_max.z {
                    self.insert_chunk(IVec3::new(x, y, z), Chunk::new());
                }
            }
        }
    }

    /// Puts two stone walls, 5 high, on a floor whose top is at y = 64: one facing +Z at z = -4, x
    /// from -3 to 4, with the blue portal of player 7 at x in 0..2 (plane z = -3); one facing -X at
    /// x = 10, z from -6 to 6, with its orange portal at z in 0..2 (plane x = 10). Through the blue
    /// one, north (-Z) turns into west (-X): a quarter turn to the left.
    pub fn add_portal_walls(&mut self) {
        self.fill_box(
            IVec3::new(-3, 64, -4),
            IVec3::new(4, 68, -4),
            BlockId::Stone,
        );
        self.fill_box(
            IVec3::new(10, 64, -6),
            IVec3::new(10, 68, 6),
            BlockId::Stone,
        );
        let portals = self.portals_mut();
        portals.insert(Portal {
            owner: 7,
            color: PortalColor::Blue,
            anchor: IVec3::new(0, 64, -4),
            face: FaceDirection::PlusZ,
            up: FaceDirection::PlusY,
        });
        portals.insert(Portal {
            owner: 7,
            color: PortalColor::Orange,
            anchor: IVec3::new(10, 64, 0),
            face: FaceDirection::MinusX,
            up: FaceDirection::PlusY,
        });
    }

    /// Two worlds of a solar system, one portal of a pair in each (`docs/rfcs/portal-far.md`,
    /// section 4): the Earth of `round_test_system`, round or flat, with a vault, and its moon
    /// of sheets. Each has a stone floor, x and z in -24..=24 over the middle of its first sheet,
    /// with a wall facing +Z at z = -4 (x in -3..=4) and one facing -X at x = 10 (z in -6..=6).
    /// Player 7's blue portal is on the moon's first wall, x in 0..2, and its orange one on the
    /// Earth's second, z in 0..2: north into the blue one is west out of the orange one.
    pub fn earth_and_moon(round: bool) -> (Self, EarthAndMoonFloors) {
        let solar = round_test_system();
        let floors = EarthAndMoonFloors {
            earth: SEA_LEVEL,
            moon: solar.planets[0].sheets.expect("a moon of sheets").sea,
        };
        let mut world = Self::default();
        world.set_bodies(Bodies::default().with_solar(Some(solar.clone())));
        world.set_earth(solar.land.filter(|_| round));
        world.set_vault(Vault::new(400, 1500));
        world.set_planet_clock(PlanetClock::running(9000, 50));
        for top in [floors.earth, floors.moon] {
            world.load_region(IVec3::new(-24, top - 40, -24), IVec3::new(24, top + 40, 24));
            world.fill_box(
                IVec3::new(-24, top - 4, -24),
                IVec3::new(24, top - 1, 24),
                BlockId::Stone,
            );
            world.fill_box(
                IVec3::new(-3, top, -4),
                IVec3::new(4, top + 4, -4),
                BlockId::Stone,
            );
            world.fill_box(
                IVec3::new(10, top, -6),
                IVec3::new(10, top + 4, 6),
                BlockId::Stone,
            );
        }
        let portals = world.portals_mut();
        portals.insert(Portal {
            owner: 7,
            color: PortalColor::Blue,
            anchor: IVec3::new(0, floors.moon, -4),
            face: FaceDirection::PlusZ,
            up: FaceDirection::PlusY,
        });
        portals.insert(Portal {
            owner: 7,
            color: PortalColor::Orange,
            anchor: IVec3::new(10, floors.earth, 0),
            face: FaceDirection::MinusX,
            up: FaceDirection::PlusY,
        });
        (world, floors)
    }

    /// Fills every block of the box `min..=max` (global positions) with `id`. The chunks of the
    /// box must be loaded.
    pub fn fill_box(&mut self, min: IVec3, max: IVec3, id: BlockId) {
        for x in min.x..=max.x {
            for y in min.y..=max.y {
                for z in min.z..=max.z {
                    let pos = IVec3::new(x, y, z);
                    assert!(
                        self.is_chunk_loaded(global_block_to_chunk_pos(&pos)),
                        "fill_box: the chunk of {pos} is not loaded"
                    );
                    self.set_block(pos, BlockData::new(id, BlockDirection::Front));
                }
            }
        }
    }
}
