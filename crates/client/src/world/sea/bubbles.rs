//! The bubbles under the water (`docs/rfcs/living-sea.md`, L6): a player whose head is under
//! water breathes out a puff of them now and then, and a player or a mob that goes into the water
//! sends up a burst of them. Each puff is a place, a time and a look, the newest `PUFFS` told to
//! the pass of the sea seen from under its surface (`under.wgsl`), which rises its bubbles to the
//! surface.

use std::collections::VecDeque;

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use shared::players::constants::EYE_HEIGHT;
use shared::players::Player;
use shared::world::liquid::eye_liquid;
use shared::world::{BlockId, ChunkMap};

use crate::camera::CameraController;
use crate::mob::Mob;
use crate::portal::PortalCamera;
use crate::world::ClientWorldMap;

/// The puffs of bubbles the shaders know at most, and the bubbles of a puff at most (`PUFFS` and
/// `BUBBLES` in `under.wgsl`).
pub const PUFFS: usize = 16;
pub const BUBBLES: u32 = 16;

/// A breath out under water: a few small bubbles from the mouth, every `BREATH_EVERY` seconds
/// give or take a third, rising for `BREATH_SECS`.
const BREATH_BUBBLES: u32 = 6;
const BREATH_SPREAD: f32 = 0.08;
const BREATH_EVERY: f32 = 3.2;
const BREATH_SECS: f32 = 2.6;

/// A body going into the water: a burst of bubbles of every size, spread around it.
const SPLASH_BUBBLES: u32 = BUBBLES;
// (a puff holds no more bubbles than the shader draws)
const _: () = assert!(SPLASH_BUBBLES <= BUBBLES && BREATH_BUBBLES <= BUBBLES);
const SPLASH_SPREAD: f32 = 0.45;
const SPLASH_SECS: f32 = 3.0;

/// How far from the camera bubbles are blown, in blocks: farther, the fog hides them.
const BUBBLE_REACH: f32 = 48.0;

/// A puff of bubbles: where it starts, when, how many bubbles, how far apart they start, a seed
/// for their sizes and ways, and how long they rise.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Puff {
    at: Vec3,
    born: f64,
    bubbles: u32,
    spread: f32,
    seed: u32,
    secs: f32,
}

/// The puffs rising, the oldest first, when each player under water breathes out next, and
/// whether each body was in the water at the last frame.
#[derive(Resource, Default)]
pub struct Bubbles {
    puffs: VecDeque<Puff>,
    breaths: HashMap<Entity, f64>,
    wet: HashMap<Entity, bool>,
    blown: u32,
}

/// What the shaders are told of the puffs: for each, its place and age in seconds (`w`), then the
/// number of its bubbles, how far apart they start, a seed and how long they rise; 0 bubbles for
/// none.
pub type PuffShading = ([Vec4; PUFFS], [Vec4; PUFFS]);

impl Bubbles {
    fn blow(&mut self, at: Vec3, now: f64, bubbles: u32, spread: f32, secs: f32) {
        self.blown = self.blown.wrapping_add(1);
        self.puffs.push_back(Puff {
            at,
            born: now,
            bubbles,
            spread,
            seed: self.blown.wrapping_mul(2_654_435_761),
            secs,
        });
        while self.puffs.len() > PUFFS {
            self.puffs.pop_front();
        }
    }

    /// A body whose middle is at `at` is in the water if `wet`, at `now`: a burst of bubbles if it
    /// just went in, once it was seen out of it.
    fn body(&mut self, body: Entity, at: Vec3, wet: bool, now: f64) {
        if let Some(was) = self.wet.insert(body, wet) {
            if wet && !was {
                self.blow(at, now, SPLASH_BUBBLES, SPLASH_SPREAD, SPLASH_SECS);
            }
        }
    }

    /// A player whose mouth is at `mouth` has its head in the water if `under`, at `now`: it
    /// breathes out now and then.
    fn breath(&mut self, player: Entity, mouth: Vec3, under: bool, now: f64) {
        if !under {
            self.breaths.remove(&player);
            return;
        }
        let next = *self.breaths.entry(player).or_insert(now + 0.8);
        if now >= next {
            self.blow(mouth, now, BREATH_BUBBLES, BREATH_SPREAD, BREATH_SECS);
            // a third more or less, by the puffs blown
            let pace = 1.0
                + ((self.blown.wrapping_mul(2_246_822_519) >> 16) % 1000) as f32 / 1500.0
                - 0.33;
            self.breaths
                .insert(player, now + f64::from(BREATH_EVERY * pace));
        }
    }

    /// Forgets the puffs whose bubbles are all gone at `now`, and the bodies not seen this frame.
    fn forget_old(&mut self, now: f64, seen: &[Entity]) {
        self.puffs
            .retain(|puff| now - puff.born < f64::from(puff.secs) + 0.5);
        self.wet.retain(|body, _| seen.contains(body));
        self.breaths.retain(|body, _| seen.contains(body));
    }

    /// What the shaders are told at `now`, the newest puff first.
    pub fn shading(&self, now: f64) -> PuffShading {
        let mut places = [Vec4::ZERO; PUFFS];
        let mut looks = [Vec4::ZERO; PUFFS];
        for (slot, puff) in self.puffs.iter().rev().enumerate() {
            places[slot] = puff.at.extend((now - puff.born) as f32);
            looks[slot] = Vec4::new(
                puff.bubbles as f32,
                puff.spread,
                (puff.seed >> 8) as f32,
                puff.secs,
            );
        }
        (places, looks)
    }
}

