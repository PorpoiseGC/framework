//! Memory from the engine, counted.
use super::eng_free;
use core::alloc::{GlobalAlloc, Layout};

unsafe extern "C" {
    fn eng_memory_left() -> u32;
    fn eng_memory(bytes: u32, align: u32) -> *mut u8;
}

/// How many bytes are free. They may be in several pieces.
pub fn memory_left() -> usize {
    unsafe { eng_memory_left() as usize }
}

/// How often memory was asked for. In the middle of a game this should stay at nothing.
static mut ASKED: u32 = 0;

pub fn asked() -> u32 {
    unsafe { core::mem::take(&mut *(&raw mut ASKED)) }
}

/// Memory for something the game can do without.
pub fn try_memory(bytes: usize) -> Option<*mut u8> {
    let memory = unsafe { eng_memory(bytes as u32, 32) };
    (!memory.is_null()).then_some(memory)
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
