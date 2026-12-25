//! The modules of the ships as drawn (`shared::vehicles::modules`, `docs/rfcs/ship-modules.md`):
//! a model each, a child of its vehicle's entity, in place of its blocks, which the grid's mesh
//! leaves out. The nodes of a model move or glow by their name: `bell` is swung by the controls,
//! `heat` glows with the fire and cools slowly, `live` with the power aboard, `fold*` unfolds (a
//! leg near the ground, the panels of a solar wing), `glass` is clear, `curtain` is the air held
//! in an opening. The boats' (`Boats`): `spin` turns about its `y` with the throttle, both ways,
//! `rudder` and `swivel` about their `z` as the driver steers (an outboard's `spin` with its
//! `swivel`), `boom`, `sheet` and `sail` about their `y` (the mast) to the trim the sea wind gives,
//! `jib` and `staysail` about their stays (`FORESTAY`); a sail furls when it is not set, is
//! reefed as the wind freshens, bellies to leeward as much as it draws and luffs in irons, and
//! `pennant` streams downwind at the masthead. The great ships' (`Big ships`): the `flap` of a
//! stern ramp swings down onto the quay and up again, and a deck crane at work (`crane::BUSY`)
//! slews its `slew` and its jib (`arm`) over the container it lifts from, lowers its `hook` on its
//! `cable`, and swings the `load` over to the other one. A submarine's (`Under the sea`): the
//! `hatch` of a conning tower swings open about its hinge, a diving bell (`dive_bell`) goes down
//! as far as it is lowered and its `dive_cable` stretches down to it. Each has a twin of the same name with `_far` after
//! it, of fewer voxels, drawn from far (`swap_meshes`). A module broken down goes dark, smokes and
//! sparks. A boat's hull or house painted in a livery is drawn with its atlas painted again
//! (`super::livery`), once a model and a livery.

use bevy::gltf::{Gltf, GltfMaterial, GltfMesh, GltfNode};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use shared::vehicles::flight::{Axes, Way};
use shared::vehicles::links::Link;
use shared::vehicles::modules::{self, Module, MODULES};
use shared::vehicles::naval::{
    self, point_of_sail, reefs, steer_sign, swing, Livery, OUTBOARD_SWIVEL, RUDDER_ANGLE,
};
use shared::vehicles::parts::{facing, parts_of, Part, PartKind};
use shared::vehicles::{
    bell, crane, lifeboat, ramp, stages, submarine, trawl, Vehicle, VehicleId, Vehicles,
};
use shared::world::{BlockData, BlockHitbox, BlockId, ChunkMap};

use super::effects::push_of;
use super::mesh::VehicleMeshes;
use super::wind::{SeaWind, WIND_SPEED};
use crate::player::model::angle_between;
use crate::portal::PortalCamera;
use crate::visibility::shown_if;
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
/// The most a jib or a staysail is let out, in radians: its sheet leads inside the shrouds.
const HEAD_SAIL_OUT: f32 = 40.0 * std::f32::consts::PI / 180.0;
/// The stays of a foresail, in its model's axes, from the tack of a sail up to its head: what its
/// jib and staysail turn about (`STAY_RISE` and `STAY_RUN` of
/// `tools/assetgen/generate_naval_modules.py`).
const FORESTAY: Vec3 = Vec3::new(0.0, 112.0, -49.0);
/// How full a sail that draws least is drawn, over its belly in the model; how far a luffing
/// sail shakes, in radians, and how fast, in radians a second.
const SLACK: f32 = 0.3;
const LUFF_SHAKE: f32 = 0.09;
const LUFF_RATE: f32 = 13.0;
/// How much of its height a sail keeps with each count of reefs taken (`naval::sail_area`).
const REEFED_HEIGHT: [f32; naval::MOST_REEFS as usize + 1] = [1.0, 0.8, 0.62];
/// The deck crane, in its model's axes, in blocks: the height of the heel of its jib, and the
/// jib's length (`CRANE_HEEL` and `CRANE_JIB` of `tools/assetgen/generate_naval_modules.py`); how
/// far its hook hangs under the tip of the jib at rest, and how far the bottom of its load hangs
/// under the hook.
const CRANE_HEEL: f32 = 46.0 / 16.0;
const CRANE_JIB: f32 = crane::REACH;
const HOOK_HANG: f32 = 1.0;
const LOAD_HANG: f32 = 26.0 / 16.0;
/// How fast the flap of a stern ramp swings, in radians a second.
const FLAP_RATE: f32 = 1.2;
/// How fast a trawl's net is streamed out or wound in, a share of its length a second.
const NET_RATE: f32 = 0.4;
/// How steeply a trawl's net sinks aft, in radians: slack, at rest, and towed at speed.
const NET_SLACK: f32 = 1.0;
const NET_TOWED: f32 = 0.35;
/// How far the lid of a conning tower's hatch swings open, in radians about its hinge, and how
/// fast, in radians a second.
const HATCH_OPEN: f32 = 1.5;
const HATCH_RATE: f32 = 3.0;
/// How fast a diving bell is drawn going down or up its cable, in blocks a second.
const BELL_RATE: f32 = 6.0;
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
    /// The lift of a deck crane at work.
    lift: Option<Lift>,
}

