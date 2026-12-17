//! The bench's menu (`ui::menus::bench`): the games of the network and the packs of the
//! content in a category each, the Abyss, opened on a new world in Creative at the edge of its
//! shaft (`server::bench`), and the world of the vehicles. The data folder of the tests is the checkout's: it has the
//! sources of the network's games and of the Abyss.

use accesskit::Role;
use bevy::prelude::*;

use super::harness::{Harness, SCREEN, SERVER};
use super::helpers::main_menu_with;
use super::locator::Locator as L;
use super::seed::GameFolder;
use crate::bench::{BENCH_VEHICLES, VEHICLES_PACK};
use crate::camera::CameraController;
use crate::constants::{INTERFACE_SETTINGS_PATH, VIDEO_SETTINGS_PATH};
use crate::i18n::tr;
use crate::player::CurrentPlayerMarker;
use crate::state::GameState;
use crate::ui::menus::bench::{BenchGameButton, BENCH_TITLE};
use crate::ui::menus::home::BENCH_LABEL;
use crate::world::ClientWorldMap;
use shared::players::game_mode::GameMode;
use shared::players::Player;

/// The bench's screen, opened from the home menu, where the developer mode shows it.
fn bench_menu() -> Harness {
    bench_menu_in(GameFolder::new())
}

/// The bench's screen of the game folder `folder`.
fn bench_menu_in(folder: GameFolder) -> Harness {
    let folder = folder.with_file(INTERFACE_SETTINGS_PATH, "(developer_mode: true)");
    let mut h = main_menu_with(folder);
    h.click_when_ready(&L::role(Role::Button, tr(BENCH_LABEL)));
    h.wait_for(&L::text(tr(BENCH_TITLE)), SCREEN);
    h.frames(2);
    h
}

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_bench_lists_the_network_and_the_content_packs_apart() {
    let mut h = bench_menu();
    for title in ["bench.network", "bench.worlds"] {
        assert!(h.is_visible(&L::text(tr(title))), "{title}");
    }
    // the lobby first
    assert!(
        h.focus_label()
            .is_some_and(|label| label.starts_with("Lobby")),
        "{:?}",
        h.focus_label()
    );
    assert_eq!(h.find(&L::text_containing("The Abyss · ")).len(), 1);
    h.hover_at(Vec2::ZERO);
    h.snapshot("bench");
}

/// The Abyss's mods are those of the data folder, built by `just build-mods`.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_abyss_opens_from_the_bench_in_creative_looking_into_the_shaft() {
    let abyss = shared::paths::source_assets().join("content/abyss");
    server::mods::testing::assert_built(&abyss);
    let mut h = bench_menu();
    h.click(&L::text_containing("The Abyss · "));
    h.wait_for_game_state(GameState::Game, SERVER);
    // turned to the shaft at its first input: the pitch of the rim, down
    h.wait_until("the look into the shaft", SERVER, |w| {
        let mut cameras = w.try_query::<&CameraController>();
        cameras.as_mut().is_some_and(|cameras| {
            cameras
                .iter(w)
                .any(|camera| (camera.angle_y - 0.35).abs() < 1e-3)
        })
    });
    h.wait_until("the game mode", SERVER, |w| {
        let mut players = w.try_query_filtered::<&Player, With<CurrentPlayerMarker>>();
        players.as_mut().is_some_and(|players| {
            players
                .iter(w)
                .any(|player| player.game_mode == GameMode::Creative)
        })
    });
    h.frames(120);
    h.snapshot("abyss_rim");
}

