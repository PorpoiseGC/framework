//! The border with the machine. On the console this calls `engine/`; on the Mac it is a pretend console for tests. Both offer the same functions.
#[cfg(target_os = "none")]
mod console;
#[cfg(target_os = "none")]
pub use console::*;
#[cfg(not(target_os = "none"))]
mod pretend;
#[cfg(not(target_os = "none"))]
pub use pretend::*;

/// How something mixes with what is behind it.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    Normal = 0,
    Glow = 1,
    Solid = 2,
}

/// The kinds of dots the graphics chip reads.
pub mod format {
    pub const RGB565: u8 = 4;
    pub const RGB5A3: u8 = 5;
}

/// What each corner of a model carries besides its place.
pub mod part {
    pub const NORMALS: u32 = 1;
    pub const COLOURS: u32 = 2;
    pub const TEXTURE: u32 = 4;
}

/// Work for `engine/files.c`.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileWork {
    Read = 0,
    List = 1,
    Write = 2,
    ReadPart = 3,
}
/// Work for `engine/cards.c`.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardWork {
    List = 0,
    Copy = 1,
    Delete = 2,
}

/// Whether the console has a network. The same as in `engine/net.c`.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Network {
    Looking = 0,
    Ready = 1,
    Missing = 2,
}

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
