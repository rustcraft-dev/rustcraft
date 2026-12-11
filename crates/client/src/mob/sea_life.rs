//! The creatures of the living sea as the client shows them (`MobKind::is_sea_creature`,
//! `docs/rfcs/living-sea.md`, L12), beside what every mob has: the octopus takes the colour of
//! the floor under it while it keeps still (`camouflage_octopuses`) and leaves a cloud of ink as
//! it flees; a dolphin throws spray as it leaps out of the water and as it falls back in, and a
//! gannet as it plunges into it and as it flies off (`ink_and_splashes`). The jellyfish's glow is its model's (`generate_sea_life.py`).

use std::collections::HashMap;

use bevy::prelude::*;
use rand::Rng;
use shared::world::{BlockId, MobAction, MobKind};

use super::hurt::OwnMaterial;
use super::Mob;
use crate::portal::particles::spawn_particle;
use crate::ui::hud::minimap::colors::MinimapColors;
use crate::world::ClientWorldMap;

/// How long an octopus takes to blend into the floor, and to show its own colours again, in
/// seconds.
const HIDE_SECONDS: f32 = 1.5;
const SHOW_SECONDS: f32 = 0.3;
/// The steps by which its palette is turned.
const BLEND_STEP: f32 = 1.0 / 16.0;
/// The colour of a floor whose colour is not known.
const SANDY: [u8; 3] = [0xA8, 0x9C, 0x82];
/// The puffs of a cloud of ink, and of a splash of a dolphin.
const INK_PUFFS: u32 = 36;
const SPLASH_DROPS: u32 = 24;

/// The cube, the spray and the ink, made once, and the colour of the body of the octopus's
/// materials.
#[derive(Resource, Default)]
pub struct SeaLook {
    particles: Option<(
        Handle<Mesh>,
        Handle<StandardMaterial>,
        Handle<StandardMaterial>,
    )>,
    /// The colour of the body of the palette of each of its own materials (`palette_body`).
    bodies: HashMap<AssetId<StandardMaterial>, Vec3>,
}

/// How far an octopus has blended into its floor, 0 to 1, and its skins: how far and into what
/// floor they were last turned.
#[derive(Component, Default)]
pub struct Camouflage {
    blend: f32,
    shown: Option<(f32, Vec3)>,
    skins: Vec<Skin>,
}

/// A material of an octopus's model, and the copy its meshes wear over `palette`, a copy of its
/// palette.
struct Skin {
    own: Handle<StandardMaterial>,
    worn: Handle<StandardMaterial>,
    palette: Handle<Image>,
}

/// A mesh of an octopus that wears its `Skin`.
#[derive(Component)]
pub struct Dressed;

/// What a creature of the sea did when last seen: an octopus fled, a dolphin was in the water.
#[derive(Component)]
pub struct SeaCues {
    fleeing: bool,
    in_water: bool,
}

/// The block of the floor under a mob of `kind` drawn at `centre`, through the water it swims in.
fn floor_under(world: &ClientWorldMap, kind: MobKind, centre: Vec3, scale: f32) -> Option<BlockId> {
    let under = centre - Vec3::Y * (kind.size().y * scale / 2.0 + 0.1);
    (0..3)
        .map(|down| under - Vec3::Y * down as f32)
        .filter_map(|at| world.blocks.get_block(at.floor().as_ivec3()))
        .map(|block| block.id)
        .find(|id| !id.is_watery())
}

/// A texel of an octopus's skin of colour `texel`, `share` of the way into a floor of colour
/// `floor`, in linear light: hidden, it takes the floor's colour, as light or as dark against it
/// as the texel is against `body`, the colour of most of the skin, so that the skin keeps its
/// pattern; but it is never lit more than `MAX_LIFT` times the floor (a dark eye is not made to
/// glow).
pub fn hide_texel(texel: Vec3, body: Vec3, floor: Vec3, share: f32) -> Vec3 {
    let hidden = floor * (light(texel) / light(body).max(0.01)).min(MAX_LIFT);
    texel.lerp(hidden, share.clamp(0.0, 1.0))
}

/// The most a texel of a hidden octopus is lit against its floor.
const MAX_LIFT: f32 = 1.3;

/// The lightness of a colour in linear light.
fn light(colour: Vec3) -> f32 {
    colour.dot(Vec3::new(0.2126, 0.7152, 0.0722))
}

/// The colour of the body of a palette texture (`generate_hostiles.py`: one pixel per colour of
/// the model, the rest black), in linear light: the one of middle lightness, the few of the eyes
/// and the spots, dark or pale, and the black unused pixels left out.
fn palette_body(image: &Image) -> Option<Vec3> {
    let size = image.size();
    let mut colours: Vec<Vec3> = (0..size.y)
        .flat_map(|y| (0..size.x).map(move |x| (x, y)))
        .filter_map(|(x, y)| image.get_color_at(x, y).ok())
        .map(|colour| colour.to_linear())
        .filter(|colour| colour.alpha >= 0.5)
        .map(|colour| Vec3::new(colour.red, colour.green, colour.blue))
        .filter(|colour| colour.element_sum() > 0.003)
        .collect();
    colours.sort_by(|a, b| light(*a).total_cmp(&light(*b)));
    colours.get(colours.len() / 2).copied()
}

