//! The seas of clouds of the veils (`world::clouds::veil`), drawn in a game.

use std::sync::Arc;

use bevy::prelude::*;
use shared::world::{BlockData, BlockDirection, BlockId, SkyWell, Veil, SKY_WELL_STEP};

use shared::{DAY_DURATION_IN_TICKS, NOON_IN_DAY};

use super::game::enter_world_with;
use super::harness::Options;
use super::portals::{mean_color, settle};
use super::seed::GameFolder;
use super::shaders::looking;
use crate::camera::CameraController;
use crate::player::CurrentPlayerMarker;
use crate::world::celestial::SkyLight;
use crate::world::rendering::climate::WorldSkyWells;
use crate::world::time::ClientTime;
use crate::world::{ClientWorldMap, ShaderQuality};

/// A sea laid over the ground around the player is drawn with the shaders off, whose camera
/// smooths the edges with four samples a pixel: the pass copies a multisampled depth then
/// (`veil_render.rs`), which a texture that no pass can draw into cannot hold, and the game
/// stopped on the error. Seen from above, the clouds hide the grass.
#[test]
fn a_sea_is_drawn_over_a_multisampled_view() {
    let folder = GameFolder::new()
        .with_file("video.ron", "(render_distance: 4)")
        .with_peaceful_world("Veil");
    let mut h = enter_world_with(folder, "Veil", small_screen());
    let world = h.world_mut();
    let camera = world
        .query_filtered::<Entity, With<CameraController>>()
        .single(world)
        .unwrap();
    world.entity_mut(camera).remove::<CameraController>();
    let player = world
        .query_filtered::<&Transform, With<CurrentPlayerMarker>>()
        .single(world)
        .unwrap()
        .translation;
    // A well of 32 by 32 cells around the player, all lowered under a veil over the ground
    let cells = 32;
    let ground = player.y as i16;
    world.insert_resource(WorldSkyWells(Arc::from(vec![SkyWell {
        zones: Vec::new(),
        min: player.xz().as_ivec2() - IVec2::splat(cells / 2 * SKY_WELL_STEP),
        size: IVec2::splat(cells),
        surfaces: vec![-200; (cells * cells) as usize],
        veil: Some(Veil {
            top: ground + 30,
            bottom: ground + 5,
            flock: 0,
        }),
    }])));
    let eye = player + Vec3::Y * 90.;
    *world.get_mut::<Transform>(camera).unwrap() = Transform::from_translation(eye)
        .with_rotation(looking(eye, player + Vec3::new(0., 0., 30.)));
    h.frames(30);

    assert!(!h.has_exited(), "the game stopped while drawing the sea");
    let world = h.world_mut();
    let samples = world
        .query_filtered::<&Msaa, With<Camera3d>>()
        .iter(world)
        .next()
        .copied();
    assert_eq!(samples, Some(Msaa::Sample4), "the view is multisampled");
    let shot = h.screenshot();
    let (w, height) = shot.dimensions();
    let [r, g, b] = shot.get_pixel(w / 2, height / 2).0.map(i32::from);
    assert!(
        r.min(g).min(b) > 150 && r.max(g).max(b) - r.min(g).min(b) < 50,
        "the middle of the view is the white of the clouds, not {r},{g},{b}"
    );
}

/// A screen of 640 by 360, drawn sooner, for a test that reads the middle of the view. Not for
/// one that compares the mean brightness of the whole screen: the HUD covers more of a small one.
fn small_screen() -> Options {
    Options {
        width: 640,
        height: 360,
        ..Options::default()
    }
}

/// A client in a world of its player, at noon, started with `options`, its camera held by the
/// test; with the player's place.
fn at_noon(options: Options) -> (super::harness::Harness, Vec3) {
    let folder = GameFolder::new()
        .with_file("video.ron", "(render_distance: 6)")
        .with_peaceful_world("Veil");
    let mut h = enter_world_with(folder, "Veil", options);
    let world = h.world_mut();
    let camera = world
        .query_filtered::<Entity, With<CameraController>>()
        .single(world)
        .unwrap();
    world.entity_mut(camera).remove::<CameraController>();
    let player = world
        .query_filtered::<&Transform, With<CurrentPlayerMarker>>()
        .single(world)
        .unwrap()
        .translation;
    let noon = 10 * DAY_DURATION_IN_TICKS + NOON_IN_DAY;
    world.insert_resource(ClientTime(noon));
    h.frames(10);
    (h, player)
}

