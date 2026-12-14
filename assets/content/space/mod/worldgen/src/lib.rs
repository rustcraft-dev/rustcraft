//! Space's worldgen, as the pack's `worldgen.wasm`: declares the vault and the solar system, and
//! lays the planets and the asteroids of `common` into the chunks of its regions.

use common::{givre, pale, rouille, Ground, Material, Place, Space, Way as CommonWay};
use rustcraft_modapi::prelude::*;

/// The blocks space is made of.
struct Palette {
    regolith: BlockId,
    anorthosite: BlockId,
    rust_dust: BlockId,
    rust_rock: BlockId,
    orange_clay: BlockId,
    red_clay: BlockId,
    brown_clay: BlockId,
    snow: BlockId,
    ice: BlockId,
    frost_ice: BlockId,
    frost_crystal: BlockId,
    crystal: BlockId,
    meteoric_iron: BlockId,
    iron_ore: BlockId,
    copper_ore: BlockId,
    gold_ore: BlockId,
    diamond_ore: BlockId,
    stone: BlockId,
    bedrock: BlockId,
    dark_rock: BlockId,
}

impl Palette {
    fn of(&self, material: Material) -> BlockId {
        match material {
            Material::Regolith => self.regolith,
            Material::Anorthosite => self.anorthosite,
            Material::RustDust => self.rust_dust,
            Material::RustRock => self.rust_rock,
            Material::OrangeClay => self.orange_clay,
            Material::RedClay => self.red_clay,
            Material::BrownClay => self.brown_clay,
            Material::Snow => self.snow,
            Material::Ice => self.ice,
            Material::FrostIce => self.frost_ice,
            Material::FrostCrystal => self.frost_crystal,
            Material::Crystal(_) => self.crystal,
            Material::MeteoricIron => self.meteoric_iron,
            Material::IronOre => self.iron_ore,
            Material::CopperOre => self.copper_ore,
            Material::GoldOre => self.gold_ore,
            Material::DiamondOre => self.diamond_ore,
            Material::Stone => self.stone,
            Material::Bedrock => self.bedrock,
            Material::DarkRock => self.dark_rock,
        }
    }
}

struct SpaceGen {
    space: Space,
    palette: Palette,
}

/// The mod API's way of `way`.
fn way(way: CommonWay) -> Way {
    match way {
        CommonWay::Down => Way::Down,
        CommonWay::Up => Way::Up,
        CommonWay::North => Way::North,
        CommonWay::South => Way::South,
        CommonWay::East => Way::East,
        CommonWay::West => Way::West,
    }
}

/// The ground of a planet, in the mod API's terms.
fn sheets(ground: &Ground) -> Sheets {
    Sheets {
        side: ground.side,
        pitch: ground.pitch,
        middle_x: ground.middle[0],
        middle_z: ground.middle[1],
        sea: ground.sea,
        bottom: ground.bottom,
        top: ground.top,
        corner: ground.corner,
    }
}

/// Where the column `(x, z)` of `ground` is on its ball.
fn lay(ground: &Ground, x: i32, z: i32) -> Place {
    let place = terrain::place_on_ball(sheets(ground), x, z);
    Place {
        way: [place.way.x, place.way.y, place.way.z],
        scale: place.scale,
    }
}

fn pos([x, y, z]: [i32; 3]) -> BlockPos {
    BlockPos { x, y, z }
}

impl Worldgen for SpaceGen {
    fn init() -> (Self, Vec<Region>) {
        let space = Space::new(terrain::seed(), lay);
        let regions = space
            .regions()
            .into_iter()
            .map(|(min, max)| Region {
                min: pos(min),
                max: pos(max),
            })
            .collect();
        let palette = Palette {
            regolith: block("space_regolith"),
            anorthosite: block("space_anorthosite"),
            rust_dust: block("space_rust_dust"),
            rust_rock: block("space_rust_rock"),
            orange_clay: block("orange_terracotta"),
            red_clay: block("red_terracotta"),
            brown_clay: block("brown_terracotta"),
            snow: block("snow"),
            ice: block("ice"),
            frost_ice: block("space_frost_ice"),
            frost_crystal: block("space_frost_crystal"),
            crystal: block("gravity_crystal"),
            meteoric_iron: block("meteoric_iron_ore"),
            iron_ore: block("iron_ore"),
            copper_ore: block("copper_ore"),
            gold_ore: block("gold_ore"),
            diamond_ore: block("diamond_ore"),
            stone: block("stone"),
            bedrock: block("bedrock"),
            dark_rock: block("gloomrock"),
        };
        (SpaceGen { space, palette }, regions)
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        let mut changed = false;
        let mut facings = Vec::new();
        let palette = &self.palette;
        self.space
            .fill_chunk([chunk.x, chunk.y, chunk.z], &mut |index, material| {
                let id = palette.of(material);
                if cells[index] != id {
                    cells[index] = id;
                    changed = true;
                }
                if let Material::Crystal(facing) = material {
                    facings.push((index, way(facing)));
                }
            });
        for (index, facing) in facings {
            cells.set_facing(index, facing);
        }
        changed
    }

