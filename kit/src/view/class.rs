//! What the words in `class="…"` mean once they are in the program. `view!` reads them while the program is built, so the console never sees a word.
use crate::{
    colour::Colour,
    text::{Font, SMALL},
};

/// One word of `class="…"`.
#[derive(Clone, Copy)]
pub enum Class {
    Along(Along),
    Pad {
        side: Side,
        dots: f32,
    },
    Gap(f32),
    Width(Size),
    Height(Size),
    Grow {
        from_nothing: bool,
    },
    Items(Place),
    Justify(Spread),
    Back(Colour),
    Line {
        side: Side,
        dots: f32,
    },
    LineColour(Colour),
    Ink(Colour),
    Letters(&'static Font),
    Words(Place),
    Truncate,
    Scroll,
    /// Only while the controller is on it.
    Focus(&'static Class),
    /// Only while it is switched off.
    Off(&'static Class),
}

/// How the parts of a box lie.
#[derive(Clone, Copy, PartialEq)]
pub enum Along {
    Row = 0,
    Column = 1,
    /// On top of each other.
    Stack = 2,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    Left,
    Top,
    Right,
    Bottom,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Size {
    Fit,
    Dots(f32),
    /// Of the box around it: 1 is all of it.
    Share(f32),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    Start,
    Middle,
    End,
    Stretch,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Spread {
    Start,
    Middle,
    End,
    Between,
}

/// Everything that the classes of one element said. The pairs are across and down.
#[derive(Clone, Copy)]
pub(super) struct Style {
    pub along: Along,
    pub before: [f32; 2],
    pub after: [f32; 2],
    pub gap: f32,
    pub size: [Size; 2],
    pub grow: bool,
    pub from_nothing: bool,
    pub items: Place,
    pub justify: Spread,
    pub back: Option<Colour>,
    /// At the left, top, right and bottom.
    pub lines: [f32; 4],
    pub line_colour: Colour,
    pub truncate: bool,
    pub scroll: bool,
    // What is inside takes these three over.
    pub ink: Colour,
    pub letters: &'static Font,
    pub words: Place,
}

impl Style {
    pub const PLAIN: Style = Style {
        along: Along::Column,
        before: [0.0; 2],
        after: [0.0; 2],
        gap: 0.0,
        size: [Size::Fit; 2],
        grow: false,
        from_nothing: false,
        items: Place::Stretch,
        justify: Spread::Start,
        back: None,
        lines: [0.0; 4],
        line_colour: crate::colour::GREY,
        truncate: false,
        scroll: false,
        ink: crate::colour::WHITE,
        letters: &SMALL,
        words: Place::Start,
    };

    pub fn inside(around: &Style) -> Style {
        Style { ink: around.ink, letters: around.letters, words: around.words, ..Style::PLAIN }
    }

    pub fn add(&mut self, class: &Class, focused: bool, off: bool) {
        match *class {
            Class::Along(along) => self.along = along,
            Class::Pad { side: Side::Left, dots } => self.before[0] = dots,
            Class::Pad { side: Side::Top, dots } => self.before[1] = dots,
            Class::Pad { side: Side::Right, dots } => self.after[0] = dots,
            Class::Pad { side: Side::Bottom, dots } => self.after[1] = dots,
            Class::Gap(dots) => self.gap = dots,
            Class::Width(size) => self.size[0] = size,
            Class::Height(size) => self.size[1] = size,
            Class::Grow { from_nothing } => (self.grow, self.from_nothing) = (true, from_nothing),
            Class::Items(place) => self.items = place,
            Class::Justify(spread) => self.justify = spread,
            Class::Back(colour) => self.back = Some(colour),
            Class::Line { side, dots } => self.lines[side as usize] = dots,
            Class::LineColour(colour) => self.line_colour = colour,
            Class::Ink(colour) => self.ink = colour,
            Class::Letters(font) => self.letters = font,
            Class::Words(place) => self.words = place,
            Class::Truncate => self.truncate = true,
            Class::Scroll => self.scroll = true,
            Class::Focus(class) if focused => self.add(class, focused, off),
            Class::Off(class) if off => self.add(class, focused, off),
            Class::Focus(_) | Class::Off(_) => {}
        }
    }
}
