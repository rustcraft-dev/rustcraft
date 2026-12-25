//! The advanced route of The Skyway (`Route::Advanced`, `docs/rfcs/skyway.md`): thirteen
//! sections, one module each, laid for good in a lane of their own north of the classic course,
//! twelve checkpoints and the gold finish. Each section is a **stage** ([`STAGES`]) that lends its
//! own gear, locked in the accessory slots as the classic course's kit, and asks for the moves of
//! that gear: the body, then one accessory after the other, the last ones mixing them.
//!
//! The modules are built as the classic ones (`modules::Build`), each a saved map of the pack
//! (`maps/adv-<nn>-<name>.ron`, written by the tests under `UPDATE_MAPS=1`), each with its
//! reference run (`runs/adv-<nn>-<name>.ron`), which names the stage's loadout and the pieces it
//! cannot do without (`crates/server/tests/skyway_runs.rs` replays it without each of them and expects
//! a fall). An expert line in purple is there when the stage has a shortcut worth it.

use super::modules::{Build, Module, Walk, LAMP, MID, RING, SCRATCH, WIDTH};
use crate::GLASS;

/// A section of the advanced route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stage {
    /// Its name, in its module's map (`adv-<nn>-<name>`) and in the keys of its texts
    /// (`skyway.section.adv.<name>`, `skyway.gear.adv.<name>`).
    pub name: &'static str,
    /// The block of its normal line.
    pub colour: &'static str,
    /// What a runner is lent from its start to its checkpoint, by the names of the content: the
    /// active, the back, then the passives (four at most).
    pub loadout: &'static [&'static str],
    /// The pieces of the loadout its line cannot be run without.
    pub needs: &'static [&'static str],
}

mod couronne;
mod crochets;
mod envol;
mod fusees;
mod haies;
mod lumiere;
mod paroi;
mod plongee;
mod rafales;
mod ressorts;
mod ruee;
mod soufflet;
mod tyroliennes;

/// The accessories of the body, worn on every stage but those that lend a passive in place of
/// one of them.
const GLOVES: &str = "grip_gloves";
const GREAVES: &str = "slide_greaves";
const CRAMPONS: &str = "crampon_soles";
const KNEES: &str = "knee_pads";

/// The stages, in the order of the route.
pub const STAGES: [Stage; 13] = [
    Stage {
        name: "haies",
        colour: "lime_wool",
        loadout: haies::LOADOUT,
        needs: haies::NEEDS,
    },
    Stage {
        name: "ressorts",
        colour: "yellow_wool",
        loadout: ressorts::LOADOUT,
        needs: ressorts::NEEDS,
    },
    Stage {
        name: "rafales",
        colour: "cyan_wool",
        loadout: rafales::LOADOUT,
        needs: rafales::NEEDS,
    },
    Stage {
        name: "ruee",
        colour: "orange_wool",
        loadout: ruee::LOADOUT,
        needs: ruee::NEEDS,
    },
    Stage {
        name: "crochets",
        colour: "red_wool",
        loadout: crochets::LOADOUT,
        needs: crochets::NEEDS,
    },
    Stage {
        name: "paroi",
        colour: "white_wool",
        loadout: paroi::LOADOUT,
        needs: paroi::NEEDS,
    },
    Stage {
        name: "fusees",
        colour: "pink_wool",
        loadout: fusees::LOADOUT,
        needs: fusees::NEEDS,
    },
    Stage {
        name: "soufflet",
        colour: "light_gray_wool",
        loadout: soufflet::LOADOUT,
        needs: soufflet::NEEDS,
    },
    Stage {
        name: "plongee",
        colour: "blue_wool",
        loadout: plongee::LOADOUT,
        needs: plongee::NEEDS,
    },
    Stage {
        name: "lumiere",
        colour: "gray_wool",
        loadout: lumiere::LOADOUT,
        needs: lumiere::NEEDS,
    },
    Stage {
        name: "tyroliennes",
        colour: "brown_wool",
        loadout: tyroliennes::LOADOUT,
        needs: tyroliennes::NEEDS,
    },
    Stage {
        name: "envol",
        colour: "magenta_wool",
        loadout: envol::LOADOUT,
        needs: envol::NEEDS,
    },
    Stage {
        name: "couronne",
        colour: "green_wool",
        loadout: couronne::LOADOUT,
        needs: couronne::NEEDS,
    },
];

/// The module of `stage`.
pub fn build(stage: usize) -> Module {
    let build: fn() -> Module = match STAGES[stage].name {
        "haies" => haies::build,
        "ressorts" => ressorts::build,
        "rafales" => rafales::build,
        "ruee" => ruee::build,
        "crochets" => crochets::build,
        "paroi" => paroi::build,
        "fusees" => fusees::build,
        "soufflet" => soufflet::build,
        "plongee" => plongee::build,
        "lumiere" => lumiere::build,
        "tyroliennes" => tyroliennes::build,
        "envol" => envol::build,
        _ => couronne::build,
    };
    build()
}

