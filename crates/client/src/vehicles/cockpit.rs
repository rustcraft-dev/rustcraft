//! The cockpit (`docs/rfcs/ship-modules.md`, Cockpit): the three screens of the dashboard of a
//! `CockpitNose`, live, for the pilot who sees from its seat. They are one picture, drawn by a
//! camera of the interface, and shown by three panes before the pilot's eyes, where the model has
//! its dashboard (`tools/assetgen/generate_ship_modules.py`, `before_the_pilot`): how hard the ship
//! pushes each way; its course, or the docking sight; its power, its ergol and its hold. At any
//! helm, the hotbar and the hand leave the view to the flight.

use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use shared::players::constants::EYE_HEIGHT;
use shared::players::sitting::seated_centre;
use shared::players::{Player, ViewMode};
use shared::vehicles::aboard::helm_of;
use shared::vehicles::flight::Axes;
use shared::vehicles::parts::parts_of;
use shared::vehicles::VehicleId;
use shared::world::BlockId;

use super::mesh::VehicleMeshes;
use crate::player::CurrentPlayerMarker;
use crate::state::GameState;
use crate::ui::hud::flight::screens;
use crate::ui::hud::helm_parts::HelmParts;
use crate::ui::hud::hotbar::Hotbar;
use crate::ui::hud::UIMode;
use crate::ui::theme;
use crate::world::ClientWorldMap;

/// How far the screens are from the eyes of the pilot, in blocks, how far under the horizon and
/// from one another, in degrees, and the size of one: as the model has them.
const FAR: f32 = 24.0 / 16.0;
const DOWN: f32 = 25.0;
const APART: f32 = 30.0;
const SIZE: Vec2 = Vec2::new(10.4 / 16.0, 7.8 / 16.0);
/// How many pixels of their picture a logical one takes.
const SHARP: f32 = 2.0;

/// What the pilot has before its eyes.
#[derive(Resource, Default, Debug)]
pub struct Cockpit {
    /// Whether the local player flies a ship: its hands are on the controls.
    pub flies: bool,
    /// The ship whose screens it reads, and the cell of its cockpit.
    screens: Option<(VehicleId, IVec3)>,
}

impl Cockpit {
    /// Whether the screens tell the pilot what the panel of the instruments would.
    pub fn has_screens(&self) -> bool {
        self.screens.is_some()
    }
}

/// The camera that draws the screens, the root of what it draws, and the panes that show it.
#[derive(Component)]
pub struct ScreenPart;

