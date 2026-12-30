//! Draw images, and rotate, scale and tint them.
use super::{Drawable, color::Color, color::WHITE, queue::push_quad};
use crate::{
    math::*,
    sys::{self, Blend},
};

/// An image from the `assets` folder, or one frame of a sprite sheet.
#[derive(Clone, Copy, Debug)]
pub struct Image {
    /// The texture that the image is on.
    pub texture: &'static sys::Texture,
    /// The width and height, in pixels.
    pub size: (u16, u16),
    /// The left, top, right and bottom on the texture, where 32768 is the full width or height.
    pub part: [u16; 4],
}

impl Image {
    /// Returns the width in pixels.
    pub fn width(self) -> f32 {
        self.size.0 as f32
    }
    /// Returns the height in pixels.
    pub fn height(self) -> f32 {
        self.size.1 as f32
    }
    /// Returns one frame of a sprite sheet with `across` frames in a row and `down` rows. Frames count from 0 at the top left. After the last frame comes the first again.
    pub fn frame(self, number: impl Number, across: u16, down: u16) -> Image {
        let n = number.float() as u16 % (across * down);
        let [left, top, right, bottom] = self.part;
        let (w, h) = ((right - left) / across, (bottom - top) / down);
        let (x, y) = (left + n % across * w, top + n / across * h);
        Image { texture: self.texture, size: (self.size.0 / across, self.size.1 / down), part: [x, y, x + w, y + h] }
    }
}

/// An image with a size, a rotation and a tint, such as `SHIP.scale(2.0).rotate(45.0)`.
#[derive(Clone, Copy)]
pub struct Sprite {
    pub(super) image: Image,
    pub(super) size: Vec2,
    pub(super) rotation: f32,
    tint: Color,
    fade: f32,
    pub(super) blend: Blend,
    pub(super) anchor: Vec2,
}

impl From<Image> for Sprite {
    fn from(image: Image) -> Sprite {
        Sprite {
            image,
            size: vec2(1, 1),
            rotation: 0.0,
            tint: WHITE,
            fade: 1.0,
            blend: Blend::Normal,
            anchor: vec2(0.5, 0.5),
        }
    }
}

/// Adds each method to both `Image` and `Sprite`, so that `SHIP.rotate(45.0)` and `SHIP.scale(2.0).rotate(45.0)` work.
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
    /// Multiplies the size: 2.0 is twice as large.
    scale(by: f32) |s, by| s.size = s.size * by;
    /// Rotates clockwise, in degrees. Several rotations add up.
    rotate(degrees: f32) |s, degrees| s.rotation += degrees;
    /// Multiplies the colors by this color. `WHITE` changes nothing. Replaces an earlier `tint`, and keeps a `fade`.
    tint(color: Color) |s, color| s.tint = color;
    /// Multiplies the opacity: 0 is invisible, and 1 changes nothing. Several fades multiply.
    fade(amount: f32) |s, amount| s.fade *= amount.clamp(0.0, 1.0);
    /// Adds the colors to what is behind the image, for sparks and fire.
    glow() |s| s.blend = Blend::Glow;
    /// Swaps left and right.
    mirror() |s| s.size.x = -s.size.x;
    /// Puts the top left corner at the position, and not the middle.
    anchor_top_left() |s| s.anchor = Vec2 { x: 0.0, y: 0.0 };
    /// Sets the width and height in pixels. Replaces an earlier `scale` or `mirror`.
    size(width: f32, height: f32) |s, width, height| s.size = Vec2 { x: width / s.image.size.0 as f32, y: height / s.image.size.1 as f32 };
}

impl Sprite {
    /// Returns what to multiply the colors and the opacity of the image by.
    pub(super) fn color(&self) -> Color {
        self.tint.fade(self.fade)
    }
}

impl Drawable for Image {
    type At = Vec2;
    fn draw_at(self, at: Vec2) {
        #[cfg(watched)]
        sys::note_picture(&self, at);
        let half = vec2(self.width() * 0.5, self.height() * 0.5);
        push_quad(self.texture, Blend::Normal, upright(at - half, at + half), self.part, WHITE);
    }
}

impl Drawable for Sprite {
    type At = Vec2;
    fn draw_at(self, at: Vec2) {
        #[cfg(watched)]
        sys::note_picture(&self.image, at);
        let size = vec2(self.image.width() * self.size.x, self.image.height() * self.size.y);
        let start = vec2(-size.x * self.anchor.x, -size.y * self.anchor.y);
        let corners = upright(start, start + size);
        let corners = if self.rotation == 0.0 {
            corners.map(|corner| at + corner)
        } else {
            let (sine, cosine) = (self.rotation.sin_degrees(), self.rotation.cos_degrees());
            corners.map(|c| vec2(at.x + c.x * cosine - c.y * sine, at.y + c.x * sine + c.y * cosine))
        };
        push_quad(self.image.texture, self.blend, corners, self.image.part, self.color());
    }
}

/// Returns the corners of a rectangle, clockwise from the top left.
pub(crate) fn upright(low: Vec2, high: Vec2) -> [Vec2; 4] {
    [low, Vec2 { x: high.x, y: low.y }, high, Vec2 { x: low.x, y: high.y }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{color::rgb, prelude::*, testing::*};

    fn star() -> Image {
        static STAR: sys::Texture = sys::Texture::PLAIN;
        Image { texture: &STAR, size: (8, 8), part: [0; 4] }
    }
    const HALF_RED: Color = Color(0xFF00_007F);

    /// Returns the color that the graphics chip gets for a sprite.
    fn drawn(sprite: Sprite) -> Color {
        struct Shown(Sprite);
        impl Scene for Shown {
            fn draw(&self) {
                draw(self.0, vec2(100, 100));
            }
        }
        start(Shown(sprite));
        sys::console(|c| Color(c.sent[0].1[0].color))
    }

    it!("fades a tinted image, whether the tint or the fade comes first", {
        let red = rgb(255, 0, 0);
        expect(drawn(star().tint(red).fade(0.5))).to_be(HALF_RED);
        expect(drawn(star().fade(0.5).tint(red))).to_be(HALF_RED);
    });
    it!("uses the last tint, and multiplies all fades", {
        expect(drawn(star().fade(0.5).tint(BLUE).fade(0.5).tint(rgb(255, 0, 0)))).to_be(Color(0xFF00_003F));
    });
}
