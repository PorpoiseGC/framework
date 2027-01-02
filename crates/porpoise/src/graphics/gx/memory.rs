//! Memory that the graphics chip reads: arrays, textures and display lists.
use super::names::*;
use crate::{
    queue::flush,
    sys::{self, gx::*},
};
use alloc::{boxed::Box, vec};
use core::{
    ops::{Deref, DerefMut},
    ptr::NonNull,
};

/// Numbers that the graphics chip can read as they are.
///
/// # Safety
/// Any bytes must be a valid value of the type.
pub unsafe trait Plain: Copy + 'static {}
unsafe impl Plain for u8 {}
unsafe impl Plain for i8 {}
unsafe impl Plain for u16 {}
unsafe impl Plain for i16 {}
unsafe impl Plain for u32 {}
unsafe impl Plain for f32 {}
unsafe impl<T: Plain, const N: usize> Plain for [T; N] {}

#[repr(C, align(32))]
#[derive(Clone, Copy)]
struct Line([u8; 32]);

/// A list of numbers for the graphics chip, such as positions, colors or the pixels of a texture. It starts with zeros.
///
/// Use it like a slice. After a change, call [`flush`](Buffer::flush), or the chip reads old values. Work in the background cannot have a buffer: let it return a `Vec`, and copy that.
pub struct Buffer<T: Plain> {
    lines: Box<[Line]>,
    length: usize,
    kind: core::marker::PhantomData<*mut T>, // so that no other thread can have one, because `flush` and `drop` talk to the chip
}

impl<T: Plain> Buffer<T> {
    /// Returns a buffer with `length` zeros.
    ///
    /// # Panics
    /// Panics if there is not enough memory.
    pub fn new(length: usize) -> Buffer<T> {
        let lines = (length * size_of::<T>()).div_ceil(size_of::<Line>());
        let buffer =
            Buffer { lines: vec![Line([0; 32]); lines].into_boxed_slice(), length, kind: core::marker::PhantomData };
        buffer.flush();
        buffer
    }
    /// Returns a buffer with a copy of these values.
    pub fn of(values: &[T]) -> Buffer<T> {
        let mut buffer = Buffer::new(values.len());
        buffer.copy_from_slice(values);
        buffer.flush();
        buffer
    }
    fn bytes(&self) -> u32 {
        size_of_val::<[Line]>(&self.lines) as u32
    }
    /// Writes the values from the processor's cache to memory, and waits until they are there. Then tells the chip to forget the old ones.
    pub fn flush(&self) {
        unsafe {
            DCStoreRange(self.lines.as_ptr() as *mut _, self.bytes());
            GX_InvVtxCache();
        }
    }
    /// Writes only a part of the values to memory.
    ///
    /// # Panics
    /// Panics if the range is not inside the buffer.
    pub fn flush_range(&self, range: core::ops::Range<usize>) {
        let part = &self[range];
        unsafe {
            DCStoreRange(part.as_ptr() as *mut _, size_of_val(part) as u32);
            GX_InvVtxCache();
        }
    }
    /// Forgets what the processor's cache has. Call it before reading what the graphics chip wrote here, after [`wait`](super::wait).
    pub fn reload(&mut self) {
        unsafe { DCInvalidateRange(self.lines.as_mut_ptr() as *mut _, self.bytes()) }
    }
}

impl<T: Plain> Deref for Buffer<T> {
    type Target = [T];
    #[inline(always)]
    fn deref(&self) -> &[T] {
        unsafe { core::slice::from_raw_parts(self.lines.as_ptr() as *const T, self.length) }
    }
}
impl<T: Plain> DerefMut for Buffer<T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut [T] {
        unsafe { core::slice::from_raw_parts_mut(self.lines.as_mut_ptr() as *mut T, self.length) }
    }
}
/// The chip may still draw with it, so the memory is freed only after that.
impl<T: Plain> Drop for Buffer<T> {
    fn drop(&mut self) {
        flush();
        sys::wait_graphics();
    }
}

#[repr(C, align(32))]
#[derive(Clone, Copy)]
struct TextureWords([u32; 8]);

/// A texture that your game made, or that the graphics chip copied from the screen.
///
/// [`Texture::from`] takes an [`Image`](crate::image::Image) from the assets.
pub struct Texture {
    words: TextureWords,
    format: TextureFormat,
    size: (u16, u16),
    pixels: NonNull<u8>,
    _own: Option<Buffer<u8>>,
}

