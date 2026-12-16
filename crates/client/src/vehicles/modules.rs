//! The modules of the ships as drawn (`shared::vehicles::modules`, `docs/rfcs/ship-modules.md`):
//! a model each, a child of its vehicle's entity, in place of its blocks, which the grid's mesh
//! leaves out. The nodes of a model move or glow by their name: `bell` is swung by the controls,
//! `heat` glows with the fire and cools slowly, `live` with the power aboard, `fold*` unfolds (a
//! leg near the ground, the panels of a solar wing), `glass` is clear, `curtain` is the air held
//! in an opening. The boats' (`Boats`): `spin` turns about its `y` with the throttle, both ways,
//! `rudder` and `swivel` about their `z` as the driver steers (an outboard's `spin` with its
//! `swivel`), `sail` about its `y` (the mast) to the trim the sea wind gives, and furls when it is
//! not set. Each has a twin of the same name with `_far` after it, of fewer voxels, drawn from far
//! (`swap_meshes`). A module broken down goes dark, smokes and sparks. A boat's hull or house
//! painted in a livery is drawn with its atlas painted again (`super::livery`), once a model and
//! a livery.

use bevy::gltf::{Gltf, GltfMaterial, GltfMesh, GltfNode};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use shared::vehicles::flight::{Axes, Way};
use shared::vehicles::links::Link;
use shared::vehicles::modules::{self, Module, MODULES};
use shared::vehicles::naval::{
    self, sea_wind, steer_sign, swing, Livery, OUTBOARD_SWIVEL, RUDDER_ANGLE,
};
use shared::vehicles::parts::{facing, parts_of, Part, PartKind};
use shared::vehicles::{stages, Vehicle, VehicleId, Vehicles};
use shared::world::{BlockData, BlockHitbox, BlockId, ChunkMap};

use super::effects::push_of;
use super::mesh::VehicleMeshes;
use crate::portal::PortalCamera;
use crate::world::solar::SolarClock;
use crate::world::ClientWorldMap;

/// How bright the lines of power and the hottest metal are, for the bloom of the shaders.
const LIVE_GLOW: f32 = 5.0;
const HEAT_GLOW: f32 = 7.0;
/// What is left of the glow of the lines on a vehicle without power.
const DEAD_GLOW: f32 = 0.03;
/// What the light of a connector, or of a port, is tinted by once another one is in reach, and
/// once it holds it.
const IN_REACH: LinearRgba = LinearRgba::rgb(1.0, 0.55, 0.02);
const LOCKED: LinearRgba = LinearRgba::rgb(0.05, 1.0, 0.15);
/// How fast the metal heats and cools, and how fast a throttle is followed, a share a second.
const HEATING: f32 = 1.1;
const COOLING: f32 = 0.22;
const THROTTLE_FOLLOW: f32 = 9.0;
/// The most a bell swings, in radians.
const GIMBAL: f32 = 0.11;
/// How far from the hull a folded leg lies, over its length.
const FOLDED_AWAY: f32 = 0.1;
/// How long a leg is once folded, over its length: its tubes slide into one another.
const FOLDED_LENGTH: f32 = 0.66;
/// How long a leg takes to fold, in seconds.
const FOLD_SECONDS: f32 = 1.8;
/// How far a panel of a solar wing slides from the one before, in blocks.
const PANEL_SLIDE: f32 = 2.0;
/// How far a module is drawn by its far model, in blocks, and how much nearer it turns back.
const FAR: f32 = 72.0;
const BACK: f32 = 8.0;
/// How fast a propeller of a boat turns at full throttle, in radians a second, and how fast a
/// rudder or an outboard follows the helm, a share a second.
const SPIN_RATE: f32 = 20.0;
const STEER_FOLLOW: f32 = 5.0;
/// The most a sail is let out from aft, in radians; how long it is furled, over its length; how
/// fast it follows its trim and is set or furled, a share a second.
const SAIL_OUT: f32 = 80.0 * std::f32::consts::PI / 180.0;
const FURLED: f32 = 0.12;
const SAIL_FOLLOW: f32 = 1.5;
/// The mark of the names of the far models.
pub(super) const FAR_NAME: &str = "_far";