/// A well of 32 by 32 cells around `player`, all lowered under a veil from 40 to 200 blocks over
/// the ground: its sea is thick everywhere, whatever its masses and valleys.
fn veiled_wells(player: Vec3) -> WorldSkyWells {
    let cells = 32;
    let ground = player.y as i16;
    WorldSkyWells(Arc::from(vec![SkyWell {
        zones: Vec::new(),
        min: player.xz().as_ivec2() - IVec2::splat(cells / 2 * SKY_WELL_STEP),
        size: IVec2::splat(cells),
        surfaces: vec![-200; (cells * cells) as usize],
        veil: Some(Veil {
            top: ground + 200,
            bottom: ground + 40,
            flock: 0,
        }),
    }]))
}

/// Points the camera of `h` from `eye` at `at`, and draws a few frames.
fn look(h: &mut super::harness::Harness, eye: Vec3, at: Vec3) {
    let world = h.world_mut();
    let camera = world
        .query_filtered::<Entity, With<Camera3d>>()
        .iter(world)
        .next()
        .unwrap();
    *world.get_mut::<Transform>(camera).unwrap() =
        Transform::from_translation(eye).with_rotation(looking(eye, at));
    h.frames(20);
}

/// The mean brightness of the view once it holds still: two pictures 10 frames apart within 0.2 %
/// of each other. On a loaded machine, chunks still come in 20 frames after a look, and a picture
/// taken then is darker or brighter than the next.
fn steady_luma(h: &mut super::harness::Harness) -> f32 {
    let timeout = super::harness::scaled(super::harness::SERVER);
    let start = web_time::Instant::now();
    let mut last = mean_luma(&h.screenshot());
    loop {
        h.frames(10);
        let luma = mean_luma(&h.screenshot());
        if (luma - last).abs() <= last * 0.002 {
            return luma;
        }
        assert!(
            start.elapsed() < timeout,
            "the view never held still: {last} then {luma}"
        );
        last = luma;
    }
}

/// The mean brightness of `shot`, from 0 to 255.
fn mean_luma(shot: &image::RgbImage) -> f32 {
    let sum: f64 = shot
        .pixels()
        .map(|p| f64::from(p.0[0]) * 0.3 + f64::from(p.0[1]) * 0.59 + f64::from(p.0[2]) * 0.11)
        .sum();
    (sum / f64::from(shot.width() * shot.height())) as f32
}

/// Lays a stone floor before the player, cleared of the terrain, with a slab hung `SLAB_HEIGHT`
/// over it, and returns the middle of the slab, on its underside.
fn build_slab(h: &mut super::harness::Harness) -> Vec3 {
    let feet = settle(h);
    let world = h.world_mut();
    let blocks = &mut world.resource_mut::<ClientWorldMap>().blocks;
    for (x, z) in (-10..=10).flat_map(|x| (4..=24).map(move |z| (x, z))) {
        for y in 0..=SLAB_HEIGHT {
            blocks.remove_block(feet + IVec3::new(x, y, z));
        }
        let stone = BlockData::new(BlockId::Stone, BlockDirection::Front);
        blocks.set_block(feet + IVec3::new(x, -1, z), stone);
        if x.abs() <= 2 && (z - 14).abs() <= 2 {
            blocks.set_block(feet + IVec3::new(x, SLAB_HEIGHT, z), stone);
        }
    }
    // Meshed and drawn
    h.frames(60);
    feet.as_vec3() + Vec3::new(0.5, SLAB_HEIGHT as f32, 14.5)
}

/// How high the slab of `build_slab` hangs over its floor, in blocks.
const SLAB_HEIGHT: i32 = 6;

