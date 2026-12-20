//! The target frame rate (`GraphicsSettings::target_fps`): while the player plays, the game
//! lowers what it draws a step at a time until the frames hold the target, and raises it back
//! toward the player's settings once there is room again.
//!
//! The settings the player chose are the ceiling (`VideoCeiling`): the Video tab shows and
//! changes them, the keys of the render distance change them, and they are what `video.ron`
//! holds. `GraphicsSettings`, `RenderDistance` and `CloudStyle` are what is drawn: the ceiling,
//! lowered by the steps the controller took (`apply_video_quality_system`). Every system of the
//! game reads those, and only that system writes them. A change of the ceiling that touches what
//! the controller lowers (`VideoQuality::same_adapted`) drops every step: what the player chose
//! shows at once, and the controller adapts again from there.
//!
//! The steps make a ladder (`ladder`), from the ceiling down to the least the controller draws,
//! in the order of `LADDER`: first what costs nothing to change and is seen the least, last what
//! the player sees the most or what is slow to change back. Each rung (`Rung`) lowers one setting
//! by a notch, and says how long the game takes to settle after it and how long the frames must
//! have room before it is undone (`Rung::timing`). The ladder is a function of the ceiling: going
//! down a step and up a step are each other's mirror.
//!
//! The render distance is lowered too, whatever the target, when the graphics card has little
//! memory left (`video_memory`).
//!
//! The controller (`Controller`) is pure: it is given the time of each frame and says when to
//! move. It measures the mean frame time of the last second, the hitches left out, and lowers a
//! step once it has been over the target by 12 % for 2 seconds (1 second when 45 % over); it
//! raises a step once it has been under the target by 18 % for the rung's time. With the vertical
//! sync at a rate the target reaches, the frames never show their room: then a step up is tried
//! after a long steady while, and taken back at once if the frames slow down in the seconds after,
//! each failure doubling the wait of the next try.
//!
//! Where the platform measures the GPU's time of a frame (timestamp queries: not in a page, nor on
//! some phones), the controller is given it too (`Controller::gpu_frame`), and lowers only what
//! slows the frames. When a step down is due while the GPU is clearly under the target
//! (`GPU_LIMIT_RATIO`), the graphics card is not what holds the frames back: the picture is kept,
//! and only the render distance is lowered (`Controller::distance_steps`), which spares the
//! processor too. And what was lowered of the picture comes back once the GPU has had room
//! (`GPU_ROOM_RATIO`) for the rung's time, or `PROBE_AFTER_SECS`, however slow the frames: a step
//! taken while the GPU was the limit, or one that brought nothing. Such a step up is taken back
//! only when the GPU is the limit again, which doubles the wait of the next, as above. A step of
//! the render distance taken while the GPU had room must make the frames faster, or it is taken
//! back and none is tried for a while (`NO_GAIN_HOLD_SECS`). Without the GPU's time, the
//! controller reads only the frames, as before.

use std::collections::VecDeque;

use bevy::prelude::*;
use bevy::render::renderer::{RenderAdapterInfo, RenderDevice};
use bevy::window::{Monitor, OnMonitor, PrimaryMonitor, PrimaryWindow};
use serde::{Deserialize, Serialize};
use shared::{GameFolderPaths, MIN_RENDER_DISTANCE};

use crate::i18n::trf;
use crate::perf_report::timing;
use crate::state::GameState;
use crate::ui::assets::FONT_PATH;
use crate::ui::hud::UIMode;
use crate::ui::widgets::toast::{show_toast, ToastKind};
use crate::world::clouds::mesh::CloudStyle;

use super::graphics::{
    apply_graphics_settings_system, GraphicsSettings, Multisampling, ShaderQuality, VerticalSync,
    MIN_RENDER_SCALE,
};
use super::render_distance::{write_video_settings, RenderDistance, ServerRenderDistanceLimit};
use crate::world::BiomeBlend;

/// The frame rate the player wants held, a video setting saved in `video.ron`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TargetFps {
    /// The game draws what the player chose, however slow.
    #[default]
    Off,
    Fps30,
    Fps45,
    Fps60,
    Fps90,
    Fps120,
}

impl TargetFps {
    /// Every choice, in the order of the control.
    pub const ALL: [TargetFps; 6] = [
        TargetFps::Off,
        TargetFps::Fps30,
        TargetFps::Fps45,
        TargetFps::Fps60,
        TargetFps::Fps90,
        TargetFps::Fps120,
    ];

    /// The frames a second held, or `None` when off.
    pub fn fps(self) -> Option<u32> {
        match self {
            TargetFps::Off => None,
            TargetFps::Fps30 => Some(30),
            TargetFps::Fps45 => Some(45),
            TargetFps::Fps60 => Some(60),
            TargetFps::Fps90 => Some(90),
            TargetFps::Fps120 => Some(120),
        }
    }
}

/// What the controller lowers, and the rest of the video settings: the player's ceiling, or what
/// is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VideoQuality {
    pub graphics: GraphicsSettings,
    pub render_distance: RenderDistance,
    pub clouds: CloudStyle,
}

impl VideoQuality {
    /// Whether `self` and `other` are the same in all the controller lowers, and in what it is
    /// steered by (the target and the vertical sync).
    pub fn same_adapted(&self, other: &VideoQuality) -> bool {
        let (a, b) = (&self.graphics, &other.graphics);
        a.msaa == b.msaa
            && a.render_scale == b.render_scale
            && a.effects == b.effects
            && a.shaders == b.shaders
            && a.shadows == b.shadows
            && a.target_fps == b.target_fps
            && a.vsync == b.vsync
            && self.render_distance == other.render_distance
            && self.clouds == other.clouds
    }
}

/// The video settings the player chose, saved in `video.ron`: the most the game draws. Read and
/// written by the Video tab and the keys of the render distance; what is drawn is
/// `GraphicsSettings`, `RenderDistance` and `CloudStyle`, this lowered by the target frame rate.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Deref, DerefMut)]
pub struct VideoCeiling(pub VideoQuality);

impl VideoCeiling {
    pub fn new(
        graphics: GraphicsSettings,
        render_distance: RenderDistance,
        clouds: CloudStyle,
    ) -> Self {
        Self(VideoQuality {
            graphics,
            render_distance,
            clouds,
        })
    }

    /// Writes the ceiling and the biome blend to `video.ron` (`write_video_settings`).
    pub fn save(&self, blend: &BiomeBlend, paths: &GameFolderPaths) {
        write_video_settings(
            &self.render_distance,
            self.clouds,
            blend,
            &self.graphics,
            paths,
        );
    }
}

/// The least render scale the controller goes to, in percent.
pub const MIN_ADAPTIVE_RENDER_SCALE: u32 = MIN_RENDER_SCALE;

/// The notch of a render scale step, in percent: 100, 90, 80...
pub const RENDER_SCALE_NOTCH: u32 = 10;

/// The render scale a step down of the shaders brings back, at most the player's: the frames the
/// shaders spare are spent on a sharper picture, which the next steps lower again if need be.
pub const SHADER_STEP_RENDER_SCALE: u32 = 85;

/// The least render distance the controller goes to, in chunks.
pub const MIN_ADAPTIVE_RENDER_DISTANCE: u32 = 4;

/// The chunks a render distance step takes off.
pub const RENDER_DISTANCE_NOTCH: u32 = 2;

/// A setting the controller lowers by a notch at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rung {
    /// The smoothing of the edges off, where it smooths: with the shaders off.
    Msaa,
    /// The render scale, `RENDER_SCALE_NOTCH` lower, down to `MIN_ADAPTIVE_RENDER_SCALE`.
    RenderScale,
    /// The clouds, from fancy to fast to none.
    Clouds,
    /// The swaying plants and the rippling water off.
    Effects,
    /// The shaders a quality lower, and the render scale brought back up to
    /// `SHADER_STEP_RENDER_SCALE`.
    Shaders,
    /// The render distance `RENDER_DISTANCE_NOTCH` chunks shorter, down to
    /// `MIN_ADAPTIVE_RENDER_DISTANCE`.
    RenderDistance,
    /// The shadows off: turned on again, they draw every chunk into new entities.
    Shadows,
}

/// The order the controller lowers in: at each step, the first rung that can lower. So the
/// render scale goes down before the clouds, and again after each step of the shaders, which
/// brings it back up. The smooth lighting is never lowered: it meshes every chunk again.
pub const LADDER: [Rung; 7] = [
    Rung::Msaa,
    Rung::RenderScale,
    Rung::Clouds,
    Rung::Effects,
    Rung::Shaders,
    Rung::RenderDistance,
    Rung::Shadows,
];

/// How long the game takes to settle after a rung moves, and how long the frames must have room
/// before it is undone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RungTiming {
    /// The seconds after a step of this rung, either way, whose frames are not measured: the
    /// hitch of the change itself (the pipelines of the shaders, the chunks loaded or drawn
    /// again).
    pub settle: f32,
    /// The seconds the frames must have room before a step of this rung is undone.
    pub restore_after: f32,
}

