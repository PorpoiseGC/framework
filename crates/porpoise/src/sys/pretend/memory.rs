//! The sound memory of the simulated console. It holds nothing.
use crate::sys::Aligned;

const PLACE: u32 = 0x4000;

pub fn is_mono() -> bool {
    false
}
pub fn set_mono(_: bool) {}
pub fn all_sounds(_: i32, _: i32) {}
pub fn chip_load() -> f32 {
    0.0
}
pub fn chip_room() -> u32 {
    345_000
}
pub fn sound_memory_take(_: usize) -> Option<u32> {
    Some(PLACE)
}
pub fn sound_memory_left() -> u32 {
    16 << 20
}
pub fn sound_memory_give(_: u32) {}
pub fn sound_memory_write<const N: usize>(_: u32, _: &Aligned<[i16; N]>, _: usize) {}
