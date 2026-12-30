//! Write text on the screen, choose a font, and measure text. The build draws the characters into a texture, so text takes no memory while the game runs.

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

/// The characters from `À` to `ÿ` without their accents.
const WITHOUT_MARKS: &[u8; 64] = b"AAAAAAACEEEEIIIIDNOOOOOxOUUUUYPsaaaaaaaceeeeiiiidnooooo/ouuuuypy";
// `Letter::step` counts in 64ths of a pixel
const STEPS: f32 = 64.0;

/// One character of a font.
#[derive(Clone, Copy)]
pub struct Letter {
    /// The left, top, right and bottom on the texture, where 32768 is the full width or height.
    pub part: [u16; 4],
    /// The width and height, in pixels.
    pub size: (u8, u8),
    /// The distance from the left and the top of the line, in pixels.
    pub offset: (i8, i8),
    /// The distance to the next character, in 64ths of a pixel.
    pub step: u16,
}

/// A font at one size, such as `SMALL`. `letters` has its characters in the order of Unicode, from the space to at least `~`. The fonts `TINY` and `SMALL` go to `ÿ`.
pub struct Font {
    /// The texture with the characters.
    pub texture: &'static sys::Texture,
    /// The height of a line, in pixels.
    pub height: u8,
    /// The characters, starting with the space.
    pub letters: &'static [Letter],
}

include!(concat!(env!("OUT_DIR"), "/fonts.rs"));

impl Font {
    #[inline]
    /// Returns a character of the font. For a missing one, returns the character without its accent, or a question mark.
    pub fn letter(&self, c: char) -> &Letter {
        self.letters.get((c as usize).wrapping_sub(' ' as usize)).unwrap_or_else(|| self.stand_in(c))
    }
    /// Returns the character to use for one that the font does not have.
    #[cold]
    fn stand_in(&self, c: char) -> &Letter {
        let plain = (c as usize).checked_sub('À' as usize).and_then(|at| WITHOUT_MARKS.get(at)).unwrap_or(&b'?');
        &self.letters[(*plain - b' ') as usize]
    }
    /// Returns the width of a text in pixels, such as `BIG.width(format_args!("{score}"))`. If the text has several lines, returns the width of the longest.
    pub fn width(&self, words: Arguments) -> f32 {
        let mut ruler = Ruler { font: self, width: 0, widest: 0 };
        let _ = ruler.write_fmt(words);
        ruler.width.max(ruler.widest) as f32 / STEPS
    }
    /// Splits a text into lines that are at most `width` pixels wide.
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
    /// Returns how many bytes fit on one line. These are whole words, or a part of one that is wider than the line.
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
    /// Shortens a text to a width in pixels. If it is too long, the result ends in three dots.
    pub fn truncate(&self, words: &str, width: impl Number) -> String {
        let (words, dots) = self.fit(words, width.float());
        String::from(words) + dots
    }
    /// Returns the part of a text that fits, and the dots that follow it. Unlike `truncate`, needs no memory.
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
    /// Writes a text with this font. `x` and `y` are the top left, in pixels. Returns the `x` after the last character.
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

/// The color and the font that the current scene chose.
#[derive(Default)]
pub struct Pen {
    pub color: Option<Color>,
    pub font: Option<&'static Font>,
}

/// Sets the color of the text that follows, until the end of `draw`. The default is `OFF_WHITE`.
pub fn text_color(color: Color) {
    state().pen.color = Some(color);
}

/// Sets the font of the text that follows, until the end of `draw`, such as `font(&TINY)`. The default is `SMALL`.
pub fn font(font: &'static Font) {
    state().pen.font = Some(font);
}

/// Returns the font that `font` chose, or `SMALL`.
#[doc(hidden)]
pub fn chosen_font() -> &'static Font {
    state().pen.font.unwrap_or(&SMALL)
}

/// Shortens a text to a width in pixels. If it is too long, the result ends in three dots: `text!(40, 30, "{}", truncate(&name, 300))`. Uses the font that `font` chose.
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
                // Characters are sharpest on whole pixels.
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

/// Writes a line of text. `side` is the part of its width that is left of `x`: 0, 0.5 or 1.
#[doc(hidden)]
pub fn write(x: impl Number, y: impl Number, side: f32, font: &'static Font, usual: Color, words: Arguments) {
    sys::note_words(words);
    let start = if side == 0.0 { x.float() } else { (x.float() - font.width(words) * side) as i32 as f32 };
    let color = state().pen.color.unwrap_or(usual);
    let _ = Line { font, start, at: vec2(start, y), color }.write_fmt(words);
}

/// Writes a text on as many lines as it needs, none wider than `width` pixels. Returns the `y` below the last line.
pub fn paragraph(x: impl Number, y: impl Number, width: impl Number, words: &str) -> f32 {
    let mut y = y.float();
    let font = chosen_font();
    for line in font.lines(words, width.float()) {
        write(x, y, 0.0, font, OFF_WHITE, format_args!("{line}"));
        y += font.height as f32;
    }
    y
}

/// Writes a line to the log on your computer. Takes a format and values, as `println!` does.
#[macro_export]
macro_rules! log {
    ($($words:tt)+) => { $crate::sys::say(&$crate::prelude::format!($($words)+)) };
}

/// Writes text that starts at a position: `text!(40, 30, "Stars {}", self.score)`. `y` is the top of the line, in pixels.
#[macro_export]
macro_rules! text {
    ($x:expr, $y:expr, $($words:tt)+) => { $crate::small_words!($x, $y, 0.0, $($words)+) };
}
/// Writes text that ends at a position: `right!(600, 30, "{}", self.score)`.
#[macro_export]
macro_rules! right {
    ($x:expr, $y:expr, $($words:tt)+) => { $crate::small_words!($x, $y, 1.0, $($words)+) };
}
/// Writes text in the middle of the screen. The first value is `y`: `center!(240, "Press Start")`.
#[macro_export]
macro_rules! center {
    ($y:expr, $($words:tt)+) => { $crate::small_words!($crate::shapes::page_width() / 2.0, $y, 0.5, $($words)+) };
}
/// Writes text with its middle at a position, such as the label of a button: `center_at!(320, 200, "Play")`.
#[macro_export]
macro_rules! center_at {
    ($x:expr, $y:expr, $($words:tt)+) => { $crate::small_words!($x, $y, 0.5, $($words)+) };
}
/// Writes large text in the middle of the screen, in the accent color. The first value is `y`: `title!(80, "Moon Lander")`.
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
