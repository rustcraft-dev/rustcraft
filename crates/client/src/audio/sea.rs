//! The sound of the sea (`docs/rfcs/living-sea.md`, lot L4, socket S8): the surf on the shore, the
//! wind over open water, the gulls by day, and, with the eyes under water, the dulled mix and a low
//! drone.
//!
//! Where the shore is comes from the world the client holds (`scan_coast`): every half second a
//! sparse star of columns around the ears is read at sea level, and the nearest place where sea
//! water meets land is the shore. The surf is as loud as that shore is near, and a rougher sea
//! (rain, thunder) is louder; the wind over the water is as loud as the share of the columns around
//! that are open sea, and in a storm (L18) it howls and the crests break all around with it. They are beds as those of the biomes (`ambience::play_biome_beds`): loops
//! without a place on the Weather channel, faded slowly, muffled under a roof and cut under a veil.
//!
//! Under water the whole mix goes through a low-pass (`rc_audio::mix::Mixer::set_lowpass`) that
//! closes and opens over a third of a second, so that nothing clicks; the surf is still heard,
//! dull, the wind is not, and a drone fades in.

use bevy::audio::Volume;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use rand::Rng;
use shared::world::{BlockId, ChunkMap, SEA_LEVEL};

use super::mix::{lowpass_coefficient, Bus, Mixer};
use super::settings::{AudioSettings, Channel};
use super::sounds::NamedSounds;
use super::voices::{Voice, VoiceSink};
use super::weather::{ease, place_of_ears, set_gain, sink_gain};
use super::PlayNamedSound;
use crate::camera::eye_under_water;
use crate::portal::PortalCamera;
use crate::state::GameState;
use crate::world::celestial::{smoothstep, sun_height};
use crate::world::precipitation::occlusion::OcclusionMap;
use crate::world::time::{local_clock, ClientTime, LocalHour};
use crate::world::under_veil::{sky_tick, UnderVeil};
use crate::world::weather::ClientWeather;
use crate::world::ClientWorldMap;

/// The directions the columns around the ears are read along, and how far apart on each, and how
/// far from the ears they reach, in blocks: 16 rays of 16 columns.
const RAYS: usize = 16;
const STEP: f32 = 3.;
const SCAN_REACH: f32 = 48.;

/// Seconds between two readings of the coast.
const SCAN_SECS: f32 = 0.5;

/// Within this distance of the shore the surf is at its loudest, and from this far it is gone.
const SURF_NEAR: f32 = 6.;
const SURF_REACH: f32 = 40.;

/// The loudest each bed plays, before the volume of the Weather channel.
const LOUDEST_SURF: f32 = 0.8;
const LOUDEST_WIND: f32 = 0.5;
const LOUDEST_DRONE: f32 = 0.6;
const LOUDEST_STORM: f32 = 0.7;

/// How much of the surf is left with the eyes under water, before the low-pass.
const SURF_UNDER_WATER: f32 = 0.4;

/// How many times slower than a loop of a block the surf and the wind fade in and out.
const BED_SLOWNESS: f32 = 6.;

/// The cutoff of the mix in the open air and with the eyes under water, in Hz.
const OPEN_CUTOFF_HZ: f32 = 18_000.;
const WATER_CUTOFF_HZ: f32 = 650.;

/// What a column of the world is, at sea level.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Column {
    Sea,
    Land,
}

/// The column at `x`, `z`, read at sea level: water is sea, anything else is land, a lake high
/// in the hills having none at sea level. `None` where the world is not loaded.
fn column(map: &ChunkMap, x: i32, z: i32) -> Option<Column> {
    let block = map.get_block(IVec3::new(x, SEA_LEVEL, z))?;
    Some(if block.id.is_watery() || block.id == BlockId::Water {
        Column::Sea
    } else {
        Column::Land
    })
}

/// What the ears have around them of the sea.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coast {
    /// The distance to the nearest shore, where sea water meets land, in blocks (the height over
    /// the sea included); `None` when there is none within `SCAN_REACH`.
    pub shore: Option<f32>,
    /// The share of the columns read around that are open sea, from 0 to 1.
    pub sea: f32,
}

