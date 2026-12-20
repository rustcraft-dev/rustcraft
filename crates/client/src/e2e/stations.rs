//! The orbital stations (`docs/rfcs/orbital-stations.md`): a station founded from the screen of
//! its orbital core in the open space, whose frame its founder ends in, on its blocks; left for
//! the open space, and come back to with `/station tp`. Then a hall built in a station (wave 2):
//! weighed down by its gravity generator, left through its hangar door. Then the thread of a
//! fixed station (wave 3): its two anchors laid, ridden up and down, and goods sent up it.

use std::sync::Arc;

use accesskit::Role;
use bevy::prelude::*;
use shared::players::game_mode::GameMode;
use shared::players::PLAYER_HEIGHT;
use shared::world::power::state::LIVE;
use shared::world::solar::station::dock::{DOCK, RECEIVED_SLOTS};
use shared::world::solar::station::thread::{End, Thread};
use shared::world::solar::station::{alcove_cell, alcove_middle, OrbitKind, STATION_DOMAIN};
use shared::world::solar::{Frame, Solar};
use shared::world::{BiomeSet, BlockId, ItemId};

use super::harness::{Harness, SCREEN, SERVER};
use super::locator::Locator as L;
use super::mobs::{look_at, right_click};
use super::places::{enter_as, settle};
use super::space_living::{local_player, packs, SEED};
use crate::camera::CameraController;
use crate::ui::hud::DOCK_TITLE;
use crate::ui::menus::station::StationForm;
use crate::world::solar::SolarClock;
use crate::world::ClientWorldMap;

/// A place of the open space, far over the Earth, where the game starts.
pub(super) const IN_SPACE: Vec3 = Vec3::new(2600.0, 11400.0, 1800.0);

pub(super) fn solar(w: &World) -> Arc<Solar> {
    let world = w.resource::<ClientWorldMap>();
    world
        .blocks
        .solar()
        .expect("the pack tells its system")
        .clone()
}

/// The frame the local player is in, as its client finds it.
pub(super) fn frame(w: &World) -> Frame {
    solar(w).frame_of(local_player(w).position)
}

