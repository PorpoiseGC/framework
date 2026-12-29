//! Words. The letters were made on the Mac, so a line costs four corners a letter and no memory.

use super::{
    color::{Color, OFF_WHITE},
    image::{Image, upright},
    queue::push_quad,
};
use crate::{
    math::{Number, Vec2, vec2},
    state::state,
    sys::{self, Blend},
};

use alloc::string::String;
use core::fmt::{self, Arguments, Write};

/// `À` to `ÿ`.
const WITHOUT_MARKS: &[u8; 64] = b"AAAAAAACEEEEIIIIDNOOOOOxOUUUUYPsaaaaaaaceeeeiiiidnooooo/ouuuuypy";
const STEPS: f32 = 64.0;

#[derive(Clone, Copy)]
pub struct Letter {
    pub part: [u16; 4],
    pub size: (u8, u8),
    pub offset: (i8, i8),
    /// To the next letter, in parts of 64 of a pixel.
    pub step: u16,
}

/// A font at one size. `letters` starts with the space and goes on in the order of Unicode, at least to `~`. Porpoise's own fonts go to `ÿ`.
pub struct Font {
    pub texture: &'static sys::Texture,
    pub height: u8,
    pub letters: &'static [Letter],
}

include!(concat!(env!("OUT_DIR"), "/fonts.rs"));

impl Font {
    #[inline]
    pub fn letter(&self, c: char) -> &Letter {
        self.letters.get((c as usize).wrapping_sub(' ' as usize)).unwrap_or_else(|| self.stand_in(c))
    }
    /// For a letter that the font does not have: the same without its mark, or a question mark.
    #[cold]
    fn stand_in(&self, c: char) -> &Letter {
        let plain = (c as usize).checked_sub('À' as usize).and_then(|at| WITHOUT_MARKS.get(at)).unwrap_or(&b'?');
        &self.letters[(*plain - b' ') as usize]
    }
    /// How wide these words would be: `BIG.width(format_args!("{score}"))`.
    pub fn width(&self, words: Arguments) -> f32 {
        let mut ruler = Ruler { font: self, width: 0, widest: 0 };
        let _ = ruler.write_fmt(words);
        ruler.width.max(ruler.widest) as f32 / STEPS
    }
    /// Cuts words into lines, none wider than `width`.
    pub fn lines<'a>(&'static self, words: &'a str, width: f32) -> impl Iterator<Item = &'a str> {
        let mut rest = words.trim_start();
        core::iter::from_fn(move || {
            if rest.is_empty() {
                return None;
            }
            let (line, after) = rest.split_at(self.fitting(rest, width));
            rest = after.trim_start();
            Some(line.trim_end())
        })
    }
    /// How much of this fits on one line: whole words, or a part of one that is wider than the line.
    fn fitting(&self, words: &str, width: f32) -> usize {
        let mut fits = 0;
        let mut wide = 0.0;
        for (at, letter) in words.char_indices() {
            if letter == '\n' {
                return at.max(1);
            }
            if letter == ' ' {
                fits = at;
            }
            wide += self.letter(letter).step as f32 / STEPS;
            if wide > width && letter != ' ' {
                return if fits > 0 { fits } else { at.max(letter.len_utf8()) };
            }
        }
        words.len()
    }
    /// Words that fit in this width. When they are too long, their end becomes dots.
    pub fn truncate(&self, words: &str, width: impl Number) -> String {
        let (words, dots) = self.fit(words, width.float());
        String::from(words) + dots
    }
    /// The same without asking for memory: what fits, and the dots that come after it.
    pub(crate) fn fit<'a>(&self, words: &'a str, width: f32) -> (&'a str, &'static str) {
        if self.width(format_args!("{words}")) <= width {
            return (words, "");
        }
        let mut left = width - self.width(format_args!("..."));
        let too_wide = |(_, letter): &(usize, char)| {
            left -= self.letter(*letter).step as f32 / STEPS;
            left < 0.0
        };
        let end = words.char_indices().find(too_wide).map_or(words.len(), |(at, _)| at);
        (words[..end].trim_end(), "...")
    }
    /// Writes with this font, from the top left. Returns where the next letter would go.
    pub fn write(&'static self, x: impl Number, y: impl Number, color: Color, words: &str) -> f32 {
        sys::note_words(format_args!("{words}"));
        let mut line = Line { font: self, start: x.float(), at: vec2(x, y), color };
        let _ = line.write_str(words);
        line.at.x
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

#[derive(Default)]
pub struct Pen {
    pub color: Option<Color>,
    pub font: Option<&'static Font>,
}

/// The color of the words that follow, until this scene has been drawn.
pub fn text_color(color: Color) {
    state().pen.color = Some(color);
}

/// The letters of the words that follow, until this scene has been drawn: `font(&TINY)`.
pub fn font(font: &'static Font) {
    state().pen.font = Some(font);
}

/// What `font` chose, or else the usual one.
#[doc(hidden)]
pub fn chosen_font() -> &'static Font {
    state().pen.font.unwrap_or(&SMALL)
}

