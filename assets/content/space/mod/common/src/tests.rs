use super::*;

const SEEDS: [u64; 4] = [0, 7, 42, 0xDEAD_BEEF];

/// The sheets seen from the middle of the cube: not the engine's map, but as whole.
fn lay(ground: &Ground, x: i32, z: i32) -> Place {
    let half = ground.side as f32 / 2.0;
    let (face, at) = ground
        .centres()
        .iter()
        .enumerate()
        .map(|(face, c)| (face, [x - c[0], z - c[1]].map(|c| (c as f32 + 0.5) / half)))
        .find(|(_, at)| at.iter().all(|c| c.abs() <= 1.0))
        .unwrap_or((0, [0.0, 0.0]));
    let [a, b] = at;
    let cube = match face {
        0 => [a, 1.0, b],
        1 => [1.0, -a, b],
        2 => [-1.0, a, b],
        3 => [a, -b, 1.0],
        4 => [a, b, -1.0],
        _ => [-a, -1.0, b],
    };
    let length = hash::dot(cube, cube).sqrt();
    Place {
        way: cube.map(|c| c / length),
        scale: 1.0,
    }
}

/// The materials of the chunk at `chunk`, by the index of the cell.
fn chunk_of(space: &Space, chunk: [i32; 3]) -> Vec<Option<Material>> {
    let mut cells = vec![None; 4096];
    let any = space.fill_chunk(chunk, &mut |index, material| cells[index] = Some(material));
    assert_eq!(any, cells.iter().any(Option::is_some), "{chunk:?}");
    cells
}

/// The chunk that holds the cell `cell`.
fn chunk_at(cell: [i32; 3]) -> [i32; 3] {
    cell.map(|c| c.div_euclid(16))
}

/// The cell of the world of the index `index` of the chunk `chunk`.
fn cell_of(chunk: [i32; 3], index: usize) -> [i32; 3] {
    let local = [index / 256, index / 16 % 16, index % 16].map(|c| c as i32);
    [0, 1, 2].map(|i| chunk[i] * 16 + local[i])
}

/// A planet: its name, its ground in the map, and what a cell of it is made of.
struct Planet<'a> {
    id: &'static str,
    ground: Ground,
    material: Box<dyn Fn([i32; 3]) -> Option<Material> + 'a>,
}

impl Planet<'_> {
    /// The height of the first air over the ground of the column, from over every relief.
    fn top(&self, x: i32, z: i32) -> i32 {
        (self.ground.bottom..self.ground.sea + 120)
            .rev()
            .find(|&y| (self.material)([x, y, z]).is_some())
            .map_or(self.ground.bottom, |y| y + 1)
    }

    /// Columns all over its sheets, clear of the spires of their corners.
    fn columns(&self) -> impl Iterator<Item = [i32; 2]> + '_ {
        let wide = self.ground.side - 6;
        let aside = move |k: i32| k % wide - wide / 2;
        self.ground.centres().into_iter().flat_map(move |centre| {
            (0..60)
                .map(move |k| [aside(k * 53), aside(k * 97)])
                .filter(|at| self.ground.corner_gap(*at) > 20.0)
                .map(move |at| [centre[0] + at[0], centre[1] + at[1]])
        })
    }
}

fn planets(space: &Space) -> [Planet<'_>; 3] {
    [
        Planet {
            id: "pale",
            ground: pale::GROUND,
            material: Box::new(|cell| space.pale.material_at(cell)),
        },
        Planet {
            id: "rouille",
            ground: rouille::GROUND,
            material: Box::new(|cell| space.rouille.material_at(cell)),
        },
        Planet {
            id: "givre",
            ground: givre::GROUND,
            material: Box::new(|cell| space.givre.material_at(cell)),
        },
    ]
}

