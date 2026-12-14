//! The memory of the graphics card: how much the game holds and how much is left to it, beside
//! the other programs (a browser, a model that runs on the card), measured twice a second.
//!
//! A card with no memory left ends the game: an allocation that fails leaves the renderer without
//! a buffer or a texture it draws with. So the game says when little is left as it starts, and
//! draws the world less far (`Guard`) before the meshes of the chunks, which grow with the square
//! of the render distance, take the rest. When it ends for want of memory all the same, the player
//! is told why (`closed_notice`) by the watcher of the run, and the report of the crash has the
//! numbers (`words`).
//!
//! Only a graphics card with memory of its own is guarded: an integrated GPU draws from the memory
//! of the computer, of which its driver tells a share that fills with no harm.
//!
//! `RUSTCRAFT_VIDEO_MEMORY_PERCENT=10` gives the game a tenth of what is left on the card, to see
//! all of this without filling it.

use std::sync::{Mutex, OnceLock};

use bevy::prelude::*;
use bevy::render::renderer::{RenderAdapter, RenderAdapterInfo};
use shared::MIN_RENDER_DISTANCE;
use wgpu::DeviceType;

use super::adaptive_quality::{apply_video_quality_system, MIN_ADAPTIVE_RENDER_DISTANCE};
use super::render_distance::{granted_render_distance, ServerRenderDistanceLimit};
use super::VideoCeiling;
use crate::i18n::{tr, trf};
use crate::ui::assets::FONT_PATH;
use crate::ui::menus::worlds::format_size;
use crate::ui::widgets::toast::{show_toast, ToastKind};
use crate::world::data::GROUP_WIDTH;
use crate::world::ClientWorldMap;

const MIB: u64 = 1024 * 1024;

/// The seconds between two measures.
const MEASURE_EVERY: f32 = 0.5;

/// What the card holds, in bytes. A resource once it was measured: never in a page, on a Mac, nor
/// with a driver that does not tell.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoMemory {
    /// What the game holds.
    pub used: u64,
    /// The most the game can hold now, what it holds included: the rest is the other programs'.
    pub budget: u64,
    /// All the memory of the card.
    pub total: u64,
}

impl VideoMemory {
    /// What the game can still take.
    pub fn free(&self) -> u64 {
        self.budget.saturating_sub(self.used)
    }

    /// What the other programs and the system hold.
    pub fn others(&self) -> u64 {
        self.total.saturating_sub(self.budget)
    }

    /// What the game keeps free: the meshes being made, and the textures a screen or a portal
    /// makes at once.
    fn reserve(&self) -> u64 {
        (self.total / 16).clamp(256 * MIB, 640 * MIB)
    }

    /// Whether other programs hold enough of the card for closing them to help.
    fn crowded(&self) -> bool {
        self.others() >= self.total / 4
    }

    /// For the reports and the debug overlay.
    pub fn words(&self) -> String {
        format!(
            "{} MiB used by the game, {} MiB free, {} MiB in all",
            self.used / MIB,
            self.free() / MIB,
            self.total / MIB
        )
    }
}

/// The share of what is left on the card that the game may take, in percents, when
/// `RUSTCRAFT_VIDEO_MEMORY_PERCENT` says one.
pub fn share_percent() -> Option<u8> {
    static PERCENT: OnceLock<Option<u8>> = OnceLock::new();
    *PERCENT.get_or_init(|| {
        let percent = std::env::var("RUSTCRAFT_VIDEO_MEMORY_PERCENT").ok()?;
        percent.parse().ok().filter(|p| (1..=100).contains(p))
    })
}