/// A module drawn, a child of its vehicle's entity.
#[derive(Component, Debug)]
pub struct ShipModule {
    pub vehicle: VehicleId,
    pub part: Part,
    /// The way it pushes, if it is a jet, and the axes of its vehicle.
    way: Option<Way>,
    axes: Axes,
    model: usize,
    /// How hard it pushes as drawn, from 0 to 1.
    pub throttle: f32,
    /// How hot its metal is, and how far it is unfolded, from 0 to 1.
    heat: f32,
    out: f32,
    /// How its leg is turned once folded, in its own axes.
    folded: Quat,
    /// Whether it is broken down (`modules::FAULT`).
    pub faulty: bool,
    /// How far its rudder or its outboard is swung as drawn, in radians about its `z`.
    steer: f32,
    /// The livery it is painted in, none as built.
    livery: Option<Livery>,
}

impl ShipModule {
    /// The axes of its vehicle.
    pub(super) fn axes(&self) -> Axes {
        self.axes
    }
}

/// A module whose model is not loaded yet.
#[derive(Component)]
pub(super) struct Bare;

/// A node of a module that moves or glows.
#[derive(Component, Debug)]
pub(super) enum ModuleNode {
    Bell,
    Glow(Glow, Handle<StandardMaterial>),
    Leg,
    Panel(f32, Vec3),
    /// The air held in an opening, while its vehicle has power.
    Curtain,
    /// A propeller of a boat: where it is at rest, how far it has turned, and the pivot of the
    /// swivel that carries it, if any.
    Spin {
        at: Vec3,
        angle: f32,
        swivel: Option<Vec3>,
    },
    /// A rudder, or the swivel of an outboard.
    Steer,
    /// A sail: how far it is let out, and how far it is set, from 0 (furled) to 1.
    Sail {
        trim: f32,
        set: f32,
    },
}

/// The two meshes of a node: from near, and from far.
#[derive(Component, Debug)]
pub(super) struct Meshes {
    near: Handle<Mesh>,
    far: Handle<Mesh>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Glow {
    Heat,
    Live,
}

/// A mesh of a module with the material it is drawn with, which the view of the networks
/// replaces for a while (`power_view`).
#[derive(Component)]
pub(super) struct Painted(pub Handle<StandardMaterial>);

/// The parts of one block drawn by a model too, in place of their cube.
const SMALL: [(BlockId, &str); 5] = [
    (BlockId::RocketNozzle, "nozzle"),
    (BlockId::ManeuveringThruster, "maneuvering"),
    (BlockId::ErgolTank, "ergol_tank"),
    (BlockId::LandingGear, "landing_gear"),
    (BlockId::IonThruster, "ion_thruster"),
];

/// What is drawn by a model, and by which.
fn modelled() -> impl Iterator<Item = (BlockId, &'static str)> {
    let modules = MODULES.iter().map(|module| (module.id, module.model));
    modules.chain(SMALL)
}

/// The models of what is drawn by one, in the order of `modelled`, and the images of the slots
/// of the paints of those that take a livery (`super::livery`).
#[derive(Resource)]
pub(super) struct ModuleModels(Vec<Handle<Gltf>>, Vec<Option<Handle<Image>>>);

/// The texture of a model of a painted module that holds the slots of its paints, after its
/// colours, its glow and its roughness.
const SLOTS_TEXTURE: usize = 3;

impl FromWorld for ModuleModels {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        let path = |model: &str| format!("models/ship/{model}.glb");
        Self(
            modelled()
                .map(|(_, model)| assets.load(path(model)))
                .collect(),
            modelled()
                .map(|(id, model)| {
                    naval::is_painted(id).then(|| {
                        assets.load(GltfAssetLabel::Texture(SLOTS_TEXTURE).from_asset(path(model)))
                    })
                })
                .collect(),
        )
    }
}

impl ModuleModels {
    pub(super) fn handle(&self, model: usize) -> &Handle<Gltf> {
        &self.0[model]
    }
}

/// Which of the models is that of the block `id`.
pub(super) fn model_of(id: BlockId) -> Option<usize> {
    modelled().position(|(other, _)| other == id)
}

fn has_model(id: BlockId) -> bool {
    Module::of(id).is_some() || SMALL.iter().any(|(small, _)| *small == id)
}

