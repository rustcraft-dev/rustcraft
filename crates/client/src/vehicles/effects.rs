//! What the vehicles throw into the air (`docs/rfcs/vehicles.md`, Client): the smoke of their
//! engines at work (never of their electric motors), the flame of their thrusters and the bigger
//! one of their rocket nozzles, the small white one of their maneuvering thrusters, the cyan glow of their ion thrusters fed with power
//! (`docs/rfcs/electricity-aboard.md`, A10), the spray off the bow of a hull making way or
//! plunging into a swell (`sea`), the
//! dust of their wheels on the ground, their crashes (`VehicleNews::Crashed`), and the dark smoke and the sparks of the modules broken down. Drawn for every vehicle near the camera, from the controls and the
//! motion the server tells.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use rand::Rng;
use shared::messages::vehicle::VehicleNews;
use shared::players::Player;
use shared::vehicles::crash::is_wreck;
use shared::vehicles::flight::{Axes, Way};
use shared::vehicles::parts::{parts_of, Part, PartKind};
use shared::vehicles::{gravity_at, modules, Vehicle, VehicleId, FACES, MAX_VEHICLE_SPEED};
use shared::world::liquid::liquid_height;
use shared::world::{BlockId, ChunkMap};

use super::sea::{self, Hull, SeaNow};
use super::{plumes, VehicleNewsSeen};
use crate::player::CurrentPlayerMarker;
use crate::portal::particles::spawn_particle;
use crate::ui::hud::minimap::colors::MinimapColors;
use crate::world::tnt::{shake_of, CameraShake};
use crate::world::ClientWorldMap;

/// How far from the camera a vehicle throws anything, in blocks.
const SEEN_FROM: f32 = 64.0;
/// Puffs a second of an engine at full throttle, and idle under its driver.
const SMOKE_RATE: f32 = 10.0;
/// Specks a second of a thruster's flame at full throttle.
const FLAME_RATE: f32 = 40.0;
/// How much bigger, longer and thicker the plume of a rocket nozzle is than a thruster's flame.
const PLUME_SCALE: f32 = 2.0;
/// How much smaller the glow of an ion thruster is than a thruster's flame.
const ION_SCALE: f32 = 0.6;
/// And that of a maneuvering thruster.
const PUFF_SCALE: f32 = 0.6;
/// How near the camera a flame may go, in blocks, over the size of its specks: nearer, a jet beside
/// a cockpit would cover the view of its pilot.
const CLEAR_OF_THE_EYE: f32 = 1.2;
/// Specks a second of spray, and of dust, at `FULL_SPEED` and over.
const SPRAY_RATE: f32 = 40.0;
/// How much more spray a bow throws in the strongest storm than on a calm sea, and how much a
/// second for each block/s it plunges into the water.
const ROUGH_SPRAY: f32 = 1.5;
const PLUNGE_SPRAY: f32 = 30.0;
/// How far back from its stem a bow throws spray, in blocks.
const BOW_LENGTH: f32 = 1.5;
const DUST_RATE: f32 = 20.0;
const FULL_SPEED: f32 = 12.0;
/// Puffs a second of a module broken down, the showers of sparks it throws a second, and the
/// sparks of each.
const FAULT_SMOKE_RATE: f32 = 16.0;
const SHOWERS_RATE: f32 = 1.2;
const SPARKS: usize = 9;
/// Below this speed, in blocks/s, a hull throws no spray and a wheel no dust.
const QUIET_SPEED: f32 = 2.0;
/// Pieces thrown by each block torn off, and the most blocks shown so.
const PIECES: usize = 6;
const MOST_TORN: usize = 16;
/// The sparks and the dust of a crash at full speed, and how far around it heaves the ground, as
/// the power of a blast, per block per second of its shock.
const CRASH_SPARKS: f32 = 60.0;
const CRASH_DUST: f32 = 90.0;
const HEAVES: f32 = 0.12;
/// The puffs of fire and smoke of tanks that blow up, per point of power of the blast, and
/// the colour of its fire.
const FIREBALL: f32 = 22.0;
const FIRE: [u8; 3] = [255, 140, 40];
/// What of its smoke a wreck gives: there are many.
const WRECK_SMOKES: f32 = 0.3;
/// The most engines, and wheels, of one vehicle that throw anything, and the most jets.
const MOST_SOURCES: usize = 6;
const MOST_JETS: usize = 36;