/// The world of the vehicles opens from the bench, its player in Creative before the vehicles,
/// which the client is sent. The Space's mods are those of the data folder, built by `just
/// build-mods`.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_vehicles_open_from_the_bench_in_creative_before_them() {
    let space = shared::paths::source_assets()
        .join("content")
        .join(VEHICLES_PACK);
    server::mods::testing::assert_built(&space);
    // far enough for the whole row in the snapshot
    let folder = GameFolder::new().with_file(VIDEO_SETTINGS_PATH, "(render_distance: 8)");
    let mut h = bench_menu_in(folder);
    let world = h.world_mut();
    let mut buttons = world.query::<(Entity, &BenchGameButton)>();
    let vehicles = buttons
        .iter(world)
        .find(|(_, button)| button.0 == BENCH_VEHICLES)
        .map(|(entity, _)| entity)
        .expect("the button of the vehicles");
    h.click_entity(vehicles, MouseButton::Left);
    h.wait_for_game_state(GameState::Game, SERVER);
    // turned to the vehicles at its first input
    let pitch = server::vehicles::showground::LOOK_PITCH;
    h.wait_until("the look at the vehicles", SERVER, |w| {
        let mut cameras = w.try_query::<&CameraController>();
        cameras.as_mut().is_some_and(|cameras| {
            cameras
                .iter(w)
                .any(|camera| (camera.angle_y - pitch).abs() < 1e-3)
        })
    });
    h.wait_until("the vehicles", SERVER, |w| {
        w.get_resource::<ClientWorldMap>()
            .is_some_and(|world| !world.blocks.vehicles().is_empty())
    });
    // the Space's mods ran: the Moon and the planets for the ships to reach
    h.wait_until("the planets", SERVER, |w| {
        w.get_resource::<ClientWorldMap>()
            .and_then(|world| world.blocks.solar().map(|solar| !solar.planets.is_empty()))
            .unwrap_or(false)
    });
    h.wait_until("the game mode", SERVER, |w| {
        let mut players = w.try_query_filtered::<&Player, With<CurrentPlayerMarker>>();
        players.as_mut().is_some_and(|players| {
            players
                .iter(w)
                .any(|player| player.game_mode == GameMode::Creative)
        })
    });
    h.frames(120);
    h.snapshot("vehicles");
}

