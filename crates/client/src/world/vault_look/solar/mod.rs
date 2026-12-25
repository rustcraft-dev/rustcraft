//! How the solar system is drawn (`docs/rfcs/solar-system.md`), from the ground, from the open
//! space and from the planets: the balls of the Earth and of the planets (`ball`), their grounds
//! baked into maps (`bake`), the ring of asteroids from afar (`belt`), the sun (`sun`), and the sky they are in
//! (`sky`). All of it is placed by `SolarSight`; a world without a system has none of it.

use bevy::asset::load_embedded_asset;
use bevy::prelude::*;

use crate::shader_assets::embed_shader;
use crate::state::{GameSet, GameState};

pub mod bake;
pub mod ball;
pub mod belt;
pub mod near;
pub mod palette;
pub mod sky;
pub mod sun;
pub mod survey;
#[cfg(test)]
mod tests;

pub fn solar_look_plugin(app: &mut App) {
    // `client::world::vault_look::solar::surface`, found by name once loaded: its handle is kept for good
    embed_shader!(app, "surface.wesl");
    std::mem::forget::<Handle<Shader>>(load_embedded_asset!(&*app, "surface.wesl"));
    embed_shader!(app, "ball.wesl");
    embed_shader!(app, "halo.wesl");
    embed_shader!(app, "belt.wesl");
    embed_shader!(app, "sun.wesl");
    app.add_plugins((
        MaterialPlugin::<ball::BallMaterial>::default(),
        MaterialPlugin::<ball::HaloMaterial>::default(),
        MaterialPlugin::<belt::BeltMaterial>::default(),
        MaterialPlugin::<sun::SunMaterial>::default(),
    ))
    .init_resource::<sky::SolarSky>()
    .init_resource::<ball::BallBakes>()
    .init_resource::<near::NearLand>()
    .init_resource::<survey::Survey>()
    .add_systems(
        Update,
        (
            survey::survey_system,
            ball::bake_system,
            near::near_land_system,
            ball::balls_system,
            belt::belt_system,
            sun::sun_system,
        )
            .chain()
            .after(GameSet::Camera)
            .after(super::globe::globe_system)
            .run_if(in_state(GameState::Game)),
    )
    .add_systems(
        OnExit(GameState::Game),
        |mut sky: ResMut<sky::SolarSky>,
         mut bakes: ResMut<ball::BallBakes>,
         mut near: ResMut<near::NearLand>,
         mut survey: ResMut<survey::Survey>| {
            *sky = sky::SolarSky::default();
            *bakes = ball::BallBakes::default();
            *near = near::NearLand::default();
            *survey = survey::Survey::default();
        },
    );
}
