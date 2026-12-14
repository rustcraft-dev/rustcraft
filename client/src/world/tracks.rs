//! The railway tracks as a client sees them (`shared::world::track`): the server tells all of them
//! (`TrackMsg`), and those within the render distance are drawn, two rails on their sleepers along
//! each curve. A section is drawn in pieces short enough to lie on the ground of a round world,
//! each put in the picture as a body is (`chart`), and on the sheet it is on.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use shared::features::FeatureCodec;
use shared::messages::FeatureMessage;
use shared::world::track::{Curve, Section, TrackMsg};
use shared::world::{world_position_to_chunk_position, ChunkMap, Globes};
use shared::CHUNK_SIZE;

use super::{granted_render_distance, ClientWorldMap, RenderDistance, ServerRenderDistanceLimit};
use crate::player::CurrentPlayerMarker;
use crate::state::GameState;

/// The longest a piece may be, in blocks: the ground of the Earth falls by less than a hundredth
/// of a block from its middle to its ends.
const PIECE: f32 = 16.0;
/// Between the middles of the two rails, in blocks.
pub(crate) const GAUGE: f32 = 2.0;
/// A rail, in blocks: how wide, and the length of the straight bars it is made of.
const RAIL: Vec2 = Vec2::new(0.14, 1.0);
/// How high the top of the rails is over the track's line, where the wheels roll.
pub(crate) const RAILHEAD: f32 = 0.34;
const STEEL: Color = Color::srgb(0.46, 0.45, 0.46);
/// A sleeper: how long across the track, how high, how wide along it, and how far apart two are.
const SLEEPER: Vec3 = Vec3::new(3.0, 0.14, 0.32);
const SLEEPER_STEP: f32 = 0.8;
const WOOD: Color = Color::srgb(0.27, 0.18, 0.11);
/// The ballast the sleepers lie in: how wide, and how high it comes between them.
const BALLAST: Vec2 = Vec2::new(3.8, 0.08);
const STONE: Color = Color::srgb(0.38, 0.37, 0.36);

/// The sections drawn: the curve and the pieces of each; and what they were chosen from.
#[derive(Resource, Default)]
pub struct DrawnTracks {
    sections: HashMap<Section, (Curve, Vec<Entity>)>,
    /// The version of the tracks, the chunk of the player and the render distance.
    from: Option<(u64, IVec3, u32)>,
    material: Option<Handle<StandardMaterial>>,
}

impl DrawnTracks {
    /// How many sections are drawn.
    #[cfg(test)]
    pub fn sections(&self) -> usize {
        self.sections.len()
    }
}

/// Takes the tracks the server told in `msg` into `blocks`, in place of those known: whether it
/// told them. They are known at once, whatever the state of the game, as the power lines are.
pub fn receive_tracks(blocks: &mut ChunkMap, msg: &FeatureMessage) -> bool {
    if msg.feature != TrackMsg::FEATURE {
        return false;
    }
    match TrackMsg::decode(msg) {
        Ok(TrackMsg::All(map)) => blocks.tracks_mut().replace(map),
        // the answers to the track layer (`trains::layer`)
        Ok(_) => return false,
        Err(err) => warn!("{err}"),
    }
    true
}

/// Draws the sections that come within the render distance, or change, and takes away those that
/// leave it, or were lifted.
fn draw_tracks(
    mut commands: Commands,
    world: Res<ClientWorldMap>,
    mut drawn: ResMut<DrawnTracks>,
    player: Query<&Transform, With<CurrentPlayerMarker>>,
    render_distance: Option<Res<RenderDistance>>,
    server_limit: Option<Res<ServerRenderDistanceLimit>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let tracks = world.blocks.tracks();
    if tracks.is_empty() && drawn.sections.is_empty() {
        return;
    }
    let Ok(player) = player.single() else {
        return;
    };
    let eye = player.translation;
    let distance = granted_render_distance(render_distance.as_deref(), server_limit.as_deref());
    let from = (
        tracks.version(),
        world_position_to_chunk_position(eye),
        distance,
    );
    if drawn.from == Some(from) {
        return;
    }
    drawn.from = Some(from);
    let drawn = &mut *drawn;
    let globes = world.blocks.globes();
    let reach = (distance as i32 * CHUNK_SIZE) as f32;
    let mut left = std::mem::take(&mut drawn.sections);
    for section in tracks.sections() {
        let Some(curve) = tracks.curve(section, globes) else {
            continue;
        };
        let middle = curve.point(curve.length() / 2.0).on_sheet(globes).at;
        if globes.distance(eye, middle) > reach + curve.length() / 2.0 {
            continue;
        }
        let pieces = match left.remove(section) {
            Some((known, pieces)) if known == curve => pieces,
            known => {
                left.extend(known.map(|known| (*section, known)));
                let material = drawn
                    .material
                    .get_or_insert_with(|| {
                        materials.add(StandardMaterial {
                            perceptual_roughness: 0.7,
                            ..default()
                        })
                    })
                    .clone();
                pieces(&curve, globes, COLORS)
                    .map(|(at, mesh)| {
                        commands
                            .spawn((
                                Name::new("Track"),
                                Mesh3d(meshes.add(mesh)),
                                MeshMaterial3d(material.clone()),
                                at,
                                NotShadowCaster,
                                DespawnOnExit(GameState::Game),
                            ))
                            .id()
                    })
                    .collect()
            }
        };
        drawn.sections.insert(*section, (curve, pieces));
    }
    for piece in left.into_values().flat_map(|(_, pieces)| pieces) {
        commands.entity(piece).despawn();
    }
}