impl Texture {
    /// Returns a black texture of this size, with memory of its own. With `mip_levels` above 1, the memory also holds the smaller copies, one after the other.
    pub fn new(width: u16, height: u16, format: TextureFormat, wrap: Wrap, mip_levels: u8) -> Texture {
        let last = mip_levels.max(1) - 1;
        let bytes = texture_bytes(width, height, format, mip_levels);
        let mut own = Buffer::new(bytes);
        let pixels = own.as_mut_ptr();
        let mut texture = unsafe { Texture::from_raw(pixels, width, height, format, wrap, mip_levels) };
        texture._own = Some(own);
        if last > 0 {
            texture.filter(Filter::LinearMipLinear, Filter::Linear, 0.0, 0);
        }
        texture
    }
    /// Returns a texture that shows pixels which something else owns.
    ///
    /// # Safety
    /// `pixels` must start at a multiple of 32, hold all pixels of the texture, and stay there for as long as the chip may draw with it.
    pub unsafe fn from_raw(
        pixels: *const u8, width: u16, height: u16, format: TextureFormat, wrap: Wrap, mip_levels: u8,
    ) -> Texture {
        assert!((pixels as usize).is_multiple_of(32), "the pixels of a texture must start at a multiple of 32");
        let mut words = TextureWords([0; 8]);
        let mipmap = (mip_levels > 1) as u8;
        unsafe {
            GX_InitTexObj(
                words.0.as_mut_ptr() as *mut _,
                pixels as *mut _,
                width,
                height,
                format as u8,
                wrap as u8,
                wrap as u8,
                mipmap,
            )
        };
        let mut texture = Texture {
            words,
            format,
            size: (width, height),
            pixels: NonNull::new(pixels as *mut u8).expect("pixels"),
            _own: None,
        };
        texture.lod(Filter::Linear, Filter::Linear, mip_levels.max(1) - 1, 0.0, 0, false);
        texture
    }
    /// Sets how the texture is read when it is smaller and larger on the screen. A lower `bias` keeps the sharper mipmaps for longer. `anisotropy` is 0, 1 or 2, and costs time.
    pub fn filter(&mut self, smaller: Filter, larger: Filter, bias: f32, anisotropy: u8) {
        self.lod(smaller, larger, 10, bias, anisotropy, anisotropy > 0);
    }
    /// Sets the filters, the last mipmap that is used, and the bias of the mipmap.
    ///
    /// With `edge`, a pixel finds its mipmap by its edges, and not by its middle.
    pub fn lod(&mut self, smaller: Filter, larger: Filter, last: u8, bias: f32, anisotropy: u8, edge: bool) {
        unsafe {
            GX_InitTexObjLOD(
                self.words.0.as_mut_ptr() as *mut _,
                smaller as u8,
                larger as u8,
                0.0,
                last as f32,
                bias,
                0,
                edge as u8,
                anisotropy,
            )
        };
    }
    /// Returns the width and height in pixels.
    pub fn size(&self) -> (u16, u16) {
        self.size
    }
    /// Returns the pixels, in the order that the chip reads them: in small tiles. Call [`flush`](Texture::flush) after a change. Returns an empty slice when something else owns the pixels.
    pub fn pixels_mut(&mut self) -> &mut [u8] {
        self._own.as_deref_mut().unwrap_or_default()
    }
    /// Writes the pixels to memory, and tells the chip to forget the old ones.
    pub fn flush(&self) {
        if let Some(own) = &self._own {
            own.flush();
        }
        unsafe { GX_InvalidateTexAll() }
    }
    pub(super) fn raw(&self) -> *const core::ffi::c_void {
        self.words.0.as_ptr() as *const _
    }
    pub(super) fn target(&self) -> (*mut core::ffi::c_void, TextureFormat) {
        (self.pixels.as_ptr() as *mut _, self.format)
    }
}

impl core::convert::From<crate::image::Image> for Texture {
    fn from(image: crate::image::Image) -> Texture {
        let t = image.texture;
        let format = match t.format {
            sys::format::I4 => TextureFormat::I4,
            sys::format::I8 => TextureFormat::I8,
            sys::format::RGB565 => TextureFormat::Rgb565,
            _ => TextureFormat::Rgb5a3,
        };
        let wrap = if t.repeat != 0 { Wrap::Repeat } else { Wrap::Clamp };
        let mut texture = unsafe { Texture::from_raw(t.pixels, t.width, t.height, format, wrap, t.mip_levels) };
        if t.mip_levels > 1 {
            texture.lod(
                Filter::LinearMipLinear,
                Filter::Linear,
                t.mip_levels - 1,
                t.lod_bias as f32 * -0.1,
                t.anisotropy,
                t.anisotropy > 0,
            );
        }
        texture
    }
}

/// Returns how many bytes a texture with its mipmaps needs.
pub fn texture_bytes(width: u16, height: u16, format: TextureFormat, mip_levels: u8) -> usize {
    let (tile_width, tile_height, tile_bytes) = match format {
        TextureFormat::I4 | TextureFormat::Cmpr => (8, 8, 32),
        TextureFormat::I8 | TextureFormat::Ia4 => (8, 4, 32),
        TextureFormat::Rgba8 => (4, 4, 64),
        _ => (4, 4, 32),
    };
    (0..mip_levels.max(1))
        .map(|level| {
            let (w, h) = ((width >> level).max(1) as usize, (height >> level).max(1) as usize);
            w.div_ceil(tile_width) * h.div_ceil(tile_height) * tile_bytes
        })
        .sum()
}

/// Commands that were recorded once, and that the chip repeats by itself. Make one with [`Gx::record`](super::Gx::record).
pub struct DisplayList {
    pub(super) commands: Buffer<u8>,
    /// Whether the list sets the inputs of the vertices.
    pub(super) sets_inputs: bool,
}

impl DisplayList {
    /// Returns the size in bytes, a multiple of 32.
    pub fn bytes(&self) -> usize {
        self.commands.len()
    }
}