const SMOKE: [u8; 3] = [92, 90, 88];
const FLAME: [u8; 3] = [255, 150, 50];
/// Electricity's cyan (`tools/assetgen/generate_power_blocks.py`).
const SOOT: [u8; 3] = [38, 36, 36];
/// How far above the core of a funnel its smoke comes out, in blocks.
const FUNNEL_TOP: f32 = 2.2;
const SPARK: [u8; 3] = [255, 214, 130];
const ION_GLOW: [u8; 3] = [127, 232, 255];
const PUFF: [u8; 3] = [196, 222, 255];
const SPRAY: [u8; 3] = [230, 240, 245];

/// The meshes and materials of the particles, made once.
#[derive(Default)]
pub struct Looks {
    cube: Option<Handle<Mesh>>,
    colours: HashMap<[u8; 3], Handle<StandardMaterial>>,
}

impl Looks {
    fn cube(&mut self, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        self.cube
            .get_or_insert_with(|| meshes.add(Cuboid::from_length(1.0)))
            .clone()
    }

    fn material(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        colour: [u8; 3],
        glows: bool,
    ) -> Handle<StandardMaterial> {
        self.colours
            .entry(colour)
            .or_insert_with(|| {
                let base_color = Color::srgb_u8(colour[0], colour[1], colour[2]);
                materials.add(StandardMaterial {
                    base_color,
                    emissive: if glows {
                        base_color.to_linear() * 4.0
                    } else {
                        LinearRgba::BLACK
                    },
                    perceptual_roughness: 1.0,
                    unlit: glows,
                    ..default()
                })
            })
            .clone()
    }
}

/// The parts of a vehicle that throw anything, read again when its blocks change: its engines,
/// its jets, its wheels, and the cells of its hull with nothing under them.
#[derive(Default)]
pub struct Sources {
    revision: u64,
    axes: Axes,
    engines: Vec<Part>,
    /// Its thrusters, nozzles and ion thrusters, and the way each pushes.
    jets: Vec<(Part, Way)>,
    wheels: Vec<Part>,
    /// What of its hull the sea meets: spray is thrown off its bow.
    hull: Hull,
    /// For each module broken down, the middles of the open faces of its cells, and their ways out.
    faults: Vec<Vec<(Vec3, Vec3)>>,
    wreck: bool,
}

impl Sources {
    fn of(vehicle: &Vehicle) -> Self {
        let parts = parts_of(vehicle.blocks());
        let kind = |kind: PartKind| -> Vec<Part> {
            parts
                .iter()
                .filter(|part| part.kind == kind)
                .take(MOST_SOURCES)
                .copied()
                .collect()
        };
        let axes = Axes::of(&parts);
        Self {
            revision: vehicle.revision(),
            axes,
            engines: kind(PartKind::Engine),
            jets: parts
                .iter()
                // the engines drawn by a model have plumes of their own
                .filter(|part| !plumes::has_plume(part.kind))
                .filter_map(|part| Some((*part, axes.way_of(part)?)))
                .take(MOST_JETS)
                .collect(),
            wheels: kind(PartKind::Wheel),
            hull: Hull::of(vehicle),
            faults: faults_of(vehicle),
            wreck: is_wreck(vehicle),
        }
    }
}