/// The cells of `vehicle` its modules and the parts drawn by a model take.
pub fn module_cells(vehicle: &Vehicle) -> Vec<IVec3> {
    vehicle
        .blocks()
        .filter(|(_, block)| modules::is_filling(block.id) || has_model(block.id))
        .map(|(cell, _)| cell)
        .collect()
}

/// Where the foot of a module whose core is `block` at `cell` is, and its axes, in the grid.
pub fn placed(cell: IVec3, block: &BlockData) -> Transform {
    let axes = modules::axes(block);
    Transform::from_translation(cell.as_vec3() + Vec3::splat(0.5) - axes.y_axis * 0.5)
        .with_rotation(Quat::from_mat3(&axes))
}

/// How a leg whose core is `block` is turned to lie along the hull of `vehicle`, toward its nose:
/// up a ship that stands, ahead under one that lies.
fn folded_leg(vehicle: &Vehicle, axes: &Axes, block: &BlockData) -> Quat {
    let Some((min, max)) = vehicle.bounds() else {
        return Quat::IDENTITY;
    };
    let size = (max - min).as_vec3();
    let stands = size.dot(axes.up.abs()) > size.dot(axes.forward.abs());
    let nose = if stands { axes.up } else { axes.forward };
    let nose = modules::axes(block).transpose() * nose;
    let lying = (nose + Vec3::Y * FOLDED_AWAY).normalize();
    Quat::from_rotation_arc(modules::LEG_FOOT.normalize(), lying)
}

/// The modules drawn of a vehicle: those of which blocks, under which entity.
#[derive(Default)]
pub(super) struct Placed {
    revision: u64,
    root: Option<Entity>,
    modules: HashMap<IVec3, (BlockData, Entity)>,
}

/// Puts the modules of the vehicles under their entities, and takes away those gone.
pub(super) fn place_modules(
    mut commands: Commands,
    world: Res<ClientWorldMap>,
    meshes: Res<VehicleMeshes>,
    mut placed_of: Local<HashMap<VehicleId, Placed>>,
) {
    let vehicles = world.blocks.vehicles();
    placed_of.retain(|id, _| vehicles.contains(*id));
    for (id, vehicle) in vehicles.iter() {
        let Some(root) = meshes.root(id) else {
            continue;
        };
        let drawn = placed_of.entry(id).or_default();
        if drawn.root != Some(root) {
            // gone with the entity they were under
            *drawn = Placed {
                root: Some(root),
                ..default()
            };
        } else if drawn.revision == vehicle.revision() {
            continue;
        }
        drawn.revision = vehicle.revision();
        let cores: HashMap<IVec3, BlockData> = vehicle
            .blocks()
            .filter(|(_, block)| has_model(block.id))
            .collect();
        drawn.modules.retain(|cell, (block, entity)| {
            // a battery that fills or a booster that burns changes its block, not its model; a
            // hull painted is drawn again
            let stays = cores.get(cell).is_some_and(|now| {
                (now.id, now.direction) == (block.id, block.direction)
                    && facing(now) == facing(block)
                    && Livery::of(now) == Livery::of(block)
            });
            if !stays {
                commands.entity(*entity).despawn();
            }
            stays
        });
        let parts = parts_of(vehicle.blocks());
        let axes = Axes::of(&parts);
        for (cell, block) in cores {
            if drawn.modules.contains_key(&cell) {
                continue;
            }
            let Some(model) = model_of(block.id) else {
                continue;
            };
            let Some(part) = parts.iter().find(|part| part.cell == cell).copied() else {
                continue;
            };
            let mut at = placed(cell, &block);
            // the two wings of a ship are each other's mirror: the sweep goes to the stern
            if block.id == BlockId::SweptWing && (at.rotation * Vec3::X).dot(axes.forward) < -0.5 {
                at.scale.x = -1.0;
            }
            let entity = commands
                .spawn((
                    Name::new("Ship module"),
                    ShipModule {
                        vehicle: id,
                        part,
                        way: axes.way_of(&part),
                        axes,
                        model,
                        throttle: 0.0,
                        heat: 0.0,
                        out: 1.0,
                        folded: folded_leg(vehicle, &axes, &block),
                        faulty: modules::is_faulty(&block),
                        steer: 0.0,
                        livery: Livery::of(&block),
                    },
                    Bare,
                    at,
                    Visibility::Inherited,
                    ChildOf(root),
                ))
                .id();
            drawn.modules.insert(cell, (block, entity));
        }
    }
}

