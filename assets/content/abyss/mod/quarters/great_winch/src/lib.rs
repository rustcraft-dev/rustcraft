//! The Great Winch: a shaft in the rock to the south, from the land down to the Lagoon, and the
//! lift that runs in it. Nothing of it is built yet.

use contract::{Blocks, Life, Quarter, World};
use rustcraft_modapi::Registry;

/// What the worldgen makes of it.
struct GreatWinch;

impl Quarter for GreatWinch {}

/// What the gameplay makes of it.
struct GreatWinchLife;

impl Life for GreatWinchLife {}

/// The quarter in the generated chunks, its blocks numbered by `blocks`.
pub fn quarter(_blocks: Blocks) -> Box<dyn Quarter> {
    Box::new(GreatWinch)
}

/// The quarter in the live world, which asks `reg` for what it handles.
pub fn life(_reg: &mut Registry, _world: World) -> Box<dyn Life> {
    Box::new(GreatWinchLife)
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_keeps_its_contract() {
        bench::keeps_the_contract("great_winch", super::quarter);
    }
}
