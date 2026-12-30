//! Paint an image pixel by pixel while the game runs.

use super::{
    Drawable,
    color::Color,
    image::{Image, Sprite},
    queue::{flush, forget},
};
use crate::{
    math::{Number, Vec2},
    sys::{self, format},
};

use alloc::{boxed::Box, vec::Vec};

/// An image that your code paints. Draw it as you draw one from `assets`: `draw(&self.map, vec2(320, 240))`.
pub struct Canvas {
    texture: Box<sys::Texture>,
    dots: Vec<Block>,
    size: (u16, u16),
    changed: core::cell::Cell<bool>,
}

#[repr(C, align(32))]
#[derive(Clone, Copy)]
struct Block([u16; 16]); // 4 by 4 pixels, in the order of the graphics chip

impl Canvas {
    /// Returns a transparent canvas. In memory, both sides are rounded up to a multiple of 4. The largest side is 1024.
    pub fn new(width: u16, height: u16) -> Canvas {
        let (across, down) = (width.div_ceil(4), height.div_ceil(4));
        let dots = alloc::vec![Block([0; 16]); across as usize * down as usize];
        Canvas {
            texture: Box::new(sys::Texture {
                pixels: dots.as_ptr() as *const u8,
                width: across * 4,
                height: down * 4,
                format: format::RGB5A3,
                ..sys::Texture::PLAIN
            }),
            dots,
            size: (width, height),
            changed: core::cell::Cell::new(true),
        }
    }
    /// Returns a canvas from bytes that are already in the order of the graphics chip. That is RGB565 in tiles of 4 by 4 pixels, high byte first. Returns `None` if there are too few bytes. Do not paint on it.
    pub fn from_blocks(width: u16, height: u16, bytes: &[u8]) -> Option<Canvas> {
        let mut new = Canvas::new(width, height);
        if bytes.len() < new.dots.len() * 32 {
            return None;
        }
        for (block, from) in new.dots.iter_mut().zip(bytes.chunks_exact(32)) {
            for (dot, two) in block.0.iter_mut().zip(from.chunks_exact(2)) {
                *dot = u16::from_be_bytes([two[0], two[1]]);
            }
        }
        new.texture.format = format::RGB565;
        Some(new)
    }
    /// Keeps hard edges between the pixels when you draw the canvas larger.
    pub fn sharp(mut self) -> Canvas {
        self.texture.smooth = 0;
        self
    }
    /// Returns the width in pixels.
    pub fn width(&self) -> u16 {
        self.size.0
    }
    /// Returns the height in pixels.
    pub fn height(&self) -> u16 {
        self.size.1
    }
    /// Paints one pixel. Outside the canvas, it does nothing.
    #[inline]
    pub fn set(&mut self, x: impl Number, y: impl Number, color: Color) {
        self.set_dot(x.float() as i32, y.float() as i32, dot(color));
    }
    #[inline]
    fn set_dot(&mut self, x: i32, y: i32, dot: u16) {
        let (width, height) = (self.texture.width as i32, self.texture.height as i32);
        if x >= 0 && y >= 0 && x < width && y < height {
            self.dots[(y / 4 * (width / 4) + x / 4) as usize].0[(y % 4 * 4 + x % 4) as usize] = dot;
            self.changed.set(true);
        }
    }
    /// Paints the whole canvas in one color.
    pub fn fill(&mut self, color: Color) {
        let dot = dot(color);
        self.dots.fill(Block([dot; 16]));
        self.changed.set(true);
    }
    /// Paints every pixel with the color that a function returns for its position. An example: `map.paint(|x, y| if wall(x, y) { OFF_WHITE } else { BLACK })`.
    pub fn paint(&mut self, mut color: impl FnMut(i32, i32) -> Color) {
        for y in 0..self.size.1 as i32 {
            for x in 0..self.size.0 as i32 {
                self.set_dot(x, y, dot(color(x, y)));
            }
        }
    }
    /// Returns the canvas as an image, to scale, rotate or tint it: `draw(self.map.image().scale(8.0), at)`. After a change, waits until the graphics chip has finished.
    pub fn image(&self) -> Image {
        if self.changed.replace(false) {
            flush();
            sys::wait_graphics();
            sys::flush_memory(self.dots.as_ptr() as *const u8, self.dots.len() * 32);
        }
        let part = |n: u16, all: u16| (n as u32 * 32768 / all as u32) as u16;
        // SAFETY: the texture is in a box that never moves, and dropping the canvas waits for the graphics chip.
        Image {
            texture: unsafe { &*(&*self.texture as *const sys::Texture) },
            size: self.size,
            part: [0, 0, part(self.size.0, self.texture.width), part(self.size.1, self.texture.height)],
        }
    }
}

/// Returns a pixel as the graphics chip reads it. That is 5 bits for each color if it is opaque, or else 4 bits for each and 3 for the opacity.
fn dot(color: Color) -> u16 {
    let [r, g, b, a] = color.0.to_be_bytes().map(|v| v as u16);
    if a >= 0xE0 {
        0x8000 | (r >> 3) << 10 | (g >> 3) << 5 | b >> 3
    } else {
        (a >> 5) << 12 | (r >> 4) << 8 | (g >> 4) << 4 | b >> 4
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        forget(&*self.texture);
        sys::wait_graphics();
    }
}

impl Drawable for &Canvas {
    type At = Vec2;
    fn draw_at(self, at: Vec2) {
        Sprite::from(self.image()).draw_at(at)
    }
}
