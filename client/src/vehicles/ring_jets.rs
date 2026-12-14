//! The jets of the maneuvering rings: a beam out of each mouth of their four blocks of thrusters
//! (`tools/assetgen/generate_ship_modules.py`, `maneuvering_ring`) that pushes the way the ship is
//! pushed, drawn as the plumes of the engines (`plumes`).

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use shared::vehicles::flight::{Axes, Way};
use shared::vehicles::parts::{Part, PartKind};
use shared::world::BlockId;

use super::effects::push_of;
use super::modules::ShipModule;
use super::plumes::PlumeMaterial;
use crate::world::{ClientWorldMap, GraphicsSettings, ShaderQuality};

/// How fast a jet follows its throttle, a share a second, and the least throttle it shows at: the
/// dampeners never quite rest.
const FOLLOW: f32 = 12.0;
const SHOWS_AT: f32 = 0.04;
/// The throttle from which a jet is as bright as it gets.
const BRIGHT_AT: f32 = 0.35;
/// How far a jet along the hull leans out of it, so as to clear the sections beside the ring.
const LEAN: f32 = 0.3;

/// The sizes of a ring, in blocks: how far its faces are from its axis, how far the mouths aside
/// of a block of thrusters are from its middle, and the beam of a mouth.
struct Size {
    face: f32,
    aside: f32,
    radius: f32,
    length: f32,
}

impl Size {
    fn of(id: BlockId) -> Self {
        if id == BlockId::SlimManeuveringRing {
            Self {
                face: 1.5,
                aside: 0.375,
                radius: 0.3,
                length: 4.5,
            }
        } else {
            Self {
                face: 2.5,
                aside: 0.56,
                radius: 0.45,
                length: 7.0,
            }
        }
    }
}

/// The mouths of a ring that blow toward `out`, in its own axes (`y` along it, from its foot):
/// where each is, and the way of its jet.
fn mouths(size: &Size, out: Vec3) -> Vec<(Vec3, Vec3)> {
    let middle = Vec3::Y * 0.5;
    let sides = [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z];
    if out.y.abs() > 0.5 {
        return sides
            .map(|side| {
                let way = (out + side * LEAN).normalize();
                (middle + side * size.face + out * 0.4, way)
            })
            .to_vec();
    }
    // the block on that side, and the mouths aside of the two blocks across it
    let across = sides.into_iter().filter(|side| side.dot(out).abs() < 0.5);
    std::iter::once((middle + out * size.face, out))
        .chain(across.map(|side| {
            let at = middle + side * (size.face - 0.25) + out * size.aside;
            (at, out)
        }))
        .collect()
}

/// The jets of a ring that push one way.
struct Group {
    way: Way,
    throttle: f32,
    sheets: Vec<Entity>,
    material: Handle<PlumeMaterial>,
}

/// The jets of a ring, which its entity carries.
#[derive(Component)]
pub(super) struct RingJets {
    axes: Axes,
    groups: Vec<Group>,
}

/// Gives the maneuvering rings their jets.
pub(super) fn light_rings(
    mut commands: Commands,
    rings: Query<(Entity, &ShipModule, &Transform), Without<RingJets>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<PlumeMaterial>>,
) {
    for (entity, module, at) in &rings {
        if module.part.kind != PartKind::Ring {
            continue;
        }
        let size = Size::of(module.part.id);
        let across = half_width(&size) * 2.0;
        let mesh = meshes.add(
            Mesh::from(Cuboid::new(across, size.length, across))
                .translated_by(Vec3::Y * size.length / 2.0),
        );
        let axes = module.axes();
        let groups = Way::ALL
            .map(|way| {
                let material = materials.add(beam(&size, 0.0, 1.0));
                let out = at.rotation.inverse() * -axes.toward(way);
                let sheets = mouths(&size, out)
                    .into_iter()
                    .map(|(mouth, way)| {
                        commands
                            .spawn((
                                Name::new("Ring jet"),
                                Mesh3d(mesh.clone()),
                                MeshMaterial3d(material.clone()),
                                Transform::from_translation(mouth)
                                    .with_rotation(Quat::from_rotation_arc(Vec3::Y, way)),
                                Visibility::Hidden,
                                NotShadowCaster,
                                ChildOf(entity),
                            ))
                            .id()
                    })
                    .collect();
                Group {
                    way,
                    throttle: 0.0,
                    sheets,
                    material,
                }
            })
            .into();
        commands.entity(entity).insert(RingJets { axes, groups });
    }
}

fn half_width(size: &Size) -> f32 {
    size.radius * 2.0
}

fn beam(size: &Size, throttle: f32, bright: f32) -> PlumeMaterial {
    PlumeMaterial::beam(
        size.radius,
        size.length,
        half_width(size),
        throttle,
        bright * (throttle / BRIGHT_AT).min(1.0),
    )
}

/// Burns the jets of the rings, each as hard as its ring pushes that way.
pub(super) fn burn_rings(
    time: Res<Time>,
    world: Res<ClientWorldMap>,
    settings: Res<GraphicsSettings>,
    mut rings: Query<(&ShipModule, &mut RingJets)>,
    mut sheets: Query<&mut Visibility>,
    mut materials: ResMut<Assets<PlumeMaterial>>,
) {
    let follow = (FOLLOW * time.delta_secs()).min(1.0);
    // as the plumes of the engines
    let bright = if settings.shaders == ShaderQuality::Off {
        0.35
    } else {
        1.0
    };
    for (module, mut ring) in &mut rings {
        let Some(vehicle) = world.blocks.vehicles().get(module.vehicle) else {
            continue;
        };
        let RingJets { axes, groups } = &mut *ring;
        let part: &Part = &module.part;
        let size = Size::of(part.id);
        for group in groups {
            let push = if module.faulty {
                0.0
            } else {
                push_of(vehicle, axes, part, group.way)
            };
            group.throttle += (push - group.throttle) * follow;
            let burns = group.throttle > SHOWS_AT;
            for sheet in &group.sheets {
                if let Ok(mut visibility) = sheets.get_mut(*sheet) {
                    visibility.set_if_neq(if burns {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    });
                }
            }
            if burns {
                if let Some(mut look) = materials.get_mut(&group.material) {
                    *look = beam(&size, group.throttle, bright);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: a way no jet shows, or a jet that blows the way the ship goes or into its
    /// own ring.
    #[test]
    fn each_way_out_of_a_ring_has_mouths_that_blow_away_from_it() {
        for id in [BlockId::ManeuveringRing, BlockId::SlimManeuveringRing] {
            let size = Size::of(id);
            for out in [
                Vec3::X,
                Vec3::NEG_X,
                Vec3::Y,
                Vec3::NEG_Y,
                Vec3::Z,
                Vec3::NEG_Z,
            ] {
                let mouths = mouths(&size, out);
                assert!(!mouths.is_empty(), "{id:?} {out}");
                for (at, way) in &mouths {
                    assert!(way.dot(out) > 0.9, "{id:?} {out}: blows {way}");
                    let from_middle = *at - Vec3::Y * 0.5;
                    assert!(from_middle.dot(*way) > 0.0, "{id:?} {out}: into the ring");
                }
            }
        }
    }
}