pub(super) fn block_at(w: &World, at: IVec3) -> Option<BlockId> {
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
pub(super) fn on_the_station(w: &World) -> bool {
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

/// A cell of the open space where a station can be founded now on the orbit that turns with the
/// Earth, in the sun, which its solar panels need: between the lowest and the highest orbits, on
/// the side of the Earth toward the sun, or a little aside.
pub(super) fn a_sunlit_place(w: &World) -> IVec3 {
    let solar = solar(w);
    let time = w.resource::<SolarClock>().time;
    let (lowest, highest) = solar.station_radii();
    let sun = solar.sun_way(solar.centre, time);
    let aside = sun.any_orthonormal_vector();
    [0.0, 0.3, -0.3, 0.6]
        .into_iter()
        .map(|share| {
            let way = (sun + aside * share).normalize();
            (solar.centre + way * (lowest + highest) / 2.0).floor()
        })
        .find(|at| {
            let figures = solar.orbit_figures(OrbitKind::Fixed, *at + 0.5, time);
            figures.is_ok() && solar.sunlight(*at + 0.5, time) > 0.0
        })
        .expect("a sunlit place of the open space for a station")
        .as_ivec3()
}

/// Founds a station by `/station found` at `a_sunlit_place`, its core laid under the feet of the
/// player, who ends on it: the cell of its core.
pub(super) fn found_a_sunlit_station(h: &mut Harness, name: &str) -> IVec3 {
    let place = a_sunlit_place(h.world());
    let over = place.as_vec3() + Vec3::new(0.5, 1.0, 0.5);
    h.command(&format!("/tp {} {} {}", over.x, over.y, over.z));
    h.wait_until("the player at the place of the station", SERVER, |w| {
        local_player(w).position.distance(over) < 3.0
    });
    settle(h);
    h.command(&format!("/station found {name} fixed"));
    h.wait_until("the founder on its station", SERVER, on_the_station);
    alcove_cell(solar(h.world()).stations[0].alcove)
}

/// A hall of a station, as `build_a_hall` lays it.
pub(super) struct Hall {
    /// The lowest cell inside, and the highest.
    pub(super) lo: IVec3,
    pub(super) hi: IVec3,
    /// The panels of its door, in its +x wall, and the cells of the curtain of air outside them.
    pub(super) door: Vec<IVec3>,
    pub(super) curtain: Vec<IVec3>,
    /// The lever inside, on the floor beside the door, that opens it.
    pub(super) lever: IVec3,
    /// The cell of its gravity generator, in its -x wall, laid by `feed`.
    pub(super) generator: IVec3,
}

impl Hall {
    /// The middle of the floor, along z.
    pub(super) fn middle_z(&self) -> i32 {
        (self.lo.z + self.hi.z) / 2
    }

    /// Lays its gravity generator, facing in.
    pub(super) fn feed(&self, h: &mut Harness) {
        let at = self.generator;
        h.command(&format!(
            "/setblock {} {} {} gravity_generator@east",
            at.x, at.y, at.z
        ));
    }
}

/// Builds by commands, as a player would, a hall of `size` cells inside from `lo` in a station: a
/// shell of white concrete on a floor of iron, a roof of solar panels over it, lanterns along
/// its long walls and hung from its ceiling; a door of hangar panels `door` wide and high in the middle of its +x wall,
/// from its floor, a curtain of air over it outside, both joined to the panels by cables, and a
/// lever inside beside the door. Its gravity generator is left for `Hall::feed`.
pub(super) fn build_a_hall(h: &mut Harness, lo: IVec3, size: IVec3, door: IVec2) -> Hall {
    let hi = lo + size - 1;
    let wall = hi.x + 1;
    let middle = (lo.z + hi.z) / 2;
    let (left, right) = (middle - door.x / 2, middle - door.x / 2 + door.x - 1);
    let top = lo.y + door.y - 1;
    let roof = hi.y + 2;
    let generator = IVec3::new(lo.x - 1, lo.y + 1, middle);
    let lever = IVec3::new(hi.x, lo.y, left);
    let cells = |a: IVec3, b: IVec3| format!("{} {} {} {} {} {}", a.x, a.y, a.z, b.x, b.y, b.z);
    let mut commands = vec![
        format!("/fill {} white_concrete hollow", cells(lo - 1, hi + 1)),
        format!(
            "/fill {} iron_block",
            cells(lo.with_y(lo.y - 1), hi.with_y(lo.y - 1))
        ),
        format!(
            "/fill {} solar_panel",
            cells((lo - 1).with_y(roof), (hi + 1).with_y(roof))
        ),
        // from behind the generator up to the panels
        format!(
            "/fill {} power_cable",
            cells(generator - IVec3::X, IVec3::new(lo.x - 2, roof, middle))
        ),
        format!(
            "/fill {} hangar_panel",
            cells(IVec3::new(wall, lo.y, left), IVec3::new(wall, top, right))
        ),
        format!(
            "/fill {} hangar_curtain",
            cells(
                IVec3::new(wall + 1, lo.y, left),
                IVec3::new(wall + 1, top, right)
            )
        ),
        // from the panels down to the curtain
        format!(
            "/fill {} power_cable",
            cells(
                IVec3::new(wall + 1, top + 1, middle),
                IVec3::new(wall + 1, roof, middle)
            )
        ),
        format!("/setblock {} {} {} lever", lever.x, lever.y, lever.z),
    ];
    // lanterns along its long walls
    for x in (lo.x + 1..hi.x).step_by(4) {
        for z in [lo.z, hi.z] {
            commands.push(format!("/setblock {x} {} {z} lantern", lo.y));
        }
    }
    for x in (lo.x + 3..hi.x - 1).step_by(8) {
        for z in (lo.z + 3..hi.z - 1).step_by(8) {
            commands.push(format!("/setblock {x} {} {z} hanging_lantern", hi.y));
        }
    }
    for command in commands {
        h.command(&command);
        h.frames(5);
    }
    let sheet = |x: i32| {
        (lo.y..=top)
            .flat_map(move |y| (left..=right).map(move |z| IVec3::new(x, y, z)))
            .collect::<Vec<_>>()
    };
    let hall = Hall {
        lo,
        hi,
        door: sheet(wall),
        curtain: sheet(wall + 1),
        lever,
        generator,
    };
    h.wait_until("the hall built", SERVER, |w| {
        block_at(w, hall.lever) == Some(BlockId::Lever)
            && hall
                .door
                .iter()
                .all(|&at| block_at(w, at) == Some(BlockId::HangarPanel))
    });
    hall
}

/// Whether every cell of `cells` holds a block that is live.
pub(super) fn all_live(w: &World, cells: &[IVec3]) -> bool {
    let world = w.resource::<ClientWorldMap>();
    cells.iter().all(|&at| {
        world
            .blocks
            .get_block(at)
            .is_some_and(|block| block.level & LIVE != 0)
    })
}

/// Whether every panel of the door of `hall` is retracted.
pub(super) fn door_open(w: &World, hall: &Hall) -> bool {
    hall.door
        .iter()
        .all(|&at| block_at(w, at) == Some(BlockId::HangarPanelOpen))
}

/// The bugs caught: a station's hall larger than a room on the ground that its gravity
/// generator, fed by solar panels, does not weigh, or weighs without its generator; a hangar door
/// whose lever does not retract all its panels, or that a player cannot walk out through, its
/// curtain of air and all; a body that keeps the hall's weight out in the open space.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_station_hall_weighs_under_its_gravity_generator_and_is_left_through_its_hangar_door() {
    let mut h = enter_as(
        "StationHall",
        SEED,
        &packs(),
        BiomeSet::Classic,
        4,
        None,
        |p| {
            p.position = IN_SPACE;
            p.game_mode = GameMode::Creative;
            p.is_flying = false;
        },
    );
    h.wait_until("the solar system", SERVER, |w| {
        w.resource::<ClientWorldMap>().blocks.solar().is_some()
    });
    settle(&mut h);
    let core = found_a_sunlit_station(&mut h, "Hall");

    // a hall of more cells than a room on the ground may hold, its door of 3 by 3 panels
    let size = IVec3::new(20, 6, 36);
    assert!(
        (size.x * size.y * size.z) as usize > shared::world::rooms::MAX_ROOM,
        "a hall larger than a room on the ground"
    );
    let hall = build_a_hall(&mut h, core + IVec3::new(5, 0, -18), size, IVec2::new(3, 3));
    h.wait_until("the curtain live on the sun", SERVER, |w| {
        all_live(w, &hall.curtain)
    });

    // in the air of the hall, near its door: it floats without its generator
    let start = Vec3::new(
        hall.hi.x as f32 - 2.5,
        hall.lo.y as f32 + 3.0,
        hall.middle_z() as f32 + 0.5,
    );
    h.command(&format!("/tp {} {} {}", start.x, start.y, start.z));
    h.wait_until("the player in the hall", SERVER, |w| {
        local_player(w).position.distance(start) < 1.5
    });
    let floating = local_player(h.world());
    h.frames(60);
    let unfed = local_player(h.world());
    assert!(!unfed.on_ground, "it floats: {}", unfed.position);
    assert!(
        (unfed.position.y - floating.position.y).abs() < 0.05,
        "it does not fall: from {} to {}",
        floating.position,
        unfed.position
    );

    // fed, the generator weighs it down to the floor
    hall.feed(&mut h);
    h.wait_until("the player on the floor of the hall", SERVER, |w| {
        let me = local_player(w);
        me.on_ground && me.position.y < unfed.position.y
    });
    let standing = local_player(h.world());
    let feet = standing.position.y - PLAYER_HEIGHT / 2.0;
    assert!(
        (feet - hall.lo.y as f32).abs() < 0.1,
        "its feet at {feet}, on the floor at {}",
        hall.lo.y
    );
    assert!(
        standing.weight > unfed.weight,
        "it weighs {} standing, {} unfed",
        standing.weight,
        unfed.weight
    );

    // the lever retracts the whole door
    look_at(&mut h, hall.lever.as_vec3() + Vec3::new(0.5, 0.3, 0.5));
    h.frames(3);
    right_click(&mut h);
    h.wait_until("the door open", SERVER, |w| door_open(w, &hall));

    // and the player walks out through it and its curtain, weightless beyond
    let out = hall.curtain[0].x as f32 + 1.0;
    look_at(
        &mut h,
        standing.position + Vec3::new(20.0, PLAYER_HEIGHT / 2.0, 0.0),
    );
    h.frames(3);
    h.key_down(KeyCode::KeyW);
    h.wait_until("the player out of the hall", SERVER, |w| {
        local_player(w).position.x > out
    });
    h.key_up(KeyCode::KeyW);
    h.wait_until("the player weightless out of the hall", SERVER, |w| {
        local_player(w).weight < standing.weight
    });
    assert!(!local_player(h.world()).on_ground);
}

/// Founds by `/station found` a fixed station straight over the point `ground` of the land,
/// halfway between the lowest and the highest orbits, its core laid under the feet of the
/// player, who ends on it: the cell of its core.
pub(super) fn found_a_station_over(h: &mut Harness, ground: Vec3, name: &str) -> IVec3 {
    let solar = solar(h.world());
    let time = h.world().resource::<SolarClock>().time;
    let (lowest, highest) = solar.station_radii();
    let way = (solar.earth_point(ground, time) - solar.centre).normalize();
    let place = (solar.centre + way * (lowest + highest) / 2.0).floor();
    assert!(
        solar
            .orbit_figures(OrbitKind::Fixed, place + 0.5, time)
            .is_ok(),
        "a fixed station may hang at {place}"
    );
    let over = place + Vec3::new(0.5, 1.0, 0.5);
    h.command(&format!("/tp {} {} {}", over.x, over.y, over.z));
    h.wait_until("the player at the place of the station", SERVER, |w| {
        local_player(w).position.distance(over) < 3.0
    });
    settle(h);
    h.command(&format!("/station found {name} fixed"));
    h.wait_until("the founder on its station", SERVER, on_the_station);
    alcove_cell(solar_of_station(h.world()).alcove)
}

fn solar_of_station(w: &World) -> shared::world::solar::Station {
    solar(w).stations[0].clone()
}

/// The highest cell of the column `(x, z)` under `top` that holds a block with a collision box
/// with nothing over it, as the client knows it: none while its chunk is not loaded, or when
/// water or a plant lies on it.
pub(super) fn open_top(w: &World, x: i32, z: i32, top: i32) -> Option<IVec3> {
    let world = w.resource::<ClientWorldMap>();
    let at = (0..top)
        .rev()
        .map(|y| IVec3::new(x, y, z))
        .find(|at| world.blocks.get_block(*at).is_some())?;
    let loaded = world
        .blocks
        .chunk(shared::world::global_block_to_chunk_pos(&at))
        .is_some();
    let block = world.blocks.get_block(at)?;
    (loaded && !matches!(block.id.get_hitbox(), shared::world::BlockHitbox::None)).then_some(at)
}

/// The nearest open top (`open_top`) to the column `column`, within 8 blocks across.
pub(super) fn open_ground_near(w: &World, column: IVec2, top: i32) -> Option<IVec3> {
    (0..=8).find_map(|ring: i32| {
        (-ring..=ring)
            .flat_map(|x| (-ring..=ring).map(move |z| IVec2::new(x, z)))
            .filter(|off| off.abs().max_element() == ring)
            .find_map(|off| open_top(w, column.x + off.x, column.y + off.y, top))
    })
}

/// The thread of the first station, as the client knows it.
pub(super) fn thread(w: &World) -> Thread {
    solar(w)
        .stations
        .first()
        .map(|station| station.thread)
        .unwrap_or_default()
}

/// Gives the player one `item` in the first slot of its hotbar, held.
pub(super) fn hold(h: &mut Harness, item: &str) {
    let id = ItemId::from_name(item).unwrap_or_else(|| panic!("the item {item}"));
    h.command("/clear all");
    h.command(&format!("/give {item} 1"));
    h.press(KeyCode::Digit1);
    h.wait_until("the item held", SERVER, |w| {
        local_player(w)
            .inventory
            .inner
            .get(&0)
            .is_some_and(|stack| stack.item_id == id)
    });
}

/// Turns the camera of the player toward `point`, until it looks there or for a second of
/// frames: the camera may take a few frames to turn, and a click before aims at what it crosses
/// on the way. Out of the gravity of the ground, its angles need not be those of the map.
fn aim_at(h: &mut Harness, point: Vec3) {
    for _ in 0..60 {
        look_at(h, point);
        h.frames(1);
        let w = h.world_mut();
        let mut cameras = w.query_filtered::<&Transform, With<CameraController>>();
        let aimed = cameras.single(w).is_ok_and(|camera| {
            let way = (point - camera.translation).normalize_or_zero();
            camera.forward().dot(way) > 0.9999
        });
        if aimed {
            break;
        }
    }
    h.frames(2);
}

/// Places the block of `item` held, as a player does, on the top of the block at `support`,
/// which the camera of the player looks at: the cell it takes, once there.
pub(super) fn place_on(h: &mut Harness, item: &str, support: IVec3) -> IVec3 {
    hold(h, item);
    let at = support + IVec3::Y;
    aim_at(h, support.as_vec3() + Vec3::new(0.5, 1.0, 0.5));
    right_click(h);
    let block = BlockId::from_name(item);
    h.wait_until(&format!("the {item} placed at {at}"), SERVER, |w| {
        block_at(w, at) == block
    });
    at
}

/// Lays the anchor `end` as `place_on` places it: its cell, once its end of the thread holds.
pub(super) fn lay_anchor(h: &mut Harness, end: End, support: IVec3) -> IVec3 {
    let at = place_on(h, end.block_name(), support);
    h.wait_until("the anchor holding its end of the thread", SERVER, |w| {
        thread(w).end(end) == Some(at)
    });
    at
}

/// Lays a block of iron at `at` by command, and waits for it.
pub(super) fn iron_at(h: &mut Harness, at: IVec3) {
    h.command(&format!("/setblock {} {} {} iron_block", at.x, at.y, at.z));
    h.wait_until("the block of iron", SERVER, |w| {
        block_at(w, at) == Some(BlockId::IronBlock)
    });
}

/// Whether the local player rides the cabin of a thread.
pub(super) fn riding(w: &World) -> bool {
    local_player(w).footwork.cabin.is_some()
}

/// Calls the cabin at the anchor `anchor`, as a player does: a right click at its top. Once it
/// took the player along.
pub(super) fn call_the_cabin(h: &mut Harness, anchor: IVec3) {
    aim_at(h, anchor.as_vec3() + Vec3::new(0.5, 1.0, 0.5));
    right_click(h);
    h.wait_until("the player in the cabin", SERVER, riding);
}

/// Whether the local player stands at the end of a ride on the anchor `anchor`, in `frame`: out
/// of the cabin, within a few blocks of the anchor's top.
pub(super) fn set_down_at(w: &World, anchor: IVec3, frame_at: Frame) -> bool {
    let me = local_player(w);
    let top = anchor.as_vec3() + Vec3::new(0.5, 1.0 + PLAYER_HEIGHT / 2.0, 0.5);
    !riding(w) && frame(w) == frame_at && me.position.distance(top) < 3.0
}

/// Opens the chest-like block at `at` with a right click on its top, and waits for its slots.
pub(super) fn open_dock(h: &mut Harness, at: IVec3) {
    aim_at(h, at.as_vec3() + Vec3::new(0.5, 1.0, 0.5));
    right_click(h);
    h.wait_for(&L::lang(DOCK_TITLE), SCREEN);
    h.wait_until("the slots of the dock", SERVER, |w| {
        w.resource::<ClientWorldMap>()
            .blocks
            .container(at)
            .is_some()
    });
}

/// A thread laid by `lay_a_thread`: the cells of its anchors and of a dock against each.
pub(super) struct LaidThread {
    pub(super) orbital: IVec3,
    pub(super) ground: IVec3,
    pub(super) up_dock: IVec3,
    pub(super) down_dock: IVec3,
}

/// Founds a fixed station over the land by the spawn, lays its orbital anchor and a dock against
/// it, then its ground anchor under it and a dock against that one, all as a player places
/// them, its player in creative. The player ends on the ground, by the ground anchor.
pub(super) fn lay_a_thread(h: &mut Harness) -> LaidThread {
    h.wait_until("the solar system", SERVER, |w| {
        w.resource::<ClientWorldMap>().blocks.solar().is_some()
    });
    settle(h);
    let ceiling = solar(h.world()).ceiling.min(320);
    let spawn = local_player(h.world()).position.floor().as_ivec3().xz();
    let start = open_ground_near(h.world(), spawn, ceiling);
    let start = start.unwrap_or_else(|| panic!("open ground under the player, under {ceiling}"));
    let core = found_a_station_over(h, start.as_vec3() + Vec3::new(0.5, 1.0, 0.5), "Fil");

    // the orbital anchor on a block beside the core, a dock placed against it
    let support = core + IVec3::new(2, 0, 0);
    iron_at(h, support);
    let orbital = lay_anchor(h, End::Orbital, support);
    assert!(!thread(h.world()).is_linked(), "one end laid");
    // aside of the way from the player to the anchor, which a click on would call its cabin
    iron_at(h, support + IVec3::Z);
    let up_dock = place_on(h, DOCK, support + IVec3::Z);

    // down to the column the station hangs over, found from its data
    let station = solar_of_station(h.world());
    let column = solar(h.world())
        .ground_under(&station, Vec2::new(start.x as f32, start.z as f32))
        .expect("a fixed station hangs over a column")
        .floor()
        .as_ivec2();
    // over it, at the height of the land the station was founded over, whose chunks come
    let high = Vec3::new(
        column.x as f32 + 0.5,
        start.y as f32 + 12.0,
        column.y as f32 + 0.5,
    );
    h.command(&format!("/tp {} {} {}", high.x, high.y, high.z));
    h.wait_until("the player back on the Earth", SERVER, |w| {
        frame(w) == Frame::Earth && local_player(w).position.distance(high) < 3.0
    });
    settle(h);
    let under = open_ground_near(h.world(), column, ceiling).expect("the ground of the column");
    let column = under.xz();
    let stand = under.as_vec3() + Vec3::new(0.5, 1.0, 0.5);
    h.command(&format!("/tp {} {} {}", stand.x, stand.y, stand.z));
    h.wait_until("the player on the column", SERVER, |w| {
        local_player(w).position.distance(stand) < 2.5
    });
    h.frames(30);
    // the ground anchor two blocks aside, under the open sky, no higher than the player's feet
    let (support, aside) = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y]
        .into_iter()
        .find_map(|way| {
            let at = column + way * 2;
            let top = open_top(h.world(), at.x, at.y, ceiling)?;
            (top.y <= under.y && top.y >= under.y - 2).then_some((top, way))
        })
        .expect("an open column beside the player");
    // a dock against the ground anchor, aside of the way to it: placed first, so that the way to
    // it never passes by the anchor, which a click on would call its cabin
    let beside = support + IVec3::new(aside.y, 0, aside.x);
    // the air cleared over them up to the player, whose sight of them no hill hides
    let (low, high) = (
        support + IVec3::new(-3, 1, -3),
        support + IVec3::new(3, 5, 3),
    );
    h.command(&format!(
        "/fill {} {} {} {} {} {} air",
        low.x, low.y, low.z, high.x, high.y, high.z
    ));
    iron_at(h, beside);
    let down_dock = place_on(h, DOCK, beside);
    let ground = lay_anchor(h, End::Ground, support);
    assert!(thread(h.world()).is_linked(), "both ends laid link it");
    LaidThread {
        orbital,
        ground,
        up_dock,
        down_dock,
    }
}

