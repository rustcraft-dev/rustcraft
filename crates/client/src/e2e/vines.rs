//! Pictures of the vines hanging from two giant trees of the seed 42, for a human to look at.

use bevy::prelude::*;

use super::caves::shoot;
use super::game::enter_world;
use super::places::settle_within;
use super::seed::GameFolder;
use super::shaders::hour;

/// The camera of a world of the seed 42 at noon, north of two giant trees whose trunks stand
/// at (-213, 59) and (-199, 59): from the ground, looking up at the vines hanging from the
/// north rims of their crowns, then close to one of them, from its open side and along it.
/// Saved with `UI_SNAPSHOTS=1`, as `vines_*`.
#[test]
#[ignore = "a picture for a human: UI_SNAPSHOTS=1 cargo test -p client e2e::vines -- --ignored"]
fn snapshot_the_vines() {
    let folder = GameFolder::new().with_world("Jungle").with_player_at(
        "Jungle",
        "Tester",
        Vec3::new(-205.5, 75., 44.5),
    );
    let mut h = enter_world(folder, "Jungle");
    let camera = h.take_the_camera();
    settle_within(&mut h, 2., f64::INFINITY, |h| h.frames(1));
    for (name, position, target) in [
        (
            "vines_under_the_crowns",
            Vec3::new(-205.5, 74., 40.5),
            Vec3::new(-205.5, 86., 56.),
        ),
        (
            "vines_close",
            Vec3::new(-208.5, 89.5, 51.),
            Vec3::new(-208.5, 88.5, 56.),
        ),
        (
            "vines_along",
            Vec3::new(-212., 89.5, 55.5),
            Vec3::new(-208.5, 88.5, 55.9),
        ),
    ] {
        shoot(&mut h, camera, position, target, hour(0.75));
        h.snapshot(name);
    }
}
