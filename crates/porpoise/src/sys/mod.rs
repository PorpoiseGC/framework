//! The border with the hardware. On the console, these functions call the C code in `engine/`. On the Mac, they are a simulated console for tests.
#[cfg(target_os = "none")]
mod console;
#[cfg(target_os = "none")]
pub use console::*;
#[cfg(not(target_os = "none"))]
mod pretend;
#[cfg(not(target_os = "none"))]
pub use pretend::*;
pub mod gx;
#[cfg(watched)]
mod watched;
#[cfg(watched)]
pub use watched::*;

use crate::sound::Sound;

/// Work for a thread in the background.
pub type Work = alloc::boxed::Box<dyn FnOnce() + Send>;

/// How an image or a model mixes with what is behind it.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    Normal = 0,
    Glow = 1,
    Solid = 2,
}

/// How a model uses the depth buffer. The values match DEPTH_ in `engine/engine.h`.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    /// Opaque: hides what is behind it.
    Solid = 1,
    /// Transparent: tests the depth and does not write it.
    SeeThrough = 2,
    /// Drawn only where something is in front of it.
    Hidden = 3,
}

/// The texture formats of the graphics chip that Porpoise uses.
pub mod format {
    /// Only the alpha of each pixel, with 4 bits.
    pub const I4: u8 = 0;
    /// Only the alpha of each pixel, with 8 bits.
    pub const I8: u8 = 1;
    pub const RGB565: u8 = 4;
    pub const RGB5A3: u8 = 5;
}

/// What each vertex of a model has besides its position.
pub mod part {
    pub const NORMALS: u32 = 1;
    pub const COLORS: u32 = 2;
    pub const TEXTURE: u32 = 4;
    /// Positions and colors are indices into a table.
    pub const NUMBERED: u32 = 8;
    /// Normals are indices into a table too, in a model that morphs.
    pub const NUMBERED_NORMALS: u32 = 16;
}

/// What the mixer needs to start a sound.
pub struct Start {
    pub voice: i32,
    pub sound: Sound,
    pub mix: Mix,
    /// Milliseconds.
    pub wait: u32,
    pub repeats: bool,
}

/// The settings of one voice, in the units of `engine/engine.h`.
#[derive(Clone, Copy, Debug)]
pub struct Mix {
    /// Left and right. 32768 is the volume of the file. A negative volume inverts the phase, which a surround receiver plays from behind.
    pub volume: (i32, i32),
    /// The volume in the echo. 32768 is the volume of the file.
    pub echo: i32,
    /// The playback rate. 65536 is 48,000 samples a second.
    pub pitch: u32,
    /// The cutoff frequency in Hz, or 0 for no filter.
    pub low_pass: i32,
    /// The time that the sound chip needs for one block, in steps of its program.
    pub cost: u32,
}

/// A job for `engine/files.c`.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileWork {
    Read = 0,
    List = 1,
    Write = 2,
    ReadPart = 3,
}
/// Why a read from the disc waits. The values match DISC_ in `engine/engine.h`.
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

/// A job for `engine/cards.c`.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardWork {
    List = 0,
    Copy = 1,
    Delete = 2,
}

/// Whether the console has a network. The values match those in `engine/net.c`.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Network {
    Looking = 0,
    Ready = 1,
    Missing = 2,
}

/// A vertex of a flat shape. The layout matches `Corner` in `engine/engine.h`: exactly 12 bytes.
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
    /// The mipmap LOD bias, in tenths of a level. A higher value uses the smaller mipmaps later.
    pub lod_bias: i8,
    /// Anisotropic filtering, from 0 (off) to 2.
    pub anisotropy: u8,
    /// 1 uses the nearest mipmap and does not blend two.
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

/// A part of a model with one texture. The engine gets a `Surface` instead, and only the pieces of the list that can be seen.
#[derive(Debug)]
pub struct Part {
    pub list: *const u8,
    pub bytes: u32,
    pub texture: *const Texture,
    pub palette: *const u8,
    pub color: u32,
    pub kind: u32,
    /// The pieces of the list. A list with only one is always drawn whole.
    pub pieces: &'static [Piece],
}

unsafe impl Sync for Part {}

/// Triangles that are close together and face about the same way, in the units of the model. `crates/porpoise-build/src/pieces.rs` explains the numbers.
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

/// The surface of a part. The layout matches `Part` in `engine/engine.h`.
#[repr(C)]
pub struct Surface {
    pub texture: *const Texture,
    pub places: *const u8,
    pub normals: *const u8,
    pub palette: *const u8,
    pub color: u32,
    pub kind: u32,
}

/// A range of a display list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Run {
    pub list: *const u8,
    pub bytes: u32,
}

/// The settings for one drawing of a model.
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

/// A point light. The position is in camera space.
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
    /// The buttons that went down since the last frame, even if they are up again.
    pub pressed: i32,
    pub x: i8,
    pub y: i8,
    pub cx: i8,
    pub cy: i8,
    pub l: u8,
    pub r: u8,
}

pub use crate::performance::FrameTimes;

/// Data at an address that is a multiple of 32, as the graphics chip needs it.
#[repr(C, align(32))]
pub struct Aligned<T: ?Sized>(pub T);
