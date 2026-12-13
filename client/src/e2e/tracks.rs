//! The railway tracks in a game (`crate::world::tracks`, `docs/rfcs/trains.md`).

use bevy::prelude::*;

use super::game::enter_world;
use super::harness::SERVER;
use super::seed::GameFolder;
use crate::world::tracks::DrawnTracks;

/// The bug caught: a line laid, saved or sent to a player who joins, and not drawn for them.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_track_laid_is_drawn_and_is_there_still_when_its_world_is_entered_again() {
    let world = "Tracks";
    let folder = GameFolder::new().with_peaceful_world(world);
    let drawn = |w: &World| w.resource::<DrawnTracks>().sections();
    let mut h = enter_world(folder.clone(), world);
    h.command("/track lay 40 right 60 45");
    h.wait_until("the track drawn", SERVER, |w| drawn(w) > 0);
    let laid = drawn(h.world());
    drop(h);

    let mut h = enter_world(folder, world);
    h.wait_until("the track drawn again", SERVER, |w| drawn(w) == laid);
    h.command("/track lift all");
    h.wait_until("the track taken away", SERVER, |w| drawn(w) == 0);
}
