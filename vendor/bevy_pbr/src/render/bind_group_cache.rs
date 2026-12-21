//! Rustcraft: the bind groups of the GPU preprocessing, reused from frame to frame.
//!
//! `prepare_preprocess_bind_groups` makes every bind group of the preprocessing again each frame,
//! for each view (the camera and each cascade of the sun's shadows) and each phase: some hundred
//! `create_bind_group` a frame, which cost the render thread more than half a millisecond. Their
//! buffers seldom change: a buffer that grows is a new buffer. A bind group is the same as long as
//! its layout and the resources it binds are, which wgpu compares by identity: one made with the
//! same is given back, and one no frame asked for in the last two is dropped, with the buffers it
//! kept alive.

use std::sync::Mutex;

use bevy_platform::collections::HashMap;
use bevy_render::{
    render_resource::{BindGroup, BindGroupEntry, BindGroupLayout, BindingResource},
    renderer::RenderDevice,
};
use core::num::NonZeroU64;

/// What a bind group binds: its layout, and each resource with its binding.
///
/// The layout is Bevy's, compared by its id, unique in the process: wgpu compares its handles by
/// an id that each instance counts on its own, so that the layouts of two apps' devices (the
/// tests run many in one process) could be taken for one another and a bind group of one device
/// given to the other. The resources bound with a layout are of its device.
#[derive(PartialEq, Eq, Hash)]
struct Key {
    layout: BindGroupLayout,
    resources: Vec<(u32, Resource)>,
}

#[derive(PartialEq, Eq, Hash)]
enum Resource {
    Buffer(wgpu::Buffer, u64, Option<NonZeroU64>),
    Sampler(wgpu::Sampler),
    TextureView(wgpu::TextureView),
}

#[derive(Default)]
struct Cache {
    frame: u64,
    bind_groups: HashMap<Key, (BindGroup, u64)>,
}

static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

/// Starts a frame: drops the bind groups no frame asked for in the last two.
pub(crate) fn next_frame() {
    let mut cache = CACHE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let cache = cache.get_or_insert_with(Cache::default);
    cache.frame += 1;
    let frame = cache.frame;
    cache
        .bind_groups
        .retain(|_, (_, used)| frame.saturating_sub(*used) <= 2);
}

pub(crate) trait CachedBindGroups {
    /// `create_bind_group`, which gives back the bind group made before with the same layout
    /// and resources.
    fn create_cached_bind_group<'a>(
        &self,
        label: impl Into<wgpu::Label<'a>>,
        layout: &'a BindGroupLayout,
        entries: &'a [BindGroupEntry<'a>],
    ) -> BindGroup;
}

impl CachedBindGroups for RenderDevice {
    fn create_cached_bind_group<'a>(
        &self,
        label: impl Into<wgpu::Label<'a>>,
        layout: &'a BindGroupLayout,
        entries: &'a [BindGroupEntry<'a>],
    ) -> BindGroup {
        let Some(key) = key(layout, entries) else {
            return self.create_bind_group(label, layout, entries);
        };
        let mut cache = CACHE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let cache = cache.get_or_insert_with(Cache::default);
        let frame = cache.frame;
        if let Some((bind_group, used)) = cache.bind_groups.get_mut(&key) {
            *used = frame;
            return bind_group.clone();
        }
        let bind_group = self.create_bind_group(label, layout, entries);
        cache.bind_groups.insert(key, (bind_group.clone(), frame));
        bind_group
    }
}

/// The key of a bind group, or `None` if it binds what is not compared here (arrays,
/// acceleration structures): such a bind group is made each time.
fn key(layout: &BindGroupLayout, entries: &[BindGroupEntry]) -> Option<Key> {
    let resources = entries
        .iter()
        .map(|entry| {
            let resource = match &entry.resource {
                BindingResource::Buffer(binding) => {
                    Resource::Buffer(binding.buffer.clone(), binding.offset, binding.size)
                }
                BindingResource::Sampler(sampler) => Resource::Sampler((*sampler).clone()),
                BindingResource::TextureView(view) => Resource::TextureView((*view).clone()),
                _ => return None,
            };
            Some((entry.binding, resource))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Key {
        layout: layout.clone(),
        resources,
    })
}
