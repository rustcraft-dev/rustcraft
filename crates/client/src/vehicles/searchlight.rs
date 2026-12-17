//! The searchlights of the boats (`shared::vehicles::submarine`, `docs/rfcs/ship-modules.md`,
//! Under the sea): switched on and on a boat under way, a searchlight throws a beam ahead of it,
//! drawn under the water at any hour and above it by night, and lights the blocks it meets as the
//! lights held do (`EngineLights`).

use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use shared::vehicles::{modules, submarine};
use shared::world::BlockId;

use super::modules::{ground_along, under_way, ShipModule};
use super::plumes::EngineLights;
use crate::world::rendering::graphics::daylight;
use crate::world::time::{local_clock, ClientTime, LocalHour};
use crate::world::ClientWorldMap;

/// Where the lens of a searchlight is, in its module's axes, in blocks: ahead along `y`, up `z`
/// (`searchlight` of `tools/assetgen/generate_naval_modules.py`).
const LENS: Vec3 = Vec3::new(0.0, 0.875, 0.125);
/// How far a beam reaches, in blocks, and how wide it opens at its far end.
const BEAM_REACH: f32 = 28.0;
const BEAM_WIDTH: f32 = 7.0;
/// The colour of a beam, and how bright it is at its lens in the dark.
const BEAM_COLOR: Color = Color::srgb(1.0, 0.95, 0.82);
const BEAM_STRENGTH: f32 = 0.35;
/// Under this share of darkness a beam above the water is not drawn.
const DARK_ENOUGH: f32 = 0.05;
/// How bright the light it throws on the blocks it meets is, as a light level, and at its lens.
const SPOT_LEVEL: f32 = 15.0;
const LENS_LEVEL: f32 = 9.0;

/// The beam of a searchlight, a child of its module.
#[derive(Component)]
pub(super) struct Beam(Entity);

/// The mesh of the beams, and their materials: above the water, as bright as it is dark, and
/// under it.
pub(super) struct Looks {
    mesh: Handle<Mesh>,
    night: Handle<StandardMaterial>,
    deep: Handle<StandardMaterial>,
}

/// A beam of light: two crossed wedges from the lens out to `BEAM_REACH` along `+Y`, opening to
/// `BEAM_WIDTH`, strongest along its middle near the lens.
fn beam_mesh() -> Mesh {
    let half = BEAM_WIDTH / 2.0;
    let (mut positions, mut colors) = (Vec::new(), Vec::new());
    let (lamp, middle, edge) = ([1.0; 4], [1.0, 1.0, 1.0, 0.2], [1.0, 1.0, 1.0, 0.0]);
    let far = Vec3::Y * BEAM_REACH;
    for across in [Vec3::X, Vec3::Z] {
        for side in [1.0, -1.0] {
            positions.extend([Vec3::ZERO, far, far + across * half * side]);
            colors.extend([lamp, middle, edge]);
        }
    }
    let count = positions.len();
    Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; count])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

fn light(strength: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: BEAM_COLOR.with_alpha(strength),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// Gives the searchlights their beams, shows those that shine, and lights what they meet. After
/// the plumes, which fill the lights again each frame.
#[allow(clippy::too_many_arguments)]
pub(super) fn shine_searchlights(
    mut commands: Commands,
    world: Res<ClientWorldMap>,
    (clock, local): (Res<ClientTime>, Option<Res<LocalHour>>),
    lamps: Query<(Entity, &ShipModule, &GlobalTransform, Option<&Beam>)>,
    mut beams: Query<(&mut Visibility, &mut MeshMaterial3d<StandardMaterial>), Without<ShipModule>>,
    mut lights: ResMut<EngineLights>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut looks: Local<Option<Looks>>,
) {
    let looks = looks.get_or_insert_with(|| Looks {
        mesh: meshes.add(beam_mesh()),
        night: materials.add(light(0.0)),
        deep: materials.add(light(BEAM_STRENGTH)),
    });
    let dark = (1.0 - daylight(local_clock(clock.0, local.as_deref()))).clamp(0.0, 1.0);
    if let Some(mut night) = materials.get_mut(&looks.night) {
        let strength = dark * BEAM_STRENGTH;
        if (night.base_color.alpha() - strength).abs() > 1e-3 {
            night.base_color = BEAM_COLOR.with_alpha(strength);
        }
    }
    let vehicles = world.blocks.vehicles();
    for (entity, module, at, beam) in &lamps {
        if module.part.id != BlockId::Searchlight {
            continue;
        }
        let Some(beam) = beam else {
            let child = commands
                .spawn((
                    Name::new("Searchlight beam"),
                    Mesh3d(looks.mesh.clone()),
                    MeshMaterial3d(looks.night.clone()),
                    Transform::from_translation(LENS),
                    Visibility::Hidden,
                    NotShadowCaster,
                    NotShadowReceiver,
                    ChildOf(entity),
                ))
                .id();
            commands.entity(entity).insert(Beam(child));
            continue;
        };
        let Ok((mut visibility, mut material)) = beams.get_mut(beam.0) else {
            continue;
        };
        let lit = vehicles.get(module.vehicle).is_some_and(|vehicle| {
            vehicle.block(module.part.cell).is_some_and(|block| {
                submarine::is_lit(block) && !modules::is_faulty(block) && under_way(vehicle, module)
            })
        });
        let lens = at.transform_point(LENS);
        let deep = submarine::depth_at(&world.blocks, lens).is_some();
        let shines = lit && (deep || dark > DARK_ENOUGH);
        visibility.set_if_neq(if shines {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !shines {
            continue;
        }
        let wanted = if deep { &looks.deep } else { &looks.night };
        if material.0 != *wanted {
            material.0 = wanted.clone();
        }
        // on the first block ahead, or at the end of the beam
        let ahead = at.rotation() * Vec3::Y;
        let reach = ground_along(&world.blocks, lens, ahead, BEAM_REACH as i32)
            .map_or(BEAM_REACH, |reach| (reach - 0.8).max(1.0));
        lights.0.push((lens + ahead * reach).extend(SPOT_LEVEL));
        lights.0.push((lens + ahead * 0.6).extend(LENS_LEVEL));
    }
}