#[test]
fn the_same_seed_gives_the_same_space_and_another_seed_another() {
    for seed in SEEDS {
        let (one, two) = (Space::new(seed, lay), Space::new(seed, lay));
        for Planet { id, ground, .. } in planets(&one) {
            let chunk = chunk_at([ground.middle[0], ground.sea - 2, ground.middle[1] + 30]);
            assert_eq!(chunk_of(&one, chunk), chunk_of(&two, chunk), "{seed} {id}");
        }
    }
    let worlds = SEEDS.map(|seed| Space::new(seed, lay));
    for Planet { id, ground, .. } in planets(&worlds[0]) {
        let chunk = chunk_at([ground.middle[0], ground.sea - 2, ground.middle[1]]);
        let chunks = worlds.each_ref().map(|space| chunk_of(space, chunk));
        assert!(chunks.windows(2).any(|w| w[0] != w[1]), "{id}");
    }
}

#[test]
fn every_planet_is_whole_ground_over_bedrock_on_its_sheets_and_nothing_between() {
    let space = Space::new(42, lay);
    for planet in planets(&space) {
        let (id, ground) = (planet.id, planet.ground);
        let mut heights = std::collections::BTreeSet::new();
        for [x, z] in planet.columns() {
            let top = planet.top(x, z);
            heights.insert(top);
            assert!(
                (ground.sea - 90..ground.sea + 90).contains(&top),
                "{id}: {top}"
            );
            let last = (planet.material)([x, ground.bottom, z]);
            assert_eq!(last, Some(Material::Bedrock), "{id}");
        }
        assert!(heights.len() > 6, "{id}: {heights:?}");
        for centre in ground.centres() {
            // between two sheets, and under them
            for cell in [
                [centre[0] + ground.side / 2 + 40, ground.sea - 8, centre[1]],
                [centre[0], ground.bottom - 1, centre[1]],
            ] {
                let cells = chunk_of(&space, chunk_at(cell));
                assert!(cells.iter().all(Option::is_none), "{id}: {cell:?}");
            }
        }
    }
}

#[test]
fn the_relief_of_the_far_planets_stays_within_the_engines() {
    // the engine flies ships over a planet without waiting for the chunks past its relief
    for seed in SEEDS {
        let space = Space::new(seed, lay);
        for planet in planets(&space).iter().filter(|planet| planet.id != "pale") {
            let over = planet.ground.sea + ground::RELIEF - 1;
            let mut columns = planet.columns();
            let high = columns.find(|[x, z]| (planet.material)([*x, over, *z]).is_some());
            assert_eq!(high, None, "{seed} {}", planet.id);
        }
    }
}

#[test]
fn the_ground_of_the_far_planets_is_their_own() {
    let space = Space::new(42, lay);
    let skins = [
        ("rouille", vec![Material::RustDust]),
        ("givre", vec![Material::Snow, Material::FrostIce]),
    ];
    for (id, skin) in skins {
        let planets = planets(&space);
        let planet = planets.iter().find(|planet| planet.id == id).unwrap();
        let (mut own, mut columns) = (0, 0);
        for [x, z] in planet.columns() {
            let found = (planet.material)([x, planet.top(x, z) - 1, z]);
            columns += 1;
            own += usize::from(found.is_some_and(|found| skin.contains(&found)));
        }
        assert!(2 * own > columns, "{id}: {own} of {columns}");
    }
}

#[test]
fn no_asteroid_leaves_the_ring_and_there_are_many() {
    for seed in SEEDS {
        let (low, high) = belt_box();
        let mut seen = 0;
        // a slice of the ring over the spawn, and one beside the Earth
        for (cx, cy) in [(-8..8, 290..312), (76..94, 210..226)] {
            for x in cx {
                for y in cy.clone() {
                    for z in low[2].div_euclid(CELL)..=high[2].div_euclid(CELL) {
                        let Some(asteroid) = asteroid_in(seed, [x, y, z]) else {
                            continue;
                        };
                        seen += 1;
                        let (a, b) = asteroid.cell_box();
                        for corner in [a, b, [a[0], b[1], a[2]], [b[0], a[1], b[2]]] {
                            let from = [0, 1, 2].map(|i| (corner[i] - EARTH[i]) as f32);
                            let out = (from[0] * from[0] + from[1] * from[1]).sqrt();
                            assert!((BELT_INNER..=BELT_OUTER).contains(&out), "{seed}: {out}");
                            assert!(from[2].abs() <= BELT_HALF_WIDTH, "{seed}: {from:?}");
                        }
                    }
                }
            }
        }
        assert!(seen > 0, "{seed}: an empty ring");
    }
}

