//! The Glass Organs: caverns of glass pipes east of the Green Deep, which the wind plays.
//! Nothing of it is built yet.

use contract::{Blocks, Life, Quarter, World};
use rustcraft_modapi::Registry;

/// What the worldgen makes of it.
struct GlassOrgans;

impl Quarter for GlassOrgans {}

/// What the gameplay makes of it.
struct GlassOrgansLife;

impl Life for GlassOrgansLife {}

/// The quarter in the generated chunks, its blocks numbered by `blocks`.
pub fn quarter(_blocks: Blocks) -> Box<dyn Quarter> {
    Box::new(GlassOrgans)
}

/// The quarter in the live world, which asks `reg` for what it handles.
pub fn life(_reg: &mut Registry, _world: World) -> Box<dyn Life> {
    Box::new(GlassOrgansLife)
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_keeps_its_contract() {
        bench::keeps_the_contract("glass_organs", super::quarter);
    }
}
