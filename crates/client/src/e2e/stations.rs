//! The orbital stations (`docs/rfcs/orbital-stations.md`): a station founded from the screen of
//! its orbital core in the open space, whose frame its founder ends in, on its blocks; left for
//! the open space, and come back to with `/station tp`.

use std::sync::Arc;

use accesskit::Role;
use bevy::prelude::*;
use shared::players::game_mode::GameMode;
use shared::world::solar::station::{alcove_cell, alcove_middle, OrbitKind, STATION_DOMAIN};
use shared::world::solar::{Frame, Solar};
use shared::world::{BiomeSet, BlockId};

use super::harness::{SCREEN, SERVER};
use super::locator::Locator as L;
use super::mobs::{look_at, right_click};
use super::places::{enter_as, settle};
use super::space_living::{local_player, packs, SEED};
use crate::ui::menus::station::StationForm;
use crate::world::solar::SolarClock;
use crate::world::ClientWorldMap;

/// A place of the open space, far over the Earth, where the game starts.
const IN_SPACE: Vec3 = Vec3::new(2600.0, 11400.0, 1800.0);

fn solar(w: &World) -> Arc<Solar> {
    let world = w.resource::<ClientWorldMap>();
    world
        .blocks
        .solar()
        .expect("the pack tells its system")
        .clone()
}

/// The frame the local player is in, as its client finds it.
fn frame(w: &World) -> Frame {
    solar(w).frame_of(local_player(w).position)
}

fn block_at(w: &World, at: IVec3) -> Option<BlockId> {
    let world = w.resource::<ClientWorldMap>();
    world.blocks.get_block(at).map(|block| block.id)
}

/// A cell of the open space where a station can be founded on a low orbit now: halfway between
/// the lowest and the highest orbits, on one side of the Earth or another.
fn a_place_for_a_station(w: &World) -> IVec3 {
    let solar = solar(w);
    let time = w.resource::<SolarClock>().time;
    let (lowest, highest) = solar.station_radii();
    [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z]
        .into_iter()
        .map(|way| (solar.centre + way * (lowest + highest) / 2.0).floor())
        .find(|at| {
            let figures = solar.orbit_figures(OrbitKind::Low, *at + 0.5, time);
            figures.is_ok()
        })
        .expect("a place of the open space for a station")
        .as_ivec3()
}

/// Whether the local player is in the frame of the first station, on the block in the middle of
/// its alcove.
fn on_the_station(w: &World) -> bool {
    let solar = solar(w);
    let Some(station) = solar.stations.first() else {
        return false;
    };
    let position = local_player(w).position;
    let middle = alcove_middle(station.alcove);
    frame(w) == Frame::Station(0)
        && position.distance(middle) < 8.0
        && position.y > middle.y
        && block_at(w, alcove_cell(station.alcove)) == BlockId::from_name("orbital_core")
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_station_founded_from_its_core_is_left_and_come_back_to() {
    let mut h = enter_as(
        "Stations",
        SEED,
        &packs(),
        BiomeSet::Classic,
        4,
        None,
        |p| {
            p.position = IN_SPACE;
            p.game_mode = GameMode::Creative;
            p.is_flying = true;
        },
    );
    h.wait_until("the solar system", SERVER, |w| {
        w.resource::<ClientWorldMap>().blocks.solar().is_some()
    });
    // in the game for good, its chat ready for the commands
    settle(&mut h);
    let core = a_place_for_a_station(h.world());
    let core_block = BlockId::from_name("orbital_core");
    assert!(core_block.is_some(), "the pack space has the orbital core");
    // there first: a block is laid only in a chunk the server has loaded
    let over = core.as_vec3() + Vec3::new(0.5, 2.0, 2.5);
    h.command(&format!("/tp {} {} {}", over.x, over.y, over.z));
    h.wait_until("the player over the place", SERVER, |w| {
        local_player(w).position.distance(over) < 2.0
    });
    settle(&mut h);
    h.command(&format!(
        "/setblock {} {} {} orbital_core",
        core.x, core.y, core.z
    ));
    h.wait_until("the core beside the player", SERVER, |w| {
        block_at(w, core) == core_block
    });
    assert_eq!(frame(h.world()), Frame::Space);

    // its screen, then Found
    look_at(&mut h, core.as_vec3() + 0.5);
    h.frames(3);
    right_click(&mut h);
    h.wait_for(&L::marker::<StationForm>(), SCREEN);
    h.assert_layout_sane();
    h.snapshot("found_a_station");
    h.click(&L::role_lang(Role::Button, "station.found"));
    h.wait_until("the founder on its station", SERVER, on_the_station);
    assert!(block_at(h.world(), core).is_none(), "the core moved");

    // out of its domain, in the open space again: farther from the Earth than where the station
    // goes now, which is where its core was laid
    let solar_now = solar(h.world());
    let station = solar_now.stations[0].clone();
    let here = solar_now.station_place(&station, h.world().resource::<SolarClock>().time);
    let away = here + (here - solar_now.centre).normalize() * (STATION_DOMAIN + 150.0);
    h.command(&format!("/tp {:.1} {:.1} {:.1}", away.x, away.y, away.z));
    h.wait_until("the player back in the open space", SERVER, |w| {
        frame(w) == Frame::Space && local_player(w).position.distance(away) < 2.0
    });

    // and back by its name
    h.command(&format!("/station tp {}", station.name));
    h.wait_until("the player back on the station", SERVER, on_the_station);
}