/// The bugs caught: an anchor laid in a fixed station, or on the ground under it, that links no
/// thread; a cabin that does not take its rider up through the frames to the orbital anchor, or
/// down to the ground anchor, or that sets it down hurt or away from the anchor; goods put in a
/// dock by the ground anchor that never come into the dock by the orbital anchor.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_thread_laid_under_a_fixed_station_carries_its_rider_up_and_down_and_its_goods_up() {
    let mut h = enter_as("Thread", SEED, &packs(), BiomeSet::Classic, 4, None, |p| {
        // at the spawn, on the land
        p.game_mode = GameMode::Creative;
        p.is_flying = true;
    });
    let LaidThread {
        orbital,
        ground,
        up_dock,
        down_dock,
    } = lay_a_thread(&mut h);
    h.command("/clear all");
    h.command("/give stone 5");
    let stone_slot = |w: &World| {
        local_player(w)
            .inventory
            .inner
            .iter()
            .find(|(_, stack)| stack.item_id == ItemId::Stone)
            .map(|(slot, _)| *slot)
    };
    h.wait_until("the stone given", SERVER, |w| stone_slot(w).is_some());
    let stone = stone_slot(h.world()).unwrap();
    open_dock(&mut h, down_dock);
    h.key_down(KeyCode::ShiftLeft);
    h.click(&L::cell(stone));
    h.key_up(KeyCode::ShiftLeft);
    h.wait_until("the stone in the dock", SERVER, |w| stone_slot(w).is_none());
    h.press(KeyCode::KeyE);
    h.frames(3);

    // up, a survival player, unhurt
    h.set_game_mode(GameMode::Survival);
    let health = local_player(h.world()).health;
    call_the_cabin(&mut h, ground);
    h.wait_until("the rider set down on the orbital anchor", SERVER, |w| {
        set_down_at(w, orbital, Frame::Station(0))
    });
    assert!(local_player(h.world()).health >= health, "unhurt up");
    // its view come back to its eyes
    h.frames(20);

    // the stone came into the part received of the dock up there
    open_dock(&mut h, up_dock);
    h.wait_until("the stone come up the thread", SERVER, |w| {
        let world = w.resource::<ClientWorldMap>();
        world.blocks.container(up_dock).is_some_and(|dock| {
            dock.slots[RECEIVED_SLOTS]
                .iter()
                .flatten()
                .any(|stack| stack.item_id == ItemId::Stone)
        })
    });
    h.press(KeyCode::KeyE);
    h.frames(3);

    // and down again, standing on the ground, unhurt by the way down
    call_the_cabin(&mut h, orbital);
    h.wait_until("the rider set down on the ground anchor", SERVER, |w| {
        set_down_at(w, ground, Frame::Earth) && local_player(w).on_ground
    });
    h.frames(20);
    let me = local_player(h.world());
    assert!(
        me.health >= health,
        "unhurt down: {} of {health}",
        me.health
    );
    assert!(me.on_ground, "standing at {}", me.position);
}
