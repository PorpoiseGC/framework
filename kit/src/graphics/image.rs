//! Flat pictures, and how they are placed, turned and tinted.
use super::{Drawable, colour::Colour, colour::PLAIN, queue::quad};
use crate::{
    math::*,
    sys::{self, Blend},
};

/// A picture from the `assets` folder.
#[derive(Clone, Copy, Debug)]
pub struct Image {
    pub texture: &'static sys::Texture,
    pub size: (u16, u16),
    pub part: [u16; 4],
}

impl Image {
    /// How wide it is, in pixels.
    pub fn width(self) -> f32 {
        self.size.0 as f32
    }
    /// How high it is, in pixels.
    pub fn height(self) -> f32 {
        self.size.1 as f32
    }
    /// One square of a sheet of equal pictures, counted from the top left.
    pub fn frame(self, number: impl Number, across: u16, down: u16) -> Image {
        let n = number.float() as u16 % (across * down);
        let [left, top, right, bottom] = self.part;
        let (w, h) = ((right - left) / across, (bottom - top) / down);
        let (x, y) = (left + n % across * w, top + n / across * h);
        Image { texture: self.texture, size: (self.size.0 / across, self.size.1 / down), part: [x, y, x + w, y + h] }
    }
}

/// A picture with a size, a turn and a tint: `SHIP.scale(2.0).turn(45.0)`.
#[derive(Clone, Copy)]
pub struct Sprite {
    pub(super) image: Image,
    pub(super) size: Point,
    pub(super) turn: f32,
    pub(super) tint: Colour,
    pub(super) blend: Blend,
    pub(super) anchor: Point,
}

impl From<Image> for Sprite {
    fn from(image: Image) -> Sprite {
        Sprite { image, size: point(1, 1), turn: 0.0, tint: Colour(!0), blend: Blend::Normal, anchor: point(0.5, 0.5) }
    }
}

/// Gives every way to change a sprite to the image as well, so that both `SHIP.turn(45)` and `SHIP.scale(2.0).turn(45.0)` work.
macro_rules! looks {
    ($($(#[$about:meta])* $name:ident($($value:ident: $kind:ty),*) $change:expr;)+) => {
        impl Image {
            $($(#[$about])*
            pub fn $name(self, $($value: $kind),*) -> Sprite {
                Sprite::from(self).$name($($value),*)
            })+
        }
        impl Sprite {
            $($(#[$about])*
            pub fn $name(mut self, $($value: $kind),*) -> Sprite {
                let change: fn(&mut Sprite, $($kind),*) = $change;
                change(&mut self, $($value),*);
                self
            })+
        }
    };
}

looks! {
    /// Larger or smaller: 2.0 is twice as large.
    scale(by: f32) |s, by| s.size = s.size * by;
    /// Turned clockwise, in degrees.
    turn(degrees: f32) |s, degrees| s.turn += degrees;
    /// Coloured. White changes nothing.
    tint(colour: Colour) |s, colour| s.tint = colour;
    /// More or less see-through: 0 is gone, 1 is solid.
    fade(amount: f32) |s, amount| s.tint = s.tint.fade(amount);
    /// Adds its light to what is behind it, for sparks and fire.
    glow() |s| s.blend = Blend::Glow;
    /// Seen in a mirror, left for right.
    mirror() |s| s.size.x = -s.size.x;
    /// Placed by its top left corner, and not by its middle.
    corner() |s| s.anchor = Point { x: 0.0, y: 0.0 };
    /// Exactly this large, in pixels.
    size(width: f32, height: f32) |s, width, height| s.size = Point { x: width / s.image.size.0 as f32, y: height / s.image.size.1 as f32 };
}

impl Drawable for Image {
    type At = Point;
    fn draw_at(self, at: Point) {
        #[cfg(not(target_os = "none"))]
        sys::note_picture(&self, at);
        let half = point(self.width() * 0.5, self.height() * 0.5);
        quad(self.texture, Blend::Normal, upright(at - half, at + half), self.part, PLAIN);
    }
}

impl Drawable for Sprite {
    type At = Point;
    fn draw_at(self, at: Point) {
        #[cfg(not(target_os = "none"))]
        sys::note_picture(&self.image, at);
        let size = point(self.image.width() * self.size.x, self.image.height() * self.size.y);
        let start = point(-size.x * self.anchor.x, -size.y * self.anchor.y);
        let corners = upright(start, start + size);
        let corners = if self.turn == 0.0 {
            corners.map(|corner| at + corner)
        } else {
            let (sine, cosine) = (self.turn.sine(), self.turn.cosine());
            corners.map(|c| point(at.x + c.x * cosine - c.y * sine, at.y + c.x * sine + c.y * cosine))
        };
        quad(self.image.texture, self.blend, corners, self.image.part, self.tint);
    }
}

/// The corners of a box, clockwise from the top left.
pub(crate) fn upright(low: Point, high: Point) -> [Point; 4] {
    [low, Point { x: high.x, y: low.y }, high, Point { x: low.x, y: high.y }]
}
