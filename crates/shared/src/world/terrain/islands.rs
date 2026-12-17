//! The seamounts of the worlds of the Atlas biomes and the islands they make (lot L16 of the
//! Living Sea, `docs/rfcs/living-sea.md`): one may rise from the sea floor in each square of
//! `SEAMOUNT_CELL` blocks, from the outer shelf out; by the temperature of the sea at its middle
//! it stays under the sea, breaks it as a green island, or is a volcano, an atoll or an
//! archipelago, the rare kinds rarer.

use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};

use bevy::math::IVec2;

use super::{
    lerp, smoothstep, splitmix64, Seabed, Spot, TerrainNoises, BOUNDS_SEA, SALT_SEAMOUNTS,
    SEA_LEVEL,
};

/// A seamount may rise from the plain in each square of `SEAMOUNT_CELL` blocks, by
/// `SEAMOUNT_CHANCE`, wholly inside it: its foot reaches out to `SEAMOUNT_FOOT` times its
/// radius, in two lobes, its radius between `SEAMOUNT_RADIUS`, from `GREAT_RADIUS` for a
/// volcano, an atoll or an archipelago.
pub(super) const SEAMOUNT_CELL: i32 = 448;
const SEAMOUNT_CHANCE: f64 = 0.45;
const SEAMOUNT_RADIUS: (f64, f64) = (40.0, 110.0);
const GREAT_RADIUS: f64 = 88.0;
pub(super) const SEAMOUNT_FOOT: f64 = 1.25;
/// A seamount under the sea rises over the plain by between these many blocks: the highest
/// come within a few blocks of the surface.
const SUNK_RISE: (f64, f64) = (30.0, 72.0);
/// Every seamount fades into the plain from `FOOT_FADE` of the way to its foot.
const FOOT_FADE: f64 = 0.85;
/// An island rises between `ISLAND_TOP` blocks over the sea, its coast ragged by
/// `ISLES_RAGGED` of its radius along a noise of `ISLES_WAVELENGTH`.
const ISLAND_TOP: (f64, f64) = (8.0, 34.0);
pub(super) const ISLES_WAVELENGTH: f64 = 70.0;
const ISLES_RAGGED: f64 = 0.16;
/// A volcano: a cone between `VOLCANO_RADIUS` blocks wide at the sea and `VOLCANO_TOP` high
/// over it, its flanks steeper toward the top, a crater of between `CRATER` of its radius at
/// the top, `CRATER_DEPTH` deep, a pool of lava in the middle of its floor, `LAVA` of its
/// width; forest on its lower flanks up to between `GREEN_LINE` over the sea, then bare rock.
const VOLCANO_RADIUS: (f64, f64) = (42.0, 70.0);
const VOLCANO_TOP: (f64, f64) = (30.0, 58.0);
const CRATER: (f64, f64) = (0.14, 0.22);
const CRATER_DEPTH: (f64, f64) = (6.0, 13.0);
const LAVA: f64 = 0.5;
pub(super) const GREEN_LINE: (f64, f64) = (6.0, 14.0);
/// An atoll: a ring of reef and sandy islets between `ATOLL_RADIUS` blocks wide and
/// `ATOLL_RING` across, its islets where a noise passes `MOTU_FROM`, around a lagoon between
/// `LAGOON_DEPTH` deep, over a seamount whose walls fall steeply from the reef.
const ATOLL_RADIUS: (f64, f64) = (46.0, 88.0);
const ATOLL_RING: (f64, f64) = (8.0, 15.0);
const MOTU_FROM: f64 = -0.1;
const LAGOON_DEPTH: (f64, f64) = (4.0, 10.0);
/// An archipelago: between `ISLETS` islets, from `ISLET_RADIUS.0` to `ISLET_RADIUS.1` blocks
/// wide (more small ones than large), up to `ISLET_TOP` over the sea, the larger the higher,
/// up to `ISLET_STRETCH` times as long as wide, spread over `ISLETS_SPREAD` of its foot, over a
/// bank `BANK_DEPTH` under the sea.
const ISLETS: (u64, u64) = (4, 9);
const ISLET_RADIUS: (f64, f64) = (9.0, 44.0);
const ISLET_TOP: (f64, f64) = (2.0, 24.0);
const ISLETS_SPREAD: f64 = 0.72;
const ISLET_STRETCH: f64 = 3.0;
const BANK_DEPTH: f64 = 13.0;

/// What a seamount makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// It stays under the sea.
    Sunk,
    /// A green island.
    Island,
    /// A volcanic island, with a crater and its lava.
    Volcano,
    /// A ring of reef and islets around a lagoon, in the warm seas.
    Atoll,
    /// A cluster of islets of every size, in the temperate and the warm seas.
    Archipelago,
}