/// Blends each octopus into the floor under it while it keeps still (`MobAction::Idle`), its
/// own colours back as soon as it moves: the meshes of its model wear a copy of their material
/// over a copy of its palette, turned toward the colour of the floor (`MinimapColors`,
/// `hide_texel`) by steps of `BLEND_STEP`. A mesh flashing red from a blow (`hurt`) is dressed
/// once the flash is over.
#[allow(clippy::type_complexity)]
pub fn camouflage_octopuses(
    mut commands: Commands,
    time: Res<Time>,
    world: Res<ClientWorldMap>,
    colours: Option<Res<MinimapColors>>,
    mut octopuses: Query<(Entity, &Mob, &Transform, Option<&mut Camouflage>)>,
    children: Query<&Children>,
    mut meshes: Query<
        (Entity, &mut MeshMaterial3d<StandardMaterial>),
        (Without<Dressed>, Without<OwnMaterial>),
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut look: ResMut<SeaLook>,
) {
    let dt = time.delta_secs();
    for (entity, mob, transform, camouflage) in &mut octopuses {
        if mob.kind != MobKind::Octopus {
            continue;
        }
        let Some(mut camouflage) = camouflage else {
            commands.entity(entity).insert(Camouflage::default());
            continue;
        };
        let still = mob.action == MobAction::Idle;
        camouflage.blend = if still {
            (camouflage.blend + dt / HIDE_SECONDS).min(1.0)
        } else {
            (camouflage.blend - dt / SHOW_SECONDS).max(0.0)
        };
        let mut meshes = meshes
            .iter_many_mut(children.iter_descendants(entity))
            .matched();
        while let Some((mesh, mut material)) = meshes.fetch_next() {
            let own = material.0.clone();
            let skin = match camouflage.skins.iter().find(|skin| skin.own == own) {
                Some(skin) => skin,
                None => {
                    let Some(skin) = skin_of(own.clone(), &mut materials, &mut images) else {
                        continue;
                    };
                    camouflage.skins.push(skin);
                    camouflage.shown = None;
                    camouflage.skins.last().unwrap()
                }
            };
            material.0 = skin.worn.clone();
            commands.entity(mesh).insert(Dressed);
        }
        let floor = floor_under(&world, mob.kind, transform.translation, mob.scale).map(|id| {
            let [r, g, b] = colours.as_ref().map_or(SANDY, |colours| colours.get(id));
            let linear = Color::srgb_u8(r, g, b).to_linear();
            Vec3::new(linear.red, linear.green, linear.blue)
        });
        // Under no known floor it shows its own colours
        let step = (camouflage.blend / BLEND_STEP).round() * BLEND_STEP;
        let wanted = floor.map_or((0.0, Vec3::ZERO), |floor| (step, floor));
        if camouflage.shown == Some(wanted) {
            continue;
        }
        let Camouflage { skins, shown, .. } = &mut *camouflage;
        for skin in skins.iter() {
            if !turn_skin(skin, wanted, &mut look, &materials, &mut images) {
                continue;
            }
            *shown = Some(wanted);
        }
    }
}

/// The copies a mesh of material `own` wears on an octopus; none while they are not loaded.
fn skin_of(
    own: Handle<StandardMaterial>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) -> Option<Skin> {
    let mut copy = materials.get(&own)?.clone();
    let palette = images.get(copy.base_color_texture.as_ref()?)?.clone();
    let palette = images.add(palette);
    copy.base_color_texture = Some(palette.clone());
    Some(Skin {
        own,
        worn: materials.add(copy),
        palette,
    })
}

/// Turns the palette of `skin` `share` of the way toward a floor of colour `floor`
/// (`wanted`); false while the own palette is not loaded.
fn turn_skin(
    skin: &Skin,
    (share, floor): (f32, Vec3),
    look: &mut SeaLook,
    materials: &Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) -> bool {
    let Some(body) = skin_body(look, &skin.own, materials, images) else {
        return false;
    };
    let own = materials
        .get(&skin.own)
        .and_then(|own| own.base_color_texture.as_ref())
        .and_then(|texture| images.get(texture))
        .cloned();
    let (Some(own), Some(mut worn)) = (own, images.get_mut(&skin.palette)) else {
        return false;
    };
    let size = own.size();
    for (x, y) in (0..size.y).flat_map(|y| (0..size.x).map(move |x| (x, y))) {
        let Ok(texel) = own.get_color_at(x, y) else {
            continue;
        };
        let linear = texel.to_linear();
        let rgb = Vec3::new(linear.red, linear.green, linear.blue);
        let hidden = hide_texel(rgb, body, floor, share);
        let colour = LinearRgba::new(hidden.x, hidden.y, hidden.z, linear.alpha);
        let _ = worn.set_color_at(x, y, colour.into());
    }
    true
}

