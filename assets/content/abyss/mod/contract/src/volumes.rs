//! The volume of each quarter: the boxes it may change, and no other quarter. Only who
//! integrates the quarters edits this table.
//!
//! What bounds them (`tests` checks it):
//! - the abyss itself reaches 308 blocks out of its centre at most: a hall stands beyond it, and
//!   only a gate, which joins it to the shaft or to a cavern, crosses it;
//! - over y -72 the engine's caves, its lava and the lair of the Ember Mother may be anywhere
//!   past 350 blocks from the centre, where the site keeps them away from: nothing goes there;
//! - the sky well holds 1024 blocks across: nothing goes past 500 in x or z.

use common::Box3;

use crate::holds;

/// The boxes of a quarter.
#[derive(Debug)]
pub struct Volume {
    /// The name of the quarter: its crate's, and its folder's.
    pub name: &'static str,
    /// Where it builds: whole rock in every world, but over the ground.
    pub halls: &'static [Box3],
    /// Where it joins the abyss: it crosses what the abyss made there, and carves as little of
    /// it as it can.
    pub gates: &'static [Box3],
}

impl Volume {
    /// The volume of the quarter `name`.
    pub fn of(name: &str) -> &'static Volume {
        VOLUMES
            .iter()
            .find(|volume| volume.name == name)
            .unwrap_or_else(|| panic!("no quarter is named {name}"))
    }

    pub fn boxes(&self) -> impl Iterator<Item = &'static Box3> {
        self.halls.iter().chain(self.gates)
    }

    pub fn holds(&self, at: [i32; 3]) -> bool {
        self.boxes().any(|b| holds(b, at))
    }
}

/// The quarters: what each is meant to be is in docs/rfcs/abyss-quarters.md.
pub const VOLUMES: [Volume; 8] = [
    // north, in the wall of the Rim, from under the lip down into the Veil
    Volume {
        name: "ropeworks",
        halls: &[([-130, -70, -320], [130, 20, -276])],
        gates: &[([-24, -70, -275], [24, 20, -190])],
    },
    // south, from the land down to the Lagoon
    Volume {
        name: "great_winch",
        halls: &[([-36, -250, 312], [36, 40, 348])],
        gates: &[
            ([-36, 41, 312], [36, 120, 348]),
            ([-10, -250, 190], [10, 40, 311]),
        ],
    },
    // east, beside the Green Deep
    Volume {
        name: "glass_organs",
        halls: &[([312, -240, -110], [500, -100, 110])],
        gates: &[([190, -240, -16], [311, -100, 16])],
    },
    // west, beside the Green Deep
    Volume {
        name: "rootwood",
        halls: &[([-500, -250, -130], [-312, -100, 130])],
        gates: &[([-311, -250, -16], [-190, -100, 16])],
    },
    // west, beside the drowned caves
    Volume {
        name: "salamander",
        halls: &[([-500, -390, -130], [-312, -265, 130])],
        gates: &[([-311, -390, -16], [-190, -265, 16])],
    },
    // east, beside the inverted forest
    Volume {
        name: "hanging_orchards",
        halls: &[([312, -770, -150], [500, -420, 150])],
        gates: &[([260, -770, -24], [311, -420, 24])],
    },
    // under the great lake
    Volume {
        name: "molt",
        halls: &[([-290, -1090, -290], [290, -830, 290])],
        gates: &[([-20, -829, -20], [20, -781, 20])],
    },
    // north: a relay at the lip, one over the Lagoon, one in the inverted forest
    Volume {
        name: "waystations",
        halls: &[
            ([-20, -140, -345], [20, -112, -312]),
            ([-20, -445, -345], [20, -412, -312]),
        ],
        gates: &[
            ([-20, 50, -320], [20, 110, -200]),
            ([-8, -140, -311], [8, -112, -190]),
            ([-8, -445, -311], [8, -412, -260]),
        ],
    },
];

#[cfg(test)]
mod tests {
    use common::{column, Cell, Shape, SITES};

    use super::*;
    use crate::meet;

    /// The ground of the sites looked at.
    const GROUND: i32 = 76;

    #[test]
    fn no_two_quarters_share_a_cell() {
        for (n, a) in VOLUMES.iter().enumerate() {
            for b in &VOLUMES[n + 1..] {
                assert_ne!(a.name, b.name);
                for (one, other) in a.boxes().flat_map(|one| b.boxes().map(move |o| (one, o))) {
                    assert!(
                        !meet(one, other),
                        "{} and {}: {one:?} {other:?}",
                        a.name,
                        b.name
                    );
                }
            }
        }
    }

    #[test]
    fn every_volume_stays_where_the_world_leaves_room() {
        for volume in &VOLUMES {
            for (min, max) in volume.boxes() {
                let name = volume.name;
                assert!((0..3).all(|k| min[k] <= max[k]), "{name}: {min:?} {max:?}");
                let far = |k: usize| min[k].abs().max(max[k].abs());
                assert!(far(0) <= 500 && far(2) <= 500, "{name}: {min:?} {max:?}");
                let out = f64::from(far(0)).hypot(f64::from(far(2)));
                assert!(max[1] <= -72 || out <= 350.0, "{name}: {min:?} {max:?}");
            }
        }
    }

    #[test]
    fn the_abyss_leaves_every_hall_whole() {
        // every 4th column of each hall, every cell, on the 6 sites
        std::thread::scope(|scope| {
            for site in SITES {
                scope.spawn(move || {
                    let shape = Shape::new(site, &|_, _| GROUND);
                    for volume in &VOLUMES {
                        for (min, max) in volume.halls {
                            for x in (min[0]..=max[0]).step_by(4) {
                                for z in (min[2]..=max[2]).step_by(4) {
                                    let column = column(&shape, site.x + x, site.z + z, GROUND);
                                    for y in min[1]..=max[1] {
                                        let cell = column.cell(y);
                                        assert_eq!(
                                            cell,
                                            Cell::Keep,
                                            "{}: {site:?} ({x}, {y}, {z})",
                                            volume.name
                                        );
                                    }
                                }
                            }
                        }
                    }
                });
            }
        });
    }
}