/// Reads the memory of the card of `adapter`, when its driver tells it.
#[cfg(any(target_os = "linux", target_os = "android", windows))]
pub fn read(adapter: &RenderAdapter) -> Option<VideoMemory> {
    use ash::vk;

    // SAFETY: the adapter is only read, and nothing of it is kept nor destroyed
    let adapter = unsafe { adapter.as_hal::<wgpu::hal::api::Vulkan>() }?;
    let instance = adapter.shared_instance();
    if !adapter
        .physical_device_capabilities()
        .supports_extension(ash::ext::memory_budget::NAME)
        || instance.instance_api_version() < vk::API_VERSION_1_1
    {
        return None;
    }
    let mut budget = vk::PhysicalDeviceMemoryBudgetPropertiesEXT::default();
    let mut properties = vk::PhysicalDeviceMemoryProperties2::default().push_next(&mut budget);
    // SAFETY: the instance and the device live as long as the adapter, Vulkan 1.1 has the call,
    // and the device the extension whose structure is chained
    unsafe {
        instance
            .raw_instance()
            .get_physical_device_memory_properties2(adapter.raw_physical_device(), &mut properties);
    }
    let heaps = properties.memory_properties;
    // a card may show a part of its memory as a small heap of its own: the largest is the card's
    let (heap, total) = heaps.memory_heaps[..heaps.memory_heap_count as usize]
        .iter()
        .enumerate()
        .filter(|(_, heap)| heap.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL))
        .map(|(n, heap)| (n, heap.size))
        .max_by_key(|(_, size)| *size)?;
    let share = share_percent().map_or(100, u64::from);
    Some(VideoMemory {
        used: budget.heap_usage[heap],
        budget: budget.heap_budget[heap] / 100 * share,
        total,
    })
}

#[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
pub fn read(_: &RenderAdapter) -> Option<VideoMemory> {
    None
}

static LAST: Mutex<Option<VideoMemory>> = Mutex::new(None);

/// The last measure, for what has no access to the resources: an allocation that failed.
pub fn last() -> Option<VideoMemory> {
    LAST.lock().ok().and_then(|last| *last)
}

/// The title and the text of the window that tells the player why the game closed, its card full.
pub fn closed_notice(memory: Option<VideoMemory>) -> (String, String) {
    let text = match memory.filter(VideoMemory::crowded) {
        Some(memory) => trf(
            "video_memory.closed.others",
            &[
                ("others", &format_size(memory.others())),
                ("total", &format_size(memory.total)),
            ],
        ),
        None => tr("video_memory.closed").to_string(),
    };
    (tr("video_memory.closed.title").to_string(), text)
}

/// The measures after a cut before the next: the server takes the chunks back, and the card their
/// meshes.
const SETTLE: u32 = 6;
/// The measures with room before the world is drawn further again, doubled by each cut.
const RAISE_AFTER: u32 = 40;
const MAX_RAISE_AFTER: u32 = 600;
/// The chunks the render distance grows by.
const RAISE_BY: u32 = 2;
/// How much the memory moves, at least, for another cut: two blocks of meshes.
const MOVED: u64 = 64 * MIB;

/// The most the world is drawn for the card not to fill, under the render distance wanted.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct Guard {
    /// The most the render distance may be, in chunks, or `None` while there is room.
    pub cap: Option<u32>,
    /// The card at the last cut.
    at_cut: Option<VideoMemory>,
    settle: u32,
    roomy: u32,
    raise_after: u32,
}

impl Default for Guard {
    fn default() -> Self {
        Self {
            cap: None,
            at_cut: None,
            settle: 0,
            roomy: 0,
            raise_after: RAISE_AFTER,
        }
    }
}

