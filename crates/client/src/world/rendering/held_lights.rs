//! The light of what the players hold: a player holding a block that gives light, such as a
//! torch, in either hand, lights the blocks around it as the block would, a level less a block,
//! while it moves. Every player's items in hand are known (the local player's from its inventory,
//! the others' from the server, `PlayerStateView::held` and `off_hand`), so each sees the torch
//! of the others light their way.
//!
//! The light of the placed blocks is worked out as the chunks are meshed (`lighting.rs`): doing
//! it again at every step of a player would mesh the chunks around it again and again. The held
//! lights are rather a buffer the chunk shader reads (`HeldLights` in `chunk.wesl`), written in
//! place as the players move: it lights each face it is turned toward by its distance, through
//! the blocks between them, which a light carried by a player crosses for a moment only.
//!
//! The buffer carries the holds of the vehicles too (`vehicles::holds`), which the liquids read,
//! and the look of the chunks (`ChunkLook`), which changes in play.

use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;
use bevy::render::storage::ShaderBuffer;
use shared::players::Player;
use shared::world::{ItemId, ItemType};

use crate::player::hand::HeldItem;
use crate::player::off_hand::OffHandItem;
use crate::portal::PortalCamera;
use crate::state::GameState;
use crate::vehicles::holds::{DryHold, DryHolds, MAX_HOLDS};
use crate::vehicles::plumes::EngineLights;
use crate::world::light_hues::LightHues;
use crate::world::lighting::MAX_LIGHT;
use crate::world::{ChunkLook, MaterialResource};

/// How many held lights the shader reads: those nearest the camera. Keep it in sync with
/// `HeldLights` in `chunk.wesl`.
pub const MAX_HELD_LIGHTS: usize = 8;

/// How high above the centre of a player's box its light is: about its hand.
const HAND_HEIGHT: f32 = 0.3;

/// The held lights, `HeldLights` in `chunk.wesl`, bound at 109 in the chunk materials: in `xyz`
/// where each is, in `w` its light level; the first `count` only are lit.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub struct HeldLightsShading {
    pub sources: [Vec4; MAX_HELD_LIGHTS],
    pub count: u32,
}

/// What the buffer holds: the held lights, then the colours of the light of the blocks around
/// the camera (`light_hues`), which would otherwise take a binding of their own, the holds of
/// the vehicles the water is not drawn in (`vehicles::holds`), which the liquids read, and the
/// look of the chunks (`ChunkLook`), which would otherwise be in their materials.
#[derive(ShaderType)]
struct LightsBuffer {
    held: HeldLightsShading,
    /// The lowest block of the grid of the colours.
    hues_corner: IVec4,
    /// The holds, `DryHold` after `DryHold`; the first `hold_count` only.
    holds: [Vec4; 5 * MAX_HOLDS],
    hold_count: u32,
    look: ChunkLook,
    #[shader(size(runtime))]
    hues: Vec<u32>,
}

impl LightsBuffer {
    fn new(held: HeldLightsShading, hues: &LightHues, dry: &[DryHold], look: ChunkLook) -> Self {
        let mut holds = [Vec4::ZERO; 5 * MAX_HOLDS];
        for (slot, hold) in holds.chunks_mut(5).zip(dry) {
            slot.copy_from_slice(hold);
        }
        Self {
            held,
            hues_corner: hues.corner.extend(0),
            holds,
            hold_count: dry.len().min(MAX_HOLDS) as u32,
            look,
            hues: hues.cells.clone(),
        }
    }
}

/// The buffer of the lights, with none.
pub fn new_held_lights_buffer() -> ShaderBuffer {
    crate::world::rendering::shader_buffers::shader_buffer_of(&LightsBuffer::new(
        HeldLightsShading::default(),
        &LightHues::default(),
        &[],
        ChunkLook::default(),
    ))
}

/// The light level of `item` held: that of the block it places, if it gives any.
pub fn held_light_level(item: ItemId) -> u8 {
    match item.get_default_type() {
        ItemType::Block(block) => block.light_emission().min(MAX_LIGHT),
        _ => 0,
    }
}

/// The light level a player holding `hands` gives: that of the brighter of the two.
fn hands_light_level(hands: [Option<ItemId>; 2]) -> u8 {
    hands
        .into_iter()
        .flatten()
        .map(held_light_level)
        .max()
        .unwrap_or(0)
}

