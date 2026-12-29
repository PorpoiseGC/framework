//! What a pretend console has no need to do.
use crate::{
    color::Color,
    scene::Scenes,
    sound::Start,
    sys::{Blend, Corner, Lamp, Look, Network, Run, Surface, Texture},
};
use core::ffi::CStr;
use std::string::String;

pub fn tv() -> (i32, i32) {
    (60, 1)
}
pub fn microseconds() -> u64 {
    0
}
pub fn frame_begin() {}
pub fn work_beside_the_game() -> bool {
    false
}
pub fn frame_end(_: Color) {}
pub fn flat(_: *const Texture, _: &[Corner], _: Blend) {}
pub fn space(_: &[[f32; 4]; 4], _: &[Lamp], _: u32) {}
pub fn page(_: f32) {}
pub fn draw_behind(_: bool) {}
pub fn picture_bytes() -> usize {
    32
}
pub fn keep_picture(_: *mut u8) {}
pub fn show_picture(_: *const u8, _: u8) {}
pub fn fog(_: f32, _: f32, _: f32, _: f32, _: u32) {}
pub fn model(_: &[[f32; 4]; 3], _: &[[f32; 4]; 3], _: &Look) {}
pub fn part(_: &Surface, _: &[Run]) {}
pub fn board(_: &[[f32; 3]; 4], _: &[u16; 4], _: *const Texture, _: u32, _: Blend) {}
pub fn flush_memory(_: *const u8, _: usize) {}
pub fn wait_graphics() {}

pub fn play<const N: usize>(_: [Start; N]) {}
pub fn volume(_: i32, _: (i32, i32)) {}
pub fn sound_late() -> u32 {
    0
}
pub fn silence(_: i32) {}
pub fn busy(_: i32) -> bool {
    false
}
pub fn memory_left() -> usize {
    16 << 20
}
pub fn stream_volume(_: i32) {}

pub fn try_memory(bytes: usize) -> Option<*mut u8> {
    Some(std::boxed::Box::leak(std::vec![0; bytes].into_boxed_slice()).as_mut_ptr())
}

pub fn server_open(_: u16) {}
pub fn server_close() {}
pub fn server_state() -> Network {
    if super::console(|c| c.without_network) { Network::Missing } else { Network::Ready }
}
pub fn server_address() -> String {
    "192.168.1.20".into()
}

pub fn new_code() -> Option<(&'static Scenes, bool)> {
    None
}
pub fn note() -> &'static str {
    ""
}
pub fn argument(_: &str) -> String {
    String::new()
}
pub fn mark(_: &'static CStr) {}
pub fn count(_: &'static CStr, _: u32) {}
pub fn zone(_: &'static CStr, _: bool) {}
pub fn quit() {
    std::panic!("the game ends here")
}
pub fn wants_to_leave() -> bool {
    false
}
pub fn disc_trouble() -> super::super::Disc {
    super::super::Disc::Fine
}
pub fn asked() -> u32 {
    0
}