/// Where each module of `vehicle` broken down smokes (`Sources::faults`).
fn faults_of(vehicle: &Vehicle) -> Vec<Vec<(Vec3, Vec3)>> {
    modules::cores(vehicle.blocks())
        .into_iter()
        .filter(|(_, block)| modules::is_faulty(block))
        .filter_map(|(at, block)| {
            let module = modules::Module::of(block.id)?;
            Some(
                module
                    .cells_at(at, &block)
                    .into_iter()
                    .flat_map(|cell| FACES.map(|way| (cell, way)))
                    .filter(|(cell, way)| vehicle.block(*cell + *way).is_none())
                    .map(|(cell, way)| (cell.as_vec3() + 0.5 + way.as_vec3() * 0.5, way.as_vec3()))
                    .collect::<Vec<_>>(),
            )
        })
        .filter(|faces| !faces.is_empty())
        .take(MOST_SOURCES)
        .collect()
}

/// How many particles to throw this frame at `rate` a second: the whole ones, and one more by
/// chance for what is left.
fn count(rate: f32, secs: f32, rng: &mut impl Rng) -> usize {
    let expected = (rate * secs).max(0.0);
    let whole = expected.floor();
    whole as usize + usize::from(rng.gen_range(0.0..1.0) < expected - whole)
}

/// How much the motion of a hull or a wheel going at `speed` blocks/s throws: none below
/// `QUIET_SPEED`, all at `FULL_SPEED`.
fn motion_share(speed: f32) -> f32 {
    ((speed - QUIET_SPEED) / (FULL_SPEED - QUIET_SPEED)).clamp(0.0, 1.0)
}

/// Whether the world block at `at` is a liquid's.
fn is_liquid(world: &ChunkMap, at: Vec3) -> bool {
    liquid_height(world, at.floor().as_ivec3()).is_some()
}