impl Guard {
    /// Reckons with a measure: `drawn` is how far the world is drawn, in chunks (0 out of a
    /// world), and `wanted` how far it would be without the guard. From `drawn` and not from
    /// `wanted`: the chunks come the nearest first, and those still to come must not.
    fn measure(&mut self, memory: &VideoMemory, drawn: u32, wanted: u32) {
        if drawn == 0 {
            *self = Self::default();
            return;
        }
        self.settle = self.settle.saturating_sub(1);
        let reserve = memory.reserve();
        if memory.free() < reserve {
            self.roomy = 0;
            // a cut always stops the memory from filling, but it may give none back (the textures
            // hold it, or blocks of meshes still used in part): then another would only take the
            // world away
            let useful = self.at_cut.is_none_or(|cut| {
                memory.used + MOVED <= cut.used || memory.free() + MOVED <= cut.free()
            });
            if self.settle > 0 || !useful {
                return;
            }
            let now = drawn.min(self.cap.unwrap_or(u32::MAX)).min(wanted);
            let least = MIN_ADAPTIVE_RENDER_DISTANCE.max(MIN_RENDER_DISTANCE);
            let cap = (now * 4 / 5).max(least);
            if cap < wanted && self.cap != Some(cap) {
                self.cap = Some(cap);
                self.at_cut = Some(*memory);
                self.settle = SETTLE;
                self.raise_after = (self.raise_after * 2).min(MAX_RAISE_AFTER);
            }
        } else if memory.free() > reserve * 2 {
            self.roomy += 1;
            if self.roomy >= self.raise_after {
                self.roomy = 0;
                self.at_cut = None;
                self.cap = self.cap.map(|cap| cap + RAISE_BY);
            }
        } else {
            self.roomy = 0;
        }
        self.cap = self.cap.filter(|cap| *cap < wanted);
    }
}

/// How far the world is drawn, in chunks: the half side of the square as large as the columns that
/// have a mesh, which a world that goes round does not stretch.
fn drawn_distance(world: &ClientWorldMap) -> u32 {
    let columns: std::collections::HashSet<IVec2> = (world.render.iter())
        .filter(|(_, group)| group.entities.iter().any(Option::is_some))
        .map(|(at, _)| at.xz())
        .collect();
    ((columns.len() as f32).sqrt() * GROUP_WIDTH as f32 / 2.).round() as u32
}

/// Whether the GPU has memory of its own.
fn has_its_own(info: Option<&RenderAdapterInfo>) -> bool {
    info.is_some_and(|info| info.device_type == DeviceType::DiscreteGpu)
}

fn measure_system(
    time: Res<Time<Real>>,
    adapter: Option<Res<RenderAdapter>>,
    mut wait: Local<f32>,
    mut commands: Commands,
) {
    *wait -= time.delta_secs();
    if *wait > 0. {
        return;
    }
    *wait = MEASURE_EVERY;
    if let Some(memory) = adapter.as_deref().and_then(read) {
        commands.insert_resource(memory);
        if let Ok(mut last) = LAST.lock() {
            *last = Some(memory);
        }
    }
}

/// At each measure, whatever the state of the game: a world loading fills the card too.
#[allow(clippy::too_many_arguments)]
fn guard_system(
    memory: Res<VideoMemory>,
    info: Option<Res<RenderAdapterInfo>>,
    world: Option<Res<ClientWorldMap>>,
    (ceiling, limit): (Res<VideoCeiling>, Option<Res<ServerRenderDistanceLimit>>),
    mut guard: ResMut<Guard>,
    mut warned: Local<bool>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    if !has_its_own(info.as_deref()) {
        return;
    }
    let mut warn = |text: &str| {
        let font = assets.load(FONT_PATH);
        show_toast(&mut commands, text, ToastKind::Warning, font);
    };
    let numbers = [format_size(memory.others()), format_size(memory.total)];
    let drawn = world.as_deref().map_or(0, drawn_distance);
    if memory.free() > memory.reserve() * 3 {
        *warned = false;
    } else if memory.free() < memory.reserve() * 2 && memory.crowded() && drawn == 0 && !*warned {
        *warned = true;
        warn!("Little video memory left: {}", memory.words());
        let args: [(&str, &dyn std::fmt::Display); 2] =
            [("others", &numbers[0]), ("total", &numbers[1])];
        warn(&trf("video_memory.low", &args));
    }

    let before = guard.cap;
    let wanted = granted_render_distance(Some(&ceiling.render_distance), limit.as_deref());
    let mut after = guard.clone();
    after.measure(&memory, drawn, wanted);
    let cap = after.cap;
    guard.set_if_neq(after);
    if before == cap {
        return;
    }
    let shown = cap.map_or("none".into(), |cap| cap.to_string());
    info!(
        "Render distance capped for the video memory: {shown} ({})",
        memory.words()
    );
    if let (None, Some(cap)) = (before, cap) {
        let key = if memory.crowded() {
            "video_memory.lowered.others"
        } else {
            "video_memory.lowered"
        };
        let args: [(&str, &dyn std::fmt::Display); 3] = [
            ("chunks", &cap),
            ("others", &numbers[0]),
            ("total", &numbers[1]),
        ];
        warn(&trf(key, &args));
    }
}