/// How bright the floor under `slab` is in the sun and in the shadow of the slab, looked at from
/// `eye`: both in one picture, so that the hour and the clouds that drift by are the same.
fn sun_and_shadow(h: &mut super::harness::Harness, eye: Vec3, slab: Vec3) -> (f32, f32) {
    look(h, eye, slab - Vec3::Y * SLAB_HEIGHT as f32);
    // The view never holds still under drifting clouds: the sea only has to be drawn
    h.frames(40);
    let world = h.world_mut();
    let to_sun = world
        .query_filtered::<&GlobalTransform, With<SkyLight>>()
        .single(world)
        .unwrap()
        .back();
    // Where the slab's shadow falls, and beside it, out of it, as far from the camera
    let shadow = slab - to_sun * (SLAB_HEIGHT as f32 / to_sun.y);
    let points = [shadow + Vec3::X * 6., shadow - Vec3::X * 6., shadow];
    let (camera, transform) = world
        .query_filtered::<(&Camera, &GlobalTransform), With<Camera3d>>()
        .iter(world)
        .next()
        .unwrap();
    let [left, right, shadow] =
        points.map(|point| camera.world_to_viewport(transform, point).unwrap());
    let shot = h.screenshot();
    let luma = |at| mean_color(&shot, at).dot(Vec3::new(0.3, 0.59, 0.11));
    ((luma(left) + luma(right)) / 2., luma(shadow))
}

/// Under a thick sea at noon with the shaders at High, the sun comes through the clouds dimmed
/// (`SHADE_LEAST`), and the light of the clouds fills the shadows (`UNDER_VEIL_AMBIENT`): the
/// shadow of a slab stands out less from the floor beside it than under the open sky, and the
/// floor is never black. How bright the floor is as a whole is not tested: the two lights are
/// tuned one against the other. Looking up, the player sees the underside of the clouds, grey,
/// not the blue sky through them (it was the colour of the sky's light on the deck, which reads
/// as the sky), and shaped, not one flat colour (it was a deck cut flat at the veil's bottom, lit
/// the same all over).
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn a_sea_softens_the_shadows_under_it_and_shows_its_underside_from_below() {
    let (mut h, player) = at_noon(Options {
        shaders: Some(ShaderQuality::High),
        ..Options::default()
    });
    let slab = build_slab(&mut h);
    // Over the floor, beside the slab, which hides neither the shadow nor the sun
    let eye = player + Vec3::new(0., 24., -4.);
    let (sun, shadow) = sun_and_shadow(&mut h, eye, slab);
    h.snapshot("open");
    assert!(sun > shadow, "a shadow under the open sky: {sun}, {shadow}");
    h.world_mut().insert_resource(veiled_wells(player));
    let (veiled_sun, veiled_shadow) = sun_and_shadow(&mut h, eye, slab);
    h.snapshot("veiled");
    assert!(!h.has_exited(), "the game stopped while drawing the sea");
    assert!(
        veiled_sun / veiled_shadow < sun / shadow,
        "the sea softens the shadow: {veiled_sun} beside {veiled_shadow} under it, {sun} beside \
         {shadow} under the open sky"
    );
    assert!(
        veiled_sun > sun * 0.3,
        "the ground under the sea is not black: {veiled_sun} against {sun}"
    );
    look(&mut h, eye, eye + Vec3::new(0., 40., 1.));
    let shot = h.screenshot();
    h.snapshot("underside");
    // Around the middle of the view, not on it: the reticle is there
    let (w, height) = shot.dimensions();
    let middle = Vec2::new(w as f32, height as f32) / 2.;
    let [r, g, b] = mean_color(&shot, middle + Vec2::splat(40.)).to_array();
    assert!(
        r.min(g).min(b) > 60. && b - r < 30.,
        "the underside of the clouds is grey, not the sky: {r},{g},{b}"
    );
    let spread = luma_spread(&shot);
    assert!(
        spread > 12.,
        "the underside of the clouds is lit unevenly by its lobes, not flat: {spread}"
    );
}