/// The pieces drawn go with the game left: the next game draws its tracks afresh.
fn forget_tracks(mut drawn: ResMut<DrawnTracks>) {
    drawn.sections.clear();
    drawn.from = None;
}

/// The colours of a track: its rails, its sleepers and its ballast.
const COLORS: [Color; 3] = [STEEL, WOOD, STONE];

/// The pieces of `curve`: the mesh of each, laid from its middle, and where that is.
pub(crate) fn pieces<'a>(
    curve: &'a Curve,
    globes: &'a Globes,
    [steel, wood, stone]: [Color; 3],
) -> impl Iterator<Item = (Transform, Mesh)> + 'a {
    let length = curve.length();
    let count = (length / PIECE).ceil().max(1.0);
    let sleepers = (length / SLEEPER_STEP).round().max(1.0);
    let step = length / count;
    (0..count as u32).map(move |i| {
        let (start, end) = (i as f32 * step, (i + 1) as f32 * step);
        let middle = curve.point((start + end) / 2.0).at;
        let mut bars = Bars::default();
        let parts = (step / RAIL.y).ceil();
        for part in 0..parts as u32 {
            let along = |part: u32| start + step * part as f32 / parts;
            let (near, far) = (curve.point(along(part)), curve.point(along(part + 1)));
            let (bed, bed_end) = (near.at - middle, far.at - middle);
            bars.add(bed, bed_end, 0.0, BALLAST.x, BALLAST.y, stone);
            for side in [-0.5, 0.5] {
                let rail = |point: shared::world::track::TrackPoint| {
                    let aside = point.along.cross(Vec3::Y).normalize_or(Vec3::X);
                    point.at - middle + aside * (side * GAUGE)
                };
                bars.add(
                    rail(near),
                    rail(far),
                    SLEEPER.y,
                    RAIL.x,
                    RAILHEAD - SLEEPER.y,
                    steel,
                );
            }
        }
        // those whose middle is on the piece, evenly along the whole section
        let first = (start / length * sleepers - 0.5).ceil().max(0.0) as u32;
        for sleeper in first..sleepers as u32 {
            let along = (sleeper as f32 + 0.5) / sleepers * length;
            if along >= end {
                break;
            }
            let point = curve.point(along);
            let half = point.along * (SLEEPER.z / 2.0);
            let at = point.at - middle;
            bars.add(at - half, at + half, 0.0, SLEEPER.x, SLEEPER.y, wood);
        }
        let seam = globes.seam_at(middle).unwrap_or_default();
        let at = Transform::from_translation(seam.point(middle)).with_rotation(seam.rotation());
        (at, bars.mesh())
    })
}