pub fn video_memory_plugin(app: &mut App) {
    app.init_resource::<Guard>().add_systems(
        Update,
        (
            measure_system,
            guard_system.run_if(resource_exists_and_changed::<VideoMemory>),
        )
            .chain()
            .before(apply_video_quality_system),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * MIB;

    fn card(used: u64, free: u64) -> VideoMemory {
        VideoMemory {
            used,
            budget: used + free,
            total: 16 * GIB,
        }
    }

    /// A world that loads from the player outwards on a card with `room` for the game: how far it
    /// is drawn at the end, and the least that was left.
    fn load(room: u64, wanted: u32) -> (u32, u64) {
        let mut guard = Guard::default();
        let (mut drawn, mut least) = (0, u64::MAX);
        // what a column of chunks takes, as a distance of 34 was measured to take 1.2 GiB
        let used = |drawn: u32| 600 * MIB + u64::from((2 * drawn).pow(2)) * 270 * 1024;
        for _ in 0..400 {
            let asked = guard.cap.unwrap_or(wanted);
            drawn = if drawn < asked { drawn + 1 } else { asked };
            let free = room.saturating_sub(used(drawn));
            least = least.min(free);
            guard.measure(&card(used(drawn), free), drawn, wanted);
        }
        (drawn, least)
    }

    #[test]
    fn a_world_too_large_for_the_card_stops_before_it_is_full() {
        let (drawn, least) = load(2 * GIB, 64);
        assert!(least > 0, "the card was full");
        assert!((MIN_ADAPTIVE_RENDER_DISTANCE..64).contains(&drawn));
    }

    #[test]
    fn a_card_with_room_draws_all_that_is_wanted() {
        assert_eq!(load(16 * GIB, 64).0, 64);
    }

    #[test]
    fn the_distance_comes_back_once_the_other_programs_close() {
        let mut guard = Guard::default();
        guard.measure(&card(GIB, 100 * MIB), 30, 34);
        let cut = guard.cap.unwrap();
        assert!(cut < 30);
        for _ in 0..10_000 {
            guard.measure(&card(GIB, 10 * GIB), guard.cap.unwrap_or(34), 34);
        }
        assert_eq!(guard.cap, None);
    }

    #[test]
    fn a_cut_that_gives_nothing_back_is_not_followed_by_another() {
        let mut guard = Guard::default();
        for _ in 0..100 {
            guard.measure(&card(GIB, 400 * MIB), guard.cap.unwrap_or(30), 34);
        }
        let cut = guard.cap.unwrap();
        assert!(cut > MIN_ADAPTIVE_RENDER_DISTANCE);
        for _ in 0..100 {
            guard.measure(&card(GIB, 200 * MIB), guard.cap.unwrap(), 34);
        }
        assert!(guard.cap.unwrap() < cut, "another program took more");
    }

    #[test]
    fn leaving_the_world_forgets_the_cut() {
        let mut guard = Guard::default();
        guard.measure(&card(GIB, 0), 30, 34);
        assert!(guard.cap.is_some());
        guard.measure(&card(GIB, 0), 0, 34);
        assert_eq!(guard.cap, None);
    }

    #[test]
    fn the_other_programs_are_named_only_when_closing_them_helps() {
        let crowded = VideoMemory {
            used: GIB,
            budget: 2 * GIB,
            total: 16 * GIB,
        };
        let alone = card(15 * GIB, GIB / 2);
        let text = |memory| closed_notice(memory).1;
        assert_ne!(text(Some(crowded)), text(Some(alone)));
        assert_eq!(text(Some(alone)), text(None));
        assert!(text(Some(crowded)).contains("14"));
    }
}
