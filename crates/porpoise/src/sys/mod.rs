//! The border with the machine. On the console this calls `engine/`; on the Mac it is a pretend console for tests. Both offer the same functions.
#[cfg(target_os = "none")]
mod console;
#[cfg(target_os = "none")]
pub use console::*;
#[cfg(not(target_os = "none"))]
mod pretend;
#[cfg(not(target_os = "none"))]
pub use pretend::*;
#[cfg(watched)]
mod watched;
#[cfg(watched)]
pub use watched::*;

/// How something mixes with what is behind it.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    Normal = 0,
    Glow = 1,
    Solid = 2,
}

/// What a model does with the depth of what was drawn before. The same as DEPTH_ in `engine/engine.h`.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    /// Hides what is behind it.
    Solid = 1,
    /// Can be hidden, but hides nothing.
    SeeThrough = 2,
    /// Only drawn where something is in front of it.
    Hidden = 3,
}

/// The kinds of dots the graphics chip reads.
pub mod format {
    /// These two only say how solid each dot is, with 4 and with 8 bits.
    pub const I4: u8 = 0;
    pub const I8: u8 = 1;
    pub const RGB565: u8 = 4;
    pub const RGB5A3: u8 = 5;
}

/// What each corner of a model carries besides its place.
pub mod part {
    pub const NORMALS: u32 = 1;
    pub const COLORS: u32 = 2;
    pub const TEXTURE: u32 = 4;
    /// Places and colors are numbers in a table.
    pub const NUMBERED: u32 = 8;
    /// So are the ways the surface faces, in a shape that bends.
    pub const NUMBERED_NORMALS: u32 = 16;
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
/// Why a read from the disc waits. The same as DISC_ in `engine/engine.h`.
#[repr(i32)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Disc {
    #[default]
    Fine = 0,
    LidOpen = 1,
    Missing = 2,
    Wrong = 3,
    Unreadable = 4,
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
    pub color: u32,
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
    pub mip_levels: u8,
    /// Tenths of a level: how much later the smaller copies are used.
    pub lod_bias: i8,
    /// 0 to 2: how much work goes into surfaces that are seen from the side.
    pub anisotropy: u8,
    /// Takes the nearest smaller copy, and mixes no two.
    pub nearest_mipmap: u8,
    pub unused: u8,
}

unsafe impl Sync for Texture {}

impl Texture {
    pub const PLAIN: Texture = Texture {
        pixels: core::ptr::null(),
        width: 0,
        height: 0,
        format: format::RGB565,
        repeat: 0,
        smooth: 1,
        mip_levels: 1,
        lod_bias: 0,
        anisotropy: 0,
        nearest_mipmap: 0,
        unused: 0,
    };
}

/// A part of a model: everything in it has the same picture. This one stays in Rust, and the engine gets a `Surface` and what can be seen of the list.
#[derive(Debug)]
pub struct Part {
    pub list: *const u8,
    pub bytes: u32,
    pub texture: *const Texture,
    pub palette: *const u8,
    pub color: u32,
    pub kind: u32,
    /// How the list can be cut, or nothing for a list that is always drawn whole.
    pub pieces: &'static [Piece],
}

unsafe impl Sync for Part {}

/// Faces that lie together and face about the same way, in the model's own units. `crates/porpoise-build/src/pieces.rs` explains the numbers.
#[derive(Debug)]
pub struct Piece {
    pub start: u32,
    pub bytes: u32,
    pub corners: u32,
    pub triangles: u32,
    pub axis: [f32; 3],
    pub near: f32,
    pub lean: f32,
    pub middle: [f32; 3],
    pub radius: f32,
}

/// `Part` in `engine/engine.h`.
#[repr(C)]
pub struct Surface {
    pub texture: *const Texture,
    pub places: *const u8,
    pub normals: *const u8,
    pub palette: *const u8,
    pub color: u32,
    pub kind: u32,
}

/// Some of a list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Run {
    pub list: *const u8,
    pub bytes: u32,
}

/// How a model looks this time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Look {
    pub tint: u32,
    pub highlight: u32,
    pub environment: *const Texture,
    pub dull: *const Texture,
    pub reflection: u32,
    pub blend: Blend,
    pub depth: Depth,
}

pub const MOST_LAMPS: usize = 3;

/// The place is already seen from the camera.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lamp {
    pub place: [f32; 3],
    pub color: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Pad {
    pub connected: i32,
    pub held: i32,
    /// Went down since the last picture, also when it is up again by now.
    pub pressed: i32,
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
