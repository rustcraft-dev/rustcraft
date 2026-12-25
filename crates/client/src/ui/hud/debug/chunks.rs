use crate::player::CurrentPlayerMarker;
use crate::state::GameState;
use crate::ui::theme;
use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use shared::CHUNK_SIZE;

use super::DebugOptions;

/// How many chunks high the borders are drawn.
const GHOST_CHUNKS: f32 = 16.0;

#[derive(Component)]
pub struct ChunkGhost;

pub fn setup_chunk_ghost(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        ChunkGhost,
        DespawnOnExit(GameState::Game),
        NotShadowCaster,
        Visibility::Visible,
        Mesh3d::from(meshes.add(create_repeated_wireframe_mesh(
            CHUNK_SIZE as f32,
            (CHUNK_SIZE as f32) * GHOST_CHUNKS,
            CHUNK_SIZE as u32,
        ))),
        MeshMaterial3d::from(materials.add(StandardMaterial {
            base_color: theme::wireframe(),
            unlit: true,
            ..default()
        })),
    ));
}

pub fn chunk_ghost_update_system(
    mut ghost_query: Query<(&mut Transform, &mut Visibility), With<ChunkGhost>>,
    player_query: Query<&Transform, (With<CurrentPlayerMarker>, Without<ChunkGhost>)>,
    debug_options: Res<DebugOptions>,
) {
    let Ok((mut transform, mut visibility)) = ghost_query.single_mut() else {
        return;
    };
    let Ok(player) = player_query.single() else {
        return;
    };

    let mut chunk = shared::world::world_position_to_chunk_position(player.translation).as_vec3();
    // the column of 16 chunks the player is in: from 0 on the ground, lower in the Abyss
    chunk.y = (chunk.y / GHOST_CHUNKS).floor() * GHOST_CHUNKS;
    // Written only when they change, as a write marks them changed for the frame
    let translation = chunk * (CHUNK_SIZE as f32);
    if transform.translation != translation {
        transform.translation = translation;
    }
    visibility.set_if_neq(if debug_options.is_chunk_debug_mode_enabled {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
}

fn create_repeated_wireframe_mesh(size: f32, height: f32, layers: u32) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::LineList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );

    let layer_height = height / layers as f32;

    let mut positions: Vec<[f32; 3]> = vec![];

    for i in 0..layers {
        let y_offset = i as f32 * layer_height;

        let top = y_offset + layer_height;
        let corners = [
            Vec3::new(0.0, y_offset, 0.0),   // bottom-back-left
            Vec3::new(size, y_offset, 0.0),  // bottom-back-right
            Vec3::new(size, y_offset, size), // bottom-front-right
            Vec3::new(0.0, y_offset, size),  // bottom-front-left
            Vec3::new(0.0, top, 0.0),        // top-back-left
            Vec3::new(size, top, 0.0),       // top-back-right
            Vec3::new(size, top, size),      // top-front-right
            Vec3::new(0.0, top, size),       // top-front-left
        ];

        let edges = [
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 0), // Bottom face edges
            (4, 5),
            (5, 6),
            (6, 7),
            (7, 4), // Top face edges
            (0, 4),
            (1, 5),
            (2, 6),
            (3, 7), // Vertical edges
        ];

        for &(start, end) in &edges {
            positions.push([corners[start].x, corners[start].y, corners[start].z]);
            positions.push([corners[end].x, corners[end].y, corners[end].z]);
        }
    }

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);

    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: no border around a player under the ground, down the Abyss.
    #[test]
    fn the_borders_are_drawn_around_the_player_at_every_height() {
        for y in [-200.5, -0.5, 70.0, 300.0] {
            let mut app = App::new();
            app.insert_resource(DebugOptions::default())
                .add_systems(Update, chunk_ghost_update_system);
            app.world_mut()
                .spawn((CurrentPlayerMarker {}, Transform::from_xyz(3.0, y, -7.0)));
            let ghost = app.world_mut().spawn((ChunkGhost, Visibility::Hidden));
            let ghost = ghost.id();
            app.world_mut()
                .entity_mut(ghost)
                .insert(Transform::default());
            app.update();
            let bottom = app.world().get::<Transform>(ghost).unwrap().translation.y;
            let height = CHUNK_SIZE as f32 * GHOST_CHUNKS;
            assert!((bottom..bottom + height).contains(&y), "at {y}");
        }
    }
}