impl Rung {
    pub const fn timing(self) -> RungTiming {
        let (settle, restore_after) = match self {
            Rung::Msaa => (1.0, 6.0),
            Rung::RenderScale => (0.5, 4.0),
            Rung::Clouds | Rung::Effects => (1.0, 8.0),
            Rung::Shaders => (2.5, 20.0),
            Rung::RenderDistance => (3.0, 15.0),
            Rung::Shadows => (3.0, 30.0),
        };
        RungTiming {
            settle,
            restore_after,
        }
    }

    /// The name of the rung in the debug overlay.
    pub fn name(self) -> &'static str {
        match self {
            Rung::Msaa => "MSAA",
            Rung::RenderScale => "render scale",
            Rung::Clouds => "clouds",
            Rung::Effects => "effects",
            Rung::Shaders => "shaders",
            Rung::RenderDistance => "render distance",
            Rung::Shadows => "shadows",
        }
    }

    /// `quality` a notch lower on this rung, or `None` when it is as low as the rung goes.
    fn lower(
        self,
        quality: &VideoQuality,
        ceiling: &VideoQuality,
        context: LadderContext,
    ) -> Option<VideoQuality> {
        let mut lower = *quality;
        let graphics = &mut lower.graphics;
        match self {
            Rung::Msaa => {
                // With the shaders, the edges are smoothed otherwise: the setting changes nothing
                if graphics.shaders != ShaderQuality::Off
                    || !graphics.msaa.enabled(context.integrated)
                {
                    return None;
                }
                graphics.msaa = Multisampling::Off;
            }
            Rung::RenderScale => {
                if graphics.render_scale <= MIN_ADAPTIVE_RENDER_SCALE {
                    return None;
                }
                let notch = (graphics.render_scale - 1) / RENDER_SCALE_NOTCH * RENDER_SCALE_NOTCH;
                graphics.render_scale = notch.max(MIN_ADAPTIVE_RENDER_SCALE);
            }
            Rung::Clouds => {
                lower.clouds = match lower.clouds {
                    CloudStyle::Fancy => CloudStyle::Fast,
                    CloudStyle::Fast => CloudStyle::Off,
                    CloudStyle::Off => return None,
                };
            }
            Rung::Effects => {
                if !graphics.effects {
                    return None;
                }
                graphics.effects = false;
            }
            Rung::Shaders => {
                let index = ShaderQuality::ALL
                    .iter()
                    .position(|&shaders| shaders == graphics.shaders)?;
                graphics.shaders = *ShaderQuality::ALL.get(index.checked_sub(1)?)?;
                let restored = SHADER_STEP_RENDER_SCALE.min(ceiling.graphics.render_scale);
                graphics.render_scale = graphics.render_scale.max(restored);
            }
            Rung::RenderDistance => {
                let floor = MIN_ADAPTIVE_RENDER_DISTANCE.max(MIN_RENDER_DISTANCE);
                // From what the server grants: a step under its limit would change nothing
                let granted = lower
                    .render_distance
                    .distance
                    .min(context.server_limit.unwrap_or(u32::MAX));
                if granted <= floor {
                    return None;
                }
                lower.render_distance.distance =
                    granted.saturating_sub(RENDER_DISTANCE_NOTCH).max(floor);
            }
            Rung::Shadows => {
                if !graphics.shadows {
                    return None;
                }
                graphics.shadows = false;
            }
        }
        Some(lower)
    }
}

/// What the ladder depends on besides the ceiling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LadderContext {
    /// Whether the GPU is integrated, where `Multisampling::Auto` is already off.
    pub integrated: bool,
    /// The largest render distance the server grants (`ServerRenderDistanceLimit`).
    pub server_limit: Option<u32>,
    /// Whether the GPU cannot draw the physical sky (`shaders::cannot_draw_the_sky`), which every
    /// shader quality but `Off` has: nothing above `Off` is then drawn.
    pub no_sky: bool,
}

/// A step of the ladder: what is drawn there, and the rung that lowered the step above to it
/// (`None` for the ceiling, the first step).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub rung: Option<Rung>,
    pub quality: VideoQuality,
    /// The steps of the render distance that can still be taken from this one, alone.
    pub distance_room: usize,
}

/// `quality` with the render distance `steps` notches shorter, as far as it goes down.
pub fn lower_distance(
    quality: &VideoQuality,
    steps: usize,
    context: LadderContext,
) -> VideoQuality {
    let mut lower = *quality;
    for _ in 0..steps {
        match Rung::RenderDistance.lower(&lower, &lower, context) {
            Some(next) => lower = next,
            None => break,
        }
    }
    lower
}

/// How many steps of the render distance can be taken from `quality`.
fn distance_room(quality: &VideoQuality, context: LadderContext) -> usize {
    let mut lower = *quality;
    let mut room = 0;
    while let Some(next) = Rung::RenderDistance.lower(&lower, &lower, context) {
        lower = next;
        room += 1;
    }
    room
}

/// Every step from `ceiling` down, or from what the GPU can draw of it: at each, the first rung
/// of `LADDER` that can lower.
pub fn ladder(ceiling: &VideoQuality, context: LadderContext) -> Vec<Step> {
    let mut first = *ceiling;
    if context.no_sky {
        first.graphics.shaders = ShaderQuality::Off;
    }
    let mut steps = vec![Step {
        rung: None,
        quality: first,
        distance_room: distance_room(&first, context),
    }];
    // Each rung lowers a finite way, and only the shaders' steps raise the render scale: a bound
    // only against a mistake
    for _ in 0..256 {
        let last = steps[steps.len() - 1].quality;
        let Some(step) = LADDER.iter().find_map(|&rung| {
            rung.lower(&last, ceiling, context).map(|quality| Step {
                rung: Some(rung),
                quality,
                distance_room: distance_room(&quality, context),
            })
        }) else {
            break;
        };
        steps.push(step);
    }
    steps
}

/// The frames are slow over the target by this much...
pub const DOWN_RATIO: f32 = 1.12;
/// ...for this long, and a step is taken down.
pub const SLOW_SECS: f32 = 2.0;
/// Over the target by this much...
pub const SEVERE_RATIO: f32 = 1.45;
/// ...a step is taken down sooner.
pub const SEVERE_SECS: f32 = 1.0;
/// Under the target by this much for the rung's `restore_after`, and a step is taken up.
pub const UP_RATIO: f32 = 0.82;
/// The seconds of frames measured, their mean the smoothed frame time.
pub const WINDOW_SECS: f32 = 1.0;
/// The seconds of frames needed before the mean is read.
pub const MIN_WINDOW_SECS: f32 = 0.5;
/// A frame longer than this many times the median is a hitch, left out of the mean.
pub const OUTLIER_RATIO: f32 = 3.0;
/// The most a frame counts for in the durations, so that one freeze weighs as a short frame.
const MAX_COUNTED_FRAME: f32 = 0.1;
/// When the frames cannot show their room (the vertical sync at the target), the seconds of
/// steady frames after which a step up is tried.
pub const PROBE_AFTER_SECS: f32 = 12.0;
/// The seconds after a step up in which slow frames take it back at once.
pub const PROBATION_SECS: f32 = 8.0;
/// The seconds of slow frames that take back a step up in its probation.
pub const PROBATION_FAIL_SECS: f32 = 0.75;
/// The most the wait before a step up is multiplied by after failures.
pub const MAX_BACKOFF: f32 = 16.0;
/// The seconds not measured after entering a world, while the first chunks load and mesh.
pub const WARMUP_SECS: f32 = 5.0;
/// The seconds not measured after a pause, a menu or the window out of focus.
pub const RESUME_SECS: f32 = 1.0;
/// The seconds not measured after the player changed a setting the controller lowers.
pub const CHANGE_SECS: f32 = 2.0;
/// The GPU's time of a frame at this share of the target or more: the graphics card is the
/// limit, or near it, and a step down may lower the picture.
pub const GPU_LIMIT_RATIO: f32 = 0.8;
/// Under this share of the target for a rung's `restore_after`, the GPU has room: a step of the
/// picture comes back. Under `GPU_LIMIT_RATIO`, so that a step up and a step down do not follow
/// each other.
pub const GPU_ROOM_RATIO: f32 = 0.6;
/// The GPU frames needed before their mean is read.
pub const MIN_GPU_FRAMES: usize = 10;
/// The seconds without a GPU frame after which its time is no longer known.
pub const GPU_STALE_SECS: f32 = 1.0;
/// A step of the render distance taken while the GPU was not the limit gains at least this share
/// of the frame time by the next step due, or it is taken back...
pub const MIN_DISTANCE_GAIN: f32 = 0.03;
/// ...and no other is taken for this many seconds, doubled by each such step, up to
/// `MAX_BACKOFF` times.
pub const NO_GAIN_HOLD_SECS: f32 = 30.0;

/// The frame time the controller holds the frames to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Budget {
    /// The target frame time, in milliseconds.
    pub target_ms: f32,
    /// Whether the frames cannot show their room, the vertical sync holding them at the target:
    /// a step up is then tried after a steady while (`PROBE_AFTER_SECS`).
    pub probe: bool,
}