impl Kind {
    /// The kind of a seamount whose roll is `roll`, in a sea of `temperature`: in the warm seas
    /// atolls, volcanoes, archipelagos and islands, in the temperate seas no atoll, in the cold
    /// ones no archipelago, in the frozen ones islands only; the volcanoes and the atolls rarer.
    fn of(roll: f64, temperature: f64) -> Kind {
        let shares: &[(Kind, f64)] = if temperature > 0.2 {
            &[
                (Kind::Atoll, 0.2),
                (Kind::Volcano, 0.11),
                (Kind::Archipelago, 0.24),
                (Kind::Island, 0.2),
            ]
        } else if temperature > -0.25 {
            &[
                (Kind::Volcano, 0.11),
                (Kind::Archipelago, 0.3),
                (Kind::Island, 0.26),
            ]
        } else if temperature > -0.88 {
            &[(Kind::Volcano, 0.1), (Kind::Island, 0.32)]
        } else {
            &[(Kind::Island, 0.25)]
        };
        let mut start = 0.0;
        for &(kind, share) in shares {
            start += share;
            if roll < start {
                return kind;
            }
        }
        Kind::Sunk
    }
}

/// A seamount (`TerrainNoises::seamount_of`).
#[derive(Debug, Clone, Copy)]
pub(super) struct Seamount {
    pub middle: (f64, f64),
    /// The farthest its foot reaches from its middle.
    pub foot: f64,
    /// The turn of its lobes, in radians.
    turn: f64,
    pub kind: Kind,
    /// Its own randomness, which its shape draws from.
    hash: u64,
}

/// 16 bits of `bits` from `shift`, in `[0, 1)`.
fn unit(bits: u64, shift: u32) -> f64 {
    (bits >> shift & 0xffff) as f64 / 65536.0
}

/// The numbers given to the noises of the terrain, so that a cache tells them apart.
static TERRAINS: AtomicU64 = AtomicU64::new(0);

/// A new number for a `TerrainNoises`.
pub(super) fn terrain_number() -> u64 {
    TERRAINS.fetch_add(1, Ordering::Relaxed)
}

/// How many seamounts each thread keeps the temperature of: the columns of a chunk read one or
/// two.
const KEPT_MOUNTS: usize = 8;

thread_local! {
    /// The temperature at the middle of the seamounts read last, by terrain and square.
    static MOUNT_TEMPERATURES: RefCell<[(u64, i32, i32, f64); KEPT_MOUNTS]> =
        const { RefCell::new([(u64::MAX, 0, 0, 0.0); KEPT_MOUNTS]) };
}

impl TerrainNoises {
    /// The seamount of the square of `SEAMOUNT_CELL` blocks `(cx, cz)`, if one rises there.
    /// None in a square an edge of the sheets cuts, nor near the Bounds.
    pub(super) fn seamount_of(&self, cx: i32, cz: i32) -> Option<Seamount> {
        let cell = SEAMOUNT_CELL;
        let hash = splitmix64(
            splitmix64(splitmix64(self.seed as u64 ^ SALT_SEAMOUNTS) ^ cx as u32 as u64)
                ^ cz as u32 as u64,
        );
        if unit(hash, 0) >= SEAMOUNT_CHANCE {
            return None;
        }
        let widest = SEAMOUNT_FOOT * SEAMOUNT_RADIUS.1;
        // `widest` at least from the sides of the square
        let free = f64::from(cell) - 2.0 * widest;
        let middle = (
            f64::from(cx * cell) + widest + free * unit(hash, 16),
            f64::from(cz * cell) + widest + free * unit(hash, 32),
        );
        if let Some(land) = &self.land {
            let square = IVec2::new(cx, cz) * cell;
            let gap = land.corner_gap(middle.0 as f32, middle.1 as f32).0;
            if !land.keeps(square, square + cell - 1) || f64::from(gap) < BOUNDS_SEA.1 + widest {
                return None;
            }
        }
        let more = splitmix64(hash);
        let kind = Kind::of(unit(more, 48), self.mount_temperature(cx, cz, middle));
        let smallest = match kind {
            Kind::Sunk | Kind::Island => SEAMOUNT_RADIUS.0,
            Kind::Volcano | Kind::Atoll | Kind::Archipelago => GREAT_RADIUS,
        };
        Some(Seamount {
            middle,
            foot: SEAMOUNT_FOOT * lerp(smallest, SEAMOUNT_RADIUS.1, unit(more, 0)),
            turn: std::f64::consts::TAU * unit(more, 32),
            kind,
            hash: splitmix64(more),
        })
    }