/// A lift of a deck crane, as drawn: how long it has run, in seconds, and where its load is
/// taken from and put, in the crane's axes from its foot, in blocks.
#[derive(Clone, Copy, Debug)]
struct Lift {
    time: f32,
    from: Vec3,
    to: Vec3,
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
    /// A sail, or a spar that swings with one: how far it is let out, how far it is set, from 0
    /// (furled) to 1, how full it is, from -1 (bellied toward its `-x`) to 1, and how much of its
    /// height is up (`REEFED_HEIGHT`).
    Sail {
        canvas: Canvas,
        trim: f32,
        set: f32,
        fill: f32,
        hoist: f32,
    },
    /// A pennant at a masthead: which way it streams, in radians about its `y` from aft.
    Pennant(f32),
    /// The flap of a stern ramp: how far it is swung up about its hinge, in radians, none before
    /// it is first drawn.
    Flap(Option<f32>),
    /// A piece of a deck crane.
    Crane(Crane),
    /// The net of a trawl: how far it is streamed out, from 0 (aboard) to 1, and how steeply it
    /// sinks aft, in radians.
    Net {
        out: f32,
        sink: f32,
    },
    /// A lifeboat on its chocks, hidden once lowered.
    Boat,
    /// The lid of the hatch of a conning tower: how far it is swung open about its hinge, in
    /// radians, none before it is first drawn.
    Hatch(Option<f32>),
    /// A diving bell (`dive_bell`), or its cable (`dive_cable`): where it is drawn raised, and how
    /// far down it is drawn, in blocks, none before it is first drawn.
    Diving {
        bell: bool,
        at: Vec3,
        depth: Option<f32>,
    },
}

/// What of a deck crane a node is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Crane {
    /// The cab, which slews about the post.
    Slew,
    /// The jib, slewed and luffed about its heel.
    Jib,
    /// The wire from the tip of the jib, as long as the hook hangs.
    Cable,
    Hook,
    /// The load under the hook, seen while it is carried.
    Load,
}

/// What of a sail a node is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Canvas {
    /// The boom of a mainsail, or its sheet: they swing with it, neither set nor filled.
    Spar,
    /// A mainsail, about its mast.
    Main,
    /// A jib or a staysail, about its stay.
    Head,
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

