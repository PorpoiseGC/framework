//! The border with the machine. On the console this calls `engine/`; on the Mac it is a pretend console for tests.
#[cfg(target_os = "none")]
mod console;
#[cfg(target_os = "none")]
pub use console::*;
#[cfg(not(target_os = "none"))]
mod pretend;
#[cfg(not(target_os = "none"))]
pub use pretend::*;

pub const NORMAL: i32 = 0;
pub const GLOW: i32 = 1;
pub const SOLID: i32 = 2;

/// The same as `Corner` in `engine/engine.h`: exactly three words.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Corner {
    pub x: i16,
    pub y: i16,
    pub colour: u32,
    pub u: u16,
    pub v: u16,
}
#[repr(C)]
#[derive(Debug)]
pub struct Texture {
    pub pixels: *const u8,
    pub width: u16,
    pub height: u16,
    pub format: u8,
    pub repeat: u8,
    pub smooth: u8,
    pub levels: u8,
}
unsafe impl Sync for Texture {}
#[repr(C)]
#[derive(Debug)]
pub struct Part {
    pub list: *const u8,
    pub bytes: u32,
    pub texture: *const Texture,
    pub colour: u32,
    pub kind: u32,
}
unsafe impl Sync for Part {}
#[repr(C)]
pub struct Light {
    pub direction: [f32; 3],
    pub colour: u32,
    pub ambient: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Pad {
    pub connected: i32,
    pub held: i32,
    pub x: i8,
    pub y: i8,
    pub cx: i8,
    pub cy: i8,
    pub l: u8,
    pub r: u8,
}
/// The graphics chip reads from addresses that are a multiple of 32.
#[repr(C, align(32))]
pub struct Aligned<T: ?Sized>(pub T);
