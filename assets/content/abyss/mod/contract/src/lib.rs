//! What a quarter of the Abyss is to the rest of the pack (docs/rfcs/abyss-quarters.md): the
//! volume it may change ([`volumes`]), its blocks in the chunks ([`Quarter`]), what it does in
//! the live world ([`Life`]), and its part of the saved state ([`saved`]). A quarter knows this
//! crate and the modapi; the others, and the shape of the abyss, it does not see.
//!
//! Every position here is in blocks from the centre column of the abyss in x and z, and the
//! world's in y, unless it says otherwise: a quarter is at the same place around the abyss in
//! every world, and only the ground, the wall and its own draws change with the seed.

mod canvas;
mod life;
mod quarter;
pub mod saved;
pub mod volumes;

pub use canvas::Canvas;
pub use common::{Box3, Site};
pub use life::{Life, Lives};
pub use quarter::{Blocks, Quarter, Quarters};
pub use volumes::Volume;

use common::Shape;

/// What a quarter may read of the world it is planned in. It gives only what the worldgen and
/// the gameplay see alike (the gameplay plans the abyss without what only the cells look at,
/// `Shape::for_life`), so that a plan made in one is the plan made in the other.
#[derive(Clone, Copy)]
pub struct World {
    shape: &'static Shape,
    ground: &'static (dyn Fn(i32, i32) -> i32 + Sync),
}

impl World {
    /// The world around the abyss `shape`, whose ground is at the height `ground` gives for a
    /// column of the world.
    pub fn new(shape: &'static Shape, ground: &'static (dyn Fn(i32, i32) -> i32 + Sync)) -> Self {
        Self { shape, ground }
    }

    /// The site of the abyss: its centre column in the world, and the numbers drawn from the
    /// seed that a quarter draws its own from.
    pub fn site(&self) -> Site {
        self.shape.site
    }

    /// The height of the engine's ground in the column `(x, z)`.
    pub fn ground(&self, x: i32, z: i32) -> i32 {
        (self.ground)(self.shape.site.x + x, self.shape.site.z + z)
    }

    /// How far from the centre column the wall of the shaft stands at `y`, toward `angle` (in
    /// radians, from x to z): where a gate opens.
    pub fn wall_radius(&self, y: i32, angle: f32) -> f32 {
        common::wall_radius(self.shape, y, angle)
    }
}

/// Whether the boxes `a` and `b` have a cell in common.
pub fn meet(a: &Box3, b: &Box3) -> bool {
    (0..3).all(|k| a.0[k] <= b.1[k] && b.0[k] <= a.1[k])
}

/// Whether the cell `at` is in the box.
pub fn holds((min, max): &Box3, at: [i32; 3]) -> bool {
    (0..3).all(|k| (min[k]..=max[k]).contains(&at[k]))
}