/// The modules drawn of a vehicle: those of which blocks, under which entity, and the axes of the
/// vehicle they were drawn for.
#[derive(Default)]
pub(super) struct Placed {
    revision: u64,
    root: Option<Entity>,
    axes: Axes,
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
        let parts = parts_of(vehicle.blocks());
        let axes = Axes::of(&parts);
        // a helm turned gives every jet another way to push
        let turned = drawn.axes != axes;
        drawn.axes = axes;
        drawn.modules.retain(|cell, (block, entity)| {
            // a battery that fills or a booster that burns changes its block, not its model; a
            // hull painted is drawn again
            let stays = !turned
                && cores.get(cell).is_some_and(|now| {
                    (now.id, now.direction) == (block.id, block.direction)
                        && facing(now) == facing(block)
                        && Livery::of(now) == Livery::of(block)
                });
            if !stays {
                commands.entity(*entity).despawn();
            }
            stays
        });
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
                        lift: None,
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
    mut made: Local<HashMap<(usize, Option<Livery>), [Handle<StandardMaterial>; 4]>>,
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
        let [hull, glass, curtain, cloth] = made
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
                // a sail is drawn mirrored on the other tack: both its faces are drawn
                let cloth = StandardMaterial {
                    cull_mode: None,
                    ..hull.clone()
                };
                [
                    materials.add(hull),
                    materials.add(glass),
                    materials.add(curtain),
                    materials.add(cloth),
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
                "boom" | "sheet" | "sail" | "jib" | "staysail" => {
                    let canvas = match name.as_ref() {
                        "sail" => Canvas::Main,
                        "jib" | "staysail" => Canvas::Head,
                        _ => Canvas::Spar,
                    };
                    let material = if canvas == Canvas::Spar {
                        hull.clone()
                    } else {
                        cloth.clone()
                    };
                    let sail = ModuleNode::Sail {
                        canvas,
                        trim: 0.0,
                        set: 0.0,
                        fill: 0.0,
                        hoist: 1.0,
                    };
                    (material, Some(sail))
                }
                "pennant" => (cloth.clone(), Some(ModuleNode::Pennant(0.0))),
                "flap" => (hull.clone(), Some(ModuleNode::Flap(None))),
                "hatch" => (hull.clone(), Some(ModuleNode::Hatch(None))),
                "dive_bell" | "dive_cable" => {
                    let diving = ModuleNode::Diving {
                        bell: name.as_ref() == "dive_bell",
                        at: node.transform.translation,
                        depth: None,
                    };
                    (hull.clone(), Some(diving))
                }
                "slew" | "arm" | "cable" | "hook" | "load" => {
                    let piece = match name.as_ref() {
                        "slew" => Crane::Slew,
                        "arm" => Crane::Jib,
                        "cable" => Crane::Cable,
                        "hook" => Crane::Hook,
                        _ => Crane::Load,
                    };
                    (hull.clone(), Some(ModuleNode::Crane(piece)))
                }
                "net" => (
                    hull.clone(),
                    Some(ModuleNode::Net {
                        out: 0.0,
                        sink: 0.0,
                    }),
                ),
                "boat" => (hull.clone(), Some(ModuleNode::Boat)),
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
        if block.id == BlockId::DeckCrane {
            let busy = crane::is_busy(block);
            match &mut module.lift {
                Some(lift) if busy => lift.time += dt,
                _ if busy => {
                    module.lift = Some(lift_of(&world.blocks, vehicle, module.part.cell, block))
                }
                _ => module.lift = None,
            }
        }
    }
}

/// The lift the deck crane `block` at `cell` of `vehicle` is at: from the container ashore to the
/// nearest aboard, or back; a point at the end of its jib for one it cannot find.
fn lift_of(world: &ChunkMap, vehicle: &Vehicle, cell: IVec3, block: &BlockData) -> Lift {
    let foot = placed(cell, block);
    let local = |grid: Vec3| foot.rotation.inverse() * (grid - foot.translation);
    let top = Vec3::new(0.5, 1.0, 0.5);
    let ahead = Vec3::new(0.0, 0.0, CRANE_JIB * 0.7);
    let ashore = crane::ashore(world, vehicle, cell)
        .map_or(ahead, |at| local(vehicle.pose.to_local(at.as_vec3() + top)));
    let aboard = crane::aboard(vehicle, cell).map_or(-ahead, |at| local(at.as_vec3() + top));
    let (from, to) = if crane::is_unloading(block) {
        (aboard, ashore)
    } else {
        (ashore, aboard)
    };
    Lift {
        time: 0.0,
        from,
        to,
    }
}

