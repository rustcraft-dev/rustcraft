//! What each thread holds of the memory, counted as it is asked for and given back.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static HELD: Cell<isize> = const { Cell::new(0) };
    static MOST: Cell<isize> = const { Cell::new(0) };
}

/// The system's allocator, counted.
pub struct Counted;

fn count(bytes: isize) {
    // a thread that ends gives back memory after its counts are gone
    let _ = HELD.try_with(|held| {
        held.set(held.get() + bytes);
        let _ = MOST.try_with(|most| most.set(most.get().max(held.get())));
    });
}

// SAFETY: every call is the system allocator's own; the counts are beside it.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(layout.size() as isize);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        count(-(layout.size() as isize));
        unsafe { System.dealloc(at, layout) }
    }
}

/// What the thread holds now; `most_since` counts from it.
pub fn start() -> isize {
    let held = HELD.get();
    MOST.set(held);
    held
}

/// The most the thread held over `start` since it was taken, in bytes.
pub fn most_since(start: isize) -> usize {
    (MOST.get() - start).max(0) as usize
}
