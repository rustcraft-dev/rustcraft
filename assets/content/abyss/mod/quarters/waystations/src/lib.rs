//! The Waystations: the relays of the descent, and the hermit who keeps them. Nothing of it is
//! built yet.

use contract::{Blocks, Life, Quarter, World};
use rustcraft_modapi::Registry;

/// What the worldgen makes of it.
struct Waystations;

impl Quarter for Waystations {}

/// What the gameplay makes of it.
struct WaystationsLife;

impl Life for WaystationsLife {}

/// The quarter in the generated chunks, its blocks numbered by `blocks`.
pub fn quarter(_blocks: Blocks) -> Box<dyn Quarter> {
    Box::new(Waystations)
}

/// The quarter in the live world, which asks `reg` for what it handles.
pub fn life(_reg: &mut Registry, _world: World) -> Box<dyn Life> {
    Box::new(WaystationsLife)
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_keeps_its_contract() {
        bench::keeps_the_contract("waystations", super::quarter);
    }
}
