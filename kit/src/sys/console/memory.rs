//! Memory from the engine, counted.
use super::eng_free;
use core::alloc::{GlobalAlloc, Layout};

unsafe extern "C" {
    fn eng_memory(bytes: u32, align: u32) -> *mut u8;
}

/// How often memory was asked for. In the middle of a game this should stay at nothing.
static mut ASKED: u32 = 0;

pub fn asked() -> u32 {
    unsafe { core::mem::take(&mut *(&raw mut ASKED)) }
}

struct Memory;

unsafe impl GlobalAlloc for Memory {
    unsafe fn alloc(&self, want: Layout) -> *mut u8 {
        unsafe {
            ASKED += 1;
            eng_memory(want.size() as u32, want.align() as u32)
        }
    }
    unsafe fn dealloc(&self, old: *mut u8, _: Layout) {
        unsafe { eng_free(old) }
    }
}

#[global_allocator]
static MEMORY: Memory = Memory;