#[test]
fn a_chunk_with_an_asteroid_is_filled_and_the_world_never_is() {
    let space = Space::new(42, lay);
    let asteroid = (290..312)
        .find_map(|y| asteroid_in(space.seed, [0, y, 0]))
        .or_else(|| (290..312).find_map(|y| asteroid_in(space.seed, [1, y, 1])))
        .expect("an asteroid over the spawn");
    let cells = chunk_of(&space, chunk_at(asteroid.centre));
    assert!(cells.iter().any(Option::is_some), "{asteroid:?}");
    for (low, _) in space.regions() {
        assert!(low[1] > CEILING, "{low:?} reaches the world");
    }
    for column in [[0, 0], [576, 100], [-40_000, 12_345]] {
        for y in (-128..CEILING).step_by(16) {
            let chunk = chunk_at([column[0], y, column[1]]);
            assert!(chunk_of(&space, chunk).iter().all(Option::is_none));
        }
    }
}

#[test]
fn the_chunks_of_a_planet_agree_with_its_cells() {
    let space = Space::new(7, lay);
    for planet in planets(&space) {
        let ground = planet.ground;
        for centre in ground.centres() {
            for (a, b) in [(0, 0), (150, -150), (-159, 64)] {
                for y in [ground.sea - 8, ground.sea + 8, ground.bottom] {
                    let chunk = chunk_at([centre[0] + a, y, centre[1] + b]);
                    let cells = chunk_of(&space, chunk);
                    for (index, material) in cells.into_iter().enumerate().step_by(7) {
                        let cell = cell_of(chunk, index);
                        assert_eq!(material, (planet.material)(cell), "{} {cell:?}", planet.id);
                    }
                }
            }
        }
    }
}

#[test]
fn the_ground_of_a_planet_goes_on_over_the_edges_of_its_sheets() {
    for seed in SEEDS {
        let space = Space::new(seed, lay);
        for planet in planets(&space) {
            let ground = planet.ground;
            let (half, [x, z]) = (ground.side / 2, ground.middle);
            // the steps over the edge between the first sheet and the one east of it, whose x goes
            // down as the land goes on, and those between two columns of the first
            let (mut over, mut within) = (0, 0);
            for along in (-half + 40..half - 40).step_by(3) {
                let top = |x| planet.top(x, z + along);
                let last = top(x + half - 1);
                over += (last - top(x + ground.pitch - half)).abs();
                within += (last - top(x + half - 2)).abs();
            }
            assert!(
                over <= 3 * within + 10,
                "{seed} {}: {over} for {within}",
                planet.id
            );
        }
    }
}

#[test]
fn a_spire_stands_on_each_corner_of_every_planet() {
    let space = Space::new(42, lay);
    for planet in planets(&space) {
        let half = planet.ground.side / 2;
        for [x, z] in planet.ground.centres() {
            for (a, b) in [
                (-half, -half),
                (half - 1, -half),
                (-half, half - 1),
                (half - 1, half - 1),
            ] {
                for y in planet.ground.sea..planet.ground.sea + 40 {
                    assert!(
                        (planet.material)([x + a, y, z + b]).is_some(),
                        "{}",
                        planet.id
                    );
                }
            }
        }
    }
}

#[test]
fn every_crystal_faces_a_block_that_holds_it() {
    for seed in SEEDS {
        let pale = Pale::new(seed, lay);
        let crystals: Vec<_> = pale.crystals().collect();
        assert!(!crystals.is_empty(), "{seed}: crystals in the crater walls");
        for (off, way) in crystals {
            assert_eq!(pale.material_at(off), Some(Material::Crystal(way)));
            let step = way.step();
            let holder = [0, 1, 2].map(|i| off[i] + step[i]);
            assert!(
                matches!(pale.material_at(holder), Some(m) if !matches!(m, Material::Crystal(_))),
                "{seed}: the crystal at {off:?} faces {way:?} and nothing"
            );
        }
    }
}
