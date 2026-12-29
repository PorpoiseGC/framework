//! Places in the world.
use super::{FloatExt, Number, RADIANS, arithmetic};
use crate::sys;
use core::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// A place in the world: x to the right, y up, z towards you.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// A place in the world, from whole numbers or decimals.
#[inline]
pub fn vec3(x: impl Number, y: impl Number, z: impl Number) -> Vec3 {
    Vec3 { x: x.float(), y: y.float(), z: z.float() }
}

impl Vec3 {
    /// How far one goes along the other, times how long that is.
    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    /// The direction that is square to both.
    pub fn cross(self, o: Vec3) -> Vec3 {
        vec3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    /// How far it is from the middle of the world.
    pub fn length(self) -> f32 {
        FloatExt::sqrt(self.dot(self))
    }
    /// The same direction, one long.
    #[doc(alias = "normalize")]
    pub fn direction(self) -> Vec3 {
        let length = self.length();
        if length > 0.0 { self * (1.0 / length) } else { self }
    }
    /// Whether two places are closer than this.
    pub fn near(self, other: Vec3, distance: impl Number) -> bool {
        let gap = self - other;
        gap.dot(gap) < distance.float() * distance.float()
    }
    /// Moves it, by so much each way.
    pub fn move_by(&mut self, x: impl Number, y: impl Number, z: impl Number) {
        *self += vec3(x, y, z);
    }
    /// How far to turn a model so that it looks this way. Models look away from you, along -z.
    pub fn heading(self) -> f32 {
        sys::atan2(-self.x, -self.z) / RADIANS
    }
    /// Moves towards a goal by at most `step`.
    pub fn move_towards(self, goal: Vec3, step: impl Number) -> Vec3 {
        let gap = goal - self;
        let (far, step) = (gap.length(), step.float());
        if far <= step { goal } else { self + gap * (step / far) }
    }
    /// Part of the way to another place: 0 is this one, 1 is the other.
    pub fn lerp(self, other: Vec3, amount: f32) -> Vec3 {
        self + (other - self) * amount
    }
}

arithmetic!(Vec3 vec3 x y z);

impl From<&Vec3> for Vec3 {
    fn from(at: &Vec3) -> Vec3 {
        *at
    }
}