/// The material a model says, as the renderer takes it.
fn standard(look: &GltfMaterial) -> StandardMaterial {
    StandardMaterial {
        base_color: look.base_color,
        base_color_texture: look.base_color_texture.clone(),
        emissive: LinearRgba::WHITE * 2.0,
        emissive_texture: look.emissive_texture.clone(),
        metallic: look.metallic,
        perceptual_roughness: look.perceptual_roughness,
        metallic_roughness_texture: look.metallic_roughness_texture.clone(),
        ..default()
    }
}

/// The atlas `atlas` of a model painted in `livery` by the image of its slots `slots`: none
/// (drawn as built) when either is not there, or they do not match.
fn painted_atlas(
    images: &Assets<Image>,
    atlas: &Handle<Image>,
    slots: &Handle<Image>,
    livery: Livery,
) -> Option<Image> {
    let mut painted = images.get(atlas)?.clone();
    let slots = images.get(slots)?;
    if painted.size() != slots.size() {
        return None;
    }
    let ok = super::livery::repaint(painted.data.as_mut()?, slots.data.as_ref()?, livery);
    ok.then_some(painted)
}

/// Gives the modules the nodes of their models once these are loaded.
#[allow(clippy::too_many_arguments)]
pub(super) fn dress_modules(
    mut commands: Commands,
    bare: Query<(Entity, &ShipModule), With<Bare>>,
    models: Res<ModuleModels>,
    (gltfs, nodes, gltf_meshes, looks): (
        Res<Assets<Gltf>>,
        Res<Assets<GltfNode>>,
        Res<Assets<GltfMesh>>,
        Res<Assets<GltfMaterial>>,
    ),
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut made: Local<HashMap<(usize, Option<Livery>), [Handle<StandardMaterial>; 3]>>,
) {
    for (entity, module) in &bare {
        let Some(gltf) = gltfs.get(&models.0[module.model]) else {
            continue;
        };
        let Some(look) = gltf.materials.first().and_then(|look| looks.get(look)) else {
            continue;
        };
        // painted once a model and a livery; as built where its atlas cannot be painted
        let model = module.model;
        let painted = module
            .livery
            .filter(|livery| !made.contains_key(&(model, Some(*livery))))
            .zip(models.1[model].as_ref())
            .and_then(|(livery, slots)| {
                let atlas = look.base_color_texture.as_ref()?;
                let atlas = painted_atlas(&images, atlas, slots, livery)?;
                Some(images.add(atlas))
            });
        let livery = module
            .livery
            .filter(|livery| painted.is_some() || made.contains_key(&(model, Some(*livery))));
        let [hull, glass, curtain] = made
            .entry((model, livery))
            .or_insert_with(|| {
                let mut hull = standard(look);
                if painted.is_some() {
                    hull.base_color_texture = painted;
                }
                // a pilot sees through the canopy all the time
                let clear = match MODULES.get(module.model) {
                    Some(of) if of.id == BlockId::CockpitNose => 0.08,
                    _ => 0.28,
                };
                let glass = StandardMaterial {
                    base_color: Color::srgba(0.55, 0.8, 0.95, clear),
                    base_color_texture: None,
                    emissive_texture: None,
                    emissive: LinearRgba::BLACK,
                    metallic_roughness_texture: None,
                    metallic: 0.0,
                    perceptual_roughness: 0.06,
                    reflectance: 0.9,
                    alpha_mode: AlphaMode::Blend,
                    ..hull.clone()
                };
                let curtain = StandardMaterial {
                    base_color: Color::srgba(0.2, 0.75, 1.0, 0.16),
                    emissive: LinearRgba::rgb(0.05, 0.45, 0.8),
                    cull_mode: None,
                    ..glass.clone()
                };
                [
                    materials.add(hull),
                    materials.add(glass),
                    materials.add(curtain),
                ]
            })
            .clone();
        let mesh_of = |node: &GltfNode| {
            let mesh = gltf_meshes.get(node.mesh.as_ref()?)?;
            Some(mesh.primitives.first()?.mesh.clone())
        };
        for (name, node) in &gltf.named_nodes {
            let Some(node) = nodes.get(node).filter(|_| !name.ends_with(FAR_NAME)) else {
                continue;
            };
            let Some(near) = mesh_of(node) else {
                continue;
            };
            let far = gltf
                .named_nodes
                .get(format!("{name}{FAR_NAME}").as_str())
                .and_then(|far| nodes.get(far))
                .and_then(mesh_of)
                .unwrap_or_else(|| near.clone());
            let mut glowing = |glow: Glow| {
                // one of its own: each engine has its heat, each ship its power
                let handle = materials.add(StandardMaterial {
                    emissive: LinearRgba::BLACK,
                    ..standard(look)
                });
                (handle.clone(), Some(ModuleNode::Glow(glow, handle)))
            };
            let (material, moves) = match name.as_ref() {
                "bell" => (hull.clone(), Some(ModuleNode::Bell)),
                "heat" => glowing(Glow::Heat),
                "live" => glowing(Glow::Live),
                "glass" => (glass.clone(), None),
                "curtain" => (curtain.clone(), Some(ModuleNode::Curtain)),
                "fold" => (hull.clone(), Some(ModuleNode::Leg)),
                "spin" => {
                    let swivel = gltf
                        .named_nodes
                        .get("swivel")
                        .and_then(|swivel| nodes.get(swivel));
                    let spin = ModuleNode::Spin {
                        at: node.transform.translation,
                        angle: 0.0,
                        swivel: swivel.map(|swivel| swivel.transform.translation),
                    };
                    (hull.clone(), Some(spin))
                }
                "rudder" | "swivel" => (hull.clone(), Some(ModuleNode::Steer)),
                "sail" => (
                    hull.clone(),
                    Some(ModuleNode::Sail {
                        trim: 0.0,
                        set: 0.0,
                    }),
                ),
                fold if fold.starts_with("fold") => {
                    let rank: f32 = fold[4..].parse().unwrap_or(0.0);
                    let at = node.transform.translation;
                    (hull.clone(), Some(ModuleNode::Panel(rank, at)))
                }
                _ => (hull.clone(), None),
            };
            let mut child = commands.spawn((
                Mesh3d(near.clone()),
                Meshes { near, far },
                MeshMaterial3d(material.clone()),
                Painted(material),
                node.transform,
                Visibility::Inherited,
                ChildOf(entity),
            ));
            if let Some(moves) = moves {
                child.insert(moves);
            }
        }
        commands.entity(entity).remove::<Bare>();
    }
}

