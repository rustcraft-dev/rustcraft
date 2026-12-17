//! The colours of the land of a round Earth seen from afar, those its blocks have there: its
//! ground as the generation lays it (the grass of the biome, the sand of its shores, the stone
//! and the snow of its heights), the crowns of its trees, and its water by its depth.

use bevy::prelude::*;
use shared::world::{BiomeDef, BiomeId, Biomes, BlockId, Tree, SEA_LEVEL, SNOW_LINE, STONE_LINE};

use super::bake::linear;
use crate::ui::hud::minimap::colors::MinimapColors;
use crate::world::rendering::voxel::{BiomeTint, FaceColor};
use crate::world::vault_look::far_bodies::draw;
use crate::world::MaterialResource;

/// The widest texel a tree is told from the next in, in blocks: the larger ones show their mean.
const TELLS_TREES: f32 = 9.;
/// How wide a crown is, and how many columns it covers, in blocks.
const CROWN: i32 = 5;
const CROWN_COLUMNS: f32 = 26.;
/// How high a crown stands over the ground, and how much higher the highest ones.
const CROWN_HEIGHT: f32 = 5.;
const CROWN_DRAW: f32 = 2.;
/// How wide the patches of a ground are (`PATCH_CELL` of the generation).
const PATCH: i32 = 12;
/// The water from above, in sRGB: shallow, then as deep as `DEEP`, in blocks.
const SHALLOW_WATER: [u8; 3] = [62, 80, 120];
const DEEP_WATER: [u8; 3] = [50, 68, 112];
const DEEP: f32 = 26.;
/// What the water takes of the colour of the sand under it.
const THROUGH_WATER: Vec3 = Vec3::new(0.35, 0.65, 0.9);

/// The colours of a biome, linear.
struct BiomeColours {
    /// Its grounds, each with the sum of the shares of the columns up to it, and their mean.
    grounds: Vec<(f32, Vec3)>,
    ground: Vec3,
    leaves: Vec3,
    /// The share of its land under the crowns of trees.
    cover: f32,
    frozen: bool,
}

/// The colours of the land, linear (`LandColours::paint`).
pub struct LandColours {
    biomes: Vec<BiomeColours>,
    sand: Vec3,
    stone: Vec3,
    snow: Vec3,
    ice: Vec3,
}

/// How a column of the land is painted.
pub struct Painted {
    pub color: Vec3,
    pub shine: f32,
    /// The height of what is seen of it: the ground, the crown of a tree or the sea.
    pub y: f32,
}

impl LandColours {
    /// Those of `biomes`, from the textures of the blocks and the colours the climate gives them.
    pub fn of(
        biomes: &Biomes,
        colours: &MinimapColors,
        resources: &MaterialResource,
        images: &Assets<Image>,
    ) -> Self {
        let looks = resources.blocks.as_ref().map(|blocks| &blocks.looks);
        let colour = |block: BlockId, biome: &BiomeDef| {
            let plain = linear(colours.get(block));
            let face = looks.and_then(|looks| looks.shape(block).faces.first());
            let map = match face.map(|face| face.biome_tint) {
                Some(BiomeTint::Grass) => &resources.grass_colors,
                Some(BiomeTint::Foliage) => &resources.foliage_colors,
                _ => return plain,
            };
            // (`MinimapColors` has it in the one green of what no climate colours)
            let [red, green, blue, _] = FaceColor::Grass.rgba();
            let fixed = Vec3::new(red, green, blue);
            plain / fixed * climate_colour(images.get(map), biome).unwrap_or(fixed)
        };
        Self {
            biomes: (biomes.defs().iter())
                .map(|biome| BiomeColours::of(biome, |block| colour(block, biome)))
                .collect(),
            sand: linear(colours.get(BlockId::Sand)),
            stone: linear(colours.get(BlockId::Stone)),
            snow: linear(colours.get(BlockId::Snow)),
            ice: linear(colours.get(BlockId::Ice)),
        }
    }

    /// The column `column` of `biome`, its ground at the height `surface`, in a texel `wide`
    /// blocks wide: the tree, the patch that stand there, or their mean in a wide one.
    pub fn paint(&self, column: IVec2, surface: i32, biome: BiomeId, wide: f32) -> Painted {
        let biome = &self.biomes[usize::from(biome.0)];
        if surface < SEA_LEVEL {
            return self.water(surface, biome.frozen);
        }
        let bare = if surface <= SEA_LEVEL + 1 && !biome.frozen {
            Some(self.sand)
        } else if surface >= SNOW_LINE {
            Some(self.snow)
        } else if surface >= STONE_LINE {
            Some(self.stone)
        } else {
            None
        };
        let y = surface as f32 + 1.;
        if let Some(color) = bare {
            return Painted {
                color,
                shine: 0.,
                y,
            };
        }
        if wide > TELLS_TREES {
            return Painted {
                color: biome.ground.lerp(biome.leaves, biome.cover),
                shine: 0.,
                y: y + CROWN_HEIGHT * biome.cover,
            };
        }
        let tree = |salt| draw_of(column, CROWN, salt);
        if tree(1) < biome.cover {
            return Painted {
                color: biome.leaves * (0.88 + 0.24 * tree(2)),
                shine: 0.,
                y: y + CROWN_HEIGHT + CROWN_DRAW * tree(3),
            };
        }
        let patch = draw_of(column, PATCH, 4);
        let ground = biome.grounds.iter().find(|(share, _)| patch < *share);
        Painted {
            color: ground.map_or(biome.ground, |(_, color)| *color),
            shine: 0.,
            y,
        }
    }