impl Budget {
    /// The budget of `fps` frames a second. With the vertical sync on a screen of `refresh_ms`
    /// a frame, no frame is faster than the screen: a target over its rate is its rate, and when
    /// the screen's frame is not under `UP_RATIO` of the target, the room is probed. A screen of
    /// an unknown rate is probed.
    pub fn new(fps: u32, vsync: bool, refresh_ms: Option<f32>) -> Self {
        let mut target_ms = 1000.0 / fps.max(1) as f32;
        let refresh_ms = refresh_ms.filter(|ms| ms.is_finite() && *ms > 0.0);
        if vsync {
            if let Some(refresh_ms) = refresh_ms {
                target_ms = target_ms.max(refresh_ms);
            }
        }
        let probe = vsync && refresh_ms.is_none_or(|refresh| refresh >= target_ms * UP_RATIO);
        Self { target_ms, probe }
    }
}

/// A move of the controller on the ladder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Down,
    Up,
}

/// What held the frames back at a step down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Limit {
    /// The graphics card: its time of a frame was near the target or over.
    Gpu,
    /// Not the graphics card, clearly under the target: the processor (the game's thread or the
    /// render thread).
    Cpu,
    /// The GPU's time is not measured here: only the frames were read.
    Unknown,
}

impl Limit {
    /// The key of the words that say, under the target frame rate, that the game draws lower and
    /// why.
    pub fn lowered_key(self) -> &'static str {
        match self {
            Limit::Gpu => "video.target_fps.lowered.gpu",
            Limit::Cpu => "video.target_fps.lowered.cpu",
            Limit::Unknown => "video.target_fps.lowered",
        }
    }

    /// The key of the toast shown the first time the game draws lower for this reason.
    pub fn toast_key(self) -> &'static str {
        match self {
            Limit::Gpu => "video.target_fps.toast.gpu",
            Limit::Cpu => "video.target_fps.toast.cpu",
            Limit::Unknown => "video.target_fps.toast",
        }
    }
}

/// A step up on trial, and how to take it back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Trial {
    /// The rung raised.
    rung: Rung,
    /// Whether it was a step of the ladder (else one of `Controller::distance_steps`).
    ladder: bool,
}

/// Where the controller stands on the ladder, and what it measured of the last frames.
#[derive(Clone, Debug)]
pub struct Controller {
    /// The step of the ladder drawn, 0 the ceiling.
    level: usize,
    /// The times of the last frames, in seconds, `WINDOW_SECS` of them.
    frames: VecDeque<f32>,
    /// Their sum.
    window: f32,
    /// The seconds left before the frames are measured.
    settle: f32,
    /// How long the smoothed frame time has been over `DOWN_RATIO`, over `SEVERE_RATIO`, under
    /// `UP_RATIO` and at most `DOWN_RATIO` of the target.
    slow_for: f32,
    severe_for: f32,
    fast_for: f32,
    steady_for: f32,
    /// The seconds left of the probation of the last step up.
    probation: f32,
    /// The step up on probation.
    trial: Option<Trial>,
    /// What the wait before a step up is multiplied by, doubled by each step up taken back.
    backoff: f32,
    /// The steps of the render distance taken under the step of the ladder, while the GPU was not
    /// the limit.
    distance_steps: usize,
    /// The GPU's times of the last frames, in milliseconds, as many as `frames`.
    gpu: VecDeque<f32>,
    /// The seconds since the last GPU frame.
    gpu_age: f32,
    /// How long the GPU has been under `GPU_ROOM_RATIO` of the target.
    gpu_room_for: f32,
    /// What held the frames back at the last step down.
    limit: Option<Limit>,
    /// The last move and the rung it moved.
    last_move: Option<(Move, Rung)>,
    /// The frame time before the last step of `distance_steps` down, in milliseconds, until the
    /// next move: what it must have gained.
    before_distance_step: Option<f32>,
    /// The seconds left before another step of `distance_steps` down, after one that gained
    /// nothing, and the wait after the next such.
    distance_hold: f32,
    next_distance_hold: f32,
}

impl Default for Controller {
    fn default() -> Self {
        Self {
            level: 0,
            frames: VecDeque::new(),
            window: 0.0,
            settle: 0.0,
            slow_for: 0.0,
            severe_for: 0.0,
            fast_for: 0.0,
            steady_for: 0.0,
            probation: 0.0,
            trial: None,
            backoff: 1.0,
            distance_steps: 0,
            gpu: VecDeque::new(),
            gpu_age: 0.0,
            gpu_room_for: 0.0,
            limit: None,
            last_move: None,
            before_distance_step: None,
            distance_hold: 0.0,
            next_distance_hold: NO_GAIN_HOLD_SECS,
        }
    }
}

impl Controller {
    /// The step of the ladder drawn, 0 the ceiling.
    pub fn level(&self) -> usize {
        self.level
    }

    /// Whether a step up is on trial.
    pub fn on_probation(&self) -> bool {
        self.probation > 0.0
    }

    /// What the wait before a step up is multiplied by.
    pub fn backoff(&self) -> f32 {
        self.backoff
    }

    /// The steps of the render distance taken under the step of the ladder, while the GPU was not
    /// the limit.
    pub fn distance_steps(&self) -> usize {
        self.distance_steps
    }

    /// Whether anything is drawn lower than the ceiling.
    pub fn lowered(&self) -> bool {
        self.level > 0 || self.distance_steps > 0
    }

    /// What held the frames back at the last step down.
    pub fn limit(&self) -> Option<Limit> {
        self.limit
    }

    /// The last move and the rung it moved.
    pub fn last_move(&self) -> Option<(Move, Rung)> {
        self.last_move
    }

    /// Counts the GPU's time of a frame, `ms` milliseconds, as it is read back (a few frames
    /// late). Not while the frames are not measured: it may be the time of a step left.
    pub fn gpu_frame(&mut self, ms: f32) {
        if self.settle > 0.0 || !ms.is_finite() || ms < 0.0 {
            return;
        }
        self.gpu.push_back(ms);
        self.gpu_age = 0.0;
        while self.gpu.len() > self.frames.len().max(MIN_GPU_FRAMES) {
            self.gpu.pop_front();
        }
    }

    /// The mean GPU time of the frames measured, in milliseconds, the hitches left out, once
    /// `MIN_GPU_FRAMES` were: `None` where it is not measured.
    pub fn smoothed_gpu_ms(&self) -> Option<f32> {
        if self.gpu.len() < MIN_GPU_FRAMES {
            return None;
        }
        mean_without_hitches(self.gpu.iter().copied())
    }

    /// Back to the ceiling, the frames not measured for `grace` seconds.
    pub fn reset(&mut self, grace: f32) {
        *self = Self {
            settle: grace,
            ..Self::default()
        };
    }

    /// Keeps the step, and forgets the frames: the next are measured after `grace` seconds.
    pub fn hold(&mut self, grace: f32) {
        self.forget_frames();
        self.probation = 0.0;
        self.trial = None;
        self.settle = self.settle.max(grace);
    }

    /// Keeps the level and the steps of the render distance within `ladder`.
    pub fn clamp(&mut self, ladder: &[Step]) {
        self.level = self.level.min(ladder.len().saturating_sub(1));
        let room = ladder.get(self.level).map_or(0, |step| step.distance_room);
        self.distance_steps = self.distance_steps.min(room);
    }

    fn forget_frames(&mut self) {
        self.frames.clear();
        self.window = 0.0;
        self.slow_for = 0.0;
        self.severe_for = 0.0;
        self.fast_for = 0.0;
        self.steady_for = 0.0;
        self.gpu.clear();
        self.gpu_age = 0.0;
        self.gpu_room_for = 0.0;
    }

    /// The mean time of the frames measured, in milliseconds, the hitches left out, once
    /// `MIN_WINDOW_SECS` of them were.
    pub fn smoothed_ms(&self) -> Option<f32> {
        if self.window < MIN_WINDOW_SECS || self.frames.is_empty() {
            return None;
        }
        mean_without_hitches(self.frames.iter().copied()).map(|seconds| seconds * 1000.0)
    }

