//! Positions, distances and speeds on the screen.
use super::{FloatExt, Number, RADIANS, arithmetic};
use crate::{shapes::page_width, sys};
use core::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// A position, a distance or a speed on the screen, in pixels.
///
/// The screen is 640 pixels wide, or 853 after `wide_screen(true)`, and 480 high. `x` grows to the right, and `y` grows downwards. You can add and subtract two vectors, and multiply one by a number.
///
/// # Examples
/// ```ignore
/// let mut ship = vec2(320, 240);
/// let speed = vec2(2, 0);
/// ship += speed * 3;
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    /// The horizontal part. It grows to the right.
    pub x: f32,
    /// The vertical part. It grows downwards.
    pub y: f32,
}

/// Makes a [`Vec2`] from integers or decimals.
#[inline]
pub fn vec2(x: impl Number, y: impl Number) -> Vec2 {
    Vec2 { x: x.float(), y: y.float() }
}

impl Vec2 {
    /// Returns the length of the vector, such as the distance `(a - b).length()` in pixels.
    #[inline]
    pub fn length(self) -> f32 {
        FloatExt::sqrt(self.x * self.x + self.y * self.y)
    }
    /// Returns a vector with this direction and the length 1 (normalized).
    ///
    /// Multiply it by a speed. A vector of length 0 has no direction, and stays as it is.
    #[doc(alias = "normalize")]
    pub fn direction(self) -> Vec2 {
        let length = self.length();
        if length > 0.0 { self * (1.0 / length) } else { self }
    }
    /// Returns the dot product.
    ///
    /// The result is positive when both point roughly the same way, 0 at a right angle, and negative when they point apart.
    #[inline]
    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
    }
    /// Returns `true` if the distance to `other` is less than `distance` pixels.
    pub fn near(self, other: impl Into<Vec2>, distance: impl Number) -> bool {
        let (gap, far) = (self - other.into(), distance.float());
        gap.x * gap.x + gap.y * gap.y < far * far
    }
    /// Adds `x` and `y` to the position, in pixels.
    pub fn move_by(&mut self, x: impl Number, y: impl Number) {
        self.x += x.float();
        self.y += y.float();
    }
    /// Moves the position to at least 20 pixels inside the edges of the screen.
    ///
    /// The screen is [`page_width`] pixels wide, so more after `wide_screen(true)`, and 480 high.
    pub fn keep_on_screen(&mut self) {
        self.x = self.x.clamp(20.0, page_width() - 20.0);
        self.y = self.y.clamp(20.0, 460.0);
    }
    /// Returns `true` if the position is more than 40 pixels outside the screen.
    ///
    /// The screen is [`page_width`] pixels wide, so more after `wide_screen(true)`, and 480 high.
    pub fn is_off_screen(self) -> bool {
        self.x < -40.0 || self.x > page_width() + 40.0 || self.y < -40.0 || self.y > 520.0
    }
    /// Returns `true` if the position is more than 20 pixels below the screen (`y` above 500).
    pub fn is_below_screen(self) -> bool {
        self.y > 500.0
    }
    /// Returns the direction or speed, turned clockwise by an angle in degrees.
    pub fn rotated(self, degrees: impl Number) -> Vec2 {
        let (s, c) = (degrees.float().sin_degrees(), degrees.float().cos_degrees());
        vec2(self.x * c - self.y * s, self.x * s + self.y * c)
    }
    /// Returns the angle of the vector in degrees, clockwise from the right.
    ///
    /// 0 is right, 90 is down, 180 is left, and -90 is up.
    pub fn angle(self) -> f32 {
        sys::atan2(self.y, self.x) / RADIANS
    }
    /// Returns a point between two points.
    ///
    /// `amount` 0.0 is the point itself, 0.5 is halfway, and 1.0 is `other`.
    #[inline]
    pub fn lerp(self, other: Vec2, amount: f32) -> Vec2 {
        self + (other - self) * amount
    }
}

arithmetic!(Vec2 vec2 x y);

impl From<&Vec2> for Vec2 {
    fn from(at: &Vec2) -> Vec2 {
        *at
    }
}

impl From<&mut Vec2> for Vec2 {
    fn from(at: &mut Vec2) -> Vec2 {
        *at
    }
}

impl<X: Number, Y: Number> From<(X, Y)> for Vec2 {
    fn from((x, y): (X, Y)) -> Vec2 {
        vec2(x, y)
    }
}

#[cfg(test)]
mod tests {
    use crate::{prelude::*, testing::*};

    it!("keeps a position on the page, also on a wide TV", {
        for (wide, right) in [(false, 620.0), (true, 833.0)] {
            wide_screen(wide);
            let mut ship = vec2(2000, 2000);
            ship.keep_on_screen();
            expect(ship.x.floor()).to_be(right);
            expect(ship.y).to_be(460.0);
        }
    });
    it!("counts a position as off the screen 40 pixels past the edge of the page, also on a wide TV", {
        expect(vec2(679, 100).is_off_screen()).to_be(false);
        expect(vec2(681, 100).is_off_screen()).to_be(true);
        wide_screen(true);
        expect(vec2(893, 100).is_off_screen()).to_be(false);
        expect(vec2(894, 100).is_off_screen()).to_be(true);
    });
}