/// The index of the stage `name` in [`STAGES`].
fn index_of(name: &str) -> usize {
    STAGES
        .iter()
        .position(|stage| stage.name == name)
        .expect("a stage of the route")
}

/// The name of the saved map of `stage`: `adv-01-haies` for the first.
pub fn module_name(stage: usize) -> String {
    format!("adv-{:02}-{}", stage + 1, STAGES[stage].name)
}

/// The stage after the checkpoint `index`: the last one from the finish on.
fn stage_of(index: usize) -> &'static Stage {
    &STAGES[index.min(STAGES.len() - 1)]
}

/// What a runner whose last checkpoint is `checkpoint` is lent: its stage's loadout.
pub fn loadout(checkpoint: usize) -> Vec<&'static str> {
    stage_of(checkpoint).loadout.to_vec()
}

/// The key of the title of the section after the checkpoint `index`.
pub fn section_key(index: usize) -> String {
    format!("skyway.section.adv.{}", stage_of(index).name)
}

/// The key of the line under that title.
pub fn gear_key(index: usize) -> String {
    format!("skyway.gear.adv.{}", stage_of(index).name)
}

/// The reference times of the advanced route, in ms: along the normal lines, and along the best
/// line of each module, its expert line where it has one.
pub fn reference_ms() -> [u64; 2] {
    let mut inputs = [super::transition_inputs_of(STAGES.len()); 2];
    for run in super::ADVANCED_REFERENCES.iter().take(STAGES.len()) {
        inputs[0] += run.normal;
        inputs[1] += run.expert.min(run.normal);
    }
    inputs.map(|n| u64::from(n) * super::RUN_TICK_MS)
}

/// The builder of the stage `name`, in its colour, its runner coming in at `level`, the last
/// stage ending on the gold finish; `solid`, its floors filled down to the bottom.
fn start(name: &str, level: i32, solid: bool) -> Build {
    start_sized(name, SCRATCH, level, solid)
}

/// The same on a scratch map of `size`, for a stage longer or higher than the scratch map.
fn start_sized(name: &str, size: [i32; 3], level: i32, solid: bool) -> Build {
    let stage = index_of(name);
    Build::sized(
        size,
        STAGES[stage].colour,
        stage + 1 == STAGES.len(),
        level,
        solid,
    )
}

/// An islet of the stage's colour from column `xs[0]` to `xs[1]` at `level` across `rows`.
fn islet(build: &mut Build, xs: [i32; 2], level: i32, rows: [i32; 2]) {
    build.floor(build.colour, xs, level, rows);
}

/// Lanterns on the outer rows of the column `x` of the line's floor: an edge to jump off.
fn lamps(build: &mut Build, walk: &Walk, x: i32) {
    for z in walk.rows {
        build.map.set([x, walk.level + 1, z], Some(LAMP));
    }
}

/// A post of the line's block on each side of `rows` at the column `x`, a lantern on it: where
/// a flight lands.
fn posts(build: &mut Build, walk: &Walk, x: i32, rows: [i32; 2]) {
    for z in [rows[0] - 1, rows[1] + 1] {
        build.floor(walk.block, [x, x], walk.level, [z, z]);
        build.map.set([x, walk.level + 1, z], Some(LAMP));
    }
}

/// A wall `height` blocks high, a column thick across the line's rows: the next run is on its
/// top.
fn wall(build: &mut Build, walk: &mut Walk, height: i32) {
    build.map.fill(
        [walk.x, walk.level + 1, walk.rows[0]],
        [walk.x, walk.level + height, walk.rows[1]],
        walk.block,
    );
    walk.level += height;
}

/// A screen of glass `height` blocks high between the lines, from the column `from` to the
/// column `to`.
fn screen(build: &mut Build, from: i32, to: i32, height: i32) {
    let z = MID + 2;
    for x in from..to {
        for y in 0..height {
            if build.map.get([x, y, z]).is_none() {
                build.map.set([x, y, z], Some(GLASS));
            }
        }
    }
}

/// A gate: a wall of the stage's colour across the whole course in the column of `centre`, a
/// window five blocks square through it round `centre`, framed in ember: a glider flies
/// through it.
fn gate(build: &mut Build, centre: [i32; 3]) {
    let [x, y, z] = centre;
    build
        .map
        .fill([x, y - 6, 0], [x, y + 8, WIDTH - 1], build.colour);
    for dy in -3..=3i32 {
        for dz in -3..=3i32 {
            let block = (dy.abs() == 3 || dz.abs() == 3).then_some(RING);
            build.map.set([x, y + dy, z + dz], block);
        }
    }
}
