//! Words. The letters were made on the Mac, so a line costs four corners a letter and no memory.
use crate::{
    colour::*,
    draw::{Image, quad},
    math::{Number, point},
    state::kit,
    sys,
};
use core::fmt::{self, Arguments, Write};

#[derive(Clone, Copy)]
pub struct Letter {
    pub part: [u16; 4],
    pub size: (u8, u8),
    pub offset: (i8, i8),
    pub step: u8,
}
/// A font at one size. `letters` starts with the space and goes on to `~`.
pub struct Font {
    pub texture: &'static sys::Texture,
    pub height: u8,
    pub letters: &'static [Letter],
}

include!(concat!(env!("OUT_DIR"), "/fonts.rs"));

impl Font {
    #[inline]
    fn letter(&self, c: char) -> &Letter {
        self.letters.get((c as usize).wrapping_sub(32)).unwrap_or(&self.letters['?' as usize - 32])
    }
    pub fn width(&self, words: Arguments) -> f32 {
        let mut ruler = Ruler { font: self, width: 0, widest: 0 };
        let _ = ruler.write_fmt(words);
        ruler.width.max(ruler.widest) as f32
    }
}
struct Ruler<'a> {
    font: &'a Font,
    width: i32,
    widest: i32,
}
impl Write for Ruler<'_> {
    fn write_str(&mut self, words: &str) -> fmt::Result {
        for c in words.chars() {
            if c == '\n' {
                self.widest = self.widest.max(self.width);
                self.width = 0;
            } else {
                self.width += self.font.letter(c).step as i32;
            }
        }
        Ok(())
    }
}

pub struct Pen {
    pub colour: Option<Colour>,
}
impl Default for Pen {
    fn default() -> Pen {
        Pen { colour: None }
    }
}
/// The colour of the words that follow, until this scene has been drawn.
pub fn ink(colour: Colour) {
    kit().pen.colour = Some(colour);
}

struct Line {
    font: &'static Font,
    start: f32,
    x: f32,
    y: f32,
    colour: u32,
}
impl Write for Line {
    fn write_str(&mut self, words: &str) -> fmt::Result {
        for c in words.chars() {
            if c == '\n' {
                self.x = self.start;
                self.y += self.font.height as f32;
                continue;
            }
            let letter = self.font.letter(c);
            if letter.size.0 > 0 {
                let (x, y) = (self.x + letter.offset.0 as f32, self.y + letter.offset.1 as f32);
                let (right, bottom) = (x + letter.size.0 as f32, y + letter.size.1 as f32);
                quad(
                    self.font.texture,
                    0,
                    [point(x, y), point(right, y), point(right, bottom), point(x, bottom)],
                    letter.part,
                    self.colour,
                );
            }
            self.x += letter.step as f32;
        }
        Ok(())
    }
}

/// Where a line starts, counted in its own width: 0 at the left, 0.5 in the middle, 1 at the right.
#[doc(hidden)]
pub fn write(x: impl Number, y: impl Number, side: f32, font: &'static Font, usual: Colour, words: Arguments) {
    #[cfg(not(target_os = "none"))]
    sys::note_words(words);
    let x = if side == 0.0 { x.float() } else { (x.float() - font.width(words) * side) as i32 as f32 };
    let _ = Line { font, start: x, x, y: y.float(), colour: kit().pen.colour.unwrap_or(usual).0 }.write_fmt(words);
}
/// Words that start at a place: `text!(40, 30, "Stars {}", self.score)`.
#[macro_export]
macro_rules! text { ($x:expr, $y:expr, $($words:tt)+) => { $crate::text::write($x, $y, 0.0, &$crate::text::SMALL, $crate::prelude::WHITE, ::core::format_args!($($words)+)) } }
/// Words that end at a place.
#[macro_export]
macro_rules! right { ($x:expr, $y:expr, $($words:tt)+) => { $crate::text::write($x, $y, 1.0, &$crate::text::SMALL, $crate::prelude::WHITE, ::core::format_args!($($words)+)) } }
/// Words in the middle of the screen.
#[macro_export]
macro_rules! center { ($y:expr, $($words:tt)+) => { $crate::text::write(320, $y, 0.5, &$crate::text::SMALL, $crate::prelude::WHITE, ::core::format_args!($($words)+)) } }
/// Large words in the middle of the screen.
#[macro_export]
macro_rules! title { ($y:expr, $($words:tt)+) => { $crate::text::write(320, $y, 0.5, &$crate::text::BIG, $crate::prelude::GOLD, ::core::format_args!($($words)+)) } }
/// A line in the log on the Mac.
#[macro_export]
macro_rules! log { ($($words:tt)+) => { $crate::sys::say(&$crate::prelude::format!($($words)+)) } }