    /// The temperature of the sea at `middle`, the middle of the seamount of the square
    /// `(cx, cz)`, kept for the next columns.
    fn mount_temperature(&self, cx: i32, cz: i32, middle: (f64, f64)) -> f64 {
        let slot =
            (splitmix64((cx as u32 as u64) << 32 | cz as u32 as u64) % KEPT_MOUNTS as u64) as usize;
        let kept = MOUNT_TEMPERATURES.with(|kept| {
            let (number, x, z, temperature) = kept.borrow()[slot];
            (number == self.number && x == cx && z == cz).then_some(temperature)
        });
        kept.unwrap_or_else(|| {
            let temperature = self.climate(middle.0, middle.1).temperature;
            MOUNT_TEMPERATURES.with(|kept| {
                kept.borrow_mut()[slot] = (self.number, cx, cz, temperature);
            });
            temperature
        })
    }

    /// The ground the seamount over the column `(x, z)`, read at `spot`, gives it, if one
    /// rises there, over the plain at `plain`, `rising` in `[0, 1]` away from the coast (it
    /// stands whole from the outer shelf out): its height, and the part of the sea floor it is.
    pub(super) fn seamount(
        &self,
        (x, z): (i32, i32),
        spot: Spot,
        plain: f64,
        rising: f64,
    ) -> Option<(f64, Seabed)> {
        let cell = SEAMOUNT_CELL;
        let mount = self.seamount_of(x.div_euclid(cell), z.div_euclid(cell))?;
        let (dx, dz) = (
            f64::from(x) + 0.5 - mount.middle.0,
            f64::from(z) + 0.5 - mount.middle.1,
        );
        let distance = (dx * dx + dz * dz).sqrt();
        if distance >= mount.foot {
            return None;
        }
        // from 1 to `SEAMOUNT_FOOT` times the radius
        let lobes =
            1.0 + (SEAMOUNT_FOOT - 1.0) * 0.5 * (1.0 + (2.0 * dz.atan2(dx) + mount.turn).sin());
        let reach = distance * lobes / mount.foot;
        if reach >= 1.0 {
            return None;
        }
        let ragged = || {
            let isles = self.sea.as_ref().map_or(0.0, |sea| sea.isles.get(spot));
            1.0 + ISLES_RAGGED * isles
        };
        let sea = SEA_LEVEL as f64;
        let hash = mount.hash;
        let (height, part) = match mount.kind {
            Kind::Sunk => {
                let rise = lerp(SUNK_RISE.0, SUNK_RISE.1, unit(hash, 0));
                (plain + rise * (1.0 - reach).powf(1.5), Seabed::Seamount)
            }
            Kind::Island => {
                let top = sea + lerp(ISLAND_TOP.0, ISLAND_TOP.1, unit(hash, 0));
                let reach = (reach * ragged()).min(1.0);
                let bell = (1.0 - reach * reach).powi(2);
                (plain + (top - plain) * bell, Seabed::Seamount)
            }
            Kind::Volcano => self.volcano(&mount, distance * lobes.sqrt() * ragged(), plain),
            Kind::Atoll => atoll(&mount, distance * lobes.sqrt() * ragged(), plain, || {
                self.sea.as_ref().map_or(0.0, |sea| sea.isles.get(spot))
            }),
            Kind::Archipelago => archipelago(&mount, (dx, dz), reach, plain, ragged()),
        };
        // the shapes of the great ones, measured their own ways, fade into the plain at the foot
        let fade = smoothstep(1.0, FOOT_FADE, reach);
        Some((plain + rising * fade * (height - plain), part))
    }

    /// The ground of the volcano `mount` at `distance` blocks from its middle, over the plain
    /// at `plain`.
    fn volcano(&self, mount: &Seamount, distance: f64, plain: f64) -> (f64, Seabed) {
        let sea = SEA_LEVEL as f64;
        let hash = mount.hash;
        // within the foot of the seamount, with room for its flanks under the sea
        let radius = lerp(VOLCANO_RADIUS.0, VOLCANO_RADIUS.1, unit(hash, 0)).min(0.6 * mount.foot);
        let top = lerp(VOLCANO_TOP.0, VOLCANO_TOP.1, unit(hash, 16));
        let crater = radius * lerp(CRATER.0, CRATER.1, unit(hash, 32));
        let cone =
            |distance: f64| sea - 2.0 + (top + 2.0) * (1.0 - distance / radius).max(0.0).powf(1.4);
        if distance < crater {
            let rim = cone(crater);
            let depth = lerp(CRATER_DEPTH.0, CRATER_DEPTH.1, unit(hash, 48)).min(rim - sea - 4.0);
            let within = distance / crater;
            let height = rim - depth * (1.0 - within * within);
            let part = if within < LAVA {
                Seabed::Crater
            } else {
                Seabed::Volcano
            };
            return (height, part);
        }
        if distance < radius {
            return (cone(distance), Seabed::Volcano);
        }
        let flank = smoothstep(mount.foot, radius, distance);
        (
            plain + (sea - 2.0 - plain) * flank.powf(0.8),
            Seabed::Volcano,
        )
    }
}