impl Coast {
    pub const NONE: Self = Self {
        shore: None,
        sea: 0.,
    };
}

/// Reads the coast around `ears`: a star of `RAYS` rays of columns every `STEP` blocks out to
/// `SCAN_REACH`, at sea level. The shore is the nearest step along a ray from sea to land or from
/// land to sea. Bounded work: 256 columns whatever the world.
///
/// The one place that knows where the shore is for the sound: a CPU map of it, if the sea's
/// shaders build one, would be read here instead.
pub fn scan_coast(map: &ChunkMap, ears: Vec3) -> Coast {
    // under the sea floor, in a cave: the sea is not heard
    if ears.y < SEA_LEVEL as f32 - 6. {
        return Coast::NONE;
    }
    let height = (ears.y - SEA_LEVEL as f32).max(0.);
    let (mut nearest, mut known, mut sea) = (f32::INFINITY, 0u32, 0u32);
    for ray in 0..RAYS {
        let angle = std::f32::consts::TAU * ray as f32 / RAYS as f32;
        let (dx, dz) = (angle.cos(), angle.sin());
        let mut before = None;
        for step in 0..=(SCAN_REACH / STEP) as usize {
            let reach = step as f32 * STEP;
            let (x, z) = (ears.x + dx * reach, ears.z + dz * reach);
            let here = column(map, x.floor() as i32, z.floor() as i32);
            if let Some(here) = here {
                known += 1;
                sea += (here == Column::Sea) as u32;
                if before.is_some_and(|before| before != here) {
                    nearest = nearest.min(reach - STEP / 2.);
                }
            }
            before = here;
        }
    }
    Coast {
        shore: nearest
            .is_finite()
            .then(|| nearest.hypot(height))
            .filter(|distance| *distance <= SCAN_REACH),
        sea: if known == 0 {
            0.
        } else {
            sea as f32 / known as f32
        },
    }
}

/// How rough the sea is, from 0 to 1: rain stirs it, a thunderstorm more.
pub fn roughness(weather: &ClientWeather) -> f32 {
    ((0.6 * weather.rain + 0.4 * weather.thunder) * weather.open()).clamp(0., 1.)
}

/// How loud the surf is, from 0 to 1, with the shore at `shore` blocks and the sea as rough as
/// `rough`: the louder the nearer, nothing from `SURF_REACH`, and a rougher sea breaks louder.
pub fn surf_volume(shore: Option<f32>, rough: f32) -> f32 {
    let Some(shore) = shore else {
        return 0.;
    };
    let far = ((shore - SURF_NEAR) / (SURF_REACH - SURF_NEAR)).clamp(0., 1.);
    LOUDEST_SURF * (1. - far).powi(2) * (0.65 + 0.35 * rough.clamp(0., 1.))
}

/// How loud the wind over the water is, from 0 to 1: as loud as the share `sea` of the columns
/// around that are open sea, from a quarter of them, and a rougher sea blows harder.
pub fn open_sea_volume(sea: f32, rough: f32) -> f32 {
    LOUDEST_WIND * smoothstep(0.25, 0.75, sea) * (0.8 + 0.6 * rough.clamp(0., 1.))
}

/// How loud the storm over the open sea is, from 0 to 1: its howling wind and its crests
/// breaking all around, as loud as the share `sea` of the columns around that are open sea and
/// as much of a storm as blows (`shared::sea::storm`).
pub fn storm_sea_volume(sea: f32, storm: f32) -> f32 {
    LOUDEST_STORM * smoothstep(0.25, 0.75, sea) * storm.clamp(0., 1.)
}

/// What the ears have of the sea this half second, and where they stand.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct SeaScene {
    pub coast: Coast,
    /// How much of the outside is heard, 0 deep in a cave to 1 in the open.
    pub outdoors: f32,
    /// Whether the eyes are under water.
    pub under_water: bool,
    /// How much of the weather reaches the camera (0 under a veil).
    pub open: f32,
    /// How rough the sea is.
    pub rough: f32,
    /// How much of a storm blows over it (`shared::sea::storm`).
    pub storm: f32,
}

