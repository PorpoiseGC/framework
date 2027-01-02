//! The functions that do nothing on the simulated console.
use crate::{
    color::Color,
    math::{Matrix, Vec3},
    scene::Scenes,
    sys::{Blend, Corner, FrameTimes, Lamp, Look, Network, Run, Surface, Texture},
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
pub fn flat(texture: *const Texture, corners: &[Corner], _: Blend) {
    super::console(|c| c.sent.push((texture as usize, corners.to_vec())));
}
pub fn space(_: &[[f32; 4]; 4], _: &[Lamp], _: u32) {}
pub fn page(_: f32) {}
pub fn draw_behind(_: bool) {}
pub fn picture_bytes() -> usize {
    32
}
pub fn keep_picture(_: *mut u8) {}
pub fn show_picture(_: *const u8, share: u8) {
    super::console(|c| c.blended.push(share));
}
pub fn fog(_: f32, _: f32, _: f32, _: f32, _: u32) {}
pub fn model(_: &[[f32; 4]; 3], _: &[[f32; 4]; 3], _: &Look) {}
pub fn part(_: &Surface, _: &[Run]) {}
pub fn board(_: &[[f32; 3]; 4], _: &[u16; 4], _: *const Texture, _: u32, _: Blend) {}
pub fn flush_memory(_: *const u8, _: usize) {}
pub fn wait_graphics() {}
pub fn pose(a: (&[i16], &[i8]), b: (&[i16], &[i8]), part: i32, places: &mut [i16], normals: &mut [i8]) {
    for ((to, a), b) in places.iter_mut().zip(a.0).zip(b.0) {
        *to = blend(*a as i32, *b as i32, part) as i16;
    }
    for ((to, a), b) in normals.iter_mut().zip(a.1).zip(b.1) {
        *to = blend(*a as i32, *b as i32, part) as i8;
    }
}
fn blend(a: i32, b: i32, part: i32) -> i32 {
    a + (((b - a) * part) >> 8)
}
pub fn points(matrix: &[[f32; 4]; 3], points: &mut [Vec3]) {
    for point in points {
        *point = Matrix(*matrix).transform_point(*point);
    }
}
pub fn product(a: &[[f32; 4]; 3], b: &[[f32; 4]; 3]) -> [[f32; 4]; 3] {
    Matrix(*a).after(&Matrix(*b)).0
}
pub fn normalized(from: Vec3) -> Vec3 {
    from.direction()
}
/// A test on the Mac draws no pixels.
pub fn pixels() -> u32 {
    0
}

pub fn mixer_reloads() -> (u32, u32) {
    (0, 0)
}

/// The first voice without a result at the last mixer reload, or -1 if none was found.
pub fn unfinished_voice() -> i32 {
    -1
}

pub fn sound_recoveries() -> (u32, u32) {
    (0, 0)
}

pub fn sound_late() -> u32 {
    0
}
pub fn sounds_without_room() -> u32 {
    0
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
pub fn game_zone(_: &str, _: bool) {}
pub fn frame_update(_: bool) {}
pub fn frame_draw() {}
pub fn frame_show() {}
/// The times that a test wrote.
pub fn frame_times() -> FrameTimes {
    super::console(|c| c.times)
}
pub fn quit() {
    std::panic!("`quit()` was called, which ends the game. A test cannot go on after that")
}
pub fn reset_was_pressed() -> bool {
    false
}
pub fn disc_trouble() -> super::super::Disc {
    super::super::Disc::Fine
}
pub fn asked() -> u32 {
    0
}
