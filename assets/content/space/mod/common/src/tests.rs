use super::*;

const SEEDS: [u64; 4] = [0, 7, 42, 0xDEAD_BEEF];

/// The sheets seen from the middle of the cube: not the engine's map, but as whole.
fn lay(x: i32, z: i32) -> pale::Place {
    let ground = pale::GROUND;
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
    pale::Place {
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

fn balls(space: &Space) -> [(&'static str, Ball); 2] {
    [
        ("rouille", space.rouille.ball),
        ("givre", space.givre.ball),
    ]
}

/// Ways all around a ball, the six of the axes first.
fn ways() -> Vec<[f32; 3]> {
    let mut ways = vec![
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
    ];
    ways.extend((0..60).map(|k| hash::way(9, 9, [k, 0])));
    ways
}

/// The materials met from over `ball` down toward its middle along `way`, the air first.
fn bore(space: &Space, ball: Ball, way: [f32; 3]) -> Vec<Option<Material>> {
    let mut chunks = std::collections::BTreeMap::new();
    (0..60)
        .map(|down| {
            let far = ball.radius + RELIEF - down as f32;
            let cell = [0, 1, 2].map(|i| ball.centre[i] + (way[i] * far).round() as i32);
            let chunk = chunk_at(cell);
            let cells = chunks
                .entry(chunk)
                .or_insert_with(|| chunk_of(space, chunk));
            let local = cell.map(|c| c.rem_euclid(16) as usize);
            cells[cell_index(local[0], local[1], local[2])]
        })
        .collect()
}

#[test]
fn the_same_seed_gives_the_same_space_and_another_seed_another() {
    for seed in SEEDS {
        let (one, two) = (Space::new(seed, lay), Space::new(seed, lay));
        for (id, ball) in balls(&one) {
            let top = [
                ball.centre[0],
                ball.centre[1] + ball.radius as i32 - 2,
                ball.centre[2] + 30,
            ];
            let chunk = chunk_at(top);
            assert_eq!(chunk_of(&one, chunk), chunk_of(&two, chunk), "{seed} {id}");
        }
    }
    let ground = [0, pale::GROUND.sea.div_euclid(16) - 1, 0];
    let chunks = SEEDS.map(|seed| chunk_of(&Space::new(seed, lay), ground));
    assert!(chunks.windows(2).any(|w| w[0] != w[1]));
}

#[test]
fn every_planet_is_a_ball_with_solid_ground_all_around() {
    let space = Space::new(42, lay);
    for (id, ball) in balls(&space) {
        for way in ways() {
            let bored = bore(&space, ball, way);
            assert_eq!(
                bored[0], None,
                "{id}: nothing over its relief toward {way:?}"
            );
            let ground = bored.iter().position(Option::is_some);
            let height = RELIEF - ground.unwrap_or_else(|| panic!("{id}: no ground")) as f32;
            assert!(height > -(ball::CORE), "{id}: {height} toward {way:?}");
            assert!(bored.last().unwrap().is_some(), "{id}: a hollow heart");
        }
    }
}

#[test]
fn the_relief_of_every_planet_stays_within_the_engines() {
    // the engine flies ships over a planet without waiting for the chunks past its relief: the
    // outermost shell must be empty, all around
    for seed in [7, 42] {
        let space = Space::new(seed, lay);
        for (id, ball) in balls(&space) {
            for k in 0..400 {
                let way = hash::way(3, 5, [k, 0]);
                let far = ball.radius + RELIEF - 0.6;
                let off = way.map(|c| (c * far).round() as i32);
                let material = match id {
                    "rouille" => space.rouille.material(Spot::at(off)),
                    _ => space.givre.material_at(off),
                };
                assert_eq!(material, None, "{seed} {id}: {off:?}");
            }
        }
    }
}

#[test]
fn the_ground_of_each_planet_is_its_own_and_varies() {
    let space = Space::new(42, lay);
    let skins = [
        vec![Material::RustDust],
        vec![Material::Snow, Material::FrostIce],
    ];
    for ((id, ball), skin) in balls(&space).into_iter().zip(skins) {
        let mut heights = std::collections::BTreeSet::new();
        let (mut own, mut bores) = (0, 0);
        for way in ways() {
            let bored = bore(&space, ball, way);
            let ground = bored.iter().position(Option::is_some).expect("ground");
            heights.insert(ground);
            bores += 1;
            own += usize::from(skin.contains(&bored[ground].unwrap()));
        }
        assert!(2 * own > bores, "{id}: {own} of {bores}");
        assert!(heights.len() > 3, "{id}: as flat as a ball: {heights:?}");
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

/// The height of the first air over the ground of the column, from over every relief.
fn ground_of(pale: &Pale, x: i32, z: i32) -> i32 {
    (pale::GROUND.bottom..pale::GROUND.sea + 120)
        .rev()
        .find(|&y| pale.material_at([x, y, z]).is_some())
        .map_or(pale::GROUND.bottom, |y| y + 1)
}

#[test]
fn the_pale_is_whole_ground_over_bedrock_on_its_sheets_and_nothing_between() {
    let space = Space::new(42, lay);
    let pale = &space.pale;
    let mut heights = std::collections::BTreeSet::new();
    for centre in pale::GROUND.centres() {
        for k in 0..60 {
            let [x, z] = [centre[0] - 157 + (k * 53) % 314, centre[1] - 157 + (k * 97) % 314];
            let top = ground_of(pale, x, z);
            heights.insert(top);
            assert!((pale::GROUND.sea - 90..pale::GROUND.sea + 90).contains(&top), "{top}");
            for y in pale::GROUND.bottom..top - 1 {
                assert!(pale.material_at([x, y, z]).is_some(), "hollow at {x} {y} {z}");
            }
            let last = pale.material_at([x, pale::GROUND.bottom, z]);
            assert_eq!(last, Some(Material::Bedrock));
        }
        let between = [centre[0] + 200, pale::GROUND.sea - 8, centre[1]];
        assert!(chunk_of(&space, chunk_at(between)).iter().all(Option::is_none));
    }
    assert!(heights.len() > 6, "{heights:?}");
}

#[test]
fn the_chunks_of_the_pale_agree_with_its_cells() {
    let space = Space::new(7, lay);
    for (x, z) in [(0, 0), (150, -150), (576, 64), (-500, 130), (600, 570)] {
        for y in [pale::GROUND.sea - 8, pale::GROUND.sea + 8, pale::GROUND.bottom] {
            let chunk = chunk_at([x, y, z]);
            for (index, material) in chunk_of(&space, chunk).into_iter().enumerate().step_by(7) {
                let cell = cell_of(chunk, index);
                assert_eq!(material, space.pale.material_at(cell), "{cell:?}");
            }
        }
    }
}

#[test]
fn the_ground_of_the_pale_goes_on_over_the_edges_of_its_sheets() {
    // the first sheet and the one east of it, whose x goes down as the land goes on
    let half = pale::GROUND.side / 2;
    for seed in SEEDS {
        let pale = Pale::new(seed, lay);
        for z in (-120..120).step_by(5) {
            let here = ground_of(&pale, half - 1, z);
            let there = ground_of(&pale, pale::GROUND.pitch - half, z);
            assert!((here - there).abs() <= 3, "{seed} at {z}: {here} then {there}");
        }
    }
}

#[test]
fn a_spire_stands_on_each_corner_of_the_pale() {
    let pale = Pale::new(42, lay);
    let half = pale::GROUND.side / 2;
    for [x, z] in pale::GROUND.centres() {
        for (a, b) in [(-half, -half), (half - 1, -half), (-half, half - 1), (half - 1, half - 1)] {
            for y in pale::GROUND.sea..pale::GROUND.sea + 40 {
                assert!(pale.material_at([x + a, y, z + b]).is_some());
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