/// The bars a piece of track is made of.
#[derive(Default)]
pub(crate) struct Bars {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Bars {
    /// Adds a bar of `width` by `height` that goes from `start` to `end`, its underside `raised`
    /// over them, which is not drawn.
    pub fn add(
        &mut self,
        start: Vec3,
        end: Vec3,
        raised: f32,
        width: f32,
        height: f32,
        color: Color,
    ) {
        let along = (end - start).normalize_or(Vec3::Z);
        let aside = along.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = aside.cross(along);
        let corner = |end: Vec3, side: f32, over: f32| {
            end + aside * (side * width / 2.0) + up * (raised + over * height)
        };
        let faces = [
            (
                up,
                [
                    (start, -1.0, 1.0),
                    (start, 1.0, 1.0),
                    (end, 1.0, 1.0),
                    (end, -1.0, 1.0),
                ],
            ),
            (
                aside,
                [
                    (start, 1.0, 1.0),
                    (start, 1.0, 0.0),
                    (end, 1.0, 0.0),
                    (end, 1.0, 1.0),
                ],
            ),
            (
                -aside,
                [
                    (start, -1.0, 0.0),
                    (start, -1.0, 1.0),
                    (end, -1.0, 1.0),
                    (end, -1.0, 0.0),
                ],
            ),
            (
                along,
                [
                    (end, -1.0, 1.0),
                    (end, 1.0, 1.0),
                    (end, 1.0, 0.0),
                    (end, -1.0, 0.0),
                ],
            ),
            (
                -along,
                [
                    (start, 1.0, 1.0),
                    (start, -1.0, 1.0),
                    (start, -1.0, 0.0),
                    (start, 1.0, 0.0),
                ],
            ),
        ];
        let color = color.to_linear().to_f32_array();
        for (normal, corners) in faces {
            let first = self.positions.len() as u32;
            for (end, side, over) in corners {
                self.positions.push(corner(end, side, over));
                self.normals.push(normal);
                self.colors.push(color);
            }
            self.indices
                .extend([0, 1, 2, 0, 2, 3].map(|index| first + index));
        }
    }

    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

pub fn tracks_plugin(app: &mut App) {
    app.init_resource::<DrawnTracks>()
        .add_systems(OnExit(GameState::Game), forget_tracks)
        .add_systems(Update, draw_tracks.run_if(in_state(GameState::Game)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::world::track::{TrackPoint, Tracks};
    use shared::world::Sheets;

    /// The bug caught: faces turned inside out, which are not drawn.
    #[test]
    fn every_face_of_a_bar_is_wound_as_its_normal() {
        let mut bars = Bars::default();
        bars.add(Vec3::ZERO, Vec3::new(3.0, 0.5, 2.0), 0.1, 0.4, 0.2, WOOD);
        for face in bars.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| bars.positions[face[i] as usize]);
            let normal = bars.normals[face[0] as usize];
            assert!((b - a).cross(c - a).dot(normal) > 0.0, "{normal}");
        }
    }

    /// The bug caught: a piece past the edge of a sheet drawn out in the map, off the world, or
    /// turned aside from the one before.
    #[test]
    fn the_pieces_of_a_section_over_an_edge_are_drawn_where_the_track_is() {
        let sheets = Sheets::earth();
        let globes = Globes::of(Some(sheets), None);
        let edge = sheets.half() as f32;
        let mut tracks = Tracks::default();
        let [from, to] = [-40.0, 60.0].map(|past| TrackPoint {
            at: Vec3::new(200.0, 70.0, edge + past),
            along: Vec3::Z,
        });
        let (p, q) = (tracks.end_at(from, &globes), tracks.end_at(to, &globes));
        let curve = tracks.lay(p, q.opposite(), &globes).unwrap();
        let placed: Vec<Transform> = pieces(&curve, &globes, COLORS).map(|(at, _)| at).collect();
        let step = curve.length() / placed.len() as f32;
        for (i, at) in placed.iter().enumerate() {
            assert_eq!(globes.seam_at(at.translation), None);
            let here = curve.point((i as f32 + 0.5) * step).on_sheet(&globes);
            assert!(here.at.distance(at.translation) < 0.1);
        }
        let turned = placed.iter().filter(|at| at.rotation != placed[0].rotation);
        let past = placed.iter().filter(|at| {
            globes
                .unfolding(placed[0].translation, at.translation)
                .is_some()
        });
        assert!(past.count() > 0);
        // turned by the seam exactly where its ways are
        let seam = globes.seam_at(to.at).unwrap();
        assert_eq!(turned.count() > 0, seam.quarters() != 0);
    }

    #[test]
    fn the_tracks_told_replace_the_tracks_known() {
        let globes = Globes::default();
        let mut told = Tracks::default();
        let [from, to] = [0.0, 50.0].map(|z| TrackPoint {
            at: Vec3::Z * z,
            along: Vec3::Z,
        });
        let (p, q) = (told.end_at(from, &globes), told.end_at(to, &globes));
        told.lay(p, q.opposite(), &globes).unwrap();
        let mut blocks = ChunkMap::default();
        for map in [told.to_map(), Default::default()] {
            let msg = TrackMsg::All(map.clone()).encode().unwrap();
            assert!(receive_tracks(&mut blocks, &msg));
            assert_eq!(blocks.tracks().to_map(), map);
        }
    }
}
