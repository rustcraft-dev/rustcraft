//! The Molt: the huge shed skin of something, in a cavern under the great lake. Nothing of it is
//! built yet.

use contract::{Blocks, Life, Quarter, World};
use rustcraft_modapi::Registry;

/// What the worldgen makes of it.
struct Molt;

impl Quarter for Molt {}

/// What the gameplay makes of it.
struct MoltLife;

impl Life for MoltLife {}

/// The quarter in the generated chunks, its blocks numbered by `blocks`.
pub fn quarter(_blocks: Blocks) -> Box<dyn Quarter> {
    Box::new(Molt)
}

/// The quarter in the live world, which asks `reg` for what it handles.
pub fn life(_reg: &mut Registry, _world: World) -> Box<dyn Life> {
    Box::new(MoltLife)
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_keeps_its_contract() {
        bench::keeps_the_contract("molt", super::quarter);
    }
}
