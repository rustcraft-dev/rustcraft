use std::path::Path;

use bevy::math::IVec3;
use shared::world::solar::station::{alcove_cell, OrbitKind, ThreadRefusal};
use shared::world::solar::test_system;
use shared::world::{BlockData, BlockDirection, Bodies, ChunkMap};

use super::*;
use crate::world::stations::{found_station, Stations};
use crate::world::weather::tests::received;

/// The cell of the ground the station of the tests hangs over.
const GROUND: IVec3 = IVec3::new(37, 70, -21);
const PLAYER: PlayerId = 3;

/// A world kept in `dir`, its chunks loaded around `GROUND`, with a station of `kind` founded
/// over it, and a cell of the station's alcove loaded, off its middle.
fn world(dir: &Path, kind: OrbitKind) -> (ServerWorldMap, IVec3) {
    let mut chunks =
        ChunkMap::with_loaded_region(GROUND - IVec3::splat(32), GROUND + IVec3::splat(32));
    let solar = test_system();
    let (lowest, highest) = solar.station_radii();
    let way = (solar.earth_point(GROUND.as_vec3() + 0.5, 0.0) - solar.centre).normalize();
    chunks.set_bodies(Bodies::default().with_solar(Some(solar.clone())));
    let mut world_map = ServerWorldMap {
        saved: Some(dir.to_path_buf()),
        chunks,
        ..Default::default()
    };
    let at = solar.centre + way * (lowest + highest) / 2.0;
    let station = found_station(&mut world_map, "Spire", kind, at).expect("founded");
    let aboard = alcove_cell(station.alcove) + IVec3::new(5, -9, 2);
    world_map
        .chunks
        .load_region(aboard - IVec3::ONE, aboard + IVec3::ONE);
    (world_map, aboard)
}

/// Places the anchor of `end` at `at` as a player does: its block, then its turn at the next
/// tick.
fn place(world_map: &mut ServerWorldMap, end: End, at: IVec3) -> Vec<(PlayerId, StationMsg)> {
    let block = end.block().expect("the anchors of the pack space");
    world_map
        .chunks
        .set_block(at, BlockData::new(block, BlockDirection::Front));
    world_map.anchors_laid.push((PLAYER, at));
    lay_anchors(world_map)
}

fn thread_of(world_map: &ServerWorldMap) -> thread::Thread {
    world_map.stations.list()[0].thread
}

/// The bugs caught: two anchors laid that leave the thread unlinked, a thread lost when the
/// world is opened again or unknown to the map the clients are told, or one that stays linked
/// once an anchor is broken.
#[test]
fn the_two_anchors_laid_link_the_thread_which_is_kept_and_breaking_one_unlinks_it() {
    let dir = tempfile::tempdir().unwrap();
    let (mut world_map, aboard) = world(dir.path(), OrbitKind::Fixed);
    let said = place(&mut world_map, End::Ground, GROUND);
    assert!(
        matches!(
            &said[..],
            [(PLAYER, StationMsg::Anchored { linked: false, .. })]
        ),
        "{said:?}"
    );
    let said = place(&mut world_map, End::Orbital, aboard);
    assert!(
        matches!(
            &said[..],
            [(PLAYER, StationMsg::Anchored { linked: true, .. })]
        ),
        "{said:?}"
    );
    let linked = thread_of(&world_map);
    assert_eq!(
        (linked.ground, linked.orbital),
        (Some(GROUND), Some(aboard))
    );
    let solar = world_map.chunks.solar().unwrap();
    assert_eq!(solar.stations[0].thread, linked, "in the map");
    assert!(solar.thread_path(0, 0.0).is_some());
    assert_eq!(Stations::load(dir.path()).list()[0].thread, linked, "saved");

    // a block changed beside it leaves it linked
    assert!(!cut_threads(&mut world_map));
    world_map.chunks.remove_block(GROUND);
    assert!(cut_threads(&mut world_map));
    let cut = thread_of(&world_map);
    assert_eq!((cut.ground, cut.orbital), (None, Some(aboard)));
    assert!(!cut.is_linked());
    assert_eq!(world_map.chunks.solar().unwrap().stations[0].thread, cut);
    assert_eq!(Stations::load(dir.path()).list()[0].thread, cut, "saved");

    // laid again, it links again; unlinked by an operator, both ends are let go
    place(&mut world_map, End::Ground, GROUND);
    assert!(thread_of(&world_map).is_linked());
    unlink(&mut world_map, "spire");
    assert_eq!(thread_of(&world_map), thread::Thread::default());
    assert_eq!(
        Stations::load(dir.path()).list()[0].thread,
        thread::Thread::default()
    );
}

/// The bugs caught: an anchor laid in a station that goes round the Earth taken for an end of
/// its thread, or one refused without a word to its player.
#[test]
fn an_anchor_laid_where_it_holds_no_thread_holds_none_and_its_player_is_told_why() {
    let dir = tempfile::tempdir().unwrap();
    let (mut world_map, aboard) = world(dir.path(), OrbitKind::Low);
    let said = place(&mut world_map, End::Orbital, aboard);
    assert_eq!(
        said,
        [(PLAYER, StationMsg::ThreadRefused(ThreadRefusal::NotFixed))]
    );
    let said = place(&mut world_map, End::Ground, GROUND);
    assert!(
        matches!(
            &said[..],
            [(
                PLAYER,
                StationMsg::ThreadRefused(ThreadRefusal::NoStationOver { .. })
            )]
        ),
        "{said:?}"
    );
    assert_eq!(thread_of(&world_map), thread::Thread::default());
    // a block that is no anchor any more by the tick holds nothing
    world_map.anchors_laid.push((PLAYER, GROUND + IVec3::X));
    assert!(lay_anchors(&mut world_map).is_empty());
}

/// The bug caught: a refusal told once, then never again for as long as no station has an anchor.
#[test]
fn a_refusal_is_told_again_when_the_player_tries_later() {
    let mut app = App::new();
    let mut server = RenetServer::new(shared::get_shared_renet_config());
    let mut client = server.new_local_client(PLAYER);
    app.insert_resource(server)
        .init_resource::<ServerWorldMap>()
        .add_systems(Update, threads_system);
    let mut refused = |app: &mut App| {
        let refusal = StationMsg::ThreadRefused(ThreadRefusal::NotFixed);
        let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
        world_map.thread_notes.push((PLAYER, refusal));
        app.update();
        !received(app, PLAYER, &mut client).is_empty()
    };
    assert!(refused(&mut app));
    assert!(!refused(&mut app), "told at each input");
    for _ in 0..SAID_AGAIN_AFTER {
        app.update();
    }
    assert!(refused(&mut app), "not told any more");
}