/// Where a deck crane is in its lift, as drawn: how far it is slewed from ahead, in radians
/// about its `y`, how far its hook reaches out across, how far it hangs under the tip of the
/// jib, in blocks, and whether it carries the load. At rest without a lift, its jib laid ahead.
fn crane_pose(lift: Option<&Lift>) -> (f32, f32, f32, bool) {
    let rest = (0.0, CRANE_JIB, HOOK_HANG);
    let Some(lift) = lift else {
        return (rest.0, rest.1, rest.2, false);
    };
    // over a point, the hook hanging short, and down to it, its load resting on it
    let over = |at: Vec3| {
        let reach = at.with_y(0.0).length().clamp(1.5, CRANE_JIB);
        (f32::atan2(at.x, at.z), reach, HOOK_HANG)
    };
    let down = |at: Vec3| {
        let (slew, reach, _) = over(at);
        let tip = CRANE_HEEL + (CRANE_JIB * CRANE_JIB - reach * reach).sqrt();
        (slew, reach, (tip - at.y - LOAD_HANG).max(HOOK_HANG))
    };
    let keys = [
        (0.0, rest),
        (0.15, over(lift.from)),
        (0.3, down(lift.from)),
        (0.45, over(lift.from)),
        (0.65, over(lift.to)),
        (0.8, down(lift.to)),
        (0.9, over(lift.to)),
        (1.0, rest),
    ];
    let u = (lift.time / crane::LIFT_SECONDS).clamp(0.0, 1.0);
    let carried = (0.3..0.8).contains(&u);
    let next = keys
        .iter()
        .position(|(at, _)| *at >= u)
        .unwrap_or(keys.len() - 1)
        .max(1);
    let ((t0, a), (t1, b)) = (keys[next - 1], keys[next]);
    let k = shared::sea::smoothstep(t0, t1, u);
    let turn = angle_between(a.0, b.0);
    (
        a.0 + turn * k,
        a.1 + (b.1 - a.1) * k,
        a.2 + (b.2 - a.2) * k,
        carried,
    )
}