impl Default for SeaScene {
    fn default() -> Self {
        Self {
            coast: Coast::NONE,
            outdoors: 1.,
            under_water: false,
            open: 1.,
            rough: 0.,
            storm: 0.,
        }
    }
}

/// The loops of the sea.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Loop {
    Surf,
    Wind,
    Storm,
    Drone,
}

impl Loop {
    const ALL: [Loop; 4] = [Loop::Surf, Loop::Wind, Loop::Storm, Loop::Drone];

    fn sound(self) -> &'static str {
        match self {
            Loop::Surf => "ambient/surf",
            Loop::Wind => "ambient/sea_wind",
            Loop::Storm => "ambient/storm_sea",
            Loop::Drone => "ambient/sea_drone",
        }
    }

    /// How many times slower than a short ease it fades in and out.
    fn slowness(self) -> f32 {
        match self {
            Loop::Drone => 2.,
            _ => BED_SLOWNESS,
        }
    }
}

/// The volume each loop is heard at in `scene`, from 0 to 1, before the channel.
fn loop_volumes(scene: &SeaScene) -> [(Loop, f32); 4] {
    let heard = scene.outdoors * scene.open;
    let under = scene.under_water;
    let surf = surf_volume(scene.coast.shore, scene.rough) * heard;
    let wind = open_sea_volume(scene.coast.sea, scene.rough) * heard;
    let storm = storm_sea_volume(scene.coast.sea, scene.storm) * heard;
    [
        (
            Loop::Surf,
            if under { surf * SURF_UNDER_WATER } else { surf },
        ),
        (Loop::Wind, if under { 0. } else { wind }),
        (Loop::Storm, if under { 0. } else { storm }),
        (Loop::Drone, if under { LOUDEST_DRONE } else { 0. }),
    ]
}

/// A bed of the sea: its volume is eased toward its target, before the channel.
#[derive(Component, Debug)]
struct SeaBed {
    which: Loop,
    volume: f32,
}

/// The sounds of the beds of the sea that play, and their volumes: what the end-to-end tests read.
#[cfg(test)]
pub(crate) fn bed_volumes(world: &World) -> Vec<(&'static str, f32)> {
    let Some(mut beds) = world.try_query::<&SeaBed>() else {
        return Vec::new();
    };
    beds.iter(world)
        .map(|bed| (bed.which.sound(), bed.volume))
        .collect()
}

/// How far the mix is closed by the water, from 0, open air, to 1, under water.
#[derive(Resource, Default, Debug)]
struct Muffle(f32);

/// The cutoff of the mix at `muffle`, evenly in octaves between the air's and the water's.
pub fn muffle_cutoff(muffle: f32) -> f32 {
    OPEN_CUTOFF_HZ * (WATER_CUTOFF_HZ / OPEN_CUTOFF_HZ).powf(muffle.clamp(0., 1.))
}

pub fn sea_plugin(app: &mut App) {
    app.init_resource::<SeaScene>()
        .init_resource::<Muffle>()
        .add_systems(OnExit(GameState::Game), |mut scene: ResMut<SeaScene>| {
            *scene = SeaScene::default()
        })
        .add_systems(
            Update,
            (survey_sea, (play_sea_beds, gull_calls))
                .chain()
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(Update, muffle_mix);
}

/// Reads the sea around the camera: whether the eyes are under water at each frame, the rest
/// each `SCAN_SECS`.
#[allow(clippy::too_many_arguments)]
fn survey_sea(
    time: Res<Time>,
    world_map: Res<ClientWorldMap>,
    occlusion: Option<Res<OcclusionMap>>,
    images: Option<Res<Assets<Image>>>,
    weather: Option<Res<ClientWeather>>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<PortalCamera>)>,
    mut scene: ResMut<SeaScene>,
    mut since: Local<f32>,
) {
    let Some(ears) = cameras.iter().next().map(GlobalTransform::translation) else {
        *scene = SeaScene::default();
        return;
    };
    scene.under_water = eye_under_water(&world_map.blocks, ears);
    *since += time.delta_secs();
    if *since < SCAN_SECS {
        return;
    }
    *since = 0.;
    scene.coast = scan_coast(&world_map.blocks, ears);
    let image = occlusion.zip(images.as_deref());
    let image = image.and_then(|(map, images)| map.shown(images));
    let (shelter, _) = place_of_ears(ears, &world_map.blocks, image);
    scene.outdoors = shelter.outdoors();
    scene.open = weather.as_ref().map_or(1., |weather| weather.open());
    scene.rough = weather.as_deref().map_or(0., roughness);
    scene.storm = weather.as_deref().map_or(0., |weather| {
        shared::sea::storm(shared::sea::wind_of(weather.rain, weather.thunder))
    });
}