/// Throws the smoke, the flames, the spray and the dust of the vehicles near the camera.
#[allow(clippy::too_many_arguments)]
pub fn throw_particles(
    mut commands: Commands,
    time: Res<Time>,
    world: Res<ClientWorldMap>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    colours: Option<Res<MinimapColors>>,
    sea: Res<SeaNow>,
    mut looks: Local<Looks>,
    mut sources: Local<HashMap<VehicleId, Sources>>,
    (meshes, materials): (
        Option<ResMut<Assets<Mesh>>>,
        Option<ResMut<Assets<StandardMaterial>>>,
    ),
) {
    let (Some(mut meshes), Some(mut materials)) = (meshes, materials) else {
        return;
    };
    let Some(eye) = cameras.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    let vehicles = world.blocks.vehicles();
    sources.retain(|id, _| vehicles.contains(*id));
    let secs = time.delta_secs();
    let mut rng = rand::thread_rng();
    let cube = looks.cube(&mut meshes);
    for (id, vehicle) in vehicles.near(eye, SEEN_FROM) {
        let parts = sources
            .entry(id)
            .and_modify(|parts| {
                if parts.revision != vehicle.revision() {
                    *parts = Sources::of(vehicle);
                }
            })
            .or_insert_with(|| Sources::of(vehicle));
        let pose = vehicle.pose;
        let up = pose.dir_to_world(Vec3::Y);
        let controls = vehicle.controls;
        let throttle = if vehicle.has_fuel() {
            controls
                .forward
                .abs()
                .max(controls.turn.abs())
                .max(controls.rise.abs())
        } else {
            0.0
        };
        // the smoke of the engines at work, out of their tops, left behind; a ship's diesel puffs
        // bigger, darker smoke out of the top of its funnel while its screws turn
        for engine in &parts.engines {
            let (top, colour, size) = if engine.id == BlockId::ShipFunnel {
                let top = engine.centre() + engine.facing.as_vec3() * FUNNEL_TOP;
                let size = if controls.forward == 0.0 { 0.0 } else { 1.6 };
                (pose.to_world(top), SOOT, size)
            } else {
                (pose.to_world(engine.centre() + Vec3::Y * 0.6), SMOKE, 1.0)
            };
            let smoke = looks.material(&mut materials, colour, false);
            for _ in 0..count(SMOKE_RATE * throttle * size, secs, &mut rng) {
                let drift = Vec3::new(rng.gen_range(-0.3..0.3), 0.0, rng.gen_range(-0.3..0.3));
                commands.queue(spawn_particle(
                    cube.clone(),
                    smoke.clone(),
                    top + drift * 0.3,
                    rng.gen_range(0.8..1.4) * size,
                    rng.gen_range(0.15..0.3) * size,
                    up * rng.gen_range(1.2..2.0) + drift + vehicle.velocity * 0.4,
                ));
            }
        }
        // the flame of the jets, out of their mouths, as hard as each pushes
        for (jet, way) in &parts.jets {
            let push = push_of(vehicle, &parts.axes, jet, *way);
            if push <= 0.0 {
                continue;
            }
            let (scale, colour) = match jet.kind {
                PartKind::Nozzle => (PLUME_SCALE, FLAME),
                PartKind::Maneuvering => (PUFF_SCALE, PUFF),
                PartKind::IonThruster => (ION_SCALE, ION_GLOW),
                _ => (1.0, FLAME),
            };
            let flame = looks.material(&mut materials, colour, true);
            let out = pose.dir_to_world(jet.facing.as_vec3());
            let nozzle = pose.to_world(jet.centre()) + out * 0.6;
            if passes_by(eye, nozzle, out * 2.0 * scale) < CLEAR_OF_THE_EYE + 0.3 * scale {
                continue;
            }
            for _ in 0..count(FLAME_RATE * scale * push, secs, &mut rng) {
                let spread = Vec3::new(
                    rng.gen_range(-1.0..1.0),
                    rng.gen_range(-1.0..1.0),
                    rng.gen_range(-1.0..1.0),
                );
                commands.queue(spawn_particle(
                    cube.clone(),
                    flame.clone(),
                    nozzle + spread * 0.15 * scale,
                    rng.gen_range(0.15..0.3) * scale,
                    rng.gen_range(0.12..0.25) * scale,
                    out * rng.gen_range(6.0..10.0) * scale + spread + vehicle.velocity,
                ));
            }
        }
        // the modules broken down: dark smoke out of their sides, and a shower of sparks at times
        let smokes = if parts.wreck { WRECK_SMOKES } else { 1.0 };
        for faces in &parts.faults {
            let soot = looks.material(&mut materials, SOOT, false);
            let spark = looks.material(&mut materials, SPARK, true);
            for _ in 0..count(FAULT_SMOKE_RATE * smokes, secs, &mut rng) {
                let (at, way) = faces[rng.gen_range(0..faces.len())];
                commands.queue(spawn_particle(
                    cube.clone(),
                    soot.clone(),
                    pose.to_world(at),
                    rng.gen_range(1.0..2.0),
                    rng.gen_range(0.3..0.7),
                    up * rng.gen_range(0.8..1.6) + pose.dir_to_world(way) * 0.5 + vehicle.velocity,
                ));
            }
            for _ in 0..count(SHOWERS_RATE * smokes, secs, &mut rng) {
                let (at, way) = faces[rng.gen_range(0..faces.len())];
                for _ in 0..SPARKS {
                    let spread = Vec3::new(
                        rng.gen_range(-1.0..1.0),
                        rng.gen_range(-1.0..1.0),
                        rng.gen_range(-1.0..1.0),
                    );
                    commands.queue(spawn_particle(
                        cube.clone(),
                        spark.clone(),
                        pose.to_world(at),
                        rng.gen_range(0.15..0.4),
                        rng.gen_range(0.07..0.15),
                        pose.dir_to_world(way) * rng.gen_range(2.0..5.0)
                            + spread * 2.0
                            + vehicle.velocity,
                    ));
                }
            }
        }
        let speed = vehicle.velocity.length();
        let share = motion_share(speed);
        // a hull going ahead, not astern nor sideways
        let making_way = motion_share(vehicle.velocity.dot(pose.dir_to_world(parts.hull.ahead)));
        // the spray of a hull in the water, off its bow at the waterline: thrown aside as it
        // makes way, the more the faster and the rougher the sea, and up as it plunges into a
        // swell
        if !parts.hull.keel.is_empty() {
            let ahead = parts.hull.ahead;
            let (bow, _) = parts.hull.end(ahead, BOW_LENGTH);
            let stem = bow.iter().map(|cell| cell.as_vec3() + 0.5).sum::<Vec3>() / bow.len() as f32;
            let stem = pose.to_world(stem - Vec3::Y * 0.5);
            let amplitude = sea.amplitude_at(&world.blocks, stem);
            let swell = sea.swell_at(&world.blocks, stem).unwrap_or_default();
            // the water as drawn: the skin of the sea, risen and fallen with the swell
            let water = sea::water_surface(&world.blocks, stem)
                .map(|surface| surface + swell.height)
                .filter(|surface| (stem.y - surface).abs() < 2.0 + amplitude);
            if let Some(surface) = water {
                let rough = sea::roughness(amplitude);
                let plunge = (swell.rise - vehicle.velocity_at(stem).y).max(0.0);
                let rate =
                    SPRAY_RATE * making_way * (1.0 + ROUGH_SPRAY * rough) + PLUNGE_SPRAY * plunge;
                let spray = looks.material(&mut materials, SPRAY, false);
                let side = pose.dir_to_world(Vec3::Y.cross(ahead).normalize_or(Vec3::X));
                for _ in 0..count(rate, secs, &mut rng) {
                    let cell = bow[rng.gen_range(0..bow.len())];
                    let at = pose.to_world(cell.as_vec3() + Vec3::new(0.5, 0.0, 0.5));
                    let out = if rng.gen_bool(0.5) { side } else { -side };
                    let lift = 0.6 + making_way + rough + plunge.min(2.0) * 0.5;
                    commands.queue(spawn_particle(
                        cube.clone(),
                        spray.clone(),
                        Vec3::new(at.x, surface + 0.1, at.z) + out * 0.4,
                        rng.gen_range(0.45..0.9),
                        rng.gen_range(0.08..0.2),
                        out * rng.gen_range(1.0..2.5) * (0.5 + making_way)
                            + Vec3::Y * rng.gen_range(1.5..3.0) * lift
                            + vehicle.velocity * 0.6,
                    ));
                }
            }
        }
        if share <= 0.0 {
            continue;
        }
        let back = -vehicle.velocity.normalize_or_zero();
        // the dust of the wheels rolling on the ground, of the colour of the ground
        for wheel in &parts.wheels {
            let at = pose.to_world(wheel.centre()) - up * 0.5;
            let Some(ground) = world
                .blocks
                .get_block((at - up * 0.6).floor().as_ivec3())
                .filter(|_| !is_liquid(&world.blocks, at - up * 0.6))
            else {
                continue;
            };
            let colour = colours
                .as_deref()
                .map_or([150, 130, 110], |colours| colours.get(ground.id));
            let dust = looks.material(&mut materials, colour, false);
            for _ in 0..count(
                DUST_RATE * share / parts.wheels.len() as f32 * 2.0,
                secs,
                &mut rng,
            ) {
                let spread = Vec3::new(
                    rng.gen_range(-1.0..1.0),
                    rng.gen_range(0.2..1.0),
                    rng.gen_range(-1.0..1.0),
                );
                commands.queue(spawn_particle(
                    cube.clone(),
                    dust.clone(),
                    at + spread * 0.2,
                    rng.gen_range(0.4..0.9),
                    rng.gen_range(0.06..0.12),
                    back * speed * 0.15 + spread * 0.8,
                ));
            }
        }
    }
}