pub(super) fn cockpit_plugin(app: &mut App) {
    app.init_resource::<Cockpit>()
        .init_resource::<HelmParts>()
        .add_systems(
            Update,
            (sit_down, light_the_screens, scale_the_screens)
                .chain()
                .after(super::pose_vehicles)
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(OnExit(GameState::Game), leave);
}

fn leave(
    mut commands: Commands,
    mut cockpit: ResMut<Cockpit>,
    parts: Query<Entity, With<ScreenPart>>,
) {
    *cockpit = Cockpit::default();
    for part in &parts {
        commands.entity(part).try_despawn();
    }
}

/// Follows whether the player flies, and from which cockpit; the hotbar goes with its hands.
fn sit_down(
    player: Query<&Player, With<CurrentPlayerMarker>>,
    world: Res<ClientWorldMap>,
    (view, ui_mode): (Res<ViewMode>, Res<UIMode>),
    mut cockpit: ResMut<Cockpit>,
    mut hotbars: Query<&mut Visibility, With<Hotbar>>,
    mut helm_parts: ResMut<HelmParts>,
) {
    let vehicles = world.blocks.vehicles();
    let flown = player.single().ok().and_then(|player| {
        let id = helm_of(player, &world.blocks).filter(|_| !player.is_dead())?;
        let ship = vehicles
            .get(id)
            .filter(|ship| helm_parts.of(id, ship).jets)?;
        let seat = player.sitting?.at;
        let sees = *view == ViewMode::FirstPerson
            && ship
                .block(seat)
                .is_some_and(|block| block.id == BlockId::CockpitNose);
        Some(sees.then_some((id, seat)))
    });
    let (flies, screens) = (flown.is_some(), flown.flatten());
    if (cockpit.flies, cockpit.screens) != (flies, screens) {
        (cockpit.flies, cockpit.screens) = (flies, screens);
    }
    let hides = flies && *ui_mode != UIMode::Opened;
    for mut visibility in &mut hotbars {
        visibility.set_if_neq(if hides {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// A pane that shows the part `rank` of the three of the picture.
fn pane(rank: usize) -> Mesh {
    let mut mesh = Mesh::from(Rectangle::from_size(SIZE));
    if let Some(VertexAttributeValues::Float32x2(at)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0) {
        for at in at {
            at[0] = (at[0] + rank as f32) / 3.0;
        }
    }
    mesh
}

/// Puts the screens before the eyes of who sits down in a cockpit, and takes them away after.
#[allow(clippy::too_many_arguments)]
fn light_the_screens(
    mut commands: Commands,
    cockpit: Res<Cockpit>,
    (world, drawn): (Res<ClientWorldMap>, Res<VehicleMeshes>),
    parts: Query<Entity, With<ScreenPart>>,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut lit: Local<Option<(VehicleId, IVec3)>>,
) {
    // lit again once the ship is drawn anew, its panes gone with what it was
    if *lit == cockpit.screens && lit.is_some() != parts.is_empty() {
        return;
    }
    for part in &parts {
        commands.entity(part).try_despawn();
    }
    *lit = None;
    let Some((id, seat)) = cockpit.screens else {
        return;
    };
    let (Some(root), Some(ship)) = (drawn.root(id), world.blocks.vehicles().get(id)) else {
        return;
    };
    *lit = cockpit.screens;
    let size = screens::SIZE * Vec2::new(3.0, 1.0) * SHARP;
    let picture = images.add(Image::new_target_texture(
        size.x as u32,
        size.y as u32,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    let camera = commands
        .spawn((
            ScreenPart,
            Camera2d,
            Camera {
                // before the world, which shows the picture the same frame
                order: -5,
                clear_color: ClearColorConfig::Custom(theme::bevel_lo()),
                ..default()
            },
            RenderTarget::Image(ImageRenderTarget {
                handle: picture.clone(),
                scale_factor: SHARP,
            }),
            Msaa::Off,
        ))
        .id();
    let content = screens::spawn(&mut commands, &assets, camera);
    commands.entity(content).insert(ScreenPart);
    let glow = materials.add(StandardMaterial {
        base_color_texture: Some(picture),
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    let ahead = Axes::of(&parts_of(ship.blocks())).rotation();
    let eye = seated_centre(seat, shared::players::PLAYER_HEIGHT) + Vec3::Y * EYE_HEIGHT;
    for rank in 0..3 {
        let aside = (1.0 - rank as f32) * APART.to_radians();
        let turn = ahead * Quat::from_rotation_y(aside) * Quat::from_rotation_x(-DOWN.to_radians());
        commands.spawn((
            ScreenPart,
            Mesh3d(meshes.add(pane(rank))),
            MeshMaterial3d(glow.clone()),
            Transform::from_translation(eye + turn * Vec3::NEG_Z * FAR).with_rotation(turn),
            NotShadowCaster,
            NotShadowReceiver,
            ChildOf(root),
        ));
    }
}

/// The picture of the screens is as large whatever the scale of the interface.
fn scale_the_screens(
    ui_scale: Res<UiScale>,
    mut cameras: Query<&mut RenderTarget, With<ScreenPart>>,
) {
    let wanted = SHARP / ui_scale.0.max(0.1);
    for mut target in &mut cameras {
        if let RenderTarget::Image(image) = &*target {
            if image.scale_factor != wanted {
                let handle = image.handle.clone();
                *target = RenderTarget::Image(ImageRenderTarget {
                    handle,
                    scale_factor: wanted,
                });
            }
        }
    }
}
