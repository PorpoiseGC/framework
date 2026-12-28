//! Places, sizes and turns. Angles are in degrees, because people think in them.
use core::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// A whole number or a decimal. Game code may write either.
#[diagnostic::on_unimplemented(message = "a number is needed here, not `{Self}`")]
pub trait Number: Copy {
    fn float(self) -> f32;
}
macro_rules! numbers { ($($kind:ty)+) => { $(impl Number for $kind { #[inline(always)] fn float(self) -> f32 { self as f32 } })+ } }
numbers!(f32 i32 u32 usize u8 i16 u16 i64);

/// What `core` leaves out: square roots, sines and friends.
pub trait Decimal {
    fn root(self) -> f32;
    /// The sine of an angle in degrees.
    fn sine(self) -> f32;
    fn cosine(self) -> f32;
    /// Moves towards a goal by at most `step`.
    fn towards(self, goal: impl Number, step: impl Number) -> f32;
    /// A part of the way to a goal: 0.1 is a tenth of what is left.
    fn ease(self, goal: impl Number, part: f32) -> f32;
}
impl Decimal for f32 {
    #[inline]
    fn root(self) -> f32 {
        crate::sys::sqrt(self)
    }
    #[inline]
    fn sine(self) -> f32 {
        crate::sys::sin(self * RADIANS)
    }
    #[inline]
    fn cosine(self) -> f32 {
        crate::sys::cos(self * RADIANS)
    }
    fn towards(self, goal: impl Number, step: impl Number) -> f32 {
        let (goal, step) = (goal.float(), step.float());
        if self < goal { (self + step).min(goal) } else { (self - step).max(goal) }
    }
    fn ease(self, goal: impl Number, part: f32) -> f32 {
        self + (goal.float() - self) * part
    }
}
/// Grows from 0 to 1 and a little past it before it rests: for words and pictures that pop up. `part` goes from 0 to 1.
pub fn pop(part: f32) -> f32 {
    let back = part.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * back * back * back + 1.7 * back * back
}
pub(crate) const RADIANS: f32 = core::f32::consts::PI / 180.0;

/// A place on the screen, 640 across and 480 down, or a distance.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}
#[inline]
pub fn point(x: impl Number, y: impl Number) -> Point {
    Point { x: x.float(), y: y.float() }
}

impl Point {
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y).root()
    }
    /// The same direction, one long. Nothing stays nothing.
    pub fn direction(self) -> Point {
        let length = self.length();
        if length > 0.0 { self * (1.0 / length) } else { self }
    }
    pub fn near(self, other: impl Into<Point>, distance: impl Number) -> bool {
        let (gap, far) = (self - other.into(), distance.float());
        gap.x * gap.x + gap.y * gap.y < far * far
    }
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
    pub fn is_below_screen(self) -> bool {
        self.y > 500.0
    }
    pub fn turned(self, degrees: impl Number) -> Point {
        let (s, c) = (degrees.float().sine(), degrees.float().cosine());
        point(self.x * c - self.y * s, self.x * s + self.y * c)
    }
    /// Which way it points, in degrees clockwise from the right.
    pub fn angle(self) -> f32 {
        crate::sys::atan2(self.y, self.x) / RADIANS
    }
    pub fn mix(self, other: Point, amount: f32) -> Point {
        self + (other - self) * amount
    }
}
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

/// A place in the world: x to the right, y up, z towards you.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
#[inline]
pub fn place(x: impl Number, y: impl Number, z: impl Number) -> Place {
    Place { x: x.float(), y: y.float(), z: z.float() }
}
impl Place {
    pub fn dot(self, o: Place) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: Place) -> Place {
        place(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn length(self) -> f32 {
        self.dot(self).root()
    }
    pub fn direction(self) -> Place {
        let length = self.length();
        if length > 0.0 { self * (1.0 / length) } else { self }
    }
    pub fn near(self, other: Place, distance: impl Number) -> bool {
        let gap = self - other;
        gap.dot(gap) < distance.float() * distance.float()
    }
    pub fn move_by(&mut self, x: impl Number, y: impl Number, z: impl Number) {
        *self += place(x, y, z);
    }
    /// How far to turn a model so that it looks this way. Models look away from you, along -z.
    pub fn heading(self) -> f32 {
        crate::sys::atan2(-self.x, -self.z) / RADIANS
    }
    /// Moves towards a goal by at most `step`.
    pub fn towards(self, goal: Place, step: impl Number) -> Place {
        let gap = goal - self;
        let (far, step) = (gap.length(), step.float());
        if far <= step { goal } else { self + gap * (step / far) }
    }
    pub fn mix(self, other: Place, amount: f32) -> Place {
        self + (other - self) * amount
    }
}
impl From<&Place> for Place {
    fn from(at: &Place) -> Place {
        *at
    }
}

macro_rules! arithmetic { ($kind:ident $make:ident $($part:ident)+) => {
    impl Add for $kind { type Output = $kind; #[inline] fn add(self, o: $kind) -> $kind { $make($(self.$part + o.$part),+) } }
    impl Sub for $kind { type Output = $kind; #[inline] fn sub(self, o: $kind) -> $kind { $make($(self.$part - o.$part),+) } }
    impl Neg for $kind { type Output = $kind; #[inline] fn neg(self) -> $kind { $make($(-self.$part),+) } }
    impl AddAssign for $kind { #[inline] fn add_assign(&mut self, o: $kind) { *self = *self + o; } }
    impl SubAssign for $kind { #[inline] fn sub_assign(&mut self, o: $kind) { *self = *self - o; } }
    impl<N: Number> Mul<N> for $kind { type Output = $kind; #[inline] fn mul(self, by: N) -> $kind { let by = by.float(); $make($(self.$part * by),+) } }
    impl<N: Number> Div<N> for $kind { type Output = $kind; #[inline] fn div(self, by: N) -> $kind { self * (1.0 / by.float()) } }
} }
arithmetic!(Point point x y);
arithmetic!(Place place x y z);

/// A turn and a move: three rows of four, as the graphics chip wants them.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Matrix(pub [[f32; 4]; 3]);
impl Matrix {
    pub const STILL: Matrix = Matrix([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);
    /// First `other`, then this.
    pub fn after(&self, other: &Matrix) -> Matrix {
        let (a, b) = (&self.0, &other.0);
        Matrix(core::array::from_fn(|r| {
            core::array::from_fn(|c| {
                a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c] + if c == 3 { a[r][3] } else { 0.0 }
            })
        }))
    }
    pub fn apply(&self, p: Place) -> Place {
        let row = |r: &[f32; 4]| r[0] * p.x + r[1] * p.y + r[2] * p.z + r[3];
        Place { x: row(&self.0[0]), y: row(&self.0[1]), z: row(&self.0[2]) }
    }
    /// Only the turn, for directions.
    pub fn turn(&self, p: Place) -> Place {
        let row = |r: &[f32; 4]| r[0] * p.x + r[1] * p.y + r[2] * p.z;
        Place { x: row(&self.0[0]), y: row(&self.0[1]), z: row(&self.0[2]) }
    }
    /// Turns about z, then x, then y, in degrees, and then moves.
    pub fn turned(x: f32, y: f32, z: f32, to: Place) -> Matrix {
        let ((sx, cx), (sy, cy), (sz, cz)) = ((x.sine(), x.cosine()), (y.sine(), y.cosine()), (z.sine(), z.cosine()));
        Matrix([
            [cy * cz + sy * sx * sz, sy * sx * cz - cy * sz, sy * cx, to.x],
            [cx * sz, cx * cz, -sx, to.y],
            [cy * sx * sz - sy * cz, sy * sz + cy * sx * cz, cy * cx, to.z],
        ])
    }
    pub fn looking(from: Place, at: Place, up: Place) -> Matrix {
        let back = (from - at).direction();
        let right = up.cross(back).direction();
        let up = back.cross(right);
        let row = |axis: Place| [axis.x, axis.y, axis.z, -axis.dot(from)];
        Matrix([row(right), row(up), row(back)])
    }
}
