//! What a pretend console has no need to do.
use crate::{
    colour::Colour,
    scene::Scenes,
    sys::{Blend, Corner, Light, Look, Network, Run, Surface, Texture},
};
use std::string::String;

pub fn tv() -> (i32, i32) {
    (60, 1)
}
pub fn microseconds() -> u64 {
    0
}
pub fn frame_begin() {}
pub fn frame_end(_: Colour) {}
pub fn flat(_: *const Texture, _: &[Corner], _: Blend) {}
pub fn space(_: &[[f32; 4]; 4], _: &Light) {}
pub fn fog(_: f32, _: f32, _: f32, _: f32, _: u32) {}
pub fn model(_: &[[f32; 4]; 3], _: &[[f32; 4]; 3], _: &Look) {}
pub fn part(_: &Surface, _: &[Run]) {}
pub fn board(_: &[[f32; 3]; 4], _: &[u16; 4], _: *const Texture, _: u32, _: Blend) {}
pub fn flush_memory(_: *const u8, _: usize) {}
pub fn wait_graphics() {}

pub fn play(_: i32, _: &'static [u8], _: i32, _: i32, _: bool) {}
pub fn volume(_: i32, _: i32) {}
pub fn silence(_: i32) {}
pub fn busy(_: i32) -> bool {
    false
}
pub fn stream_open(_: u32) {}
pub fn stream_close() {}
pub fn stream_room() -> usize {
    1024
}
pub fn stream_pause(_: bool) {}
pub fn stream_volume(_: i32) {}

pub fn site_open(_: u16) {}
pub fn site_close() {}
pub fn site_state() -> Network {
    Network::Ready
}
pub fn site_address() -> String {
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
pub fn count(_: &'static str, _: u32) {}
pub fn zone(_: &'static str, _: bool) {}
pub fn asked() -> u32 {
    0
}
