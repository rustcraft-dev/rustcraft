//! The scope of the portal gun (`docs/rfcs/portal-far.md`, section 6): holding the zoom key with
//! the gun and aiming far opens a viewfinder over where the far aim ends, whose chunks the server
//! sends. `UI_SNAPSHOTS=1` keeps pictures of it, over the far ground of the Earth and from the
//! planet of sheets at the Earth in its sky.

use bevy::prelude::*;
use shared::world::solar::Frame;
use shared::world::world_position_to_chunk_position;

use super::harness::{Harness, SERVER};
use super::places::settle;
use super::portal_worlds::{frame, space_world_with_the_gun, stand_over_the_ground};
use super::space_living::local_player;
use crate::camera::CameraController;
use crate::input::data::GameAction;
use crate::portal::elsewhere::Elsewhere;
use crate::portal::scope::{Scope, ScopeCamera, ScopeInset, SCOPE_BACK};
use crate::state::KeyMap;
use crate::world::solar::SolarSight;
use crate::world::ClientWorldMap;

/// Turns the player's camera to look along `way`, a way of the map.
pub(super) fn look_along(h: &mut Harness, way: Vec3) {
    let w = h.world_mut();
    let mut controller = w.query::<&mut CameraController>().single_mut(w).unwrap();
    controller.angle_x = (-way.x).atan2(-way.z);
    controller.angle_y = -way.y.clamp(-1.0, 1.0).asin();
}

/// The key of the zoom.
pub(super) fn zoom_key(w: &World) -> KeyCode {
    w.resource::<KeyMap>().map[&GameAction::Zoom][0]
}

/// Where the viewfinder looks, once its camera draws, its chunks are there and a face is picked.
fn scoped(w: &World) -> Option<Vec3> {
    let scope = w.resource::<Scope>();
    let (at, _) = scope.view?;
    scope.pick?;
    let map = &w.resource::<ClientWorldMap>().blocks;
    map.is_chunk_loaded(world_position_to_chunk_position(at))
        .then_some(at)
}

/// Holds the zoom key and waits for the viewfinder: its camera stands back from where it looks,
/// looking at it, and the chunks there came. Returns where it looks.
pub(super) fn open_the_scope(h: &mut Harness) -> Vec3 {
    let key = zoom_key(h.world());
    h.key_down(key);
    h.wait_until("the viewfinder over where the aim ends", SERVER, |w| {
        scoped(w).is_some()
    });
    settle(h);
    h.frames(30);
    let w = h.world_mut();
    let at = scoped(w).expect("still open");
    let mut cameras = w.query_filtered::<(&Transform, &Camera), With<ScopeCamera>>();
    let (pose, camera) = cameras.single(w).expect("one camera of the viewfinder");
    assert!(camera.is_active);
    let back = pose.translation.distance(at);
    assert!((back - SCOPE_BACK).abs() < 1.0, "{back} blocks back");
    let toward = (at - pose.translation).normalize();
    assert!(pose.forward().dot(toward) > 0.99, "looking away from it");
    let mut insets = w.query_filtered::<&Visibility, With<ScopeInset>>();
    assert_eq!(insets.iter(w).count(), 1, "one viewfinder on the screen");
    at
}

/// Lets go of the zoom key: the viewfinder closes.
pub(super) fn close_the_scope(h: &mut Harness) {
    let key = zoom_key(h.world());
    h.key_up(key);
    h.wait_until("the viewfinder closed", SERVER, |w| {
        w.resource::<Scope>().view.is_none()
    });
    h.frames(2);
    let w = h.world_mut();
    assert_eq!(
        w.query_filtered::<(), With<ScopeCamera>>().iter(w).count(),
        0
    );
    assert_eq!(
        w.query_filtered::<(), With<ScopeInset>>().iter(w).count(),
        0
    );
}

/// The bugs caught: holding the zoom with the gun aimed far opening no viewfinder, its camera not
/// looking at where the aim ends, the chunks there never coming, or the viewfinder staying once
/// the key is let go.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_scope_of_the_portal_gun_shows_the_blocks_where_a_far_aim_ends() {
    let mut h = space_world_with_the_gun("PortalScope");
    h.hide_the_view_model();

    // High over the Earth, looking down far ahead, past the chunks held
    let start = local_player(h.world()).position;
    stand_over_the_ground(&mut h, start.x, start.y, start.z);
    let feet = local_player(h.world()).position;
    h.command(&format!("/tp {} {} {}", feet.x, feet.y + 60., feet.z));
    h.wait_until("high", SERVER, |w| {
        local_player(w).position.y > feet.y + 55.
    });
    look_along(&mut h, Vec3::new(0., -0.25, -1.).normalize());
    let at = open_the_scope(&mut h);
    assert!(at.distance(feet) > 128., "{at} not far");
    h.snapshot("far_ground");
    close_the_scope(&mut h);

    // From the planet of sheets, the Earth over its head
    let (rank, sheets, solar) = {
        let map = h.world().resource::<ClientWorldMap>();
        let solar = map
            .blocks
            .solar()
            .expect("the pack tells its system")
            .clone();
        let (rank, planet) = solar
            .planets
            .iter()
            .enumerate()
            .find(|(_, planet)| planet.sheets.is_some())
            .expect("a planet of sheets");
        (rank, planet.sheets.unwrap(), solar)
    };
    let time = |h: &Harness| {
        let sight = h.world().resource::<SolarSight>();
        sight.0.as_ref().map_or(0., |sight| sight.time)
    };
    let planet = &solar.planets[rank];
    let toward = (solar.centre - solar.place(planet, time(&h))).normalize();
    let column = sheets.column_under(toward.as_dvec3());
    stand_over_the_ground(
        &mut h,
        column.x as f32 + 0.5,
        (sheets.top - 40) as f32,
        column.y as f32 + 0.5,
    );
    assert!(matches!(frame(h.world()), Some(Frame::Planet(seen)) if seen == rank));
    let eye = local_player(h.world()).position;
    let anchor = local_player(h.world()).sky_anchor;
    let view = solar.view(eye, time(&h), anchor);
    look_along(&mut h, view.direction((solar.centre - view.at).normalize()));
    open_the_scope(&mut h);
    // the viewfinder sees the Earth as it is, as a portal into it does
    h.wait_until("the viewfinder seeing the Earth", SERVER, |w| {
        let mut cameras = w
            .try_query_filtered::<&Elsewhere, With<ScopeCamera>>()
            .unwrap();
        cameras.iter(w).next().is_some()
    });
    h.frames(30);
    h.snapshot("from_the_planet_the_earth");
    close_the_scope(&mut h);
}
