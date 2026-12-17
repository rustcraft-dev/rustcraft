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
        if has(BlockId::PressureBow) {
            Some("submarine")
        } else if has(BlockId::DivingBell) {
            Some("tender")
        } else if has(BlockId::SternRamp) {
            Some("ferry")
        } else if has(BlockId::GreatBow) {
            Some("liner")
        } else if has(BlockId::SailMast) {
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
    let found = |h: &Harness| -> Vec<Boat> {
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
    // the row of boats runs east out of the view: along it until no other comes in sight
    let mut boats = found(&h);
    while let Some(east) = boats.iter().max_by(|a, b| a.2.x.total_cmp(&b.2.x)) {
        let at = east.2 + Vec3::new(east.3.x + 32.0, 8.0, 0.0);
        h.command(&format!("/tp {} {} {}", at.x, at.y, at.z));
        h.frames(120);
        let more = found(&h);
        if more.len() <= boats.len() {
            break;
        }
        boats = more;
    }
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

/// A sea dug east of the boats of the basin, as deep as the swell's open water, cleared above:
/// the cell of the middle of its surface.
fn open_sea(h: &mut Harness, boats: &[Boat]) -> IVec3 {
    use shared::vehicles::swell::water_top;

    let (east, keel) = boats
        .iter()
        .fold((f32::MIN, Vec3::ZERO), |(east, _), boat| {
            let keel = boat.2 - Vec3::Y * (boat.3.y / 2.0 - 0.5);
            (east.max(boat.2.x + boat.3.x / 2.0), keel)
        });
    // the basin's chunks known about the player
    h.command(&format!("/tp {} {} {}", keel.x, keel.y + 12.0, keel.z));
    h.wait_until("the basin's water", SERVER, |w| {
        let world = w.resource::<ClientWorldMap>();
        water_top(&world.blocks, keel, 8).is_some()
    });
    let top = {
        let world = h.world().resource::<ClientWorldMap>();
        let column: Vec<_> = (-10..10)
            .map(|dy| {
                let cell = keel.floor().as_ivec3() + IVec3::Y * dy;
                (dy, world.blocks.get_block(cell).map(|b| b.id))
            })
            .collect();
        water_top(&world.blocks, keel, 8)
            .unwrap_or_else(|| panic!("the water of the basin at {keel}: {column:?} {boats:?}"))
    };
    let centre = IVec3::new(east as i32 + 64, top.y, keel.z as i32);
    let half = IVec3::new(56, 0, 56);
    let fill = |h: &mut Harness, a: IVec3, b: IVec3, block: &str| {
        h.command(&format!(
            "/fill {} {} {} {} {} {} {block} solid cuboid",
            a.x, a.y, a.z, b.x, b.y, b.z
        ));
    };
    fill(
        h,
        centre - half + IVec3::Y,
        centre + half + IVec3::Y * 16,
        "air",
    );
    fill(h, centre - half - IVec3::Y * 11, centre + half, "water");
    centre
}

/// Not a check: a motorboat on a sea dug beside the showground, deep and wide enough for the
/// whole swell, driven round in fair weather then in a thunderstorm: its bow spray and the foam
/// of its wake seen from beside and from above, the wake left lingering once it stops, and the
/// boat rocking at rest in the storm.
#[test]
#[ignore = "review: UI_SNAPSHOTS=1 cargo test --release -p client --lib the_boats_make_way -- --ignored"]
fn the_boats_make_way() {
    use super::mobs::{look_at, right_click};
    use crate::vehicles::VehicleMeshes;
    use shared::world::BlockId;

    let (mut h, boats) = into_the_basin();
    let centre = open_sea(&mut h, &boats);
    let player = |w: &World| {
        let mut players = w
            .try_query_filtered::<&Player, With<CurrentPlayerMarker>>()
            .unwrap();
        players.single(w).unwrap().clone()
    };
    if !player(h.world()).is_flying {
        h.press(KeyCode::KeyF);
    }
    let stand = centre.as_vec3() + Vec3::new(0.5, 4.0, 12.0);
    h.command(&format!("/tp {} {} {}", stand.x, stand.y, stand.z));
    h.wait_until("at the sea", SERVER, |w| {
        player(w).position.distance(stand) < 2.0
    });
    h.frames(120);
    look_at(&mut h, stand + Vec3::new(0.0, -3.0, -10.0));
    h.frames(5);
    let before: Vec<_> = {
        let world = h.world().resource::<ClientWorldMap>();
        world.blocks.vehicles().ids().collect()
    };
    h.command("/vehicle spawn motorboat");
    let spawned = |w: &World| {
        let meshes = w.resource::<VehicleMeshes>();
        let world = w.resource::<ClientWorldMap>();
        let vehicles = world.blocks.vehicles();
        vehicles
            .ids()
            .find(|id| meshes.root(*id).is_some() && !before.contains(id))
    };
    h.wait_until("the motorboat drawn", SERVER, |w| spawned(w).is_some());
    let id = spawned(h.world()).unwrap();
    h.frames(120);
    let of_boat = |w: &World| {
        let world = w.resource::<ClientWorldMap>();
        let boat = world.blocks.vehicles().get(id).expect("the motorboat");
        let (seat, _) = boat
            .blocks()
            .find(|(_, block)| block.id == BlockId::HelmSeat)
            .expect("its helm seat");
        (
            boat.pose.to_world(seat.as_vec3() + 0.5),
            boat.pose,
            boat.velocity,
        )
    };
    // seated at its helm, as a player boards it: a right click on the seat from beside it
    for attempt in 0.. {
        if attempt == 4 {
            h.snapshot("not-seated");
            panic!("not seated at the helm");
        }
        let (seat, pose, _) = of_boat(h.world());
        let eye = seat + pose.dir_to_world(Vec3::new(2.0, 1.0, 0.5));
        h.command(&format!("/tp {:.3} {:.3} {:.3}", eye.x, eye.y, eye.z));
        h.frames(60);
        look_at(&mut h, seat);
        h.frames(3);
        right_click(&mut h);
        h.frames(60);
        if player(h.world()).sitting.is_some() {
            break;
        }
    }

    let sea = centre.as_vec3() + Vec3::new(0.5, 1.0, 0.5);
    let shots = |h: &mut Harness, name: &str| {
        // round and round on the sea
        h.key_down(KeyCode::KeyW);
        h.key_down(KeyCode::KeyD);
        h.wait_until("the motorboat under way", SERVER, |w| {
            of_boat(w).2.length() > 4.0
        });
        h.frames(60);
        let (at, pose, velocity) = of_boat(h.world());
        let back = -velocity
            .with_y(0.0)
            .normalize_or(pose.dir_to_world(Vec3::NEG_Z));
        let side = Vec3::Y.cross(back).normalize();
        super::places::shoot(
            h,
            &format!("{name}-spray"),
            at - back * 6.0 + side * 5.0 + Vec3::Y * 1.2,
            at - back * 2.0,
            Vec3::Y,
        );
        let (at, _, _) = of_boat(h.world());
        super::places::shoot(
            h,
            &format!("{name}-wake"),
            at + back * 16.0 + side * 4.0 + Vec3::Y * 10.0,
            at + back * 5.0,
            Vec3::Y,
        );
        h.frames(30);
        let above = sea + Vec3::Y * 40.0 + Vec3::Z * 0.1;
        let (at, _, _) = of_boat(h.world());
        super::places::shoot(h, &format!("{name}-wake-turning"), above, at, Vec3::NEG_Z);
        h.key_up(KeyCode::KeyD);
        h.key_up(KeyCode::KeyW);
        h.frames(90);
        super::places::shoot(h, &format!("{name}-wake-lingers"), above, at, Vec3::NEG_Z);
        let (at, pose, _) = of_boat(h.world());
        let side = pose.dir_to_world(Vec3::X);
        super::places::shoot(
            h,
            &format!("{name}-at-rest"),
            at + side * 9.0 + Vec3::Y * 1.5,
            at,
            Vec3::Y,
        );
    };
    shots(&mut h, "fair");
    h.command("/weather thunder");
    h.wait_until("the storm", SERVER, |w| {
        w.resource::<crate::world::weather::ClientWeather>().thunder > 0.95
    });
    // the swell of the server grows over half a minute
    let start = web_time::Instant::now();
    h.wait_until("the storm swell", SERVER, |_| {
        start.elapsed().as_secs() > 30
    });
    shots(&mut h, "storm");
}

/// Not a check: the trades of the sea on a sea dug beside the showground. A trawler spawned
/// there, its lifeboat lowered and its net shot by a player's right clicks, seen from off its
/// side, from astern and under the water; a crab pot dropped from the surface, its buoy and the
/// pot on the floor; and the chest of a harbour office, once a second one opened far enough
/// away, its contract crates in it and the tooltip of one.
#[test]
#[ignore = "review: UI_SNAPSHOTS=1 cargo test --release -p client --lib the_trades_of_the_sea -- --ignored"]
fn the_trades_of_the_sea() {
    use super::mobs::{look_at, right_click};
    use crate::vehicles::VehicleMeshes;
    use shared::players::inventory::CHEST_SLOT_START;
    use shared::vehicles::{lifeboat, trawl, VehicleId};
    use shared::world::{BlockData, BlockId};

    let (mut h, boats) = into_the_basin();
    let centre = open_sea(&mut h, &boats);
    let player = |w: &World| {
        let mut players = w
            .try_query_filtered::<&Player, With<CurrentPlayerMarker>>()
            .unwrap();
        players.single(w).unwrap().clone()
    };
    if !player(h.world()).is_flying {
        h.press(KeyCode::KeyF);
    }
    let stand = centre.as_vec3() + Vec3::new(0.5, 4.0, 12.0);
    h.command(&format!("/tp {} {} {}", stand.x, stand.y, stand.z));
    h.wait_until("at the sea", SERVER, |w| {
        player(w).position.distance(stand) < 2.0
    });
    h.frames(120);
    look_at(&mut h, stand + Vec3::new(0.0, -3.0, -10.0));
    h.frames(5);
    let drawn = |w: &World| -> Vec<VehicleId> {
        let meshes = w.resource::<VehicleMeshes>();
        let world = w.resource::<ClientWorldMap>();
        let ids = world.blocks.vehicles().ids();
        ids.filter(|id| meshes.root(*id).is_some()).collect()
    };
    let before = drawn(h.world());
    h.command("/vehicle spawn trawler");
    h.wait_until("the trawler drawn", SERVER, |w| {
        drawn(w).len() > before.len()
    });
    let ship = *drawn(h.world())
        .iter()
        .find(|id| !before.contains(id))
        .unwrap();
    h.frames(240);
    // the core of the module `id` of the trawler as the client has it, and where it is
    let module = |w: &World, id: BlockId| -> (IVec3, BlockData, Vec3) {
        let world = w.resource::<ClientWorldMap>();
        let vehicle = world.blocks.vehicles().get(ship).expect("the trawler");
        let (cell, block) = vehicle
            .blocks()
            .find(|(_, block)| block.id == id)
            .expect("the module aboard");
        (cell, block, vehicle.pose.to_world(cell.as_vec3() + 0.5))
    };
    let towards = |w: &World, local: Vec3| {
        let world = w.resource::<ClientWorldMap>();
        world
            .blocks
            .vehicles()
            .get(ship)
            .unwrap()
            .pose
            .dir_to_world(local)
    };
    // a module used by a right click from `off` it, in the trawler's frame, until `done`
    let use_module =
        |h: &mut Harness, id: BlockId, off: Vec3, done: &dyn Fn(&BlockData) -> bool| {
            for attempt in 0.. {
                assert!(attempt < 4, "{id:?} not used");
                let (_, _, at) = module(h.world(), id);
                let eye = at + towards(h.world(), off);
                h.command(&format!("/tp {:.3} {:.3} {:.3}", eye.x, eye.y, eye.z));
                h.frames(60);
                look_at(h, at);
                h.frames(3);
                right_click(h);
                h.frames(60);
                if done(&module(h.world(), id).1) {
                    break;
                }
            }
        };

    // the lifeboat lowered beside the ship, from the deck beside its chocks
    let before = drawn(h.world());
    use_module(
        &mut h,
        BlockId::Lifeboat,
        Vec3::new(1.0, 0.0, 0.0),
        &lifeboat::is_launched,
    );
    h.wait_until("the launch drawn", SERVER, |w| {
        drawn(w).len() > before.len()
    });
    h.frames(60);

    // the net shot from the gallows over the stern, from the deck ahead of them
    use_module(
        &mut h,
        BlockId::TrawlWinch,
        Vec3::new(0.0, 0.0, -2.5),
        &trawl::is_set,
    );

    // a crab pot dropped from the surface, off the bow
    h.command("/clear all");
    h.command("/give crab_pot 4");
    h.press(KeyCode::Digit1);
    let water = centre.as_vec3() + Vec3::new(-20.5, 0.5, -20.5);
    h.command(&format!(
        "/tp {} {} {}",
        water.x,
        water.y + 2.0,
        water.z + 2.5
    ));
    h.frames(60);
    look_at(&mut h, water);
    h.frames(3);
    right_click(&mut h);
    h.wait_until("the buoy", SERVER, |w| {
        let world = w.resource::<ClientWorldMap>();
        (-2..=2).any(|dy| {
            let cell = water.floor().as_ivec3() + IVec3::Y * dy;
            world
                .blocks
                .get_block(cell)
                .is_some_and(|b| b.id == BlockId::PotBuoy)
        })
    });

    // two harbour offices on stone landings a route apart, placed by the player
    let route = shared::world::harbour::SHORTEST_ROUTE as i32 + 16;
    let landing = |h: &mut Harness, at: IVec3| {
        // there first, for its chunks
        let eye = at.as_vec3() + Vec3::new(0.5, 1.0, 2.5);
        h.command(&format!("/tp {} {} {}", eye.x, eye.y, eye.z));
        h.wait_until("the landing's chunk", SERVER, |w| {
            let world = w.resource::<ClientWorldMap>();
            let chunk = shared::world::global_block_to_chunk_pos(&at);
            world.blocks.chunk(chunk).is_some() && player(w).position.distance(eye) < 2.0
        });
        h.frames(60);
        h.command(&format!(
            "/fill {} {} {} {} {} {} stone solid cuboid",
            at.x - 2,
            at.y - 1,
            at.z - 2,
            at.x + 2,
            at.y,
            at.z + 2
        ));
        h.command(&format!(
            "/fill {} {} {} {} {} {} air solid cuboid",
            at.x - 2,
            at.y + 1,
            at.z - 2,
            at.x + 2,
            at.y + 6,
            at.z + 2
        ));
        h.wait_until("the landing", SERVER, |w| {
            let world = w.resource::<ClientWorldMap>();
            world
                .blocks
                .get_block(at)
                .is_some_and(|b| b.id == BlockId::Stone)
        });
        h.frames(30);
    };
    let place = |h: &mut Harness, at: IVec3| {
        let office = at + IVec3::Y;
        for attempt in 0.. {
            assert!(attempt < 4, "no harbour office placed at {office}");
            look_at(h, at.as_vec3() + Vec3::new(0.5, 1.0, 0.5));
            h.frames(3);
            right_click(h);
            h.frames(30);
            let world = h.world().resource::<ClientWorldMap>();
            if world
                .blocks
                .get_block(office)
                .is_some_and(|b| b.id == BlockId::TradePost)
            {
                break;
            }
        }
    };
    h.command("/clear all");
    h.command("/give trade_post 2");
    h.press(KeyCode::Digit1);
    let home = centre + IVec3::new(30, 0, 30);
    let far = home + IVec3::new(route, 0, 0);
    landing(&mut h, far);
    place(&mut h, far);
    landing(&mut h, home);
    place(&mut h, home);
    // its chest opened empty-handed, once the office had a look at its register
    h.press(KeyCode::Digit9);
    h.frames(90);
    look_at(&mut h, home.as_vec3() + Vec3::new(0.5, 1.5, 0.5));
    h.frames(3);
    right_click(&mut h);
    h.frames(60);
    h.snapshot("trades-harbour-chest");
    let cell = h.center_of(&L::cell(CHEST_SLOT_START));
    h.move_cursor(cell);
    h.frames(30);
    h.snapshot("trades-harbour-crate-tooltip");
    h.press(KeyCode::Escape);
    h.frames(30);

    // the pictures, last: a shot leaves the player's camera without its controller
    boat_shot(
        &mut h,
        "trades-harbour-office",
        home.as_vec3() + Vec3::new(3.5, 2.5, 4.0),
        home.as_vec3() + Vec3::new(0.5, 1.5, 0.5),
    );
    boat_shot(
        &mut h,
        "trades-pot-buoy",
        water + Vec3::new(3.0, 2.0, 4.0),
        water,
    );
    let floor = water - Vec3::Y * 11.0;
    boat_shot(
        &mut h,
        "trades-pot-floor",
        floor + Vec3::new(2.5, 2.5, 3.5),
        floor,
    );
    let (_, _, chocks) = module(h.world(), BlockId::Lifeboat);
    let eye = chocks + towards(h.world(), Vec3::new(-14.0, 7.0, 6.0));
    boat_shot(&mut h, "trades-lifeboat-lowered", eye, chocks);
    let (_, _, gallows) = module(h.world(), BlockId::TrawlWinch);
    let eye = gallows + towards(h.world(), Vec3::new(9.0, 5.0, 10.0));
    let aft = gallows + towards(h.world(), Vec3::new(0.0, -1.5, 3.0));
    boat_shot(&mut h, "trades-trawl-shot", eye, aft);
    let eye = gallows + towards(h.world(), Vec3::new(7.0, -3.5, 6.0));
    boat_shot(&mut h, "trades-trawl-underwater", eye, aft);
}

/// Not a check: the great ships of the basin at work on the client's copies: the ferry's stern
/// ramp lowered, then the liner's deck crane through its lift, seen at moments of it, for a look
/// at the ramp's flap and the crane's jib, hook and load as drawn.
#[test]
#[ignore = "review: UI_SNAPSHOTS=1 cargo test -p client --lib the_big_ships_at_work -- --ignored"]
fn the_big_ships_at_work() {
    use shared::vehicles::{crane, ramp};
    use shared::world::BlockId;

    let (mut h, boats) = into_the_basin();
    for (name, id, centre, size) in boats {
        let mut world = h.world_mut().resource_mut::<ClientWorldMap>();
        let Some(vehicle) = world.blocks.vehicles_mut().get_mut(id) else {
            continue;
        };
        let worked: Vec<_> = vehicle
            .blocks()
            .filter(|(_, block)| matches!(block.id, BlockId::SternRamp | BlockId::DeckCrane))
            .collect();
        if worked.is_empty() {
            continue;
        }
        for (cell, block) in &worked {
            let level = if block.id == BlockId::SternRamp {
                block.level | ramp::LOWERED | 0b11
            } else {
                block.level | crane::BUSY
            };
            let mut block = *block;
            block.level = level;
            vehicle.set_block(*cell, Some(block)).unwrap();
        }
        let (cell, _) = worked[0];
        let at = vehicle.pose.to_world(cell.as_vec3() + Vec3::splat(0.5));
        let far = size.length() * 0.35 + 4.0;
        let eye = at + Vec3::new(-0.8, 0.5, 0.9).normalize() * far;
        // a lift takes `LIFT_SECONDS`: a picture at a few moments of it
        for (rank, wait) in [30, 90, 150, 150].into_iter().enumerate() {
            h.frames(wait);
            boat_shot(
                &mut h,
                &format!("at-work-{name}-{rank}"),
                eye,
                at.lerp(centre, 0.3),
            );
        }
    }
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

/// Not a check: the harbour of the showground's basin: a boat moored at the quay and its lines,
/// close on a line at its bollard, the buoy, the slipway and its gantry, at noon; then the quay
/// and the lighthouse by night, its beam sweeping.
#[test]
#[ignore = "review: UI_SNAPSHOTS=1 cargo test --release -p client --lib the_harbour -- --ignored"]
fn the_harbour() {
    use crate::vehicles::harbour::cells_of;
    use shared::vehicles::mooring::{bollard_point, cleat_point};
    use shared::world::BlockId;

    let (mut h, _) = into_the_basin();
    let moored: Vec<(Vec3, Vec3, Vec3)> = {
        let world = h.world().resource::<ClientWorldMap>();
        world
            .blocks
            .vehicles()
            .iter()
            .filter_map(|(_, vehicle)| {
                let line = vehicle.moorings.first()?;
                let (lo, hi) = vehicle.world_box()?;
                let post = bollard_point(line.post);
                Some(((lo + hi) / 2.0, post, cleat_point(vehicle, line.cleat)))
            })
            .collect()
    };
    assert!(!moored.is_empty(), "boats moored at the quay");
    let (boat, post, cleat) = moored[0];
    let off = (boat - post).with_y(0.0).normalize_or(Vec3::X);
    let side = off.cross(Vec3::Y);
    boat_shot(
        &mut h,
        "harbour-quay",
        boat + off * 16.0 + side * 6.0 + Vec3::Y * 8.0,
        (boat + post) / 2.0,
    );
    let middle = (post + cleat) / 2.0;
    boat_shot(
        &mut h,
        "harbour-line",
        middle + side * 3.0 + off * 5.0 + Vec3::Y * 2.5,
        middle,
    );

    // the buoy, the lighthouse, the slipway and its gantry, found in the chunks near the quay
    let find = |h: &Harness, id: BlockId| {
        let world = h.world().resource::<ClientWorldMap>();
        let mut cells = cells_of(&world.blocks, id, boat, 160.0);
        cells.sort_by(|a, b| {
            a.as_vec3()
                .distance(boat)
                .total_cmp(&b.as_vec3().distance(boat))
        });
        cells.first().map(|cell| cell.as_vec3() + 0.5)
    };
    if let Some(buoy) = find(&h, BlockId::MooringBuoy) {
        boat_shot(
            &mut h,
            "harbour-buoy",
            buoy + Vec3::new(5.0, 3.0, 4.0),
            buoy,
        );
    }
    let gantry = find(&h, BlockId::ShipGantry).expect("the gantry of the slipway");
    let slipway = find(&h, BlockId::Slipway).expect("the slipway");
    let way = (slipway - gantry).with_y(0.0).normalize_or(Vec3::Z);
    boat_shot(
        &mut h,
        "harbour-slipway",
        gantry - way * 6.0 + way.cross(Vec3::Y) * 10.0 + Vec3::Y * 9.0,
        gantry + way * 8.0,
    );
    let lantern = find(&h, BlockId::LighthouseLantern).expect("the lighthouse");
    let to_lantern = (lantern - boat).with_y(0.0).normalize_or(Vec3::X);
    let lighthouse_eye = lantern - to_lantern * 30.0 - to_lantern.cross(Vec3::Y) * 12.0;
    boat_shot(
        &mut h,
        "harbour-lighthouse",
        lighthouse_eye.with_y(lantern.y - 2.0),
        lantern - Vec3::Y * 5.0,
    );

    h.command("/time set midnight");
    h.frames(60);
    boat_shot(
        &mut h,
        "harbour-lighthouse-night",
        lighthouse_eye.with_y(lantern.y - 2.0),
        lantern - Vec3::Y * 5.0,
    );
    h.frames(30);
    boat_shot(
        &mut h,
        "harbour-lighthouse-night-later",
        lighthouse_eye.with_y(lantern.y + 6.0),
        lantern,
    );
    boat_shot(
        &mut h,
        "harbour-quay-night",
        boat + off * 16.0 + side * 6.0 + Vec3::Y * 8.0,
        (boat + post) / 2.0,
    );
}

/// Not a check: the submarine and the tender in the showground's pit. The submarine off its bow
/// and its stern, its hatch open (on the client's copy); then boarded through its room, dived from
/// its helm and let go under the surface: the helm's view with its depth gauge, its room, the boat
/// seen from the sea with its searchlight; blown back up and seen by night. The tender's bell
/// lowered by a right click on its davit, seen from the water, and from inside its air.
#[test]
#[ignore = "review: UI_SNAPSHOTS=1 cargo test --release -p client --lib under_the_sea -- --ignored"]
fn under_the_sea() {
    use super::mobs::{look_at, right_click};
    use shared::vehicles::{bell, submarine, VehicleId};
    use shared::world::BlockId;

    let (mut h, boats) = into_the_basin();
    let boat = |name: &str| *boats.iter().find(|boat| boat.0 == name).expect(name);
    let player = |w: &World| {
        let mut players = w
            .try_query_filtered::<&Player, With<CurrentPlayerMarker>>()
            .unwrap();
        players.single(w).unwrap().clone()
    };
    // a cell of a block of the vehicle `id`, in the world, and its box
    let cell_of = |w: &World, id: VehicleId, of: BlockId, offset: Vec3| {
        let world = w.resource::<ClientWorldMap>();
        let vehicle = world.blocks.vehicles().get(id).expect("the boat");
        let (cell, _) = vehicle
            .blocks()
            .find(|(_, block)| block.id == of)
            .unwrap_or_else(|| panic!("its {of:?}"));
        let (lo, hi) = vehicle.world_box().unwrap();
        (vehicle.pose.to_world(cell.as_vec3() + offset), (lo, hi))
    };
    // `places::shoot` takes the camera from the player: it is given back before a look
    let give_back_the_camera = |h: &mut Harness| {
        let world = h.world_mut();
        let camera = world
            .query_filtered::<Entity, With<Camera3d>>()
            .iter(world)
            .next()
            .unwrap();
        world.entity_mut(camera).insert(CameraController::default());
    };
    let (_, sub, centre, size) = boat("submarine");
    let far = size.length() * 0.8 + 4.0;
    let bow_eye = centre + Vec3::new(0.85, 0.42, -0.75).normalize() * far;
    boat_shot(&mut h, "sub-bow", bow_eye, centre);
    let stern_eye = centre + Vec3::new(0.9, 0.3, 0.8).normalize() * far;
    boat_shot(&mut h, "sub-stern", stern_eye, centre);

    // its hatch open, as drawn on the client's copy, then shut again
    let set_tower = |h: &mut Harness, open: bool| {
        let mut world = h.world_mut().resource_mut::<ClientWorldMap>();
        let vehicle = world.blocks.vehicles_mut().get_mut(sub).unwrap();
        let (cell, block) = vehicle
            .blocks()
            .find(|(_, block)| block.id == BlockId::ConningTower)
            .unwrap();
        let level = if open {
            block.level | submarine::HATCH_OPEN
        } else {
            block.level & !submarine::HATCH_OPEN
        };
        let block = shared::world::BlockData { level, ..block };
        vehicle.set_block(cell, Some(block)).unwrap();
    };
    set_tower(&mut h, true);
    h.frames(60);
    let (tower, _) = cell_of(h.world(), sub, BlockId::ConningTower, Vec3::splat(0.5));
    let eye = tower + Vec3::new(-6.0, 5.0, 7.0);
    boat_shot(&mut h, "sub-hatch-open", eye, tower);
    set_tower(&mut h, false);
    give_back_the_camera(&mut h);

    // into its room and seated at its helm
    let (seat, (_, surfaced_top)) = cell_of(h.world(), sub, BlockId::HelmSeat, Vec3::splat(0.5));
    let pose = {
        let world = h.world().resource::<ClientWorldMap>();
        world.blocks.vehicles().get(sub).unwrap().pose
    };
    for attempt in 0.. {
        if attempt == 4 {
            h.snapshot("sub-not-seated");
            panic!("not seated at the helm");
        }
        let stand = seat + pose.dir_to_world(Vec3::Z) + Vec3::Y * 0.2;
        h.command(&format!("/tp {:.3} {:.3} {:.3}", stand.x, stand.y, stand.z));
        h.frames(60);
        look_at(&mut h, seat);
        h.frames(3);
        right_click(&mut h);
        h.frames(60);
        if player(h.world()).sitting.is_some() {
            break;
        }
    }
    let ballast = |w: &World| {
        let world = w.resource::<ClientWorldMap>();
        world.blocks.vehicles().get(sub).unwrap().ballast
    };
    h.key_down(KeyCode::ShiftLeft);
    h.wait_until("the tanks flooded", SERVER, |w| ballast(w) > 0.95);
    // the key held down to the depth: let go, the submarine holds the depth it is at
    let height = surfaced_top.y - (centre.y - size.y / 2.0);
    h.wait_until("the submarine under", SERVER, |w| {
        cell_of(w, sub, BlockId::HelmSeat, Vec3::ZERO).1 .1.y < surfaced_top.y - height - 2.0
    });
    h.key_up(KeyCode::ShiftLeft);
    h.frames(240);
    let (seat, (lo, hi)) = cell_of(h.world(), sub, BlockId::HelmSeat, Vec3::splat(0.5));
    let pose = {
        let world = h.world().resource::<ClientWorldMap>();
        world.blocks.vehicles().get(sub).unwrap().pose
    };
    let ahead = pose.dir_to_world(Vec3::NEG_Z);
    look_at(&mut h, seat + ahead * 12.0 + Vec3::Y * 1.2);
    h.frames(30);
    h.snapshot("sub-helm");
    // the room aft of the helm
    let room = seat + Vec3::Y * 1.0 + ahead * 1.2;
    super::places::shoot(&mut h, "sub-room", room, room - ahead * 8.0, Vec3::Y);
    let side = pose.dir_to_world(Vec3::X);
    let middle = (lo + hi) / 2.0;
    let out = middle + side * 14.0 + ahead * 6.0 + Vec3::Y * 2.0;
    super::places::shoot(&mut h, "sub-under", out, middle, Vec3::Y);
    let (lamp, _) = cell_of(h.world(), sub, BlockId::Searchlight, Vec3::splat(0.5));
    let beam = lamp + ahead * 16.0 + side * 9.0 + Vec3::Y * 3.0;
    super::places::shoot(&mut h, "sub-searchlight", beam, lamp + ahead * 6.0, Vec3::Y);

    // blown back up, by night
    h.key_down(KeyCode::Space);
    h.wait_until("the tanks blown", SERVER, |w| ballast(w) < 0.05);
    h.wait_until("the submarine up", SERVER, |w| {
        cell_of(w, sub, BlockId::HelmSeat, Vec3::ZERO).1 .1.y > surfaced_top.y - 1.0
    });
    h.key_up(KeyCode::Space);
    h.command("/time set midnight");
    h.frames(120);
    let (lamp, _) = cell_of(h.world(), sub, BlockId::Searchlight, Vec3::splat(0.5));
    let night = lamp + ahead * 18.0 + side * 10.0 + Vec3::Y * 6.0;
    super::places::shoot(&mut h, "sub-night", night, lamp + ahead * 8.0, Vec3::Y);
    h.command("/time set noon");
    h.press(KeyCode::KeyF);
    h.frames(30);
    give_back_the_camera(&mut h);

    // the tender's bell, lowered by a right click on its davit
    let (_, tender, _, _) = boat("tender");
    let (davit, _) = cell_of(h.world(), tender, BlockId::DivingBell, Vec3::splat(0.5));
    let depth = |w: &World| {
        let world = w.resource::<ClientWorldMap>();
        let vehicle = world.blocks.vehicles().get(tender).unwrap();
        vehicle
            .blocks()
            .find(|(_, block)| block.id == BlockId::DivingBell)
            .map_or(0, |(_, block)| bell::depth_of(&block))
    };
    for attempt in 0.. {
        if attempt == 4 {
            h.snapshot("bell-not-lowered");
            panic!("the bell did not go down");
        }
        // on the deck, inboard of the davit, which swings its bell out over the stern
        let stand = davit + Vec3::new(0.0, 1.5, -2.5);
        h.command(&format!("/tp {:.3} {:.3} {:.3}", stand.x, stand.y, stand.z));
        h.frames(60);
        look_at(&mut h, davit);
        h.frames(3);
        right_click(&mut h);
        h.frames(60);
        if depth(h.world()) > 0 {
            break;
        }
    }
    h.frames(240);
    let air = {
        let world = h.world().resource::<ClientWorldMap>();
        let vehicle = world.blocks.vehicles().get(tender).unwrap();
        let cells = bell::air(vehicle);
        vehicle.pose.to_world(cells[0].as_vec3() + Vec3::splat(0.5))
    };
    super::places::shoot(
        &mut h,
        "bell-lowered",
        air + Vec3::new(9.0, 3.0, 7.0),
        air,
        Vec3::Y,
    );
    let cable = (davit + air) / 2.0;
    super::places::shoot(
        &mut h,
        "bell-cable",
        cable + Vec3::new(14.0, 2.0, 10.0),
        cable,
        Vec3::Y,
    );
    give_back_the_camera(&mut h);
    h.command(&format!("/tp {:.3} {:.3} {:.3}", air.x, air.y - 0.4, air.z));
    h.frames(120);
    h.snapshot("bell-inside");
}