/// The held lights of `players`, by where each is and what it holds in its two hands, the
/// nearest `eye` first.
fn shading_of(
    players: impl IntoIterator<Item = (Vec3, [Option<ItemId>; 2])>,
    eye: Vec3,
) -> HeldLightsShading {
    let mut lights: Vec<Vec4> = players
        .into_iter()
        .filter_map(|(at, hands)| {
            let level = hands_light_level(hands);
            (level > 0).then(|| (at + Vec3::Y * HAND_HEIGHT).extend(level as f32))
        })
        .collect();
    lights.sort_by(|a, b| {
        a.truncate()
            .distance_squared(eye)
            .total_cmp(&b.truncate().distance_squared(eye))
    });
    let mut shading = HeldLightsShading::default();
    for (slot, light) in shading.sources.iter_mut().zip(&lights) {
        *slot = *light;
    }
    shading.count = lights.len().min(MAX_HELD_LIGHTS) as u32;
    shading
}

/// Adds the fire of the big `engines` to the lights held: once no slot is free, it takes the
/// place of the farthest of them.
fn add_engine_lights(shading: &mut HeldLightsShading, engines: &[Vec4]) {
    let engines = &engines[..engines.len().min(MAX_HELD_LIGHTS)];
    let first = (shading.count as usize).min(MAX_HELD_LIGHTS - engines.len());
    shading.sources[first..first + engines.len()].copy_from_slice(engines);
    shading.count = shading.count.max((first + engines.len()) as u32);
}

/// Writes the held lights in the buffer of the chunk materials, and the look of the chunks
/// whenever it changes, in the menus too.
pub fn held_lights_plugin(app: &mut App) {
    app.init_resource::<ChunkLook>().add_systems(
        PostUpdate,
        held_lights_system
            .after(TransformSystems::Propagate)
            .run_if(in_state(GameState::Game).or_else(resource_changed::<ChunkLook>)),
    );
}

