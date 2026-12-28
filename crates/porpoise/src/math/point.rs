//! Places on the screen.
use super::{Decimal, Number, RADIANS, arithmetic};
use crate::sys;
use core::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// A place on the screen, 640 across and 480 down, or a distance.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

/// A place on the screen, from whole numbers or decimals.
#[inline]
pub fn point(x: impl Number, y: impl Number) -> Point {
    Point { x: x.float(), y: y.float() }
}

impl Point {
    /// How long it is, when it is a distance or a speed.
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y).root()
    }
    /// The same direction, one long. Nothing stays nothing.
    pub fn direction(self) -> Point {
        let length = self.length();
        if length > 0.0 { self * (1.0 / length) } else { self }
    }
    /// How far one goes along the other, times how long that is: nothing when they are square to each other.
    pub fn dot(self, other: Point) -> f32 {
        self.x * other.x + self.y * other.y
    }
    /// Whether two places are closer than this, in pixels.
    pub fn near(self, other: impl Into<Point>, distance: impl Number) -> bool {
        let (gap, far) = (self - other.into(), distance.float());
        gap.x * gap.x + gap.y * gap.y < far * far
    }
    /// Moves it, by so much each way.
    pub fn move_by(&mut self, x: impl Number, y: impl Number) {
        self.x += x.float();
        self.y += y.float();
    }
    /// Keeps the place a little inside the edges.
    pub fn keep_on_screen(&mut self) {
        self.x = self.x.clamp(20.0, 620.0);
        self.y = self.y.clamp(20.0, 460.0);
    }
    /// Far enough outside that nobody sees it any more.
    pub fn is_off_screen(self) -> bool {
        self.x < -40.0 || self.x > 680.0 || self.y < -40.0 || self.y > 520.0
    }
    /// Fell out at the bottom.
    pub fn is_below_screen(self) -> bool {
        self.y > 500.0
    }
    /// Turned clockwise about the top left corner, in degrees. For a direction or a speed.
    pub fn turned(self, degrees: impl Number) -> Point {
        let (s, c) = (degrees.float().sine(), degrees.float().cosine());
        point(self.x * c - self.y * s, self.x * s + self.y * c)
    }
    /// Which way it points, in degrees clockwise from the right.
    pub fn angle(self) -> f32 {
        sys::atan2(self.y, self.x) / RADIANS
    }
    /// Part of the way to another place: 0 is this one, 1 is the other.
    pub fn mix(self, other: Point, amount: f32) -> Point {
        self + (other - self) * amount
    }
}

arithmetic!(Point point x y);

impl From<&Point> for Point {
    fn from(at: &Point) -> Point {
        *at
    }
}

impl From<&mut Point> for Point {
    fn from(at: &mut Point) -> Point {
        *at
    }
}

impl<X: Number, Y: Number> From<(X, Y)> for Point {
    fn from((x, y): (X, Y)) -> Point {
        point(x, y)
    }
}