/// Plays the beds of the sea at the volumes of the scene, fading them in and out.
fn play_sea_beds(
    mut commands: Commands,
    time: Res<Time>,
    settings: Res<AudioSettings>,
    scene: Res<SeaScene>,
    mut named: ResMut<NamedSounds>,
    asset_server: Res<AssetServer>,
    mut beds: Query<(Entity, &mut SeaBed, Option<&mut VoiceSink>)>,
) {
    let wanted: HashMap<Loop, f32> = loop_volumes(&scene).into_iter().collect();
    let channel = settings.volume_of(Channel::Weather);
    let mut present = Vec::new();
    for (entity, mut bed, sink) in &mut beds {
        present.push(bed.which);
        let target = wanted[&bed.which];
        let secs = time.delta_secs() / bed.which.slowness();
        bed.volume = ease(bed.volume, target, secs);
        if bed.volume <= 0. && target <= 0. {
            commands.entity(entity).despawn();
        } else if let Some(mut sink) = sink {
            set_gain(&mut sink, sink_gain(bed.volume, channel));
        }
    }
    for which in Loop::ALL {
        if wanted[&which] <= 0. || present.contains(&which) {
            continue;
        }
        let Some(source) = named.get(which.sound(), &asset_server) else {
            continue;
        };
        commands.spawn((
            Name::new("Sea bed"),
            Voice::new(source, Bus::Ambience),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
            SeaBed { which, volume: 0. },
            DespawnOnExit(GameState::Game),
        ));
    }
}

/// Closes the low-pass of the mix as the eyes go under water, opens it as they come out, eased
/// so that it does not click.
fn muffle_mix(
    time: Res<Time>,
    scene: Res<SeaScene>,
    mixer: Option<Res<Mixer>>,
    mut muffle: ResMut<Muffle>,
) {
    let target = if scene.under_water { 1. } else { 0. };
    muffle.0 = ease(muffle.0, target, time.delta_secs());
    if let Some(mixer) = mixer {
        mixer.set_lowpass(if muffle.0 <= 0. {
            1.
        } else {
            lowpass_coefficient(muffle_cutoff(muffle.0))
        });
    }
}

/// The names of the gulls' calls.
const GULLS: [&str; 3] = ["sea/gull1", "sea/gull2", "sea/gull3"];

/// How long, in seconds, a gull is waited for after the last one: a call every minute or so, not
/// every few seconds.
const GULL_GAP: std::ops::Range<f32> = 30.0..90.0;

/// Whether a gull may cry now: by day, in the open, by a shore (or over its sea), over the water,
/// in no storm.
pub fn gulls_may_cry(scene: &SeaScene, daylight: f32) -> bool {
    daylight > 0.1
        && !scene.under_water
        && scene.coast.shore.is_some()
        && scene.outdoors > 0.9
        && scene.rough < 0.5
}