/// Tells the chunk shader where the players holding a light are, and the look of the chunks,
/// when that changes.
pub fn held_lights_system(
    players: Query<(&GlobalTransform, &HeldItem, Option<&OffHandItem>), With<Player>>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<PortalCamera>)>,
    engines: Option<Res<EngineLights>>,
    (hues, holds, look): (Res<LightHues>, Option<Res<DryHolds>>, Res<ChunkLook>),
    materials: Res<MaterialResource>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut written: Local<Option<(HeldLightsShading, u32, Vec<DryHold>, ChunkLook)>>,
) {
    let eye = cameras
        .iter()
        .next()
        .map_or(Vec3::ZERO, GlobalTransform::translation);
    let mut shading = shading_of(
        players.iter().map(|(transform, held, off_hand)| {
            let off_hand = off_hand.and_then(|off_hand| off_hand.item());
            (transform.translation(), [held.item(), off_hand])
        }),
        eye,
    );
    add_engine_lights(
        &mut shading,
        engines.as_ref().map_or(&[], |lights| &lights.0),
    );
    let dry = holds.as_ref().map_or(&[][..], |holds| &holds.0[..]);
    if written
        .as_ref()
        .is_some_and(|(held, version, was, looked)| {
            (*held, *version, *looked) == (shading, hues.version, *look) && was == dry
        })
    {
        return;
    }
    if let Some(mut buffer) = buffers.get_mut(&materials.held_lights) {
        // The same size: the buffer on the GPU is written in place, and stays bound
        crate::world::rendering::shader_buffers::write_shader_buffer(
            &mut buffer,
            &LightsBuffer::new(shading, &hues, dry, *look),
        );
        *written = Some((shading, hues.version, dry.to_vec(), *look));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::world::BlockId;

    #[test]
    fn a_torch_gives_the_light_of_its_block_and_a_stick_none() {
        assert_eq!(
            held_light_level(ItemId::Torch),
            BlockId::Torch.light_emission()
        );
        assert!(held_light_level(ItemId::Torch) > 0);
        assert_eq!(held_light_level(ItemId::Stick), 0);
        assert_eq!(held_light_level(ItemId::Dirt), 0);
    }

    #[test]
    fn only_the_players_holding_a_light_are_lit_the_nearest_first() {
        let far = Vec3::new(40., 0., 0.);
        let near = Vec3::new(2., 0., 0.);
        let shading = shading_of(
            [
                (far, [Some(ItemId::Torch), None]),
                (Vec3::ZERO, [None, None]),
                (Vec3::ONE, [Some(ItemId::Stick), None]),
                (near, [Some(ItemId::IronPickaxe), Some(ItemId::Torch)]),
            ],
            Vec3::ZERO,
        );
        assert_eq!(shading.count, 2);
        let level = held_light_level(ItemId::Torch) as f32;
        assert_eq!(
            shading.sources[0],
            (near + Vec3::Y * HAND_HEIGHT).extend(level)
        );
        assert_eq!(
            shading.sources[1],
            (far + Vec3::Y * HAND_HEIGHT).extend(level)
        );
    }

    #[test]
    fn past_the_most_the_shader_reads_the_farthest_are_left_out() {
        let players =
            (0..MAX_HELD_LIGHTS + 3).map(|i| (Vec3::X * i as f32, [Some(ItemId::Torch), None]));
        let shading = shading_of(players, Vec3::ZERO);
        assert_eq!(shading.count as usize, MAX_HELD_LIGHTS);
        assert_eq!(
            shading.sources[MAX_HELD_LIGHTS - 1].x,
            (MAX_HELD_LIGHTS - 1) as f32
        );
    }

    #[test]
    fn every_engine_light_has_a_slot_of_its_own_and_takes_none_of_a_nearer_torch() {
        for held in 0..=MAX_HELD_LIGHTS {
            let players = (0..held).map(|i| (Vec3::X * i as f32, [Some(ItemId::Torch), None]));
            let torches = shading_of(players, Vec3::ZERO);
            for burning in 0..=MAX_HELD_LIGHTS {
                let engines: Vec<Vec4> = (0..burning)
                    .map(|i| Vec4::new(0., 100. + i as f32, 0., 9.))
                    .collect();
                let mut shading = torches;
                add_engine_lights(&mut shading, &engines);
                let lit = &shading.sources[..shading.count as usize];
                assert_eq!(lit.len(), (held + burning).min(MAX_HELD_LIGHTS));
                assert!(engines.iter().all(|light| lit.contains(light)));
                let kept = held.min(MAX_HELD_LIGHTS - burning);
                assert_eq!(lit[..kept], torches.sources[..kept]);
            }
        }
    }

    /// The look of the chunks changes in play (the zone's light, night vision) and in the menus
    /// (the brightness) without a change of their materials, which would prepare every chunk
    /// drawn again: it must reach the shader through this buffer, whatever the state.
    #[test]
    fn a_change_of_the_look_of_the_chunks_is_written_in_the_buffer_in_the_menus_too() {
        use bevy::state::app::StatesPlugin;

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), StatesPlugin))
            .init_state::<GameState>()
            .init_asset::<ShaderBuffer>()
            .init_resource::<LightHues>()
            .add_plugins(held_lights_plugin);
        let buffer = app
            .world_mut()
            .resource_mut::<Assets<ShaderBuffer>>()
            .add(new_held_lights_buffer());
        app.insert_resource(MaterialResource {
            held_lights: buffer.clone(),
            ..default()
        });
        let written = |app: &App| {
            let buffers = app.world().resource::<Assets<ShaderBuffer>>();
            buffers
                .get(&buffer)
                .unwrap()
                .cast_slice::<u8>()
                .map(<[u8]>::to_vec)
        };
        let buffer_of = |look| {
            Some(crate::world::rendering::shader_buffers::storage_bytes(
                &LightsBuffer::new(
                    HeldLightsShading::default(),
                    &LightHues::default(),
                    &[],
                    look,
                ),
            ))
        };
        app.update();
        assert_eq!(written(&app), buffer_of(ChunkLook::default()));

        let look = ChunkLook {
            night_vision: 1.0,
            dark_light: Vec4::new(0.2, 0.3, 0.4, 1.0),
            ..default()
        };
        *app.world_mut().resource_mut::<ChunkLook>() = look;
        app.update();
        assert_eq!(*app.world().resource::<State<GameState>>(), GameState::Menu);
        assert_eq!(written(&app), buffer_of(look));
    }

    #[test]
    fn the_brighter_hand_lights_a_torch_in_the_off_hand_as_in_the_main_one() {
        let torch = held_light_level(ItemId::Torch);
        assert_eq!(hands_light_level([None, Some(ItemId::Torch)]), torch);
        assert_eq!(hands_light_level([Some(ItemId::Torch), None]), torch);
        assert_eq!(
            hands_light_level([Some(ItemId::Torch), Some(ItemId::Lantern)]),
            torch.max(held_light_level(ItemId::Lantern))
        );
        assert_eq!(hands_light_level([Some(ItemId::Stick), None]), 0);
        assert_eq!(hands_light_level([None, None]), 0);
    }
}
