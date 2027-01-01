//! The Ropeworks: the workshops of those who made the ropes of the descent, cut in the north
//! wall of the Rim from under the lip down into the Veil. Nothing of it is built yet.

use contract::{Blocks, Life, Quarter, World};
use rustcraft_modapi::Registry;

/// What the worldgen makes of it.
struct Ropeworks;

impl Quarter for Ropeworks {}

/// What the gameplay makes of it.
struct RopeworksLife;

impl Life for RopeworksLife {}

/// The quarter in the generated chunks, its blocks numbered by `blocks`.
pub fn quarter(_blocks: Blocks) -> Box<dyn Quarter> {
    Box::new(Ropeworks)
}

/// The quarter in the live world, which asks `reg` for what it handles.
pub fn life(_reg: &mut Registry, _world: World) -> Box<dyn Life> {
    Box::new(RopeworksLife)
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_keeps_its_contract() {
        bench::keeps_the_contract("ropeworks", super::quarter);
    }
}