/// A gull's cry now and then near a coast by day: the call and where it comes from, 15 to 40
/// blocks off and above the ears.
#[allow(clippy::too_many_arguments)]
fn gull_calls(
    time: Res<Time>,
    scene: Res<SeaScene>,
    clock: Option<Res<ClientTime>>,
    under_veil: Option<Res<UnderVeil>>,
    local: Option<Res<LocalHour>>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<PortalCamera>)>,
    mut calls: MessageWriter<PlayNamedSound>,
    mut wait: Local<Option<f32>>,
) {
    let mut rng = rand::thread_rng();
    let left = wait.get_or_insert_with(|| rng.gen_range(GULL_GAP));
    let tick = clock.map_or(0, |clock| local_clock(clock.0, local.as_deref()));
    let daylight = sun_height(sky_tick(tick, under_veil.as_deref()));
    if !gulls_may_cry(&scene, daylight) {
        return;
    }
    *left -= time.delta_secs();
    if *left > 0. {
        return;
    }
    *wait = Some(rng.gen_range(GULL_GAP));
    let Some(ears) = cameras.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    let angle = rng.gen_range(0.0..std::f32::consts::TAU);
    let away = rng.gen_range(15.0..40.0);
    calls.write(PlayNamedSound {
        name: GULLS[rng.gen_range(0..GULLS.len())].to_string(),
        at: Some(
            ears + Vec3::new(
                angle.cos() * away,
                rng.gen_range(4.0..14.0),
                angle.sin() * away,
            ),
        ),
        volume: rng.gen_range(0.5..0.9),
        pitch: None,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sea in the west and a beach in the east, the shore along x = 0: sea water from the
    /// bottom to sea level at x < 0, sand up to sea level at x >= 0 and stone under it.
    fn coast_map() -> ChunkMap {
        let mut map =
            ChunkMap::with_loaded_region(IVec3::new(-128, 0, -128), IVec3::new(127, 100, 127));
        let sea = SEA_LEVEL;
        map.fill_box(
            IVec3::new(-128, sea - 10, -128),
            IVec3::new(-1, sea, 127),
            BlockId::Water,
        );
        map.fill_box(
            IVec3::new(0, sea - 10, -128),
            IVec3::new(127, sea, 127),
            BlockId::Sand,
        );
        map
    }

    fn ears_at(x: f32) -> Vec3 {
        Vec3::new(x, SEA_LEVEL as f32 + 2., 0.5)
    }

    #[test]
    fn a_listener_on_the_beach_hears_the_surf_louder_than_one_inland() {
        let map = coast_map();
        let beach = scan_coast(&map, ears_at(3.));
        let inland = scan_coast(&map, ears_at(40.));
        let far_inland = scan_coast(&map, ears_at(100.));
        assert!(beach.shore.is_some());
        let (on_beach, inland_surf) = (surf_volume(beach.shore, 0.), surf_volume(inland.shore, 0.));
        assert!(on_beach > inland_surf, "{on_beach} then {inland_surf}");
        assert!(on_beach > 0.);
        assert_eq!(surf_volume(far_inland.shore, 0.), 0.);
    }

    #[test]
    fn the_surf_fades_with_the_distance_to_the_shore_and_from_the_water_side_too() {
        let map = coast_map();
        let volume = |x| surf_volume(scan_coast(&map, ears_at(x)).shore, 0.);
        assert!(volume(2.) >= volume(12.) && volume(12.) > volume(24.));
        assert!(volume(24.) > volume(34.));
        // offshore as well as inland
        assert!(volume(-3.) > volume(-25.));
        assert_eq!(volume(-60.), 0.);
    }

    #[test]
    fn a_rougher_sea_breaks_louder() {
        assert!(surf_volume(Some(10.), 1.) > surf_volume(Some(10.), 0.));
        assert!(open_sea_volume(1., 1.) > open_sea_volume(1., 0.));
        let mut storm = ClientWeather::settled(shared::world::WeatherKind::Thunder);
        let clear = ClientWeather::default();
        assert!(roughness(&storm) > roughness(&clear));
        // under a veil the weather does not reach the sea
        storm.under_veil = 1.;
        assert_eq!(roughness(&storm), 0.);
    }

    #[test]
    fn no_surf_by_a_lake_far_above_the_sea() {
        let mut map =
            ChunkMap::with_loaded_region(IVec3::new(-128, 0, -128), IVec3::new(127, 160, 127));
        map.fill_box(
            IVec3::new(-128, 40, -128),
            IVec3::new(127, 120, 127),
            BlockId::Stone,
        );
        // a lake at 120, with a sand shore
        map.fill_box(
            IVec3::new(-128, 115, -128),
            IVec3::new(-1, 120, 127),
            BlockId::Water,
        );
        let by_the_lake = scan_coast(&map, Vec3::new(2., 122., 0.5));
        assert_eq!(by_the_lake, Coast::NONE);
        assert_eq!(surf_volume(by_the_lake.shore, 1.), 0.);
        assert_eq!(open_sea_volume(by_the_lake.sea, 1.), 0.);
    }

    #[test]
    fn a_cliff_high_over_the_sea_is_quieter_than_the_beach_and_a_cave_under_it_is_silent() {
        let map = coast_map();
        let beach = scan_coast(&map, ears_at(3.));
        let cliff = scan_coast(&map, Vec3::new(3., SEA_LEVEL as f32 + 40., 0.5));
        assert!(surf_volume(cliff.shore, 0.) < surf_volume(beach.shore, 0.));
        assert_eq!(
            scan_coast(&map, Vec3::new(3., SEA_LEVEL as f32 - 20., 0.5)),
            Coast::NONE
        );
    }

    #[test]
    fn the_open_sea_is_mostly_water_around_and_a_beach_half() {
        let map = coast_map();
        let open = scan_coast(&map, ears_at(-90.));
        let beach = scan_coast(&map, ears_at(3.));
        let land = scan_coast(&map, ears_at(100.));
        assert!(open.shore.is_none() && open.sea > 0.95);
        assert!(beach.sea > 0.3 && beach.sea < 0.7, "{beach:?}");
        assert_eq!(land.sea, 0.);
        assert!(open_sea_volume(open.sea, 0.) > open_sea_volume(beach.sea, 0.));
        assert_eq!(open_sea_volume(land.sea, 0.), 0.);
    }

    #[test]
    fn unloaded_columns_are_not_read_as_land() {
        let map = ChunkMap::default();
        assert_eq!(scan_coast(&map, ears_at(0.)), Coast::NONE);
    }

    #[test]
    fn under_water_the_surf_is_dulled_the_wind_gone_and_a_drone_plays() {
        let on_shore = SeaScene {
            coast: Coast {
                shore: Some(4.),
                sea: 0.6,
            },
            ..default()
        };
        let under = SeaScene {
            under_water: true,
            ..on_shore.clone()
        };
        let volumes = |scene: &SeaScene| loop_volumes(scene).into_iter().collect::<HashMap<_, _>>();
        let (air, water) = (volumes(&on_shore), volumes(&under));
        assert!(air[&Loop::Wind] > 0. && water[&Loop::Wind] == 0.);
        assert!(water[&Loop::Surf] > 0. && water[&Loop::Surf] < air[&Loop::Surf]);
        assert!(air[&Loop::Drone] == 0. && water[&Loop::Drone] > 0.);
    }

    #[test]
    fn a_storm_roars_over_the_open_sea_and_not_in_a_rain_nor_under_water() {
        use shared::sea::{storm, wind_of};
        let scene = |rain: f32, thunder: f32, sea: f32| SeaScene {
            coast: Coast { shore: None, sea },
            storm: storm(wind_of(rain, thunder)),
            ..default()
        };
        let storm_of = |scene: &SeaScene| {
            loop_volumes(scene)
                .into_iter()
                .find(|(which, _)| *which == Loop::Storm)
                .unwrap()
                .1
        };
        let gale = scene(1., 1., 1.);
        assert!(storm_of(&gale) > 0.);
        assert_eq!(storm_of(&scene(1., 0., 1.)), 0.);
        assert!(storm_of(&scene(1., 1., 0.4)) < storm_of(&gale));
        assert_eq!(storm_of(&scene(1., 1., 0.)), 0.);
        let under = SeaScene {
            under_water: true,
            ..gale
        };
        assert_eq!(storm_of(&under), 0.);
    }

    #[test]
    fn the_mix_is_closed_more_the_deeper_under_water_and_open_in_the_air() {
        assert_eq!(muffle_cutoff(0.), OPEN_CUTOFF_HZ);
        assert!(muffle_cutoff(1.) < muffle_cutoff(0.5) && muffle_cutoff(0.5) < muffle_cutoff(0.));
        assert!(lowpass_coefficient(muffle_cutoff(1.)) < 0.2);
        assert_eq!(lowpass_coefficient(1e9), 1.);
    }

    #[test]
    fn gulls_cry_by_day_near_a_coast_and_not_at_night_under_water_or_in_a_storm() {
        let coast = SeaScene {
            coast: Coast {
                shore: Some(20.),
                sea: 0.5,
            },
            ..default()
        };
        assert!(gulls_may_cry(&coast, 0.8));
        assert!(!gulls_may_cry(&coast, -0.5));
        assert!(!gulls_may_cry(
            &SeaScene {
                under_water: true,
                ..coast.clone()
            },
            0.8
        ));
        assert!(!gulls_may_cry(
            &SeaScene {
                rough: 1.,
                ..coast.clone()
            },
            0.8
        ));
        assert!(!gulls_may_cry(&SeaScene::default(), 0.8));
    }

    /// A client with the sea of `scene` around its camera, at the start of a game.
    fn app(scene: SeaScene) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<AudioSource>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(50),
            ))
            .init_resource::<AudioSettings>()
            .init_resource::<NamedSounds>()
            .insert_resource(scene)
            .init_resource::<Muffle>()
            .add_systems(Update, (play_sea_beds, muffle_mix));
        app
    }

    fn beds_after(app: &mut App, frames: usize) -> HashMap<Loop, f32> {
        for _ in 0..frames {
            app.update();
        }
        let world = app.world_mut();
        let mut beds = world.query::<&SeaBed>();
        beds.iter(world)
            .map(|bed| (bed.which, bed.volume))
            .collect()
    }

    #[test]
    fn the_beds_fade_in_by_the_shore_and_out_with_it_and_the_drone_follows_the_water() {
        let mut app = app(SeaScene {
            coast: Coast {
                shore: Some(4.),
                sea: 0.5,
            },
            ..default()
        });
        let shore = beds_after(&mut app, 1_000);
        assert!(shore[&Loop::Surf] > 0. && !shore.contains_key(&Loop::Drone));
        // into the water: the drone comes, the wind goes; its low-pass closes, then opens again
        app.world_mut().resource_mut::<SeaScene>().under_water = true;
        let under = beds_after(&mut app, 1_000);
        assert!(under[&Loop::Drone] > 0. && !under.contains_key(&Loop::Wind));
        assert!(app.world().resource::<Muffle>().0 > 0.99);
        app.world_mut().resource_mut::<SeaScene>().under_water = false;
        let out = beds_after(&mut app, 1_000);
        assert!(!out.contains_key(&Loop::Drone) && out[&Loop::Surf] > 0.);
        assert_eq!(app.world().resource::<Muffle>().0, 0.);
        // far from any shore: nothing of the sea
        app.world_mut().resource_mut::<SeaScene>().coast = Coast::NONE;
        assert!(beds_after(&mut app, 1_000).is_empty());
    }

    #[test]
    fn the_mix_closes_by_degrees_rather_than_at_once() {
        let mut app = app(SeaScene {
            under_water: true,
            ..default()
        });
        app.update();
        app.update();
        let after_two = app.world().resource::<Muffle>().0;
        assert!(after_two > 0. && after_two < 0.5, "{after_two}");
    }

    #[test]
    fn every_sound_of_the_sea_is_a_file_of_the_assets() {
        let assets = shared::paths::source_assets();
        for sound in Loop::ALL.map(Loop::sound).into_iter().chain(GULLS) {
            assert!(
                crate::audio::playback::is_sound_name(sound)
                    && assets.join(format!("sounds/{sound}.ogg")).is_file(),
                "no sound {sound:?}"
            );
        }
    }
}