/// The ground of the atoll `mount` at `distance` blocks from its middle, over the plain at
/// `plain`; `motu` reads the noise that lays its islets out.
fn atoll(mount: &Seamount, distance: f64, plain: f64, motu: impl Fn() -> f64) -> (f64, Seabed) {
    let sea = SEA_LEVEL as f64;
    let hash = mount.hash;
    let ring = lerp(ATOLL_RING.0, ATOLL_RING.1, unit(hash, 16)) / 2.0;
    // within the foot, with room for the walls of its reef
    let radius = lerp(ATOLL_RADIUS.0, ATOLL_RADIUS.1, unit(hash, 0)).min(mount.foot - ring - 30.0);
    let across = (distance - radius).abs() / ring;
    if across < 1.0 {
        // the reef awash, an islet of sand where the noise lifts it
        let islet = smoothstep(MOTU_FROM, MOTU_FROM + 0.25, motu()) * (1.0 - across * across);
        let height = lerp(sea - 1.4, sea + 2.3, islet);
        let part = if height >= sea - 0.5 {
            Seabed::Atoll
        } else {
            Seabed::Shelf
        };
        return (height, part);
    }
    if distance < radius {
        let lagoon = lerp(LAGOON_DEPTH.0, LAGOON_DEPTH.1, unit(hash, 32));
        let inner = radius - ring;
        let bowl = smoothstep(inner, inner * 0.55, distance);
        return (
            sea - 1.4 - lagoon * bowl - 0.6 * (1.0 - bowl),
            Seabed::Shelf,
        );
    }
    // the outer wall of the reef, steep under its edge
    let outer = radius + ring;
    let wall = smoothstep(mount.foot, outer, distance);
    (
        plain + (sea - 1.4 - plain) * wall.powf(0.45),
        Seabed::Seamount,
    )
}

/// The ground of the archipelago `mount` at `(dx, dz)` from its middle, `reach` of the way to
/// its foot, over the plain at `plain`; its coasts ragged by `ragged`.
fn archipelago(
    mount: &Seamount,
    (dx, dz): (f64, f64),
    reach: f64,
    plain: f64,
    ragged: f64,
) -> (f64, Seabed) {
    let sea = SEA_LEVEL as f64;
    let bank = sea - BANK_DEPTH;
    let mut height = plain + (bank - plain) * smoothstep(1.0, 0.35, reach);
    let mut part = Seabed::Shelf;
    let count = ISLETS.0 + mount.hash % (ISLETS.1 - ISLETS.0 + 1);
    let mut bits = mount.hash;
    for _ in 0..count {
        bits = splitmix64(bits);
        let angle = std::f64::consts::TAU * unit(bits, 0);
        let out = ISLETS_SPREAD * mount.foot * unit(bits, 16).sqrt();
        let size = unit(bits, 32);
        let radius = lerp(ISLET_RADIUS.0, ISLET_RADIUS.1, size * size);
        let top =
            sea + lerp(ISLET_TOP.0, ISLET_TOP.1, unit(bits, 48)) * (radius / ISLET_RADIUS.1).sqrt();
        // long or round, turned its own way
        bits = splitmix64(bits);
        let stretch = lerp(1.0, ISLET_STRETCH, unit(bits, 0)).sqrt();
        let (sin, cos) = (std::f64::consts::PI * unit(bits, 16)).sin_cos();
        let (ix, iz) = (dx - out * angle.cos(), dz - out * angle.sin());
        let (along, side) = (
            (ix * cos + iz * sin) / stretch,
            (iz * cos - ix * sin) * stretch,
        );
        let within = (along * along + side * side).sqrt() * ragged / radius;
        if within >= 1.6 {
            continue;
        }
        // a dome over the sea, its shores falling to the bank
        let islet = top - (top - bank) * within.powf(1.6).min(1.0) - 6.0 * (within - 1.0).max(0.0);
        if islet > height {
            height = islet;
            part = Seabed::Seamount;
        }
    }
    (height, part)
}
