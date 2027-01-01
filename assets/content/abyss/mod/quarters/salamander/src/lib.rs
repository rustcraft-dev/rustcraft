//! The Salamander: the flooded halls west of the drowned caves, and the beast of les Yeux that
//! sleeps there. Nothing of it is built yet.

use contract::{Blocks, Life, Quarter, World};
use rustcraft_modapi::Registry;

/// What the worldgen makes of it.
struct Salamander;

impl Quarter for Salamander {}

/// What the gameplay makes of it.
struct SalamanderLife;

impl Life for SalamanderLife {}

/// The quarter in the generated chunks, its blocks numbered by `blocks`.
pub fn quarter(_blocks: Blocks) -> Box<dyn Quarter> {
    Box::new(Salamander)
}

/// The quarter in the live world, which asks `reg` for what it handles.
pub fn life(_reg: &mut Registry, _world: World) -> Box<dyn Life> {
    Box::new(SalamanderLife)
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_keeps_its_contract() {
        bench::keeps_the_contract("salamander", super::quarter);
    }
}
