//! The threads of the stations, as every client draws them (`docs/rfcs/orbital-stations.md`,
//! 11; `shared::world::solar::station::thread`): a cable of light from the ground anchor to the
//! orbital anchor of each linked thread, in every frame it is seen from.
//!
//! From the frame of the Earth, its leg there rises straight from the ground anchor in the map
//! (bent onto the ball by the chart, as all that stands in the world), and the rest of it is seen
//! as the stations are seen from there (`View::seen`), joined to the top of the leg: the land and
//! the open space are not drawn at one size (a block of space is 3.5 of the land), so that from
//! afar the leg and the rest would part, the cable ending in the sky under its station. From the
//! open space, a planet or a station, it goes from the point of the ball of the ground anchor to
//! the orbital anchor. Each thread is a few stretched boxes of one mesh, placed again at each
//! frame and never meshed again, each as wide as a few pixels at its distance, never thinner than
//! `CORE`: a line of light from afar.

use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use shared::world::solar::Frame;

use crate::state::{GameSet, GameState};
use crate::world::chart::{Unbent, WorldChart};
use crate::world::solar::{Sight, SolarSight};

/// How thick the cable is drawn near, in blocks.
const CORE: f32 = 0.3;
/// How much thicker it is drawn for each block of distance from the camera: a few pixels wide
/// whatever the distance.
const SPREAD: f32 = 0.0035;
/// How many boxes the leg in the Earth's frame is drawn with, shorter near the ground: the
/// chart bends each about its middle.
const EARTH_PIECES: usize = 16;
/// How many boxes each stretch through space is drawn with, for their widths to follow the
/// distance.
const SPACE_PIECES: usize = 16;
/// The light of the cable: a pale cyan that glows.
const GLOW: LinearRgba = LinearRgba::rgb(1.2, 3.2, 4.0);

/// A box of a cable drawn by `draw_threads`, which keeps as many as the threads need: in the
/// map, bent by the chart, or `Unbent` where it is placed as seen from the camera.
#[derive(Component)]
pub struct ThreadPiece;

/// The mesh and the material of the cables, made once.
#[derive(Resource, Default)]
struct ThreadLook(Option<(Handle<Mesh>, Handle<StandardMaterial>)>);

/// A piece of a cable as the camera draws it: from `from` to `to`, and whether it lies in the
/// map, for the chart to bend, or is placed as seen already.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub from: Vec3,
    pub to: Vec3,
    pub in_map: bool,
}

/// The pieces of the line through `points`, each stretch cut in `count` at the shares `cut`
/// gives (from 0 to 1).
fn cut_line(points: &[Vec3], count: usize, cut: impl Fn(f32) -> f32, in_map: bool) -> Vec<Piece> {
    let mut pieces = Vec::new();
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if a.distance_squared(b) < 1e-6 {
            continue;
        }
        let at = |i: usize| a.lerp(b, cut(i as f32 / count as f32));
        pieces.extend((0..count).map(|i| Piece {
            from: at(i),
            to: at(i + 1),
            in_map,
        }));
    }
    pieces
}

/// The pieces of every linked thread of the solar system of the camera of `sight`, `drawn` the
/// place a point of the map is drawn at (the chart of a round Earth).
pub fn thread_pieces(sight: &Sight, drawn: impl Fn(Vec3) -> Vec3) -> Vec<Piece> {
    let solar = &sight.solar;
    let seen = |place: Vec3| sight.view.seen(sight.eye, place);
    let mut pieces = Vec::new();
    for rank in 0..solar.stations.len() {
        let (Some([earth, ..]), Some([ball, out, hold])) = (
            solar.thread_path(rank, sight.time),
            solar.thread_in_space(rank, sight.time),
        ) else {
            continue;
        };
        if sight.frame == Frame::Earth {
            // shorter near the ground, where the chart bends the most around the camera
            let leg = [earth.from, earth.to];
            pieces.extend(cut_line(&leg, EARTH_PIECES, |t| t * t, true));
            // on from the top of the leg as it is drawn: right under, it meets the rest where it
            // is seen; from afar, the cable bends there rather than ending in the sky
            pieces.extend(cut_line(
                &[drawn(earth.to), seen(out), seen(hold)],
                SPACE_PIECES,
                |t| t,
                false,
            ));
        } else {
            let line = [seen(ball), seen(out), seen(hold)];
            pieces.extend(cut_line(&line, SPACE_PIECES, |t| t, false));
        }
    }
    pieces
}

