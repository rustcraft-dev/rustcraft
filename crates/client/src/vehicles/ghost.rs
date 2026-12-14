//! The module the player holds, shown where it would go (`docs/rfcs/ship-modules.md`, Yard): a
//! light in its shape, green where it has room and red where it has none, and its twin's with the
//! mirror on. It is what `building::preview` says, which the server's placing follows.

use bevy::gltf::{Gltf, GltfMesh, GltfNode};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use shared::messages::NetworkAction;
use shared::players::{Player, ViewMode};
use shared::vehicles::building::{preview, Preview};
use shared::vehicles::{aboard, VehiclePose};
use shared::world::{BlockData, BlockId};

use super::modules::{model_of, placed, ModuleModels, FAR_NAME};
use super::power_view::{ghostly, HoloMaterial};
use super::ships::Mirror;
use crate::camera::CameraController;
use crate::input::data::GameAction;
use crate::input::keyboard::is_action_pressed;
use crate::network::buffered_client::CurrentFrameInputs;
use crate::player::CurrentPlayerMarker;
use crate::state::{GameSet, GameState, KeyMap};
use crate::ui::hud::UIMode;
use crate::world::{ClientWorldMap, GraphicsSettings};

const FITS: Vec3 = Vec3::new(0.2, 1.0, 0.45);
const REFUSED: Vec3 = Vec3::new(1.0, 0.12, 0.08);

/// A module shown where it is not yet.
#[derive(Component)]
pub struct Ghost;

/// What the ghosts drawn show.
#[derive(Default, PartialEq)]
struct Drawn(Vec<(BlockId, bool)>);

pub(super) fn ghost_plugin(app: &mut App) {
    app.add_systems(
        Update,
        show_ghosts
            .after(GameSet::Camera)
            .run_if(in_state(GameState::Game)),
    );
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show_ghosts(
    mut commands: Commands,
    (world, ui_mode, view_mode): (Res<ClientWorldMap>, Res<UIMode>, Res<ViewMode>),
    (keys, key_map, mirror): (Res<ButtonInput<KeyCode>>, Res<KeyMap>, Res<Mirror>),
    frame_inputs: Res<CurrentFrameInputs>,
    player: Query<&Player, With<CurrentPlayerMarker>>,
    camera: Query<&Transform, (With<CameraController>, Without<Ghost>)>,
    mut ghosts: Query<(Entity, &mut Transform), With<Ghost>>,
    (models, gltfs, nodes, gltf_meshes): (
        Res<ModuleModels>,
        Res<Assets<Gltf>>,
        Res<Assets<GltfNode>>,
        Res<Assets<GltfMesh>>,
    ),
    settings: Res<GraphicsSettings>,
    mut materials: ResMut<Assets<HoloMaterial>>,
    mut drawn: Local<Drawn>,
) {
    let seen = || -> Option<Preview> {
        let (player, camera) = (player.single().ok()?, camera.single().ok()?);
        if *ui_mode != UIMode::Closed || player.is_dead() || !player.game_mode.may_build() {
            return None;
        }
        let mut input = frame_inputs.0.clone();
        input.camera = view_mode.look(camera);
        input.view_mode = *view_mode;
        input.deck_frame = aboard::frame_for(player, &world.blocks);
        input.inputs.remove(&NetworkAction::SneakOrFlyDown);
        if is_action_pressed(GameAction::FlyDown, &keys, &key_map) {
            input.inputs.insert(NetworkAction::SneakOrFlyDown);
        }
        if mirror.0 {
            input.inputs.insert(NetworkAction::Mirror);
        }
        preview(player, &world.blocks, &input)
    };
    let seen = seen();
    let pose = seen
        .as_ref()
        .and_then(|seen| world.blocks.vehicles().get(seen.on?))
        .map_or(VehiclePose::default(), |vehicle| vehicle.pose);
    let cores = seen.map(|seen| seen.cores).unwrap_or_default();
    let at = |cell: IVec3, block: &BlockData| {
        Transform::from_translation(pose.translation).with_rotation(pose.rotation)
            * placed(cell, block)
    };
    let wanted = Drawn(
        cores
            .iter()
            .map(|(_, block, fits)| (block.id, *fits))
            .collect(),
    );
    if *drawn == wanted {
        for ((_, mut transform), (cell, block, _)) in ghosts.iter_mut().sort::<Entity>().zip(&cores)
        {
            transform.set_if_neq(at(*cell, block));
        }
        return;
    }
    for (entity, _) in &ghosts {
        commands.entity(entity).despawn();
    }
    for (cell, block, fits) in &cores {
        let Some(gltf) = model_of(block.id).and_then(|model| gltfs.get(models.handle(model)))
        else {
            // not loaded yet: drawn at the next frame
            *drawn = Drawn::default();
            return;
        };
        let colour = if *fits { FITS } else { REFUSED };
        let light = materials.add(ghostly(colour, settings.shaders));
        let ghost = commands
            .spawn((
                Ghost,
                Name::new("Module preview"),
                at(*cell, block),
                Visibility::Visible,
                DespawnOnExit(GameState::Game),
            ))
            .id();
        for (name, node) in &gltf.named_nodes {
            let Some(node) = nodes.get(node).filter(|_| !name.ends_with(FAR_NAME)) else {
                continue;
            };
            let mesh = node.mesh.as_ref().and_then(|mesh| gltf_meshes.get(mesh));
            let Some(primitive) = mesh.and_then(|mesh| mesh.primitives.first()) else {
                continue;
            };
            commands.spawn((
                Mesh3d(primitive.mesh.clone()),
                MeshMaterial3d(light.clone()),
                node.transform,
                NotShadowCaster,
                ChildOf(ghost),
            ));
        }
    }
    *drawn = wanted;
}