/// Whether `module` is of a boat under way, whose lights are lit: its anchor lifted, or driven.
pub(super) fn under_way(vehicle: &Vehicle, module: &ShipModule) -> bool {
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
    wind: Res<SeaWind>,
    world: Res<ClientWorldMap>,
    drawn: Query<&ShipModule>,
    mut nodes: Query<(&mut ModuleNode, &mut Transform, &mut Visibility, &ChildOf)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let now = time.elapsed_secs();
    let dt = time.delta_secs();
    let vehicles = world.blocks.vehicles();
    // whether each boat has a foresail aboard, found once a frame
    let mut rigs: HashMap<VehicleId, bool> = HashMap::new();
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
            ModuleNode::Sail {
                canvas,
                trim,
                set,
                fill,
                hoist,
            } => {
                // let out half-way from aft toward where the wind blows to, as a sailor trims it
                let Some(block) = vehicle.block(module.part.cell) else {
                    continue;
                };
                let to_local = modules::axes(block).transpose()
                    * Mat3::from_quat(vehicle.pose.rotation.inverse());
                let local = to_local * wind.to;
                let most = if *canvas == Canvas::Head {
                    HEAD_SAIL_OUT
                } else {
                    SAIL_OUT
                };
                // how much it draws on its point of sail: none in irons, where it luffs
                let ahead = vehicle.pose.dir_to_world(module.axes.forward);
                let off = ahead.with_y(0.0).angle_between(wind.to.with_y(0.0));
                let foresail = *rigs
                    .entry(module.vehicle)
                    .or_insert_with(|| naval::has_foresail(vehicle));
                let draws = point_of_sail(off, foresail);
                let luffing = draws <= 0.0;
                let mut wanted = (f32::atan2(-local.x, -local.z) / 2.0).clamp(-most, most);
                if luffing {
                    // it shakes on the centreline, flogging from side to side
                    wanted = (now * LUFF_RATE * 0.37).sin() * LUFF_SHAKE * 2.0;
                }
                let follow = (SAIL_FOLLOW * dt).min(1.0);
                *trim += (wanted - *trim) * follow;
                let setting = f32::from(u8::from(vehicle.controls.forward > 0.0));
                *set += (setting - *set) * follow;
                // to leeward, as full as it draws; flogging both ways in irons
                let full = if luffing {
                    (now * LUFF_RATE).sin() * SLACK
                } else {
                    local.x.signum() * (SLACK + (1.0 - SLACK) * draws.min(1.0))
                };
                *fill += (full - *fill) * (SAIL_FOLLOW * 2.0 * dt).min(1.0);
                let height = REEFED_HEIGHT[usize::from(reefs(wind.strength))];
                *hoist += (height - *hoist) * follow;
                let up = (FURLED + (1.0 - FURLED) * *set) * *hoist;
                let shake = if luffing {
                    (now * LUFF_RATE * 1.7).sin() * LUFF_SHAKE * 0.3 * *set
                } else {
                    0.0
                };
                match canvas {
                    Canvas::Spar => {
                        transform.rotation = Quat::from_rotation_y(*trim);
                    }
                    Canvas::Main => {
                        transform.rotation = Quat::from_rotation_y(*trim + shake);
                        // furled, it lies in a bundle on the boom
                        let bundled = fill.abs() + (1.0 - fill.abs()) * (1.0 - *set);
                        transform.scale = Vec3::new(fill.signum() * bundled, up, 1.0);
                    }
                    Canvas::Head => {
                        let stay = FORESTAY.normalize();
                        transform.rotation = Quat::from_axis_angle(stay, *trim + shake);
                        transform.scale = Vec3::new(*fill * up, up, up);
                    }
                }
            }
            ModuleNode::Pennant(angle) => {
                // it streams where the wind the boat feels blows to: the sea wind, less the boat's
                // own way
                let Some(block) = vehicle.block(module.part.cell) else {
                    continue;
                };
                let felt = wind.to * (wind.strength * WIND_SPEED) - vehicle.velocity;
                let to_local = modules::axes(block).transpose()
                    * Mat3::from_quat(vehicle.pose.rotation.inverse());
                let local = to_local * felt;
                let wanted = f32::atan2(-local.x, -local.z);
                let turn = angle_between(*angle, wanted);
                *angle += turn * (4.0 * dt).min(1.0);
                // it flutters the faster, the harder it blows
                let rate = 8.0 + 10.0 * felt.length() / WIND_SPEED;
                let flutter = (now * rate).sin() * 0.12 + (now * rate * 1.9 + 1.0).sin() * 0.05;
                transform.rotation =
                    Quat::from_rotation_y(*angle + flutter) * Quat::from_rotation_z(flutter * 0.6);
            }
            ModuleNode::Flap(angle) => {
                let Some(block) = vehicle.block(module.part.cell) else {
                    continue;
                };
                let wanted = ramp::flap_angle(block);
                let now = angle.map_or(wanted, |angle| nudge(angle, wanted, FLAP_RATE * dt));
                *angle = Some(now);
                transform.rotation = Quat::from_rotation_x(now);
            }
            ModuleNode::Hatch(angle) => {
                let Some(block) = vehicle.block(module.part.cell) else {
                    continue;
                };
                let wanted = if submarine::is_open(block) {
                    HATCH_OPEN
                } else {
                    0.0
                };
                let now = angle.map_or(wanted, |angle| nudge(angle, wanted, HATCH_RATE * dt));
                *angle = Some(now);
                transform.rotation = Quat::from_rotation_x(now);
            }
            ModuleNode::Diving { bell, at, depth } => {
                let Some(block) = vehicle.block(module.part.cell) else {
                    continue;
                };
                let wanted = bell::depth_of(block) as f32;
                let now = depth.map_or(wanted, |depth| nudge(depth, wanted, BELL_RATE * dt));
                *depth = Some(now);
                // down the module's `z`, which is up; the cable a block long raised
                if *bell {
                    transform.translation = *at - Vec3::Z * now;
                } else {
                    transform.scale = Vec3::new(1.0, 1.0, 1.0 + now);
                }
            }
            ModuleNode::Crane(piece) => {
                let (slew, reach, hang, carried) = crane_pose(module.lift.as_ref());
                let luff = (reach / CRANE_JIB).clamp(-1.0, 1.0).acos();
                let turn = Quat::from_rotation_y(slew);
                let tip = Vec3::Y * CRANE_HEEL
                    + turn * Vec3::new(0.0, luff.sin(), luff.cos()) * CRANE_JIB;
                match piece {
                    Crane::Slew => transform.rotation = turn,
                    Crane::Jib => transform.rotation = turn * Quat::from_rotation_x(-luff),
                    Crane::Cable => {
                        transform.translation = tip;
                        transform.scale = Vec3::new(1.0, hang, 1.0);
                    }
                    Crane::Hook | Crane::Load => {
                        transform.translation = tip - Vec3::Y * hang;
                        transform.rotation = turn;
                    }
                }
                if *piece == Crane::Load {
                    visibility.set_if_neq(shown_if(carried));
                }
            }
            ModuleNode::Net { out, sink } => {
                let Some(block) = vehicle.block(module.part.cell) else {
                    continue;
                };
                // shot, it streams out; towed, it rises toward the surface behind the boat
                let wanted = f32::from(u8::from(trawl::is_set(block)));
                *out = nudge(*out, wanted, NET_RATE * dt);
                let towed = (vehicle.velocity.with_y(0.0).length() / trawl::TOWING_SPEED).min(1.0);
                let deep = NET_SLACK + (NET_TOWED - NET_SLACK) * towed;
                *sink += (deep - *sink) * (2.0 * dt).min(1.0);
                let sway = (now * 0.9).sin() * 0.05 * *out;
                transform.rotation =
                    Quat::from_rotation_y(sway) * Quat::from_rotation_x(-*sink * *out);
                transform.scale = Vec3::new(1.0, 1.0, out.max(0.01));
                visibility.set_if_neq(shown_if(*out > 0.02));
            }
            ModuleNode::Boat => {
                let aboard = vehicle
                    .block(module.part.cell)
                    .is_some_and(|block| !lifeboat::is_launched(block));
                visibility.set_if_neq(shown_if(aboard));
            }
            ModuleNode::Curtain => {
                let on = has_power(vehicle) && !module.faulty;
                visibility.set_if_neq(shown_if(on));
            }
            ModuleNode::Glow(glow, handle) => {
                let level = match glow {
                    Glow::Heat => module.heat.powf(1.6) * HEAT_GLOW,
                    Glow::Live if module.faulty => {
                        // what is left of it flickers
                        LIVE_GLOW
                            * f32::from(u8::from((now * 23.0).sin() * (now * 7.3).sin() > 0.7))
                    }
                    // a searchlight switched off, or of a boat at rest, is dark
                    Glow::Live if module.part.id == BlockId::Searchlight => {
                        let lit = vehicle
                            .block(module.part.cell)
                            .is_some_and(submarine::is_lit);
                        if lit && under_way(vehicle, module) {
                            LIVE_GLOW
                        } else {
                            DEAD_GLOW
                        }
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

#[cfg(test)]
mod tests {
    use shared::vehicles::parts::facing_block;
    use shared::vehicles::VehiclePose;

    use super::*;

    #[test]
    fn the_jets_drawn_follow_a_helm_placed_again_the_other_way() {
        const SHIP: VehicleId = VehicleId(1);
        let helm = |facing: IVec3| facing_block(BlockId::VehicleCockpit, facing);
        let engine = facing_block(BlockId::RocketNozzle, IVec3::Z);
        let mut world = World::new();
        let root = world.spawn_empty().id();
        world.insert_resource(VehicleMeshes::with_root(SHIP, root));
        let mut map = ClientWorldMap::default();
        let blocks = [(IVec3::ZERO, helm(IVec3::NEG_Z)), (IVec3::Z, engine)];
        let ship = Vehicle::from_blocks(blocks, VehiclePose::at(Vec3::ZERO));
        map.blocks.vehicles_mut().insert(SHIP, ship);
        world.insert_resource(map);
        let place = world.register_system(place_modules);
        let ways = |world: &mut World| -> Vec<Option<Way>> {
            world.run_system(place).unwrap();
            let mut modules = world.query::<&ShipModule>();
            modules.iter(world).map(|module| module.way).collect()
        };
        assert_eq!(ways(&mut world), [Some(Way::Ahead)]);

        let mut map = world.resource_mut::<ClientWorldMap>();
        let ship = map.blocks.vehicles_mut().get_mut(SHIP).unwrap();
        ship.put_blocks(&[(IVec3::ZERO, Some(helm(IVec3::Z)))]);
        assert_eq!(ways(&mut world), [Some(Way::Back)]);
    }
}
