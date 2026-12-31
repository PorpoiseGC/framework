//! The sound memory of the simulated console. It holds nothing, and its sounds are not heard.
use crate::{
    sound::Tone,
    sys::{Aligned, MemorySound},
};

const PLACE: u32 = 0x4000;

pub fn play_from_memory(_: MemorySound, _: Tone, _: u32) {}
pub fn voice_change(_: i32, _: Tone, _: u32) {}
pub fn all_sounds(_: i32, _: i32) {}
pub fn chip_load() -> (bool, f32) {
    (false, 0.0)
}
pub fn sound_memory_take(_: usize) -> Option<u32> {
    Some(PLACE)
}
pub fn sound_memory_left() -> u32 {
    16 << 20
}
pub fn sound_memory_give(_: u32) {}
pub fn sound_memory_write<const N: usize>(_: u32, _: &Aligned<[i16; N]>, _: usize) {}
pub fn track_open(_: i32, _: &[[i16; 16]; 2], _: u32) -> Option<i32> {
    Some(1)
}
pub fn track_close(_: i32) {}
pub fn track_free_packs(_: i32) -> usize {
    0
}
pub fn track_push(_: i32, _: &[u8]) {}
pub fn track_finish(_: i32) {}
pub fn track_waiting(_: i32) -> usize {
    8192
}
pub fn track_gaps(_: i32) -> u32 {
    0
}