/// How far the first block along `way` from `from` is, up to `most`, in blocks.
pub(super) fn ground_along(world: &ChunkMap, from: Vec3, way: Vec3, most: i32) -> Option<f32> {
    (0..=most * 2).map(|step| step as f32 / 2.0).find(|reach| {
        world
            .get_block((from + way * *reach).floor().as_ivec3())
            .is_some_and(|block| block.get_hitbox() != BlockHitbox::None)
    })
}

/// `value` brought toward `wanted` by at most `step`.
fn nudge(value: f32, wanted: f32, step: f32) -> f32 {
    value + (wanted - value).clamp(-step, step)
}

/// Runs the engines as drawn: their throttle, their heat, the folds.
pub(super) fn run_modules(
    time: Res<Time>,
    world: Res<ClientWorldMap>,
    mut drawn: Query<&mut ShipModule>,
) {
    let dt = time.delta_secs();
    let vehicles = world.blocks.vehicles();
    for mut module in &mut drawn {
        let Some(vehicle) = vehicles.get(module.vehicle) else {
            continue;
        };
        let Some(block) = vehicle.block(module.part.cell) else {
            continue;
        };
        module.faulty = modules::is_faulty(block);
        let steering = match module.part.kind {
            PartKind::Outboard => OUTBOARD_SWIVEL,
            PartKind::Screw => RUDDER_ANGLE,
            _ => 0.0,
        };
        if steering > 0.0 {
            let forward = module.axes.forward;
            let sign = steer_sign(module.part.centre(), vehicle.mass().centre, forward);
            let wanted = swing(vehicle.controls.turn, sign, steering);
            module.steer += (wanted - module.steer) * (STEER_FOLLOW * dt).min(1.0);
        }
        let push = if steering > 0.0 {
            // a boat's propeller turns with the throttle, astern too, while its engines run
            if module.faulty || !vehicle.has_fuel() {
                0.0
            } else {
                vehicle.controls.forward
            }
        } else if module.part.kind == PartKind::Ring && !module.faulty {
            vehicle.throttles.iter().copied().fold(0.0, f32::max)
        } else if module.part.kind == PartKind::Booster {
            f32::from(u8::from(stages::is_lit(block)))
        } else if module.faulty || modules::is_covered(vehicle, module.part.cell, block) {
            0.0
        } else {
            module
                .way
                .map_or(0.0, |way| push_of(vehicle, &module.axes, &module.part, way))
        };
        module.throttle += (push - module.throttle) * (THROTTLE_FOLLOW * dt).min(1.0);
        // a radiator glows with the heat of its whole ship, not with a fire of its own
        let hot = if module.part.kind == PartKind::Radiator {
            vehicle.heat
        } else {
            push.abs()
        };
        let pace = if hot > module.heat { HEATING } else { COOLING };
        module.heat = nudge(module.heat, hot, pace * dt);
        let out = !vehicle.is_folded(block.id);
        module.out = nudge(module.out, f32::from(u8::from(out)), dt / FOLD_SECONDS);
    }
}