    fn vault(&self) -> Option<Vault> {
        Some(Vault {
            fade_bottom: common::FADE_BOTTOM,
            void_bottom: common::VOID_BOTTOM,
        })
    }

    fn solar(&self) -> Option<Solar> {
        let palette = &self.palette;
        let planet = |id: &str, ground: &Ground, radius: f32, strength: f32, orbit: Orbit| Planet {
            id: id.to_string(),
            home: pos([ground.middle[0], ground.sea, ground.middle[1]]),
            radius,
            strength,
            orbit,
            air: 0.0,
            ground: palette.regolith,
            patches: palette.dark_rock,
            poles: palette.regolith,
            terrain: TerrainLook::Craters,
            sheets: Some(sheets(ground)),
            was: None,
            around_sun: false,
            spin: orbit.period,
        };
        let moon = Planet {
            was: Some(OldBall {
                centre: pos(pale::old_centre(terrain::seed())),
                radius: pale::OLD_RADIUS,
                made_of: vec![
                    palette.regolith,
                    palette.anorthosite,
                    palette.dark_rock,
                    palette.ice,
                    palette.meteoric_iron,
                    palette.crystal,
                ],
            }),
            ..planet("pale", &pale::GROUND, pale::RADIUS, pale::STRENGTH, MOON)
        };
        let rouille = Planet {
            air: rouille::AIR,
            ground: palette.rust_dust,
            patches: palette.rust_rock,
            poles: palette.snow,
            terrain: TerrainLook::Dunes,
            around_sun: true,
            spin: ROUILLE_SPIN,
            ..planet(
                "rouille",
                &rouille::GROUND,
                rouille::RADIUS,
                rouille::STRENGTH,
                ROUILLE,
            )
        };
        let givre = Planet {
            ground: palette.snow,
            patches: palette.frost_ice,
            poles: palette.frost_ice,
            terrain: TerrainLook::Cracks,
            around_sun: true,
            spin: GIVRE_SPIN,
            ..planet(
                "givre",
                &givre::GROUND,
                givre::RADIUS,
                givre::STRENGTH,
                GIVRE,
            )
        };
        Some(Solar {
            earth: common::EARTH_RADIUS,
            sky: common::FADE_BOTTOM,
            ceiling: common::CEILING,
            centre: vec3(common::EARTH.map(|c| c as f32)),
            edge: common::EDGE,
            space_floor: common::SPACE_FLOOR,
            planets: vec![moon, rouille, givre],
            belt: Some(Belt {
                inner: common::BELT_INNER,
                outer: common::BELT_OUTER,
                half_width: common::BELT_HALF_WIDTH,
                axis: vec3([0.0, 0.0, 1.0]),
            }),
            sun: Some(Sun {
                radius: common::SUN_RADIUS,
                centre: vec3(common::SUN.map(|c| c as f32)),
                edge: common::SUN_EDGE,
                floor: common::SUN_FLOOR,
                earth: EARTH,
                bubble: common::BUBBLE,
            }),
        })
    }
}

const fn vec3([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3 { x, y, z }
}

/// The Earth's orbit: a year of 12 days. The way up of the map is across it, so that it goes
/// level through the space of the sun, which is far wider than it is high.
const EARTH: Orbit = Orbit {
    radius: 20_000.0,
    axis: UP,
    period: 12 * DAY,
    phase: 0.0,
};
/// The moon's orbit: in the plane of the Earth's, so that it goes before the sun at each new moon,
/// full on the first day, then every 8 days as the sun sees it, as the nights always had it. It
/// always shows the same side.
const MOON: Orbit = Orbit {
    radius: 5200.0,
    axis: UP,
    period: DAY * 24 / 5,
    phase: 0.0,
};
/// The planets' orbits lean a little, each its own way, and their years are those of their
/// distances (the third law of Kepler, the Earth's for measure). On their ground a day is one of
/// the world's on Rouille and one and a half on Givre.
const ROUILLE: Orbit = Orbit {
    radius: 12_000.0,
    axis: vec3([0.0523, 0.99756, 0.0453]),
    period: 133_850,
    phase: 0.93,
};
const GIVRE: Orbit = Orbit {
    radius: 29_500.0,
    axis: vec3([-0.0349, 0.99864, 0.0388]),
    period: 515_900,
    phase: 0.12,
};
const ROUILLE_SPIN: i64 = turn_of(DAY, ROUILLE.period);
const GIVRE_SPIN: i64 = turn_of(DAY * 3 / 2, GIVRE.period);

/// The ticks a planet turns in among the stars for its days to be `day`, its year being `year`.
const fn turn_of(day: i64, year: i64) -> i64 {
    day * year / (day + year)
}

const UP: Vec3 = vec3([0.0, 1.0, 0.0]);
/// The ticks of a day of the world.
const DAY: i64 = 24_000;

rustcraft_modapi::worldgen!(SpaceGen);