/// Whether the cell at `at` holds water.
fn in_water(blocks: &ChunkMap, at: Vec3) -> bool {
    eye_liquid(blocks, at).is_some_and(|liquid| liquid != BlockId::Lava)
}

/// Blows the bubbles of the players and the mobs near the camera.
pub fn blow_bubbles(
    mut bubbles: ResMut<Bubbles>,
    real: Res<Time<Real>>,
    world: Res<ClientWorldMap>,
    players: Query<(Entity, &Transform), With<Player>>,
    mobs: Query<(Entity, &Transform), With<Mob>>,
    cameras: Query<
        (&GlobalTransform, Has<CameraController>),
        (With<Camera3d>, Without<PortalCamera>),
    >,
    mut seen: Local<Vec<Entity>>,
) {
    // the camera the player looks through, else the one drawn (that of a shot of the places)
    let Some(eye) = cameras
        .iter()
        .max_by_key(|(_, controlled)| *controlled)
        .map(|(transform, _)| transform.translation())
    else {
        return;
    };
    let now = real.elapsed_secs_f64();
    seen.clear();
    for (player, transform) in &players {
        // its position is the middle of its body
        let centre = transform.translation;
        if centre.distance(eye) > BUBBLE_REACH {
            continue;
        }
        seen.push(player);
        let head = centre + Vec3::Y * EYE_HEIGHT;
        let ahead = (transform.forward().as_vec3() * Vec3::new(1.0, 0.0, 1.0)).normalize_or_zero();
        bubbles.body(player, centre, in_water(&world.blocks, centre), now);
        bubbles.breath(
            player,
            head + ahead * 0.3 - Vec3::Y * 0.1,
            in_water(&world.blocks, head),
            now,
        );
    }
    for (mob, transform) in &mobs {
        let at = transform.translation + Vec3::Y * 0.3;
        if at.distance(eye) > BUBBLE_REACH {
            continue;
        }
        seen.push(mob);
        bubbles.body(mob, at, in_water(&world.blocks, at), now);
    }
    bubbles.forget_old(now, &seen);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bubbles_rising(bubbles: &Bubbles, now: f64) -> f32 {
        let (places, looks) = bubbles.shading(now);
        places
            .iter()
            .zip(looks)
            .filter(|(place, look)| look.x > 0.0 && place.w < look.w)
            .map(|(_, look)| look.x)
            .sum()
    }

    #[test]
    fn a_player_breathes_out_bubbles_now_and_then_only_with_its_head_under_water() {
        let mut bubbles = Bubbles::default();
        let player = Entity::from_raw_u32(3).unwrap();
        let mouth = Vec3::new(0.5, 50.0, 0.5);
        // a minute with the head under water, 20 frames a second
        let mut puffs = 0;
        for frame in 0..1200 {
            let now = f64::from(frame) / 20.0;
            let before = bubbles.blown;
            bubbles.breath(player, mouth, true, now);
            puffs += bubbles.blown - before;
        }
        let every = 60.0 / puffs as f32;
        assert!(
            every > BREATH_SECS * 0.5 && every < BREATH_EVERY * 2.0,
            "a breath every {every} s"
        );
        // the head out of the water, none
        let before = bubbles.blown;
        for frame in 1200..2400 {
            bubbles.breath(player, mouth, false, f64::from(frame) / 20.0);
        }
        assert_eq!(bubbles.blown, before);
    }

    #[test]
    fn a_body_going_into_the_water_sends_up_a_burst_once_and_a_fish_never() {
        let mut bubbles = Bubbles::default();
        let diver = Entity::from_raw_u32(1).unwrap();
        let fish = Entity::from_raw_u32(2).unwrap();
        let at = Vec3::new(0.5, 60.0, 0.5);
        bubbles.body(diver, at, false, 0.0);
        bubbles.body(fish, at, true, 0.0);
        assert_eq!(bubbles_rising(&bubbles, 0.1), 0.0);
        bubbles.body(diver, at, true, 1.0);
        bubbles.body(fish, at, true, 1.0);
        let burst = bubbles_rising(&bubbles, 1.1);
        assert!(burst >= BREATH_BUBBLES as f32, "{burst}");
        // staying in the water: no more
        for frame in 0..40 {
            bubbles.body(diver, at, true, 1.0 + f64::from(frame) * 0.05);
        }
        assert_eq!(bubbles.blown, 1);
        // and the burst is gone once its bubbles have risen
        bubbles.forget_old(10.0, &[diver, fish]);
        assert_eq!(bubbles_rising(&bubbles, 10.0), 0.0);
    }

    #[test]
    fn the_shaders_are_told_the_newest_puffs_and_no_more() {
        let mut bubbles = Bubbles::default();
        for i in 0..(3 * PUFFS) {
            bubbles.blow(Vec3::X * i as f32, i as f64 * 0.01, 4, 0.1, 2.0);
        }
        let (places, _) = bubbles.shading(1.0);
        // the newest first
        assert_eq!(places[0].x, (3 * PUFFS - 1) as f32);
        assert!(places.windows(2).all(|pair| pair[0].w <= pair[1].w));
    }

    #[test]
    fn the_shaders_hold_as_many_puffs_and_bubbles_as_they_are_told() {
        let source = include_str!("under.wgsl");
        assert!(source.contains(&format!("const PUFFS: u32 = {PUFFS}u;")));
        assert!(source.contains(&format!("const BUBBLES: u32 = {BUBBLES}u;")));
        assert!(source.contains(&format!("puffs: array<vec4<f32>, {PUFFS}>,")));
        assert!(source.contains(&format!("puff_looks: array<vec4<f32>, {PUFFS}>,")));
    }
}