    /// Counts a frame of `dt` seconds against `budget`, on `ladder`, and moves a step when the
    /// frames say so.
    pub fn tick(&mut self, dt: f32, budget: Budget, ladder: &[Step]) -> Option<Move> {
        self.clamp(ladder);
        if ladder.is_empty() || !dt.is_finite() || dt <= 0.0 {
            return None;
        }
        if self.settle > 0.0 {
            self.settle -= dt;
            return None;
        }
        self.frames.push_back(dt);
        self.window += dt;
        while self.frames.len() > 1 && self.window - self.frames[0] >= WINDOW_SECS {
            self.window -= self.frames.pop_front().unwrap_or_default();
        }
        self.gpu_age += dt;
        if self.gpu_age > GPU_STALE_SECS {
            self.gpu.clear();
        }
        let ms = self.smoothed_ms()?;
        let gpu = self.smoothed_gpu_ms();
        let counted = dt.min(MAX_COUNTED_FRAME);
        let grow = |time: &mut f32, condition: bool| {
            *time = if condition { *time + counted } else { 0.0 };
        };
        grow(&mut self.slow_for, ms > budget.target_ms * DOWN_RATIO);
        grow(&mut self.severe_for, ms > budget.target_ms * SEVERE_RATIO);
        grow(&mut self.fast_for, ms < budget.target_ms * UP_RATIO);
        grow(&mut self.steady_for, ms <= budget.target_ms * DOWN_RATIO);
        grow(
            &mut self.gpu_room_for,
            gpu.is_some_and(|gpu| gpu < budget.target_ms * GPU_ROOM_RATIO),
        );
        // The graphics card is the limit, or it cannot be told
        let gpu_bound = gpu.is_none_or(|gpu| gpu >= budget.target_ms * GPU_LIMIT_RATIO);
        let limit = match gpu {
            None => Limit::Unknown,
            Some(_) if gpu_bound => Limit::Gpu,
            Some(_) => Limit::Cpu,
        };
        self.distance_hold = (self.distance_hold - counted).max(0.0);
        if self.slow_for == 0.0 {
            // The last step of the render distance made the frames hold: it gained
            self.before_distance_step = None;
        }
        let probation = self.probation > 0.0;
        if probation {
            self.probation -= counted;
            if self.probation <= 0.0 {
                // The step up held
                self.backoff = (self.backoff / 2.0).max(1.0);
                self.trial = None;
            }
        }

        // A step up of the picture is taken back only when the GPU is the limit again: frames
        // slowed by the processor are not its doing
        let trial = self.trial.filter(|_| probation);
        let failed = trial.filter(|trial| {
            self.slow_for >= PROBATION_FAIL_SECS
                && (trial.rung == Rung::RenderDistance || gpu_bound)
        });
        if let Some(trial) = failed {
            self.backoff = (self.backoff * 2.0).min(MAX_BACKOFF);
            if trial.ladder {
                self.level += 1;
            } else {
                self.distance_steps += 1;
            }
            return Some(self.step(Move::Down, trial.rung, limit));
        }
        let bottom = ladder.len().saturating_sub(1);
        if self.slow_for >= SLOW_SECS || self.severe_for >= SEVERE_SECS {
            if gpu_bound && self.level < bottom {
                // When frame time is more than double the target, cross two consecutive
                // render-scale notches in one step so starting far below target converges
                // promptly.
                let jump_scale = ms > budget.target_ms * 2.0
                    && self.level + 2 <= bottom
                    && ladder[self.level + 1].rung == Some(Rung::RenderScale)
                    && ladder[self.level + 2].rung == Some(Rung::RenderScale);
                self.level += if jump_scale { 2 } else { 1 };
                let rung = ladder[self.level].rung.unwrap_or(Rung::RenderScale);
                return Some(self.step(Move::Down, rung, limit));
            }
            // The GPU has time to spare: only the render distance, which spares the processor,
            // as long as its steps make the frames faster
            if !gpu_bound {
                if let Some(before) = self.before_distance_step.take() {
                    if ms > before * (1.0 - MIN_DISTANCE_GAIN) {
                        self.distance_steps = self.distance_steps.saturating_sub(1);
                        self.distance_hold = self.next_distance_hold;
                        self.next_distance_hold =
                            (self.next_distance_hold * 2.0).min(NO_GAIN_HOLD_SECS * MAX_BACKOFF);
                        return Some(self.step(Move::Up, Rung::RenderDistance, limit));
                    }
                }
                if self.distance_hold <= 0.0
                    && self.distance_steps < ladder[self.level].distance_room
                {
                    self.distance_steps += 1;
                    let moved = self.step(Move::Down, Rung::RenderDistance, limit);
                    self.before_distance_step = Some(ms);
                    return Some(moved);
                }
            }
        }

        if probation {
            return None;
        }
        // The frames have room: the render distance first, then the ladder
        let room = |rung: Option<Rung>| {
            let timing = rung.map_or(RungTiming::default_up(), Rung::timing);
            let wait = timing.restore_after * self.backoff;
            let probe_wait = timing.restore_after.max(PROBE_AFTER_SECS) * self.backoff;
            self.fast_for >= wait || (budget.probe && self.steady_for >= probe_wait)
        };
        if self.distance_steps > 0 && room(Some(Rung::RenderDistance)) {
            self.distance_steps -= 1;
            return Some(self.trial(Rung::RenderDistance, false));
        }
        if self.distance_steps == 0 && self.level > 0 {
            let rung = ladder[self.level].rung;
            if room(rung) {
                self.level -= 1;
                let rung = rung.unwrap_or(Rung::RenderScale);
                return Some(self.trial(rung, true));
            }
        }
        // The GPU has room: the picture comes back, however slow the frames, after a steady
        // while as when the frames cannot show their room. The steps of the render distance
        // above are kept, as steps of their own
        let kept = ladder[1..=self.level]
            .iter()
            .rev()
            .take_while(|step| step.rung == Some(Rung::RenderDistance))
            .count();
        let top = self.level - kept;
        if top > 0 {
            if let Some(rung) = ladder[top].rung {
                let wait = rung.timing().restore_after.max(PROBE_AFTER_SECS) * self.backoff;
                if self.gpu_room_for >= wait {
                    self.level = top - 1;
                    self.distance_steps += kept;
                    return Some(self.trial(rung, true));
                }
            }
        }
        None
    }

    /// A step of `rung` taken by `moved`, `limit` holding the frames back.
    fn step(&mut self, moved: Move, rung: Rung, limit: Limit) -> Move {
        self.moved(Some(rung));
        self.probation = 0.0;
        self.trial = None;
        self.before_distance_step = None;
        self.last_move = Some((moved, rung));
        if moved == Move::Down {
            self.limit = Some(limit);
        }
        moved
    }

    /// A step up of `rung`, on trial: of the ladder, or of `distance_steps`.
    fn trial(&mut self, rung: Rung, ladder: bool) -> Move {
        self.moved(Some(rung));
        self.probation = PROBATION_SECS;
        self.before_distance_step = None;
        self.trial = Some(Trial { rung, ladder });
        self.last_move = Some((Move::Up, rung));
        Move::Up
    }

    /// After a step of `rung`: the frames are measured again once it settled.
    fn moved(&mut self, rung: Option<Rung>) {
        self.forget_frames();
        self.settle = rung.map_or(0.0, |rung| rung.timing().settle);
    }
}

/// The mean of `times`, those longer than `OUTLIER_RATIO` times the median left out.
fn mean_without_hitches(times: impl Iterator<Item = f32>) -> Option<f32> {
    let mut sorted: Vec<f32> = times.collect();
    if sorted.is_empty() {
        return None;
    }
    sorted.sort_by(f32::total_cmp);
    let limit = sorted[sorted.len() / 2] * OUTLIER_RATIO;
    let (sum, count) = sorted
        .iter()
        .filter(|&&time| time <= limit)
        .fold((0.0, 0), |(sum, count), time| (sum + time, count + 1));
    (count > 0).then_some(sum / count as f32)
}

impl RungTiming {
    /// A step of no rung, which the ladder never has past the first.
    const fn default_up() -> Self {
        Self {
            settle: 0.0,
            restore_after: 0.0,
        }
    }
}

/// The controller of the target frame rate and the ladder it stands on.
#[derive(Resource, Default)]
pub struct AdaptiveQuality {
    pub controller: Controller,
    ladder: Vec<Step>,
    /// The ceiling and the context the ladder was made of.
    made_of: Option<(VideoQuality, LadderContext)>,
    /// The budget of the last frame measured, for the debug overlay.
    pub budget: Option<Budget>,
}

impl AdaptiveQuality {
    /// The step drawn, 0 the ceiling.
    pub fn level(&self) -> usize {
        self.controller.level()
    }

    /// The steps under the ceiling.
    pub fn depth(&self) -> usize {
        self.ladder.len().saturating_sub(1)
    }

    /// Whether anything is drawn lower than the ceiling.
    pub fn lowered(&self) -> bool {
        self.controller.lowered()
    }

    /// What is drawn at the step the controller stands on, once a ladder was made.
    pub fn quality(&self) -> Option<VideoQuality> {
        let step = self.ladder.get(self.controller.level())?;
        let context = self.made_of.map(|(_, context)| context).unwrap_or_default();
        Some(lower_distance(
            &step.quality,
            self.controller.distance_steps(),
            context,
        ))
    }

    /// Whether the ladder must be made again for `ceiling` in `context`.
    fn stale(&self, ceiling: &VideoQuality, context: LadderContext) -> bool {
        self.made_of != Some((*ceiling, context))
    }

    /// Makes the ladder of `ceiling` in `context` again if it changed. A change of what the
    /// controller lowers takes it back to the ceiling: what the player chose shows at once.
    pub fn refresh(&mut self, ceiling: &VideoQuality, context: LadderContext) {
        if !self.stale(ceiling, context) {
            return;
        }
        if let Some((before, _)) = &self.made_of {
            if !before.same_adapted(ceiling) {
                self.controller.reset(CHANGE_SECS);
            }
        }
        if ceiling.graphics.target_fps == TargetFps::Off {
            self.controller.reset(0.0);
        }
        self.ladder = ladder(ceiling, context);
        self.made_of = Some((*ceiling, context));
        self.controller.clamp(&self.ladder);
    }

    /// Counts a frame of `dt` seconds against `budget`.
    pub fn tick(&mut self, dt: f32, budget: Budget) -> Option<Move> {
        self.budget = Some(budget);
        self.controller.tick(dt, budget, &self.ladder)
    }
}

