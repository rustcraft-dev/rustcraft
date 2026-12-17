//! The sound of the sea in a real world: standing on the warm coast of the seed 42 with the Atlas
//! biomes (`docs/rfcs/living-sea.md`), the surf bed plays. The runs are silent
//! (`RUSTCRAFT_SILENT`): what is checked is which beds the game starts, not what is heard.

use std::time::Duration;

use bevy::prelude::*;
use shared::world::{BiomeSet, SEA_LEVEL};

use super::places::enter_at;
use crate::audio::sea::{bed_volumes, SeaScene};

#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn the_surf_plays_on_the_warm_coast_of_the_seed_42() {
    // the beach near x 740, z 0, a few blocks over the water
    let stand = Vec3::new(740.5, SEA_LEVEL as f32 + 6., 0.5);
    let mut h = enter_at("Surf", 42, &[], BiomeSet::Atlas, false, 8, stand, None);
    h.wait_until("the surf is heard", Duration::from_secs(300), |world| {
        bed_volumes(world)
            .iter()
            .any(|(sound, volume)| *sound == "ambient/surf" && *volume > 0.)
    });
    let scene = h.world().resource::<SeaScene>();
    assert!(scene.coast.shore.is_some(), "{scene:?}");
}
