//! The ids of the mini-game bench its client and its server both know (`server::bench`,
//! `client::bench`).

/// The start of the host of the places the bench hub gives, which no server has: `lobby` after
/// it for the way back, a game's id for another game.
pub const BENCH_HOST_PREFIX: &str = "bench-";
/// The start of the id of a world of the bench, before the name of a pack of the content
/// (`world:abyss`).
pub const BENCH_WORLD_PREFIX: &str = "world:";
/// The id of the world of the vehicles on the bench: every vehicle of the game on a showground
/// (`server::vehicles::showground`) at the spawn of a new world.
pub const BENCH_VEHICLES: &str = "vehicles";