/// The colour of the body of the palette of the material `own`, read once; none while its
/// texture is not loaded.
fn skin_body(
    look: &mut SeaLook,
    own: &Handle<StandardMaterial>,
    materials: &Assets<StandardMaterial>,
    images: &Assets<Image>,
) -> Option<Vec3> {
    if let Some(body) = look.bodies.get(&own.id()) {
        return Some(*body);
    }
    let texture = materials.get(own)?.base_color_texture.as_ref()?;
    let body = palette_body(images.get(texture)?)?;
    look.bodies.insert(own.id(), body);
    Some(body)
}

/// A cloud of ink where an octopus starts to flee; spray where a dolphin or a gannet leaves the
/// water and where it goes back in.
pub fn ink_and_splashes(
    mut commands: Commands,
    world: Res<ClientWorldMap>,
    mut creatures: Query<(Entity, &Mob, &Transform, Option<&mut SeaCues>)>,
    mut look: ResMut<SeaLook>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut rng = rand::thread_rng();
    for (entity, mob, transform, cues) in &mut creatures {
        if !matches!(
            mob.kind,
            MobKind::Octopus | MobKind::Dolphin | MobKind::Gannet
        ) {
            continue;
        }
        let at = transform.translation;
        let fleeing = mob.action == MobAction::Flee;
        let in_water = world
            .blocks
            .get_block(at.floor().as_ivec3())
            .is_some_and(|block| block.id.is_watery());
        let Some(mut cues) = cues else {
            commands
                .entity(entity)
                .insert(SeaCues { fleeing, in_water });
            continue;
        };
        let (cube, spray, ink) = look
            .particles
            .get_or_insert_with(|| particle_assets(&mut meshes, &mut materials))
            .clone();
        if mob.kind == MobKind::Octopus && fleeing && !cues.fleeing {
            let back = transform.rotation * Vec3::NEG_Z;
            for _ in 0..INK_PUFFS {
                let out = Vec3::new(
                    rng.gen_range(-1.0..1.0),
                    rng.gen_range(-0.5..1.0),
                    rng.gen_range(-1.0..1.0),
                );
                commands.queue(spawn_particle(
                    cube.clone(),
                    ink.clone(),
                    at + out * 0.3,
                    rng.gen_range(2.0..3.5),
                    rng.gen_range(0.35..0.8),
                    out * rng.gen_range(0.5..2.0) + back * 1.5,
                ));
            }
        }
        if matches!(mob.kind, MobKind::Dolphin | MobKind::Gannet) && in_water != cues.in_water {
            for _ in 0..SPLASH_DROPS {
                let angle = rng.gen_range(0.0..std::f32::consts::TAU);
                let out = Vec3::new(angle.cos(), 0.0, angle.sin());
                commands.queue(spawn_particle(
                    cube.clone(),
                    spray.clone(),
                    at + out * rng.gen_range(0.1..0.6),
                    rng.gen_range(0.6..1.1),
                    rng.gen_range(0.1..0.25),
                    out * rng.gen_range(1.0..3.0) + Vec3::Y * rng.gen_range(3.0..7.0),
                ));
            }
        }
        cues.fleeing = fleeing;
        cues.in_water = in_water;
    }
}