pub fn adaptive_quality_plugin(app: &mut App) {
    // The ceiling is loaded from `video.ron` by `add_client`
    app.init_resource::<VideoCeiling>()
        .init_resource::<AdaptiveQuality>()
        .add_systems(
            Update,
            (
                (adapt_quality_system, tell_the_player_system)
                    .chain()
                    .run_if(in_state(GameState::Game)),
                apply_video_quality_system,
            )
                .chain()
                .before(apply_graphics_settings_system),
        )
        // The first chunks load and mesh: not measured
        .add_systems(
            OnEnter(GameState::Game),
            |mut adaptive: ResMut<AdaptiveQuality>| adaptive.controller.reset(WARMUP_SECS),
        )
        // The menus and the next world start from the ceiling
        .add_systems(
            OnExit(GameState::Game),
            |mut adaptive: ResMut<AdaptiveQuality>| {
                adaptive.controller.reset(0.0);
                timing::want_gpu_time(false);
            },
        );
}

/// The context of the ladder: the GPU and the server of the session.
fn ladder_context(
    adapter: Option<&RenderAdapterInfo>,
    device: Option<&RenderDevice>,
    limit: Option<&ServerRenderDistanceLimit>,
) -> LadderContext {
    LadderContext {
        integrated: super::shaders::integrated_gpu(adapter),
        server_limit: limit.map(|limit| limit.0),
        no_sky: super::shaders::cannot_draw_the_sky(device),
    }
}

/// The time of a frame of the screen the window is on, in milliseconds, or of the primary
/// screen when the window's is not known.
fn refresh_ms(
    window: Option<&OnMonitor>,
    monitors: &Query<(&Monitor, Has<PrimaryMonitor>)>,
) -> Option<f32> {
    let of = |monitor: &Monitor| {
        monitor
            .refresh_rate_millihertz
            .filter(|&rate| rate > 0)
            .map(|rate| 1_000_000.0 / rate as f32)
    };
    window
        .and_then(|on| monitors.get(on.0).ok())
        .and_then(|(monitor, _)| of(monitor))
        .or_else(|| {
            monitors
                .iter()
                .find(|(_, primary)| *primary)
                .and_then(|(monitor, _)| of(monitor))
        })
}

/// Measures the frame while the player plays, and moves the controller a step when the frames
/// say so. Not in a menu, a dialog or with the window out of focus: the frames are then not the
/// game's.
#[allow(clippy::too_many_arguments)]
pub fn adapt_quality_system(
    time: Res<Time<Real>>,
    ceiling: Res<VideoCeiling>,
    ui_mode: Option<Res<UIMode>>,
    windows: Query<(&Window, Option<&OnMonitor>), With<PrimaryWindow>>,
    monitors: Query<(&Monitor, Has<PrimaryMonitor>)>,
    (adapter, device, limit): (
        Option<Res<RenderAdapterInfo>>,
        Option<Res<RenderDevice>>,
        Option<Res<ServerRenderDistanceLimit>>,
    ),
    mut adaptive: ResMut<AdaptiveQuality>,
    mut gpu_frames_read: Local<u32>,
) {
    let fps = ceiling.graphics.target_fps.fps();
    timing::want_gpu_time(fps.is_some());
    let Some(fps) = fps else {
        return;
    };
    adaptive.refresh(
        &ceiling,
        ladder_context(adapter.as_deref(), device.as_deref(), limit.as_deref()),
    );
    let window = windows.single().ok();
    let focused = window.is_none_or(|(window, _)| window.focused);
    let playing = ui_mode.is_none_or(|mode| *mode == UIMode::Closed);
    if !(focused && playing) {
        adaptive.controller.hold(RESUME_SECS);
        return;
    }
    let refresh = refresh_ms(window.and_then(|(_, on)| on), &monitors);
    let budget = Budget::new(fps, ceiling.graphics.vsync == VerticalSync::On, refresh);
    // The GPU's time of the last frame read back, if a new one was
    if let Some((read, ms)) = timing::last_gpu_ms() {
        if read != *gpu_frames_read {
            *gpu_frames_read = read;
            adaptive.controller.gpu_frame(ms);
        }
    }
    if let Some(moved) = adaptive.tick(time.delta_secs(), budget) {
        let controller = &adaptive.controller;
        let level = controller.level();
        let distance = controller.distance_steps();
        let depth = adaptive.depth();
        let rung = controller.last_move().map_or("", |(_, rung)| rung.name());
        let limit = controller.limit();
        let gpu = controller
            .smoothed_gpu_ms()
            .map_or("unknown".to_string(), |ms| format!("{ms:.1} ms"));
        info!(
            "Target {fps} FPS: a step {moved:?} ({rung}), now {level} of {depth} under the \
             settings and {distance} of the render distance; limit {limit:?}, GPU {gpu}"
        );
    }
}

/// Tells the player, the first time in a run for each reason, that the game draws lower than the
/// settings to hold the target frame rate, and why: a full graphics card, or a slow processor
/// while the graphics card has room, where only the render distance is lowered.
fn tell_the_player_system(
    ceiling: Res<VideoCeiling>,
    adaptive: Res<AdaptiveQuality>,
    assets: Option<Res<AssetServer>>,
    mut told: Local<Vec<Limit>>,
    mut commands: Commands,
) {
    let (Some(fps), Some(limit)) = (
        ceiling.graphics.target_fps.fps(),
        adaptive.controller.limit(),
    ) else {
        return;
    };
    if !adaptive.lowered() || told.contains(&limit) {
        return;
    }
    told.push(limit);
    let font = assets.map_or_else(Handle::default, |assets| assets.load(FONT_PATH));
    let text = trf(limit.toast_key(), &[("fps", &fps)]);
    show_toast(&mut commands, &text, ToastKind::Info, font);
}

/// Draws the ceiling lowered by the steps of the controller: writes into `GraphicsSettings`,
/// `RenderDistance` and `CloudStyle` what changed of it since the last frame, whether the ceiling
/// or the step. Only what changed: a setting written there by other means (a test) stays until
/// the ceiling or the step changes it.
#[allow(clippy::too_many_arguments)]
pub fn apply_video_quality_system(
    ceiling: Res<VideoCeiling>,
    (adapter, device, limit): (
        Option<Res<RenderAdapterInfo>>,
        Option<Res<RenderDevice>>,
        Option<Res<ServerRenderDistanceLimit>>,
    ),
    mut adaptive: ResMut<AdaptiveQuality>,
    guard: Option<Res<super::video_memory::Guard>>,
    mut applied: Local<Option<VideoQuality>>,
    mut graphics: ResMut<GraphicsSettings>,
    mut render_distance: ResMut<RenderDistance>,
    mut clouds: ResMut<CloudStyle>,
) {
    let context = ladder_context(adapter.as_deref(), device.as_deref(), limit.as_deref());
    if adaptive.stale(&ceiling, context) {
        adaptive.refresh(&ceiling, context);
    }
    let mut now = adaptive.quality().unwrap_or(ceiling.0);
    if let Some(cap) = guard.and_then(|guard| guard.cap) {
        now.render_distance.distance = now.render_distance.distance.min(cap);
    }
    // At the start, the ceiling is drawn, as it was loaded
    let before = applied.replace(now).unwrap_or(ceiling.0);
    if before == now {
        return;
    }
    let mut drawn = VideoQuality {
        graphics: *graphics,
        render_distance: *render_distance,
        clouds: *clouds,
    };
    carry_changes(&before, &now, &mut drawn);
    graphics.set_if_neq(drawn.graphics);
    render_distance.set_if_neq(drawn.render_distance);
    clouds.set_if_neq(drawn.clouds);
}

/// Writes into `drawn` each setting that changed from `before` to `now`.
pub fn carry_changes(before: &VideoQuality, now: &VideoQuality, drawn: &mut VideoQuality) {
    macro_rules! carry {
        ($($field:ident),* $(,)?) => {{
            // Every field, or this does not compile: a new setting must be carried too
            let GraphicsSettings { $($field: _),* } = now.graphics;
            $(
                if before.graphics.$field != now.graphics.$field {
                    drawn.graphics.$field = now.graphics.$field;
                }
            )*
        }};
    }
    carry!(
        smooth_lighting,
        brightness,
        shadows,
        effects,
        shaders,
        vsync,
        perf_data,
        preload,
        msaa,
        render_scale,
        target_fps,
    );
    if before.render_distance != now.render_distance {
        drawn.render_distance = now.render_distance;
    }
    if before.clouds != now.clouds {
        drawn.clouds = now.clouds;
    }
}

