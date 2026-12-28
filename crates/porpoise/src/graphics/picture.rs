//! Pictures made while the game runs: read from a file, or painted dot by dot.

use super::{
    Drawable,
    colour::Colour,
    image::{Image, Sprite},
    queue::{flush, forget},
};
use crate::{
    math::{Number, Point},
    sys::{self, format},
};

use alloc::{boxed::Box, vec::Vec};

/// A picture of its own. It can be painted, and drawn like one from `assets`.
pub struct Picture {
    texture: Box<sys::Texture>,
    dots: Vec<Block>,
    size: (u16, u16),
    changed: core::cell::Cell<bool>,
}

#[repr(C, align(32))]
#[derive(Clone, Copy)]
struct Block([u16; 16]); // 4 by 4 dots, as the chip reads them

impl Picture {
    /// Clear all over. The sides are rounded up to a multiple of 4.
    pub fn new(width: u16, height: u16) -> Picture {
        let (across, down) = (width.div_ceil(4), height.div_ceil(4));
        let dots = alloc::vec![Block([0; 16]); across as usize * down as usize];
        Picture {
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
    /// From bytes that a tool already put in the chip's order: RGB565, in blocks of 4 by 4.
    pub fn from_blocks(width: u16, height: u16, bytes: &[u8]) -> Option<Picture> {
        let mut new = Picture::new(width, height);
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
    /// Keeps the dots sharp when it is drawn larger.
    pub fn sharp(mut self) -> Picture {
        self.texture.smooth = 0;
        self
    }
    /// How wide it is, in dots.
    pub fn width(&self) -> u16 {
        self.size.0
    }
    /// How high it is, in dots.
    pub fn height(&self) -> u16 {
        self.size.1
    }
    /// Paints one dot. Outside the picture nothing happens.
    #[inline]
    pub fn set(&mut self, x: impl Number, y: impl Number, colour: Colour) {
        self.set_dot(x.float() as i32, y.float() as i32, dot(colour));
    }
    #[inline]
    fn set_dot(&mut self, x: i32, y: i32, dot: u16) {
        let (width, height) = (self.texture.width as i32, self.texture.height as i32);
        if x >= 0 && y >= 0 && x < width && y < height {
            self.dots[(y / 4 * (width / 4) + x / 4) as usize].0[(y % 4 * 4 + x % 4) as usize] = dot;
            self.changed.set(true);
        }
    }
    /// Paints all of it in one colour.
    pub fn fill(&mut self, colour: Colour) {
        let dot = dot(colour);
        self.dots.fill(Block([dot; 16]));
        self.changed.set(true);
    }
    /// Paints many dots with a question for each: `picture.paint(|x, y| if on(x, y) { WHITE } else { BLACK })`.
    pub fn paint(&mut self, mut colour: impl FnMut(i32, i32) -> Colour) {
        for y in 0..self.size.1 as i32 {
            for x in 0..self.size.0 as i32 {
                self.set_dot(x, y, dot(colour(x, y)));
            }
        }
    }
    /// To draw it larger, turned or tinted: `draw(self.screen.image().scale(8), at)`.
    pub fn image(&self) -> Image {
        if self.changed.replace(false) {
            flush();
            sys::wait_graphics();
            sys::flush_memory(self.dots.as_ptr() as *const u8, self.dots.len() * 32);
        }
        let part = |n: u16, all: u16| (n as u32 * 32768 / all as u32) as u16;
        // The picture lives in a box that never moves, and dropping it waits for the chip.
        Image {
            texture: unsafe { &*(&*self.texture as *const sys::Texture) },
            size: self.size,
            part: [0, 0, part(self.size.0, self.texture.width), part(self.size.1, self.texture.height)],
        }
    }
}

/// 5 bits for each colour when it is solid; 4 for each and 3 for how solid it is otherwise.
fn dot(colour: Colour) -> u16 {
    let [r, g, b, a] = colour.0.to_be_bytes().map(|v| v as u16);
    if a >= 0xE0 {
        0x8000 | (r >> 3) << 10 | (g >> 3) << 5 | b >> 3
    } else {
        (a >> 5) << 12 | (r >> 4) << 8 | (g >> 4) << 4 | b >> 4
    }
}

impl Drop for Picture {
    fn drop(&mut self) {
        forget(&*self.texture);
        sys::wait_graphics();
    }
}

impl Drawable for &Picture {
    type At = Point;
    fn draw_at(self, at: Point) {
        Sprite::from(self.image()).draw_at(at)
    }
}