/// How near `eye` a flame goes that comes out at `from` and goes `along`.
fn passes_by(eye: Vec3, from: Vec3, along: Vec3) -> f32 {
    let share = (eye - from).dot(along) / along.length_squared().max(1e-6);
    eye.distance(from + along * share.clamp(0.0, 1.0))
}

/// How hard `jet` pushes, `axes` being the vehicle's: as its group does (`Vehicle::throttles`),
/// but in a turn in the air, where only those that yaw the vehicle that way push, as the server
/// has it (`server::vehicles::forces`); an ion thruster only on the power aboard.
pub(super) fn push_of(vehicle: &Vehicle, axes: &Axes, jet: &Part, way: Way) -> f32 {
    if matches!(jet.kind, PartKind::IonThruster | PartKind::IonDrive) && !vehicle.powered {
        return 0.0;
    }
    let turn = vehicle.controls.turn;
    if turn != 0.0 && matches!(way, Way::Left | Way::Right) {
        if jet.kind == PartKind::Ring {
            return 0.0;
        }
        let ahead = (jet.centre() - vehicle.mass().centre).dot(axes.forward) >= 0.0;
        if (turn > 0.0) != (ahead == (way == Way::Right)) {
            return 0.0;
        }
    }
    vehicle.throttles[way.index()]
}