/// The cube, the spray and the ink.
fn particle_assets(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> (
    Handle<Mesh>,
    Handle<StandardMaterial>,
    Handle<StandardMaterial>,
) {
    let flat = |colour: Color| StandardMaterial {
        base_color: colour,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    };
    (
        meshes.add(Cuboid::from_length(1.0)),
        materials.add(flat(Color::srgba(0.93, 0.97, 1.0, 0.8))),
        materials.add(flat(Color::srgba(0.04, 0.03, 0.07, 0.8))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hidden_skin_takes_the_floor_colour_and_keeps_its_pattern() {
        let body = Vec3::new(0.6, 0.2, 0.12);
        let floor = Vec3::new(0.2, 0.2, 0.22);
        let (pale, dark) = (body * 1.2, body * 0.5);
        assert_eq!(hide_texel(pale, body, floor, 0.0), pale);
        // As light as the body, it is the floor; lighter or darker, it stays so
        assert!((hide_texel(body, body, floor, 1.0) - floor).length() < 1e-4);
        let (pale, dark) = (
            hide_texel(pale, body, floor, 1.0),
            hide_texel(dark, body, floor, 1.0),
        );
        assert!(pale.cmpgt(floor).all() && dark.cmplt(floor).all());
        // halfway lies between
        let half = hide_texel(body, body, floor, 0.5);
        for axis in 0..3 {
            let (a, b) = (body[axis].min(floor[axis]), body[axis].max(floor[axis]));
            assert!((a..=b).contains(&half[axis]), "{half}");
        }
    }

    /// A palette of `colours`, one pixel each, the rest black, as the models' are.
    fn palette(colours: &[[u8; 4]]) -> Image {
        use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
        let mut pixels = vec![0u8; 8 * 8 * 4];
        for (pixel, colour) in pixels.chunks_mut(4).zip(colours) {
            pixel.copy_from_slice(colour);
        }
        Image::new(
            Extent3d {
                width: 8,
                height: 8,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            default(),
        )
    }

    #[test]
    fn an_octopus_keeping_still_takes_the_colour_of_its_floor_and_its_own_once_it_moves() {
        use shared::world::{BlockData, BlockDirection, Chunk, ServerMob};
        use std::time::Duration;
        let mut map = ClientWorldMap::default();
        map.blocks.insert_chunk(IVec3::ZERO, Chunk::new());
        let stone = BlockData::new(BlockId::Stone, BlockDirection::Front);
        map.blocks.set_block(IVec3::new(1, 0, 1), stone);
        for y in 1..4 {
            let water = BlockData::new(BlockId::Water, BlockDirection::Front);
            map.blocks.set_block(IVec3::new(1, y, 1), water);
        }
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<SeaLook>()
            .insert_resource(map)
            .add_systems(Update, camouflage_octopuses);
        let texture = app
            .world_mut()
            .resource_mut::<Assets<Image>>()
            .add(palette(&[[200, 60, 40, 255]]));
        let own = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color_texture: Some(texture),
                ..default()
            });
        let mesh = app.world_mut().spawn(MeshMaterial3d(own.clone())).id();
        let server = ServerMob::new(MobKind::Octopus, Vec3::new(1.5, 1.4, 1.5));
        let mut mob = Mob::of(0, &server);
        mob.action = MobAction::Idle;
        let at = Transform::from_translation(server.position);
        let octopus = app.world_mut().spawn((mob, at)).add_child(mesh).id();
        let advance = |app: &mut App, seconds: f32| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(seconds));
            app.update();
        };
        // The colour of its skin where its palette has a colour
        let worn = |app: &App| {
            let worn = &app
                .world()
                .get::<MeshMaterial3d<StandardMaterial>>(mesh)
                .unwrap()
                .0;
            let materials = app.world().resource::<Assets<StandardMaterial>>();
            let texture = materials.get(worn).unwrap().base_color_texture.as_ref();
            let images = app.world().resource::<Assets<Image>>();
            let colour = images.get(texture.unwrap()).unwrap().get_color_at(0, 0);
            colour.unwrap().to_srgba().to_vec3()
        };
        let own_colour = worn(&app);
        let [r, g, b] = SANDY.map(|channel| f32::from(channel) / 255.0);
        let floor = Vec3::new(r, g, b);
        for _ in 0..4 {
            advance(&mut app, HIDE_SECONDS);
        }
        let hidden = worn(&app);
        assert!(
            hidden.distance(floor) < own_colour.distance(floor) / 2.0,
            "still, it takes the colour of its floor: {hidden} {own_colour}"
        );
        app.world_mut().get_mut::<Mob>(octopus).unwrap().action = MobAction::Walk;
        for _ in 0..4 {
            advance(&mut app, SHOW_SECONDS);
        }
        assert!(
            worn(&app).distance(own_colour) < 0.02,
            "moving, its own colours"
        );
    }

    #[test]
    fn a_bright_spot_on_a_dark_skin_is_not_made_to_glow() {
        let body = Vec3::splat(0.01);
        let floor = Vec3::splat(0.5);
        let hidden = hide_texel(Vec3::ONE, body, floor, 1.0);
        assert!(hidden.max_element() <= floor.max_element() * MAX_LIFT + 1e-6);
    }

    #[test]
    fn the_body_of_a_palette_is_neither_its_eye_nor_its_unused_black_pixels() {
        let linear = |[r, g, b, _]: [u8; 4]| {
            let colour = Color::srgb_u8(r, g, b).to_linear();
            Vec3::new(colour.red, colour.green, colour.blue)
        };
        let (eye, body, spot) = ([20, 20, 24, 255], [200, 90, 50, 255], [250, 230, 200, 255]);
        let read = palette_body(&palette(&[body])).unwrap();
        assert!(read.distance(linear(body)) < 1e-3);
        let read = palette_body(&palette(&[eye, body, [190, 80, 45, 255], body, spot])).unwrap();
        assert!(read.distance(linear(body)) < 1e-3, "{read}");
    }
}