/// A boat of the showground's basin: what it is, its vehicle, the middle of its box and its size.
type Boat = (&'static str, shared::vehicles::VehicleId, Vec3, Vec3);

/// The showground of the vehicles, opened from the bench, at noon in clear weather, and its boats.
fn into_the_basin() -> (Harness, Vec<Boat>) {
    use shared::world::BlockId;

    let space = shared::paths::source_assets()
        .join("content")
        .join(VEHICLES_PACK);
    server::mods::testing::assert_built(&space);
    let folder = GameFolder::new().with_file(VIDEO_SETTINGS_PATH, "(render_distance: 8)");
    let mut h = bench_menu_in(folder);
    let world = h.world_mut();
    let mut buttons = world.query::<(Entity, &BenchGameButton)>();
    let vehicles = buttons
        .iter(world)
        .find(|(_, button)| button.0 == BENCH_VEHICLES)
        .map(|(entity, _)| entity)
        .expect("the button of the vehicles");
    h.click_entity(vehicles, MouseButton::Left);
    h.wait_for_game_state(GameState::Game, SERVER);
    h.wait_until("the vehicles", SERVER, |w| {
        w.get_resource::<ClientWorldMap>()
            .is_some_and(|world| !world.blocks.vehicles().is_empty())
    });
    h.resize(1600, 900);
    h.hide_the_view_model();
    h.command("/time set noon");
    h.command("/weather clear");
    h.frames(60);

    // the boats, named by what they are built of, with their boxes
    let named = |blocks: &[BlockId]| {
        let has = |id| blocks.contains(&id);
        if has(BlockId::SailMast) {
            Some("schooner")
        } else if has(BlockId::LargeBow) {
            Some("coaster")
        } else if has(BlockId::Wheelhouse) {
            Some("trawler")
        } else if has(BlockId::SmallBow) {
            Some("motorboat")
        } else if has(BlockId::OutboardMotor) {
            Some("raft")
        } else {
            None
        }
    };
    let boats: Vec<Boat> = {
        let world = h.world().resource::<ClientWorldMap>();
        world
            .blocks
            .vehicles()
            .iter()
            .filter_map(|(id, vehicle)| {
                let ids: Vec<BlockId> = vehicle.blocks().map(|(_, block)| block.id).collect();
                let (lo, hi) = vehicle.world_box()?;
                Some((named(&ids)?, id, (lo + hi) / 2.0, hi - lo))
            })
            .collect()
    };
    assert!(!boats.is_empty(), "the boats of the basin");
    (h, boats)
}

/// The player stands near the eye, for its chunks, and a camera of its own takes the picture.
fn boat_shot(h: &mut Harness, name: &str, eye: Vec3, at: Vec3) {
    h.command(&format!("/tp {} {} {}", eye.x, eye.y, eye.z));
    h.frames(60);
    super::places::shoot(h, name, eye, at, Vec3::Y);
}

/// Not a check: each boat of the showground's basin seen from the air off its bow, at noon, its
/// holds from inside, then the whole basin with every boat's controls held on the client's copies (sails set, engines
/// running), for a look at the naval modules as drawn.
#[test]
#[ignore = "review: UI_SNAPSHOTS=1 cargo test -p client --lib the_boats_in_the_basin -- --ignored"]
fn the_boats_in_the_basin() {
    use shared::vehicles::flight::Way;
    use shared::vehicles::Controls;

    let (mut h, boats) = into_the_basin();
    let shot = boat_shot;
    for (name, _, centre, size) in boats.clone() {
        let far = size.length() * 0.95 + 6.0;
        let eye = centre + Vec3::new(-0.85, 0.42, -0.75).normalize() * far;
        shot(&mut h, &format!("boat-{name}"), eye, centre);
        let eye = centre + Vec3::new(-0.9, 0.3, 0.8).normalize() * far;
        shot(&mut h, &format!("boat-{name}-stern"), eye, centre);
    }

    // below deck: each hold seen from one end to the other, at the height of the eyes, and the
    // foot of its companion's ladder
    let holds: Vec<(&str, Vec<(Vec3, Vec3)>)> = {
        let world = h.world().resource::<ClientWorldMap>();
        world
            .blocks
            .vehicles()
            .iter()
            .filter_map(|(id, vehicle)| {
                let name = boats.iter().find(|boat| boat.1 == id)?.0;
                let views = vehicle.holds().boxes().iter().flat_map(|(lo, hi)| {
                    let (lo, hi) = (lo.as_vec3(), (*hi + IVec3::ONE).as_vec3());
                    let x = (lo.x + hi.x) / 2.0;
                    let ends = [(lo.z + 0.3, hi.z), (hi.z - 0.3, lo.z)];
                    ends.map(|(from, to)| {
                        let eye = Vec3::new(x, lo.y + 1.6, from);
                        let at = Vec3::new(x, lo.y + 0.9, to);
                        (vehicle.pose.to_world(eye), vehicle.pose.to_world(at))
                    })
                });
                Some((name, views.collect()))
            })
            .collect()
    };
    for (name, views) in holds {
        for (rank, (eye, at)) in views.into_iter().enumerate() {
            shot(&mut h, &format!("hold-{name}-{rank}"), eye, at);
        }
    }

    // the whole basin, every boat under way as drawn
    let middle = boats.iter().map(|(_, _, c, _)| *c).sum::<Vec3>() / boats.len() as f32;
    let spread = boats
        .iter()
        .map(|(_, _, c, s)| (*c - middle).length() + s.length() / 2.0)
        .fold(0.0, f32::max);
    let eye = middle + Vec3::new(-0.7, 0.45, 0.75).normalize() * (spread * 1.6 + 10.0);
    for _ in 0..90 {
        let mut world = h.world_mut().resource_mut::<ClientWorldMap>();
        for (_, vehicle) in world.blocks.vehicles_mut().iter_mut() {
            vehicle.controls = Controls {
                forward: 1.0,
                turn: 0.6,
                ..Controls::IDLE
            };
            vehicle.throttles[Way::Ahead.index()] = 1.0;
        }
        h.frames(1);
    }
    shot(&mut h, "basin-under-way", eye, middle);
}

/// Not a check: the boats of the basin painted in each livery on the client's copies, two by two
/// rounds, each seen off its bow and its stern, for a look at the liveries as drawn.
#[test]
#[ignore = "review: UI_SNAPSHOTS=1 cargo test -p client --lib the_boats_in_liveries -- --ignored"]
fn the_boats_in_liveries() {
    use shared::vehicles::naval::{is_painted, Livery};

    let (mut h, boats) = into_the_basin();
    // each round gives each boat the next livery, so that each is seen on boats of every size
    for round in 0..2 {
        let mut painted = Vec::new();
        for (k, (name, id, centre, size)) in boats.iter().enumerate() {
            let livery = Livery::ALL[(k + round * 3) % Livery::ALL.len()];
            let mut world = h.world_mut().resource_mut::<ClientWorldMap>();
            let Some(vehicle) = world.blocks.vehicles_mut().get_mut(*id) else {
                continue;
            };
            let cores: Vec<_> = vehicle
                .blocks()
                .filter(|(_, block)| is_painted(block.id))
                .collect();
            if cores.is_empty() {
                continue;
            }
            for (cell, block) in cores {
                vehicle.set_block(cell, Some(livery.on(block))).unwrap();
            }
            painted.push((format!("{name}-{livery:?}").to_lowercase(), *centre, *size));
        }
        h.frames(30);
        for (name, centre, size) in painted {
            // nearer than the basin's pictures: the paint, not the boat in its setting
            let far = size.length() * 0.55 + 3.0;
            let eye = centre + Vec3::new(-0.85, 0.42, -0.75).normalize() * far;
            boat_shot(&mut h, &format!("livery-{name}"), eye, centre);
            let eye = centre + Vec3::new(-0.9, 0.3, 0.8).normalize() * far;
            boat_shot(&mut h, &format!("livery-{name}-stern"), eye, centre);
        }
    }
}

/// Not a check: the schooner of the basin under sail, seen off its quarter, off its bow and low
/// over the water, in fair weather then in a thunderstorm, its sails reefed and the wind
/// streaking the water, for a look at the sails, the foresails, the pennant and the streaks as
/// drawn.
#[test]
#[ignore = "review: UI_SNAPSHOTS=1 cargo test -p client --lib the_boats_in_the_wind -- --ignored"]
fn the_boats_in_the_wind() {
    use shared::vehicles::Controls;

    let (mut h, boats) = into_the_basin();
    let (_, id, centre, size) = *boats
        .iter()
        .find(|(name, ..)| *name == "schooner")
        .expect("the schooner in the basin");
    let (ahead, length) = {
        let world = h.world().resource::<ClientWorldMap>();
        let pose = world.blocks.vehicles().get(id).expect("the schooner").pose;
        let ahead = pose.dir_to_world(Vec3::NEG_Z).with_y(0.0).normalize();
        (ahead, size.dot(ahead.abs()))
    };
    let bow = centre + ahead * (length * 0.42) + Vec3::Y * 3.0;
    // the sails set on the client's copies, for as many frames
    let sailing = |h: &mut Harness, frames: usize| {
        for _ in 0..frames {
            let mut world = h.world_mut().resource_mut::<ClientWorldMap>();
            for (_, vehicle) in world.blocks.vehicles_mut().iter_mut() {
                vehicle.controls = Controls {
                    forward: 1.0,
                    ..Controls::IDLE
                };
            }
            h.frames(1);
        }
    };
    let far = size.length() * 0.75 + 4.0;
    let views = [
        ("quarter", Vec3::new(-0.9, 0.35, 0.8)),
        ("bow", Vec3::new(0.85, 0.3, -0.8)),
        ("low", Vec3::new(-0.7, 0.1, 0.7)),
    ];
    for weather in ["clear", "thunder"] {
        h.command(&format!("/weather {weather}"));
        for (view, way) in views {
            let eye = centre + way.normalize() * far;
            h.command(&format!("/tp {} {} {}", eye.x, eye.y, eye.z));
            sailing(&mut h, 150);
            super::places::shoot(
                &mut h,
                &format!("wind-{weather}-{view}"),
                eye,
                centre + Vec3::Y * 3.0,
                Vec3::Y,
            );
        }
        // the foresails and the foremast, near
        let eye = bow + ahead.cross(Vec3::Y) * 9.0 - ahead * 3.0 + Vec3::Y * 2.0;
        h.command(&format!("/tp {} {} {}", eye.x, eye.y, eye.z));
        sailing(&mut h, 150);
        super::places::shoot(
            &mut h,
            &format!("wind-{weather}-bow-near"),
            eye,
            bow,
            Vec3::Y,
        );
    }
}