/// Going up through the underside of a thick sea at noon with the shaders at High, the clouds
/// keep their colour: in the sea, the clouds around the bubble the eye is in are the grey of
/// their underside seen from under it, not the blue of the sky (they were lit as their tops
/// once the eye was over their underside, so the whole view turned blue from one block to the
/// next).
#[test]
fn a_sea_keeps_its_colour_as_the_eye_goes_up_into_it() {
    let (mut h, player) = at_noon(Options {
        shaders: Some(ShaderQuality::High),
        ..small_screen()
    });
    h.world_mut().insert_resource(veiled_wells(player));
    let colour = |h: &mut super::harness::Harness, y: f32| {
        let eye = player + Vec3::Y * y;
        look(h, eye, eye + Vec3::new(40., 8., 30.));
        let shot = h.screenshot();
        let (w, height) = shot.dimensions();
        let mut sum = [0.; 3];
        let mut n = 0.;
        for y in height / 4..height * 3 / 4 {
            for x in w / 4..w * 3 / 4 {
                let p = shot.get_pixel(x, y).0;
                for (s, c) in sum.iter_mut().zip(p) {
                    *s += f32::from(c);
                }
                n += 1.;
            }
        }
        sum.map(|s| s / n)
    };
    let under = colour(&mut h, 20.);
    for y in [70., 100.] {
        let [r, g, b] = colour(&mut h, y);
        assert!(
            b - r < 20. && (r - under[0]).abs() < 70.,
            "at {y} over the ground, in the sea, its clouds are grey as their underside \
             ({under:?}), not the sky's blue: {r},{g},{b}"
        );
    }
    assert!(!h.has_exited(), "the game stopped while drawing the sea");
}

/// How far apart the darkest and the brightest of the middle of `shot` are: the 95th and the
/// 5th percentiles of the brightness of the middle half of its width and height, from 0 to 255.
fn luma_spread(shot: &image::RgbImage) -> f32 {
    let (w, h) = shot.dimensions();
    let mut lumas: Vec<f32> = (h / 4..h * 3 / 4)
        .flat_map(|y| (w / 4..w * 3 / 4).map(move |x| (x, y)))
        .map(|(x, y)| {
            let p = shot.get_pixel(x, y).0.map(f32::from);
            p[0] * 0.3 + p[1] * 0.59 + p[2] * 0.11
        })
        .collect();
    lumas.sort_by(f32::total_cmp);
    let at = |q: f32| lumas[((lumas.len() - 1) as f32 * q) as usize];
    at(0.95) - at(0.05)
}

/// The mean brightness of the middle half of the width and the height of `shot`, from 0 to 255:
/// the HUD lies out of it.
fn middle_luma(shot: &image::RgbImage) -> f32 {
    let (w, h) = shot.dimensions();
    let (xs, ys) = (w / 4..w * 3 / 4, h / 4..h * 3 / 4);
    let count = (xs.len() * ys.len()) as f32;
    let sum: f32 = ys
        .flat_map(|y| xs.clone().map(move |x| (x, y)))
        .map(|(x, y)| {
            let p = shot.get_pixel(x, y).0.map(f32::from);
            p[0] * 0.3 + p[1] * 0.59 + p[2] * 0.11
        })
        .sum();
    sum / count
}

/// With the shaders off, a sea does not shade the ground under it: the camera under it sees it
/// only lit more, by the brighter light under a veil (`UNDER_VEIL_AMBIENT`). Measured on the
/// ground near the player, looked at steeply, in the middle of the view: toward the horizon, the
/// fog and the sky, which no veil lights, and the HUD took half the screen and thinned the
/// ground's brightening to about 2 %, right at its bound, which whatever else came into view (the
/// foam along a far shore, a pig) moved it across.
#[test]
fn a_sea_shades_nothing_with_the_shaders_off() {
    let (mut h, player) = at_noon(Options {
        shaders: Some(ShaderQuality::Off),
        ..Options::default()
    });
    let eye = player + Vec3::Y * 30.;
    let ground = player + Vec3::new(0., 0., 15.);
    look(&mut h, eye, ground);
    steady_luma(&mut h);
    let open = middle_luma(&h.screenshot());
    h.world_mut().insert_resource(veiled_wells(player));
    look(&mut h, eye, ground);
    steady_luma(&mut h);
    let veiled = middle_luma(&h.screenshot());
    assert!(
        veiled > open * 1.02 && veiled < open * 1.5,
        "the ground is not shaded, a little brighter: {veiled} against {open}"
    );
}