/// Where the box of `piece` is drawn for a camera at `eye`: along it, as wide as `SPREAD` of
/// the distance to its nearest point.
fn placed(piece: &Piece, eye: Vec3) -> Transform {
    let along = piece.to - piece.from;
    let length = along.length();
    let way = along / length.max(1e-6);
    let nearest = piece.from + way * (eye - piece.from).dot(way).clamp(0.0, length);
    let wide = CORE.max(nearest.distance(eye) * SPREAD);
    Transform::from_translation((piece.from + piece.to) / 2.0)
        .with_rotation(Quat::from_rotation_arc(Vec3::Z, way))
        .with_scale(Vec3::new(wide, wide, length))
}

/// Draws the threads for the camera: the boxes kept, placed again, hidden when unused, and those
/// missing made.
fn draw_threads(
    mut commands: Commands,
    sight: Res<SolarSight>,
    chart: Option<Res<WorldChart>>,
    mut look: ResMut<ThreadLook>,
    mut drawn: Query<(&mut Transform, &mut Visibility, Has<Unbent>), With<ThreadPiece>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let Some(sight) = sight.0.as_ref() else {
        for (_, mut visibility, _) in &mut drawn {
            visibility.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let bent = |at: Vec3| {
        let chart = chart.as_deref().and_then(|chart| chart.holding(at));
        chart.map_or(at, |(_, chart)| chart.point(at))
    };
    let (mut in_map, mut seen): (Vec<Piece>, Vec<Piece>) = thread_pieces(sight, bent)
        .into_iter()
        .partition(|piece| piece.in_map);
    for (mut transform, mut visibility, unbent) in &mut drawn {
        match if unbent { seen.pop() } else { in_map.pop() } {
            Some(piece) => {
                *transform = placed(&piece, sight.eye);
                visibility.set_if_neq(Visibility::Inherited);
            }
            None => {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
    }
    if in_map.is_empty() && seen.is_empty() {
        return;
    }
    let (Some(mut meshes), Some(mut materials)) = (meshes, materials) else {
        return;
    };
    let (mesh, material) = look
        .0
        .get_or_insert_with(|| {
            let material = StandardMaterial {
                base_color: Color::srgb(0.55, 0.9, 1.0),
                emissive: GLOW,
                perceptual_roughness: 1.0,
                fog_enabled: false,
                ..default()
            };
            (
                meshes.add(Cuboid::from_length(1.0)),
                materials.add(material),
            )
        })
        .clone();
    let mut spawn = |piece: Piece, unbent: bool| {
        let mut entity = commands.spawn((
            ThreadPiece,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            placed(&piece, sight.eye),
            Visibility::Inherited,
            NotShadowCaster,
            NotShadowReceiver,
            // thousands of blocks long, past the far plane of the culling
            NoFrustumCulling,
            DespawnOnExit(GameState::Game),
        ));
        if unbent {
            entity.insert(Unbent);
        }
    };
    for piece in in_map {
        spawn(piece, false);
    }
    for piece in seen {
        spawn(piece, true);
    }
}

/// Draws the threads of the stations.
pub fn threads_plugin(app: &mut App) {
    app.init_resource::<ThreadLook>().add_systems(
        Update,
        draw_threads
            .after(GameSet::Camera)
            .run_if(in_state(GameState::Game)),
    );
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use bevy::ecs::system::RunSystemOnce;
    use shared::world::solar::station::{alcove_cell, OrbitKind, Thread};
    use shared::world::solar::{round_test_system, Solar};

    use super::*;
    use crate::world::solar::SolarClock;

    const TIME: f64 = 12_345.0;
    const GROUND: IVec3 = IVec3::new(37, 70, -21);

    /// A round system with a fixed station over `GROUND`, its thread linked, and the cell of its
    /// orbital anchor.
    fn threaded() -> (Solar, IVec3) {
        let mut solar = round_test_system();
        let (lowest, highest) = solar.station_radii();
        let way = (solar.earth_point(GROUND.as_vec3() + 0.5, TIME) - solar.centre).normalize();
        let at = solar.centre + way * (lowest + highest) / 2.0;
        let mut station = solar
            .found_station((0, "Spire"), OrbitKind::Fixed, at, (TIME, 0))
            .expect("founded");
        let orbital = alcove_cell(station.alcove) + IVec3::new(4, -6, 9);
        station.thread = Thread {
            orbital: Some(orbital),
            ground: Some(GROUND),
        };
        solar.stations.push(station);
        (solar, orbital)
    }

    fn sight(solar: &Solar, eye: Vec3) -> Sight {
        let clock = SolarClock {
            time: TIME,
            running: true,
        };
        Sight::new(Arc::new(solar.clone()), eye, &clock, IVec2::ZERO)
    }

    /// The bugs caught: a linked thread drawn nowhere, or drawn broken, or away from its
    /// anchors, from the ground or from its station; an unlinked one drawn.
    #[test]
    fn a_linked_thread_is_drawn_whole_from_its_ground_anchor_and_from_its_station() {
        let (solar, orbital) = threaded();
        let foot = GROUND.as_vec3() + Vec3::new(0.5, 1.0, 0.5);
        // from the ground beside the ground anchor
        let pieces = thread_pieces(&sight(&solar, foot + Vec3::new(6.0, 1.0, 2.0)), |at| at);
        let in_map: Vec<&Piece> = pieces.iter().filter(|p| p.in_map).collect();
        assert!(in_map.first().is_some_and(|p| p.from.distance(foot) < 1e-3));
        assert!(in_map
            .windows(2)
            .all(|w| w[0].to.distance(w[1].from) < 1e-3));
        assert!(in_map.iter().all(|p| p.to.y > p.from.y), "straight up");
        assert!(pieces.iter().any(|p| !p.in_map), "and on into the sky");
        // from inside the station, ending on its orbital anchor
        let hold = orbital.as_vec3() + 0.5;
        let pieces = thread_pieces(&sight(&solar, hold + Vec3::new(-3.0, 2.0, 5.0)), |at| at);
        assert!(!pieces.is_empty() && pieces.iter().all(|p| !p.in_map));
        assert!(pieces.last().is_some_and(|p| p.to.distance(hold) < 0.5));
        assert!(pieces
            .windows(2)
            .all(|w| w[0].to.distance(w[1].from) < 1e-2));
        // unlinked, nothing
        let mut cut = solar.clone();
        cut.stations[0].thread.ground = None;
        assert!(thread_pieces(&sight(&cut, foot), |at| at).is_empty());
    }

    /// The bug caught: the cable seen from the land far from its ground anchor ending in the
    /// sky, its part through space seen elsewhere, at the size of space: on a flat Earth, whose
    /// sky is seen from the top of the ball wherever one stands, far aside.
    #[test]
    fn the_cable_seen_from_afar_on_the_land_is_one_line_from_its_anchor_to_its_station() {
        let (round, _) = threaded();
        let flat = Solar {
            land: None,
            ..round.clone()
        };
        let foot = GROUND.as_vec3() + Vec3::new(0.5, 1.0, 0.5);
        for (solar, far) in [&round, &flat]
            .into_iter()
            .flat_map(|solar| [50.0, 400.0, 1500.0].map(|far| (solar, far)))
        {
            let eye = foot + Vec3::new(far, 20.0, far / 3.0);
            let sight = sight(solar, eye);
            assert_eq!(sight.frame, Frame::Earth);
            let pieces = thread_pieces(&sight, |at| at);
            assert!(pieces.first().is_some_and(|p| p.from.distance(foot) < 1e-3));
            assert!(
                pieces
                    .windows(2)
                    .all(|w| w[0].to.distance(w[1].from) < 1e-2),
                "from {far} blocks: {pieces:?}"
            );
            let station = sight
                .view
                .seen(eye, solar.thread_in_space(0, TIME).unwrap()[2]);
            assert!(pieces.last().is_some_and(|p| p.to.distance(station) < 1e-2));
        }
    }

    /// The bug caught: a thread with no box to show it, or boxes left shown once it is gone.
    #[test]
    fn the_cable_of_a_linked_thread_has_boxes_shown_and_hidden_once_it_is_unlinked() {
        let (solar, _) = threaded();
        let eye = GROUND.as_vec3() + Vec3::new(10.0, 2.0, 0.0);
        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<StandardMaterial>>();
        world.init_resource::<ThreadLook>();
        world.insert_resource(SolarSight(Some(sight(&solar, eye))));
        world.run_system_once(draw_threads).unwrap();
        let shown = |world: &mut World| {
            let mut query = world.query_filtered::<(&Visibility, &Mesh3d), With<ThreadPiece>>();
            query
                .iter(world)
                .filter(|(visibility, _)| **visibility != Visibility::Hidden)
                .count()
        };
        assert!(shown(&mut world) > 0, "the cable is drawn");
        let mut cut = solar.clone();
        cut.stations[0].thread.orbital = None;
        world.insert_resource(SolarSight(Some(sight(&cut, eye))));
        world.run_system_once(draw_threads).unwrap();
        assert_eq!(shown(&mut world), 0, "and hidden once unlinked");
    }
}
