use serde::Serialize;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn grew(bytes: usize) {
    let now = LIVE.fetch_add(bytes, Relaxed) + bytes;
    PEAK.fetch_max(now, Relaxed);
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            grew(layout.size());
        }
        p
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            grew(layout.size());
        }
        p
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        LIVE.fetch_sub(layout.size(), Relaxed);
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let p = unsafe { System.realloc(ptr, layout, size) };
        if !p.is_null() {
            LIVE.fetch_sub(layout.size(), Relaxed);
            grew(size);
        }
        p
    }
}

#[global_allocator]
static HEAP: Counting = Counting;

pub(super) fn live() -> usize {
    LIVE.load(Relaxed)
}
pub(super) fn peak() -> usize {
    PEAK.load(Relaxed)
}
pub(super) fn reset_peak() -> usize {
    let now = live();
    PEAK.store(now, Relaxed);
    now
}

#[derive(Serialize)]
pub(super) struct Control {
    allocated_bytes: usize,
    live_rise_bytes: usize,
    live_fall_bytes: usize,
    pub(super) passed: bool,
}

pub(super) fn control() -> Control {
    let size = 64 << 20;
    let before = live();
    let block = black_box(vec![1u8; size]);
    let during = live();
    drop(block);
    let after = live();
    let rise = during.saturating_sub(before);
    let fall = during.saturating_sub(after);
    Control {
        allocated_bytes: size,
        live_rise_bytes: rise,
        live_fall_bytes: fall,
        passed: rise >= size && fall >= size,
    }
}