    fn water(&self, bed: i32, frozen: bool) -> Painted {
        let deep = ((SEA_LEVEL - bed) as f32 / DEEP).min(1.);
        let water = linear(SHALLOW_WATER).lerp(linear(DEEP_WATER), deep);
        let bed = self.sand * THROUGH_WATER;
        let (color, shine) = if frozen {
            (self.ice, 0.2)
        } else {
            (water.lerp(bed, 0.4 * (-3.2 * deep).exp()), 1.)
        };
        Painted {
            color,
            shine,
            y: SEA_LEVEL as f32,
        }
    }
}

impl BiomeColours {
    fn of(biome: &BiomeDef, colour: impl Fn(BlockId) -> Vec3) -> Self {
        let ground = &biome.ground;
        let own = colour(ground.surface);
        let mut shared_out = 0.;
        let mut mean = Vec3::ZERO;
        let mut grounds = Vec::new();
        for patch in &ground.patches {
            let color = colour(patch.surface);
            let share = patch.share.min(1. - shared_out);
            shared_out += share;
            mean += color * share;
            grounds.push((shared_out, color));
        }
        mean += own * (1. - shared_out);
        grounds.push((f32::INFINITY, own));

        let mut trees: Vec<(BlockId, f32)> = (biome.flora.trees.iter())
            .map(|(tree, chance)| (leaves_of(tree), (chance.edge + chance.heart) / 2.))
            .collect();
        if biome.flora.giant_trees {
            trees.push((BlockId::JungleLeaves, 0.05));
        }
        let chance: f32 = trees.iter().map(|(_, chance)| chance).sum();
        let leaves: Vec3 = trees
            .iter()
            .map(|(leaves, chance)| colour(*leaves) * *chance)
            .sum();
        Self {
            grounds,
            ground: mean,
            leaves: leaves / chance.max(1e-6),
            cover: 1. - (-CROWN_COLUMNS * chance).exp(),
            frozen: ground.frozen,
        }
    }
}

/// The block the crown of `tree` is of, as the generation grows it.
fn leaves_of(tree: &Tree) -> BlockId {
    match tree {
        Tree::Oak | Tree::BigOak => BlockId::OakLeaves,
        Tree::Jungle | Tree::Bush | Tree::Mangrove => BlockId::JungleLeaves,
        Tree::Acacia => BlockId::AcaciaLeaves,
        Tree::BounceMushroom => BlockId::BounceMushroomCap,
        Tree::Shape(shape) => shape.leaves,
    }
}

/// The colour of `map` (the grass or the leaves by climate) in `biome`, as `biome_color` in
/// `chunk.wgsl` reads it.
fn climate_colour(map: Option<&Image>, biome: &BiomeDef) -> Option<Vec3> {
    let map = map?;
    let [temperature, downfall] = biome.look.colormap.map(|value| value.clamp(0., 1.));
    let last = (map.size() - 1).as_dvec2();
    let x = (1. - temperature) * last.x;
    let y = (1. - temperature * downfall) * last.y;
    let color = map.get_color_at(x.round() as u32, y.round() as u32).ok()?;
    let color = color.to_linear();
    Some(Vec3::new(color.red, color.green, color.blue))
}

/// A draw from 0 to 1, the same for all the columns of a square of `side` blocks.
fn draw_of(column: IVec2, side: i32, salt: u64) -> f32 {
    let cell = column.div_euclid(IVec2::splat(side));
    draw(
        salt,
        u64::from(cell.x as u32) << 32 | u64::from(cell.y as u32),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Else the far ground would not go on as the blocks end: a beach in the middle of a wood, a
    /// white sea.
    #[test]
    fn the_land_from_afar_has_the_colours_of_the_blocks_laid_there() {
        let biomes = Biomes::classic();
        let colours = MinimapColors::of([
            (BlockId::Grass, [10, 200, 10]),
            (BlockId::Sand, [240, 220, 150]),
            (BlockId::Stone, [120, 120, 120]),
            (BlockId::Snow, [250, 250, 250]),
        ]);
        let land = LandColours::of(
            &biomes,
            &colours,
            &MaterialResource::default(),
            &Assets::default(),
        );
        let of = |block| linear(colours.get(block));
        for (id, biome) in biomes.defs().iter().enumerate() {
            let id = BiomeId(id as u16);
            let at = |surface| land.paint(IVec2::new(70, -300), surface, id, 4.);
            assert_eq!(at(SNOW_LINE).color, of(BlockId::Snow), "{}", biome.key);
            assert_eq!(at(STONE_LINE).color, of(BlockId::Stone), "{}", biome.key);
            if !biome.ground.frozen {
                assert_eq!(at(SEA_LEVEL).color, of(BlockId::Sand), "{}", biome.key);
                assert!(at(SEA_LEVEL - 1).shine > at(SEA_LEVEL).shine);
            }
            // under the sea, what is seen is its surface
            assert_eq!(at(SEA_LEVEL - 30).y, at(SEA_LEVEL - 1).y);
        }
    }
}
