//! Rustcraft: the staging buffers of the queue's writes, kept for reuse.
//!
//! Each `Queue::write_buffer`, `write_buffer_with` (`create_staging_buffer`) and `write_texture`
//! made a buffer of its own (a [`StagingBuffer`]) and destroyed it once the GPU had run its copy:
//! some 150 a frame in a flight over new land, each a `vkCreateBuffer`, a search of
//! gpu-allocator's free list and a `vkBindBufferMemory`, then, in a later `Queue::submit`'s
//! triage, a `vkDestroyBuffer` and a free. A buffer is now made to a size class (its size rounded
//! up to a power of two), and, when the GPU is done with it (where it was destroyed), it goes back
//! to the pool of its class, from which the next write of that class takes it. Only the first
//! `size` bytes of a buffer are written and copied, as before.
//!
//! [`StagingBuffer`]: crate::resource::StagingBuffer

use alloc::{boxed::Box, vec::Vec};

/// The smallest buffer made for the pool: 4 KiB (2^12 bytes).
const MIN_CLASS: u32 = 12;
/// The largest: 16 MiB (2^24 bytes). A larger write gets a buffer of its own size, destroyed after
/// use as before.
const MAX_CLASS: u32 = 24;
const CLASSES: usize = (MAX_CLASS - MIN_CLASS + 1) as usize;
/// The bytes of the buffers the pool keeps at most: a buffer given back past it is destroyed.
const MAX_POOLED_BYTES: u64 = 64 << 20;

/// The size of the buffer to make for a write of `size` bytes, if buffers of that size are pooled.
pub(crate) fn pooled_capacity(size: u64) -> Option<u64> {
    if !enabled() {
        return None;
    }
    let capacity = size.max(1 << MIN_CLASS).checked_next_power_of_two()?;
    (capacity <= 1 << MAX_CLASS).then_some(capacity)
}

/// Whether the pool is used: `RUSTCRAFT_STAGING_POOL=0` makes and destroys a buffer for each
/// write as wgpu did, for an A/B bench in one build.
#[cfg(feature = "std")]
fn enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("RUSTCRAFT_STAGING_POOL").is_none_or(|v| v != "0"))
}

#[cfg(not(feature = "std"))]
fn enabled() -> bool {
    true
}

fn class(capacity: u64) -> usize {
    (capacity.trailing_zeros() - MIN_CLASS) as usize
}

/// The staging buffers the GPU is done with, by size class. A leaf lock: nothing is locked while
/// it is held.
#[derive(Default)]
pub(crate) struct StagingPool {
    inner: parking_lot::Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    free: [Vec<Box<dyn hal::DynBuffer>>; CLASSES],
    bytes: u64,
}

impl StagingPool {
    /// A buffer of `capacity` bytes (a [`pooled_capacity`]) the GPU is done with, if there is one.
    pub(crate) fn take(&self, capacity: u64) -> Option<Box<dyn hal::DynBuffer>> {
        let mut inner = self.inner.lock();
        let raw = inner.free[class(capacity)].pop()?;
        inner.bytes -= capacity;
        Some(raw)
    }

    /// Takes back a buffer the GPU is done with, made `capacity` bytes large for the pool, or
    /// destroys it.
    pub(crate) fn give_back(
        &self,
        raw: Box<dyn hal::DynBuffer>,
        capacity: Option<u64>,
        device: &dyn hal::DynDevice,
    ) {
        if let Some(capacity) = capacity {
            let mut inner = self.inner.lock();
            if inner.bytes + capacity <= MAX_POOLED_BYTES {
                inner.bytes += capacity;
                inner.free[class(capacity)].push(raw);
                return;
            }
        }
        unsafe { device.destroy_buffer(raw) };
    }

    /// Destroys the buffers kept, as the device is.
    pub(crate) fn dispose(&mut self, device: &dyn hal::DynDevice) {
        let inner = self.inner.get_mut();
        for class in inner.free.iter_mut() {
            for raw in class.drain(..) {
                unsafe { device.destroy_buffer(raw) };
            }
        }
        inner.bytes = 0;
    }
}
