//! The Hanging Orchards: the terraces of a lost garden east of the inverted forest, tended
//! upside down. Nothing of it is built yet.

use contract::{Blocks, Life, Quarter, World};
use rustcraft_modapi::Registry;

/// What the worldgen makes of it.
struct HangingOrchards;

impl Quarter for HangingOrchards {}

/// What the gameplay makes of it.
struct HangingOrchardsLife;

impl Life for HangingOrchardsLife {}

/// The quarter in the generated chunks, its blocks numbered by `blocks`.
pub fn quarter(_blocks: Blocks) -> Box<dyn Quarter> {
    Box::new(HangingOrchards)
}

/// The quarter in the live world, which asks `reg` for what it handles.
pub fn life(_reg: &mut Registry, _world: World) -> Box<dyn Life> {
    Box::new(HangingOrchardsLife)
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_keeps_its_contract() {
        bench::keeps_the_contract("hanging_orchards", super::quarter);
    }
}