/// Whether `module` is of a boat under way, whose lights are lit: its anchor lifted, or driven.
fn under_way(vehicle: &Vehicle, module: &ShipModule) -> bool {
    naval::is_naval(module.part.id) && (!vehicle.anchored || !vehicle.controls.is_idle())
}

/// Whether the networks of `vehicle` carry power.
pub(super) fn has_power(vehicle: &Vehicle) -> bool {
    vehicle.powered || vehicle.charge.is_some_and(|charge| charge > 0)
}

/// Both ends of the links `link` tells of, each a vehicle and the cell of its connector.
fn ends(vehicles: &Vehicles, link: impl Fn(&Vehicle) -> Option<Link>) -> Vec<(VehicleId, IVec3)> {
    let links = vehicles.iter().filter_map(|(id, v)| Some((id, link(v)?)));
    links
        .flat_map(|(id, (other, own, theirs))| [(id, own), (other, theirs)])
        .collect()
}

/// Swings the bells, unfolds what folds and lights what glows.
pub(super) fn move_nodes(
    time: Res<Time>,
    clock: Option<Res<SolarClock>>,
    world: Res<ClientWorldMap>,
    drawn: Query<&ShipModule>,
    mut nodes: Query<(&mut ModuleNode, &mut Transform, &mut Visibility, &ChildOf)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let now = time.elapsed_secs();
    let dt = time.delta_secs();
    let wind = sea_wind(clock.map_or(0.0, |clock| clock.time)).0;
    let vehicles = world.blocks.vehicles();
    // the connectors that hold another one, and those that draw one, by what each tells of itself
    let (held, drawn_in) = (ends(vehicles, |v| v.docked), ends(vehicles, |v| v.pulled));
    for (mut node, mut transform, mut visibility, parent) in &mut nodes {
        let Ok(module) = drawn.get(parent.parent()) else {
            continue;
        };
        let Some(vehicle) = world.blocks.vehicles().get(module.vehicle) else {
            continue;
        };
        match &mut *node {
            ModuleNode::Bell => {
                // against the turn of the ship, and shaken by the fire
                let spin = vehicle.pose.rotation.inverse() * vehicle.spin;
                let local = unturned(module.part, vehicle, spin);
                let shake = module.throttle * 0.006;
                let x = (local.x * 0.35).clamp(-1.0, 1.0) * GIMBAL + (now * 91.0).sin() * shake;
                let z = (local.z * 0.35).clamp(-1.0, 1.0) * GIMBAL + (now * 77.0).cos() * shake;
                let wanted = Quat::from_euler(EulerRot::XYZ, x, 0.0, z);
                transform.rotation = transform
                    .rotation
                    .slerp(wanted, (8.0 * time.delta_secs()).min(1.0));
            }
            ModuleNode::Leg => {
                let folded = 1.0 - module.out;
                let eased = folded * folded * (3.0 - 2.0 * folded);
                transform.rotation = Quat::IDENTITY.slerp(module.folded, eased);
                transform.scale = Vec3::splat(1.0 + (FOLDED_LENGTH - 1.0) * eased);
            }
            ModuleNode::Panel(rank, at) => {
                transform.translation = *at - Vec3::Y * PANEL_SLIDE * *rank * (1.0 - module.out);
            }
            ModuleNode::Spin { at, angle, swivel } => {
                *angle = (*angle + module.throttle * SPIN_RATE * dt) % std::f32::consts::TAU;
                let spun = Quat::from_rotation_y(*angle);
                let (turn, pivot) = match swivel {
                    Some(pivot) => (Quat::from_rotation_z(module.steer), *pivot),
                    None => (Quat::IDENTITY, Vec3::ZERO),
                };
                transform.translation = pivot + turn * (*at - pivot);
                transform.rotation = turn * spun;
            }
            ModuleNode::Steer => transform.rotation = Quat::from_rotation_z(module.steer),
            ModuleNode::Sail { trim, set } => {
                // let out half-way from aft toward where the wind blows to, as a sailor trims it
                let Some(block) = vehicle.block(module.part.cell) else {
                    continue;
                };
                let grid = vehicle.pose.rotation.inverse() * wind;
                let local = modules::axes(block).transpose() * grid;
                let wanted = (f32::atan2(-local.x, -local.z) / 2.0).clamp(-SAIL_OUT, SAIL_OUT);
                let follow = (SAIL_FOLLOW * dt).min(1.0);
                *trim += (wanted - *trim) * follow;
                let setting = f32::from(u8::from(vehicle.controls.forward > 0.0));
                *set += (setting - *set) * follow;
                transform.rotation = Quat::from_rotation_y(*trim);
                transform.scale = Vec3::new(1.0, FURLED + (1.0 - FURLED) * *set, 1.0);
            }
            ModuleNode::Curtain => {
                let on = has_power(vehicle) && !module.faulty;
                visibility.set_if_neq(if on {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
            ModuleNode::Glow(glow, handle) => {
                let level = match glow {
                    Glow::Heat => module.heat.powf(1.6) * HEAT_GLOW,
                    Glow::Live if module.faulty => {
                        // what is left of it flickers
                        LIVE_GLOW
                            * f32::from(u8::from((now * 23.0).sin() * (now * 7.3).sin() > 0.7))
                    }
                    Glow::Live if has_power(vehicle) || under_way(vehicle, module) => {
                        // the power runs, and its lines breathe with it
                        LIVE_GLOW * (0.85 + 0.15 * (now * 2.6).sin())
                    }
                    Glow::Live => DEAD_GLOW,
                };
                let end = (module.vehicle, module.part.cell);
                let tint = if *glow == Glow::Heat {
                    LinearRgba::WHITE
                } else if held.contains(&end) {
                    LOCKED
                } else if drawn_in.contains(&end) {
                    IN_REACH
                } else {
                    LinearRgba::WHITE
                };
                let emissive = tint * level;
                let changed = materials.get(&*handle).is_some_and(|look| {
                    let off = look.emissive.to_vec4() - emissive.to_vec4();
                    off.truncate().abs().max_element() > 0.02
                });
                if changed {
                    if let Some(mut look) = materials.get_mut(&*handle) {
                        look.emissive = emissive;
                    }
                }
            }
        }
    }
}

/// Draws the modules far from the camera by their far models: of a fleet, only the ships near by
/// cost all their voxels.
pub(super) fn swap_meshes(
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<PortalCamera>)>,
    drawn: Query<(&GlobalTransform, &Children), With<ShipModule>>,
    mut nodes: Query<(&Meshes, &mut Mesh3d)>,
) {
    let Some(eye) = cameras.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    for (at, children) in &drawn {
        let away = at.translation().distance(eye);
        for child in children {
            let Ok((meshes, mut mesh)) = nodes.get_mut(*child) else {
                continue;
            };
            let is_far = mesh.0 == meshes.far;
            let far = away > FAR - if is_far { BACK } else { 0.0 };
            if far != is_far {
                mesh.0 = if far { &meshes.far } else { &meshes.near }.clone();
            }
        }
    }
}

/// `v`, in the grid of `vehicle`, in the axes of its module `part`.
fn unturned(part: Part, vehicle: &Vehicle, v: Vec3) -> Vec3 {
    vehicle
        .block(part.cell)
        .map_or(v, |block| modules::axes(block).transpose() * v)
}