/// What is drawn lower than the ceiling, in words, for the debug overlay: "scale 70%, clouds
/// Fast, shaders Medium".
pub fn lowered_words(ceiling: &VideoQuality, drawn: &VideoQuality) -> String {
    let (c, d) = (&ceiling.graphics, &drawn.graphics);
    let mut words = Vec::new();
    if c.msaa != d.msaa {
        words.push("MSAA off".to_string());
    }
    if c.render_scale != d.render_scale {
        words.push(format!("scale {}%", d.render_scale));
    }
    if ceiling.clouds != drawn.clouds {
        words.push(format!("clouds {:?}", drawn.clouds));
    }
    if c.effects != d.effects {
        words.push("effects off".to_string());
    }
    if c.shaders != d.shaders {
        words.push(format!("shaders {:?}", d.shaders));
    }
    if ceiling.render_distance != drawn.render_distance {
        words.push(format!("distance {}", drawn.render_distance.distance));
    }
    if c.shadows != d.shadows {
        words.push("shadows off".to_string());
    }
    words.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The most the player can choose: every rung has steps to take.
    fn high() -> VideoQuality {
        VideoQuality {
            graphics: GraphicsSettings {
                shaders: ShaderQuality::Ultra,
                target_fps: TargetFps::Fps60,
                vsync: VerticalSync::Off,
                ..default()
            },
            render_distance: RenderDistance { distance: 12 },
            clouds: CloudStyle::Fancy,
        }
    }

    const NO_CONTEXT: LadderContext = LadderContext {
        integrated: false,
        server_limit: None,
        no_sky: false,
    };

    /// Whether `quality` draws nothing more than `ceiling` in any setting the controller lowers.
    fn within(quality: &VideoQuality, ceiling: &VideoQuality) -> bool {
        let rank = |shaders| ShaderQuality::ALL.iter().position(|&q| q == shaders);
        let clouds = |style| {
            [CloudStyle::Off, CloudStyle::Fast, CloudStyle::Fancy]
                .iter()
                .position(|&s| s == style)
        };
        let (q, c) = (&quality.graphics, &ceiling.graphics);
        q.render_scale <= c.render_scale
            && rank(q.shaders) <= rank(c.shaders)
            && clouds(quality.clouds) <= clouds(ceiling.clouds)
            && (c.effects || !q.effects)
            && (c.shadows || !q.shadows)
            && (q.msaa == c.msaa || q.msaa == Multisampling::Off)
            && quality.render_distance.distance <= ceiling.render_distance.distance
            && q.smooth_lighting == c.smooth_lighting
            && q.brightness == c.brightness
            && q.target_fps == c.target_fps
    }

    #[test]
    fn the_ladder_lowers_in_its_order_and_never_over_the_ceiling() {
        let ceiling = high();
        let steps = ladder(&ceiling, NO_CONTEXT);
        assert_eq!(steps[0].rung, None);
        assert_eq!(steps[0].quality, ceiling);
        for pair in steps.windows(2) {
            assert!(within(&pair[1].quality, &ceiling), "{:?}", pair[1]);
            assert_ne!(
                pair[0].quality, pair[1].quality,
                "each step changes something"
            );
        }
        let rungs: Vec<Rung> = steps.iter().filter_map(|step| step.rung).collect();
        use Rung::*;
        let scale_down = [RenderScale; 5];
        let mut expected = Vec::new();
        expected.extend(scale_down);
        expected.extend([Clouds, Clouds, Effects]);
        // Each step of the shaders brings the scale back to 85 %: 80, 70, 60, 50 again
        for _ in 0..3 {
            expected.push(Shaders);
            expected.extend([RenderScale; 4]);
        }
        // Down to off: the smoothing of the edges counts again
        expected.extend([Shaders, Msaa]);
        expected.extend([RenderScale; 4]);
        expected.extend([RenderDistance; 4]);
        expected.push(Shadows);
        assert_eq!(rungs, expected);

        let bottom = steps.last().unwrap().quality.graphics;
        assert_eq!(bottom.shaders, ShaderQuality::Off);
        assert_eq!(bottom.render_scale, MIN_ADAPTIVE_RENDER_SCALE);
        assert_eq!(bottom.msaa, Multisampling::Off);
        assert!(!bottom.shadows && !bottom.effects);
        // The smooth lighting is never touched: it meshes every chunk again
        assert!(bottom.smooth_lighting);
        let bottom = steps.last().unwrap().quality;
        assert_eq!(
            bottom.render_distance.distance,
            MIN_ADAPTIVE_RENDER_DISTANCE
        );
        assert_eq!(bottom.clouds, CloudStyle::Off);
    }

    /// The GPU of the Pixel 10: the physical sky drawn there quit the game at once.
    #[test]
    fn a_gpu_without_the_physical_sky_never_draws_the_shaders() {
        let context = LadderContext {
            no_sky: true,
            ..NO_CONTEXT
        };
        let steps = ladder(&high(), context);
        for step in &steps {
            assert_eq!(step.quality.graphics.shaders, ShaderQuality::Off);
        }
        // Nothing else of what the player chose is lowered before the controller says so
        let mut first = high();
        first.graphics.shaders = ShaderQuality::Off;
        assert_eq!(steps[0].quality, first);
    }

    #[test]
    fn a_step_down_of_the_shaders_brings_the_render_scale_back_up_to_at_most_the_ceiling() {
        let steps = ladder(&high(), NO_CONTEXT);
        let first = steps
            .iter()
            .position(|step| step.rung == Some(Rung::Shaders))
            .unwrap();
        assert_eq!(steps[first - 1].quality.graphics.render_scale, 50);
        let after = steps[first].quality.graphics;
        assert_eq!(
            (after.shaders, after.render_scale),
            (ShaderQuality::High, SHADER_STEP_RENDER_SCALE)
        );
        // A player at 70 % gets 70 % back, not more
        let mut ceiling = high();
        ceiling.graphics.render_scale = 70;
        let steps = ladder(&ceiling, NO_CONTEXT);
        let shaders = steps
            .iter()
            .find(|step| step.rung == Some(Rung::Shaders))
            .unwrap();
        assert_eq!(shaders.quality.graphics.render_scale, 70);
    }

    #[test]
    fn the_ladder_skips_what_the_player_already_turned_down() {
        let ceiling = VideoQuality {
            graphics: GraphicsSettings {
                shaders: ShaderQuality::Off,
                msaa: Multisampling::Off,
                render_scale: 50,
                effects: false,
                shadows: false,
                target_fps: TargetFps::Fps60,
                ..default()
            },
            render_distance: RenderDistance { distance: 4 },
            clouds: CloudStyle::Off,
        };
        assert_eq!(ladder(&ceiling, NO_CONTEXT).len(), 1);
        // Auto is already off on an integrated GPU
        let ceiling = VideoQuality {
            graphics: GraphicsSettings {
                msaa: Multisampling::Auto,
                ..ceiling.graphics
            },
            ..ceiling
        };
        let integrated = LadderContext {
            integrated: true,
            ..NO_CONTEXT
        };
        assert_eq!(ladder(&ceiling, integrated).len(), 1);
        let steps = ladder(&ceiling, NO_CONTEXT);
        assert_eq!(steps.len(), 2);
        assert_eq!(steps[1].rung, Some(Rung::Msaa));
    }

    #[test]
    fn the_render_distance_steps_from_what_the_server_grants() {
        let mut ceiling = high();
        ceiling.render_distance.distance = 16;
        let context = LadderContext {
            server_limit: Some(8),
            ..NO_CONTEXT
        };
        let distances: Vec<u32> = ladder(&ceiling, context)
            .iter()
            .filter(|step| step.rung == Some(Rung::RenderDistance))
            .map(|step| step.quality.render_distance.distance)
            .collect();
        assert_eq!(distances, [6, 4]);
        // A short distance is kept: nothing under the floor
        ceiling.render_distance.distance = 3;
        assert!(ladder(&ceiling, NO_CONTEXT)
            .iter()
            .all(|step| step.rung != Some(Rung::RenderDistance)));
    }

    /// 60 frames a second, the vertical sync off.
    const AT_60: Budget = Budget {
        target_ms: 1000.0 / 60.0,
        probe: false,
    };

    /// Runs `controller` for `seconds` of frames of `frame_ms(level)`, and returns its moves.
    fn run(
        controller: &mut Controller,
        steps: &[Step],
        budget: Budget,
        seconds: f32,
        frame_ms: impl Fn(usize) -> f32,
    ) -> Vec<Move> {
        let mut moves = Vec::new();
        let mut elapsed = 0.0;
        while elapsed < seconds {
            let dt = frame_ms(controller.level()) / 1000.0;
            elapsed += dt;
            moves.extend(controller.tick(dt, budget, steps));
        }
        moves
    }

    #[test]
    fn frames_at_the_target_never_lower_anything() {
        let steps = ladder(&high(), NO_CONTEXT);
        let mut controller = Controller::default();
        // At the target, and a little slower, within the margin
        for ms in [16.7, 18.0, 18.6] {
            assert!(run(&mut controller, &steps, AT_60, 60.0, |_| ms).is_empty());
            assert_eq!(controller.level(), 0);
        }
    }

    #[test]
    fn brief_hitches_lower_nothing() {
        let steps = ladder(&high(), NO_CONTEXT);
        let mut controller = Controller::default();
        let mut moves = Vec::new();
        for frame in 0..60 * 60 {
            // Two frames of 120 ms each second, and a freeze of 2 s each 20 seconds
            let ms = match frame % 60 {
                0 | 1 => 120.0,
                30 if frame % 1200 == 30 => 2000.0,
                _ => 15.0,
            };
            moves.extend(controller.tick(ms / 1000.0, AT_60, &steps));
        }
        assert!(moves.is_empty(), "{moves:?}");
        assert_eq!(controller.level(), 0);
    }

    #[test]
    fn slow_frames_lower_a_step_at_a_time_down_to_the_bottom() {
        let steps = ladder(&high(), NO_CONTEXT);
        let mut controller = Controller::default();
        // 50 fps: slower than the margin, not by far
        let mut levels = vec![0];
        let mut elapsed = 0.0;
        while elapsed < 600.0 {
            elapsed += 0.02;
            if controller.tick(0.02, AT_60, &steps).is_some() {
                levels.push(controller.level());
            }
        }
        let bottom = steps.len() - 1;
        assert_eq!(
            levels,
            (0..=bottom).collect::<Vec<_>>(),
            "one step at a time"
        );
        // At least the 2 seconds of slow frames between two steps
        let first = run(&mut Controller::default(), &steps, AT_60, 2.4, |_| 20.0);
        assert!(first.is_empty());
        let first = run(&mut Controller::default(), &steps, AT_60, 3.2, |_| 20.0);
        assert_eq!(first, [Move::Down]);
        // Far slower, a step sooner
        let severe = run(&mut Controller::default(), &steps, AT_60, 1.8, |_| 30.0);
        assert_eq!(severe, [Move::Down]);
    }

    #[test]
    fn room_again_raises_back_to_the_ceiling() {
        let steps = ladder(&high(), NO_CONTEXT);
        let mut controller = Controller {
            level: steps.len() - 1,
            ..Controller::default()
        };
        let moves = run(&mut controller, &steps, AT_60, 1200.0, |_| 8.0);
        assert!(moves.iter().all(|&moved| moved == Move::Up));
        assert_eq!(moves.len(), steps.len() - 1);
        assert_eq!(controller.level(), 0);
    }

    /// A GPU whose frames take `base_ms` at the bottom of the ladder and a share more for each
    /// step up.
    fn gpu(steps: usize, base_ms: f32, top_ms: f32) -> impl Fn(usize) -> f32 {
        move |level| {
            let up = (steps - 1 - level) as f32 / (steps - 1) as f32;
            base_ms + (top_ms - base_ms) * up
        }
    }

    #[test]
    fn it_settles_on_a_step_and_does_not_swing() {
        let steps = ladder(&high(), NO_CONTEXT);
        let gpu = gpu(steps.len(), 8.0, 40.0);
        let mut controller = Controller::default();
        run(&mut controller, &steps, AT_60, 300.0, &gpu);
        let held = controller.level();
        assert!(gpu(held) <= AT_60.target_ms * DOWN_RATIO, "{held}");
        // Then it stays: the step above is too slow, and the room of this one under the margin
        let moves = run(&mut controller, &steps, AT_60, 600.0, &gpu);
        let ups = moves.iter().filter(|&&m| m == Move::Up).count();
        assert!(ups <= 1, "{moves:?}");
        assert!((controller.level() as isize - held as isize).abs() <= 1);
    }

    /// Runs `controller` for `seconds` of frames of `frame_ms`, the GPU's time of each `gpu_ms`
    /// (`None` where it is not measured), and returns its moves and the rung each moved. `each`
    /// sees the controller after every frame.
    fn run_measured(
        controller: &mut Controller,
        steps: &[Step],
        seconds: f32,
        frame_ms: impl Fn(&Controller) -> f32,
        gpu_ms: impl Fn(&Controller) -> Option<f32>,
        mut each: impl FnMut(&Controller),
    ) -> Vec<(Move, Rung)> {
        let mut moves = Vec::new();
        let mut elapsed = 0.0;
        while elapsed < seconds {
            let dt = frame_ms(controller) / 1000.0;
            elapsed += dt;
            if let Some(gpu) = gpu_ms(controller) {
                controller.gpu_frame(gpu);
            }
            if let Some(moved) = controller.tick(dt, AT_60, steps) {
                moves.push((moved, controller.last_move().unwrap().1));
            }
            each(controller);
        }
        moves
    }

    /// Frames slower than the target, from the processor: the GPU's time far under it.
    const CPU_BOUND_MS: f32 = 1000.0 / 60.0 * (DOWN_RATIO + SEVERE_RATIO) / 2.0;
    const IDLE_GPU_MS: f32 = 1000.0 / 60.0 * GPU_ROOM_RATIO / 2.0;

    #[test]
    fn a_slow_processor_never_lowers_the_picture_while_the_gpu_has_room() {
        let steps = ladder(&high(), NO_CONTEXT);
        // The GPU not measured: the picture is lowered, as it always was
        let mut blind = Controller::default();
        let moves = run_measured(&mut blind, &steps, 30.0, |_| CPU_BOUND_MS, |_| None, |_| ());
        assert!(
            moves.iter().any(|&(_, rung)| rung != Rung::RenderDistance),
            "{moves:?}"
        );
        assert_eq!(blind.limit(), Some(Limit::Unknown));

        // Measured and idle: only the render distance moves, and never the picture
        let mut controller = Controller::default();
        let moves = run_measured(
            &mut controller,
            &steps,
            600.0,
            |_| CPU_BOUND_MS,
            |_| Some(IDLE_GPU_MS),
            |controller| assert_eq!(controller.level(), 0),
        );
        assert!(!moves.is_empty());
        assert!(
            moves.iter().all(|&(_, rung)| rung == Rung::RenderDistance),
            "{moves:?}"
        );
        assert_eq!(controller.limit(), Some(Limit::Cpu));
    }

    #[test]
    fn a_shorter_render_distance_is_kept_only_while_it_makes_the_frames_faster() {
        let steps = ladder(&high(), NO_CONTEXT);
        let target = AT_60.target_ms;
        // Each step of the distance spares a tenth of the target: it goes down until they hold
        let helps = |controller: &Controller| {
            CPU_BOUND_MS + target * 0.2 - target * 0.1 * controller.distance_steps() as f32
        };
        let mut controller = Controller::default();
        run_measured(
            &mut controller,
            &steps,
            300.0,
            helps,
            |_| Some(IDLE_GPU_MS),
            |_| (),
        );
        assert!(controller.distance_steps() > 1);
        assert!(helps(&controller) <= target * DOWN_RATIO);
        assert_eq!(controller.level(), 0);

        // Steps that spare nothing are taken back, and tried ever more rarely
        let mut controller = Controller::default();
        let mut most = 0;
        let moves = run_measured(
            &mut controller,
            &steps,
            1800.0,
            |_| CPU_BOUND_MS,
            |_| Some(IDLE_GPU_MS),
            |controller| most = most.max(controller.distance_steps()),
        );
        assert_eq!(most, 1, "one step at most, taken back");
        let tries = moves
            .iter()
            .filter(|&&(moved, _)| moved == Move::Down)
            .count();
        let steady_tries = (1800.0 / NO_GAIN_HOLD_SECS) as usize;
        assert!(tries < steady_tries / 2, "{tries} tries in 30 minutes");
    }

    #[test]
    fn a_full_gpu_lowers_the_picture_as_when_it_is_not_measured() {
        let steps = ladder(&high(), NO_CONTEXT);
        // The GPU's time is the frame's: the GPU is the limit
        let gpu = gpu(steps.len(), 8.0, 40.0);
        let frame = |controller: &Controller| gpu(controller.level());
        let mut measured = Controller::default();
        let with_gpu = run_measured(
            &mut measured,
            &steps,
            300.0,
            frame,
            |controller| Some(frame(controller)),
            |_| (),
        );
        let mut blind = Controller::default();
        let without = run_measured(&mut blind, &steps, 300.0, frame, |_| None, |_| ());
        assert!(measured.level() > 0);
        assert!(with_gpu
            .iter()
            .any(|&(moved, rung)| moved == Move::Down && rung != Rung::RenderDistance));
        assert_eq!(with_gpu, without);
        assert_eq!(measured.level(), blind.level());
        assert_eq!(measured.distance_steps(), 0);
        assert_eq!(measured.limit(), Some(Limit::Gpu));
    }

    #[test]
    fn the_picture_comes_back_once_the_gpu_has_room_however_slow_the_frames() {
        let ceiling = high();
        let steps = ladder(&ceiling, NO_CONTEXT);
        // At the bottom, lowered while the GPU was the limit; now the processor holds the frames
        let mut controller = Controller {
            level: steps.len() - 1,
            ..Controller::default()
        };
        let distance = |controller: &Controller| {
            lower_distance(
                &steps[controller.level()].quality,
                controller.distance_steps(),
                NO_CONTEXT,
            )
            .render_distance
        };
        let bottom = distance(&controller);
        let moves = run_measured(
            &mut controller,
            &steps,
            1200.0,
            |_| CPU_BOUND_MS,
            |_| Some(IDLE_GPU_MS),
            // The render distance stays: it spares the processor
            |controller| assert_eq!(distance(controller), bottom),
        );
        assert!(
            moves.iter().all(|&(moved, _)| moved == Move::Up),
            "{moves:?}"
        );
        assert_eq!(controller.level(), 0);
        assert_eq!(
            lower_distance(&steps[0].quality, controller.distance_steps(), NO_CONTEXT).graphics,
            ceiling.graphics
        );
    }

    #[test]
    fn a_step_of_the_picture_that_fills_the_gpu_is_taken_back_and_tried_ever_more_rarely() {
        let steps = ladder(&high(), NO_CONTEXT);
        let target = AT_60.target_ms;
        // Under `held` the GPU has room; one step up and it is the limit. The processor holds
        // the frames all along
        let held = steps.len() / 2;
        let gpu_ms = move |controller: &Controller| {
            Some(if controller.level() >= held {
                target * GPU_ROOM_RATIO * 0.9
            } else {
                target * (GPU_LIMIT_RATIO + 1.0) / 2.0
            })
        };
        let mut controller = Controller {
            level: held,
            ..Controller::default()
        };
        let moves = run_measured(
            &mut controller,
            &steps,
            1800.0,
            |_| CPU_BOUND_MS,
            gpu_ms,
            |controller| assert!(controller.level() + 1 >= held, "{}", controller.level()),
        );
        let tries = moves
            .iter()
            .filter(|&&(moved, rung)| moved == Move::Up && rung != Rung::RenderDistance)
            .count();
        assert!((1..=12).contains(&tries), "{tries} tries in 30 minutes");
        assert_eq!(controller.backoff(), MAX_BACKOFF);
    }

    #[test]
    fn with_the_vertical_sync_a_step_up_is_tried_and_taken_back_ever_more_rarely() {
        let steps = ladder(&high(), NO_CONTEXT);
        let budget = Budget::new(60, true, Some(1000.0 / 60.0));
        assert!(budget.probe);
        // The screen shows no frame faster than its own: the frames never show their room
        let screen = 1000.0 / 60.0;
        let gpu = gpu(steps.len(), 6.0, 40.0);
        let shown = |level| {
            let ms: f32 = gpu(level);
            (ms / screen).ceil() * screen
        };
        // The best step that holds 60
        let held = (0..steps.len())
            .find(|&level| shown(level) <= screen + 0.01)
            .unwrap();
        assert!(held > 0);
        let mut controller = Controller {
            level: steps.len() - 1,
            ..Controller::default()
        };
        // It climbs while each step holds 60, then tries the step above now and then
        run(&mut controller, &steps, budget, 900.0, shown);
        let at_held = |controller: &Controller| {
            controller.level() == held
                || (controller.on_probation() && controller.level() + 1 == held)
        };
        assert!(at_held(&controller), "{} {held}", controller.level());
        // Each try fails, and the tries come ever more rarely
        let moves = run(&mut controller, &steps, budget, 1800.0, shown);
        let tries = moves.iter().filter(|&&m| m == Move::Up).count();
        assert!((1..=12).contains(&tries), "{tries} tries in 30 minutes");
        assert_eq!(controller.backoff(), MAX_BACKOFF);
        assert!(at_held(&controller), "{} {held}", controller.level());
    }

    #[test]
    fn the_budget_reckons_with_the_screen() {
        // A target over the screen's rate is the screen's
        let budget = Budget::new(120, true, Some(1000.0 / 60.0));
        assert!((budget.target_ms - 1000.0 / 60.0).abs() < 1e-3);
        assert!(budget.probe);
        // A faster screen shows the room
        let budget = Budget::new(60, true, Some(1000.0 / 144.0));
        assert!((budget.target_ms - 1000.0 / 60.0).abs() < 1e-3);
        assert!(!budget.probe);
        // Not at 144 for 120: its frames are not under the margin
        assert!(Budget::new(120, true, Some(1000.0 / 144.0)).probe);
        assert!(!Budget::new(120, false, Some(1000.0 / 60.0)).probe);
        // An unknown screen is probed
        assert!(Budget::new(60, true, None).probe);
    }

    #[test]
    fn the_warmup_and_the_pauses_are_not_measured() {
        let steps = ladder(&high(), NO_CONTEXT);
        let mut controller = Controller::default();
        controller.reset(WARMUP_SECS);
        assert!(run(&mut controller, &steps, AT_60, WARMUP_SECS, |_| 100.0).is_empty());
        // Held each frame, as while paused: never moves
        for _ in 0..1000 {
            controller.hold(RESUME_SECS);
            assert_eq!(controller.tick(0.1, AT_60, &steps), None);
        }
        assert_eq!(controller.level(), 0);
    }

    /// An app with the drawn settings following the ceiling, at `ceiling`.
    fn app(ceiling: VideoQuality) -> App {
        let mut app = App::new();
        app.insert_resource(VideoCeiling(ceiling))
            .init_resource::<AdaptiveQuality>()
            .insert_resource(ceiling.graphics)
            .insert_resource(ceiling.render_distance)
            .insert_resource(ceiling.clouds)
            .add_systems(Update, apply_video_quality_system);
        app.update();
        app
    }

    fn drawn(app: &App) -> VideoQuality {
        let world = app.world();
        VideoQuality {
            graphics: *world.resource::<GraphicsSettings>(),
            render_distance: *world.resource::<RenderDistance>(),
            clouds: *world.resource::<CloudStyle>(),
        }
    }

    fn lower_to(app: &mut App, level: usize) {
        app.world_mut()
            .resource_mut::<AdaptiveQuality>()
            .controller
            .level = level;
        app.update();
    }

    #[test]
    fn the_steps_lower_what_is_drawn_and_never_the_ceiling() {
        let ceiling = high();
        let mut app = app(ceiling);
        assert_eq!(drawn(&app), ceiling);
        let steps = ladder(&ceiling, NO_CONTEXT);
        for level in [3, 12, steps.len() - 1, 1, 0] {
            lower_to(&mut app, level);
            assert_eq!(drawn(&app), steps[level].quality, "{level}");
            assert_eq!(app.world().resource::<VideoCeiling>().0, ceiling);
        }
    }

    #[test]
    fn steps_of_the_render_distance_alone_keep_the_picture() {
        let ceiling = high();
        let mut app = app(ceiling);
        app.world_mut()
            .resource_mut::<AdaptiveQuality>()
            .controller
            .distance_steps = 2;
        app.update();
        let drawn = drawn(&app);
        assert_eq!(drawn.graphics, ceiling.graphics);
        assert_eq!(drawn.clouds, ceiling.clouds);
        assert!(drawn.render_distance.distance < ceiling.render_distance.distance);
        assert_eq!(app.world().resource::<VideoCeiling>().0, ceiling);
    }

    #[test]
    fn turning_the_target_off_draws_the_ceiling_at_once() {
        let ceiling = high();
        let mut app = app(ceiling);
        lower_to(&mut app, 10);
        assert_ne!(drawn(&app), ceiling);
        app.world_mut()
            .resource_mut::<VideoCeiling>()
            .graphics
            .target_fps = TargetFps::Off;
        app.update();
        let off = VideoQuality {
            graphics: GraphicsSettings {
                target_fps: TargetFps::Off,
                ..ceiling.graphics
            },
            ..ceiling
        };
        assert_eq!(drawn(&app), off);
        assert_eq!(app.world().resource::<AdaptiveQuality>().level(), 0);
    }

    #[test]
    fn a_setting_changed_while_lowered_becomes_the_ceiling_and_is_drawn() {
        let ceiling = high();
        let mut app = app(ceiling);
        lower_to(&mut app, 12);
        assert_eq!(drawn(&app).graphics.shaders, ShaderQuality::High);
        // The player asks for Medium shaders: drawn at once, all the steps dropped
        app.world_mut()
            .resource_mut::<VideoCeiling>()
            .graphics
            .shaders = ShaderQuality::Medium;
        app.update();
        let now = *app.world().resource::<VideoCeiling>();
        assert_eq!(now.graphics.shaders, ShaderQuality::Medium);
        assert_eq!(drawn(&app), now.0);
        assert_eq!(app.world().resource::<AdaptiveQuality>().level(), 0);
        // What the controller does not lower keeps the steps
        lower_to(&mut app, 4);
        let lowered = drawn(&app);
        app.world_mut()
            .resource_mut::<VideoCeiling>()
            .graphics
            .brightness = 0.9;
        app.update();
        assert_eq!(app.world().resource::<AdaptiveQuality>().level(), 4);
        assert_eq!(drawn(&app).graphics.brightness, 0.9);
        assert_eq!(
            drawn(&app).graphics.render_scale,
            lowered.graphics.render_scale
        );
    }

    #[test]
    fn leaving_the_world_draws_the_ceiling_again() {
        use bevy::state::app::StatesPlugin;
        let ceiling = high();
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .init_resource::<Time<Real>>()
            .insert_state(GameState::Game)
            .insert_resource(VideoCeiling(ceiling))
            .insert_resource(ceiling.graphics)
            .insert_resource(ceiling.render_distance)
            .insert_resource(ceiling.clouds)
            .add_plugins(adaptive_quality_plugin);
        app.update();
        lower_to(&mut app, 8);
        assert_ne!(drawn(&app), ceiling);
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Menu);
        app.update();
        app.update();
        assert_eq!(drawn(&app), ceiling);
    }

    #[test]
    fn only_what_changed_is_carried_to_what_is_drawn() {
        let before = high();
        let mut now = before;
        now.graphics.render_scale = 70;
        // Written by other means, as a test does: kept
        let mut drawn = before;
        drawn.graphics.shaders = ShaderQuality::Low;
        carry_changes(&before, &now, &mut drawn);
        assert_eq!(drawn.graphics.render_scale, 70);
        assert_eq!(drawn.graphics.shaders, ShaderQuality::Low);
    }

    #[test]
    fn the_overlay_names_what_is_lowered() {
        let ceiling = high();
        let steps = ladder(&ceiling, NO_CONTEXT);
        assert_eq!(lowered_words(&ceiling, &steps[0].quality), "");
        assert_eq!(
            lowered_words(&ceiling, &steps[9].quality),
            "scale 85%, clouds Off, effects off, shaders High"
        );
    }
}