/// Shows the crashes: the camera shakes, more aboard; the pieces of the blocks broken fly, of
/// their colours, with sparks; and the ground rises in dust, of its own.
#[allow(clippy::too_many_arguments)]
pub fn show_crashes(
    mut commands: Commands,
    mut news: MessageReader<VehicleNewsSeen>,
    world: Res<ClientWorldMap>,
    player: Query<&Player, With<CurrentPlayerMarker>>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    colours: Option<Res<MinimapColors>>,
    (mut looks, mut shake): (Local<Looks>, ResMut<CameraShake>),
    (meshes, materials): (
        Option<ResMut<Assets<Mesh>>>,
        Option<ResMut<Assets<StandardMaterial>>>,
    ),
) {
    let (Some(mut meshes), Some(mut materials)) = (meshes, materials) else {
        news.clear();
        return;
    };
    let mut rng = rand::thread_rng();
    let eye = cameras.iter().next().map(GlobalTransform::translation);
    let aboard = player
        .single()
        .ok()
        .and_then(|player| Some(player.deck?.vehicle));
    for VehicleNewsSeen(news) in news.read() {
        let VehicleNews::Crashed {
            id,
            at,
            shock,
            blast,
            blocks,
        } = news
        else {
            continue;
        };
        let hard = shock / MAX_VEHICLE_SPEED;
        let distance = eye.map_or(0.0, |eye| eye.distance(*at));
        let shakes = if aboard == Some(*id) {
            0.25 + 1.2 * hard
        } else {
            shake_of(distance, shock * HEAVES) * hard.sqrt()
        };
        shake.trauma = shake.trauma.max(shakes).min(1.0);
        if distance > SEEN_FROM * 2.0 {
            continue;
        }
        let cube = looks.cube(&mut meshes);
        let any_way = |rng: &mut rand::rngs::ThreadRng| {
            Vec3::new(
                rng.gen_range(-1.0..1.0),
                rng.gen_range(-1.0..1.0),
                rng.gen_range(-1.0..1.0),
            )
        };
        let colour_of = |block| {
            colours
                .as_deref()
                .map_or([140, 110, 80], |colours| colours.get(block))
        };
        for &(at, block) in blocks.iter().take(MOST_TORN) {
            let material = looks.material(&mut materials, colour_of(block), false);
            for _ in 0..PIECES {
                let out = any_way(&mut rng) + Vec3::Y * 0.4;
                commands.queue(spawn_particle(
                    cube.clone(),
                    material.clone(),
                    at + out * 0.3,
                    rng.gen_range(0.8..1.8),
                    rng.gen_range(0.15..0.35),
                    out * rng.gen_range(3.0..7.0) * (1.0 + hard),
                ));
            }
        }
        let spark = looks.material(&mut materials, SPARK, true);
        for _ in 0..(CRASH_SPARKS * hard) as usize {
            let out = any_way(&mut rng) + Vec3::Y * 0.3;
            commands.queue(spawn_particle(
                cube.clone(),
                spark.clone(),
                *at + out * 0.5,
                rng.gen_range(0.2..0.7),
                rng.gen_range(0.06..0.16),
                out * rng.gen_range(6.0..16.0),
            ));
        }
        if let Some(power) = blast {
            let fire = looks.material(&mut materials, FIRE, true);
            let soot = looks.material(&mut materials, SOOT, false);
            for puff in 0..(FIREBALL * power) as usize {
                // the fire first, then the smoke it leaves, which lasts and rises
                let burns = puff % 5 < 3;
                let out = any_way(&mut rng).normalize_or(Vec3::Y);
                let up = -gravity_at(&world.blocks, *at).normalize_or_zero();
                let (material, lifetime, size, way) = if burns {
                    let way = (out + up * 0.5) * rng.gen_range(4.0..18.0);
                    (
                        &fire,
                        rng.gen_range(0.35..1.1),
                        rng.gen_range(0.8..2.2),
                        way,
                    )
                } else {
                    let way = (out + up * 1.2) * rng.gen_range(3.0..12.0);
                    (&soot, rng.gen_range(1.5..4.0), rng.gen_range(0.6..1.8), way)
                };
                commands.queue(spawn_particle(
                    cube.clone(),
                    material.clone(),
                    *at + out * rng.gen_range(0.0..power * 0.5),
                    lifetime,
                    size * power / 5.0,
                    way * power / 5.0,
                ));
            }
        }
        // what it hit, around where it did
        let ground = FACES
            .into_iter()
            .chain([IVec3::ZERO, IVec3::NEG_Y * 2])
            .find_map(|side| world.blocks.get_block(at.floor().as_ivec3() + side));
        let Some(ground) = ground else { continue };
        let dust = looks.material(&mut materials, colour_of(ground.id), false);
        let down = gravity_at(&world.blocks, *at).normalize_or(Vec3::NEG_Y);
        for _ in 0..(CRASH_DUST * hard) as usize {
            let way = any_way(&mut rng);
            // out along the ground, and up a little
            let out = (way - down * way.dot(down)).normalize_or_zero();
            let lift = -down * rng.gen_range(0.1..0.6);
            commands.queue(spawn_particle(
                cube.clone(),
                dust.clone(),
                *at + out * rng.gen_range(0.0..2.5),
                rng.gen_range(0.8..2.4),
                rng.gen_range(0.2..0.7) * (0.6 + hard),
                (out + lift) * rng.gen_range(2.0..14.0) * hard.max(0.2),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;

    use super::*;

    /// The bug caught: a pilot who sees nothing but the flames of the nozzles beside its cockpit.
    #[test]
    fn a_flame_is_near_the_eye_along_its_whole_way_and_not_behind_it() {
        let eye = Vec3::new(1.0, 2.0, 0.0);
        let up = Vec3::Y * 4.0;
        assert!((passes_by(eye, Vec3::ZERO, up) - 1.0).abs() < 1e-5);
        assert!((passes_by(eye, Vec3::Y * 4.0, up) - eye.distance(Vec3::Y * 4.0)).abs() < 1e-5);
        assert!((passes_by(eye, Vec3::ZERO, -up) - eye.length()).abs() < 1e-5);
    }

    #[test]
    fn a_rate_throws_as_many_particles_as_it_says_over_time() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(7);
        let thrown: usize = (0..600).map(|_| count(30.0, 1.0 / 60.0, &mut rng)).sum();
        // 10 s at 30 a second
        assert!((250..350).contains(&thrown), "{thrown}");
        assert_eq!(count(0.0, 1.0 / 60.0, &mut rng), 0);
    }

    #[test]
    fn a_slow_vehicle_throws_nothing_and_a_fast_one_all() {
        assert_eq!(motion_share(0.0), 0.0);
        assert_eq!(motion_share(QUIET_SPEED), 0.0);
        assert!(motion_share(6.0) > 0.0);
        assert_eq!(motion_share(100.0), 1.0);
    }
}