/// Words that fit in this width. When they are too long, their end becomes dots: `text!(40, 30, "{}", truncate(&name, 300))`.
pub fn truncate(words: &str, width: impl Number) -> String {
    chosen_font().truncate(words, width)
}

struct Line {
    font: &'static Font,
    start: f32,
    at: Vec2,
    color: Color,
}

impl Write for Line {
    fn write_str(&mut self, words: &str) -> fmt::Result {
        for c in words.chars() {
            if c == '\n' {
                self.at.x = self.start;
                self.at.y += self.font.height as f32;
                continue;
            }
            let letter = self.font.letter(c);
            if letter.size.0 > 0 {
                // On whole pixels letters are sharpest.
                let start =
                    vec2((self.at.x + 0.5) as i32 + letter.offset.0 as i32, self.at.y as i32 + letter.offset.1 as i32);
                let corners = upright(start, start + vec2(letter.size.0, letter.size.1));
                push_quad(self.font.texture, Blend::Normal, corners, letter.part, self.color);
            }
            self.at.x += letter.step as f32 / STEPS;
        }
        Ok(())
    }
}

/// Writes words. `side` is where the line starts, counted in its own width: 0 at the left, 0.5 in the middle, 1 at the right.
#[doc(hidden)]
pub fn write(x: impl Number, y: impl Number, side: f32, font: &'static Font, usual: Color, words: Arguments) {
    sys::note_words(words);
    let start = if side == 0.0 { x.float() } else { (x.float() - font.width(words) * side) as i32 as f32 };
    let color = state().pen.color.unwrap_or(usual);
    let _ = Line { font, start, at: vec2(start, y), color }.write_fmt(words);
}

/// Words on as many lines as they need, none wider than `width`. Returns where the next thing can go below them.
pub fn paragraph(x: impl Number, y: impl Number, width: impl Number, words: &str) -> f32 {
    let mut y = y.float();
    let font = chosen_font();
    for line in font.lines(words, width.float()) {
        write(x, y, 0.0, font, OFF_WHITE, format_args!("{line}"));
        y += font.height as f32;
    }
    y
}

/// A line in the log on the Mac.
#[macro_export]
macro_rules! log {
    ($($words:tt)+) => { $crate::sys::say(&$crate::prelude::format!($($words)+)) };
}

/// Words that start at a place: `text!(40, 30, "Stars {}", self.score)`.
#[macro_export]
macro_rules! text {
    ($x:expr, $y:expr, $($words:tt)+) => { $crate::small_words!($x, $y, 0.0, $($words)+) };
}
/// Words that end at a place.
#[macro_export]
macro_rules! right {
    ($x:expr, $y:expr, $($words:tt)+) => { $crate::small_words!($x, $y, 1.0, $($words)+) };
}
/// Words in the middle of the screen.
#[macro_export]
macro_rules! center {
    ($y:expr, $($words:tt)+) => { $crate::small_words!($crate::shapes::page_width() / 2.0, $y, 0.5, $($words)+) };
}
/// Words with their middle at a place, such as a button's.
#[macro_export]
macro_rules! center_at {
    ($x:expr, $y:expr, $($words:tt)+) => { $crate::small_words!($x, $y, 0.5, $($words)+) };
}
/// Large words in the middle of the screen.
#[macro_export]
macro_rules! title {
    ($y:expr, $($words:tt)+) => {
        $crate::text::write($crate::shapes::page_width() / 2.0, $y, 0.5, &$crate::text::BIG, $crate::prelude::ACCENT, ::core::format_args!($($words)+))
    };
}
#[doc(hidden)]
#[macro_export]
macro_rules! small_words {
    ($x:expr, $y:expr, $side:expr, $($words:tt)+) => {
        $crate::text::write($x, $y, $side, $crate::text::chosen_font(), $crate::prelude::OFF_WHITE, ::core::format_args!($($words)+))
    };
}
