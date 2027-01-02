//! Positions, distances and directions in a 3D world.
use super::{FloatExt, Number, RADIANS, arithmetic};
use crate::sys;
use core::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// A position, a distance or a direction in a 3D world.
///
/// `x` grows to the right, `y` grows upwards, and `z` grows towards the viewer. You choose what one unit means, for example a meter.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    /// It grows to the right.
    pub x: f32,
    /// It grows upwards.
    pub y: f32,
    /// It grows towards the viewer.
    pub z: f32,
}

/// Makes a [`Vec3`] from integers or decimals.
#[inline]
pub fn vec3(x: impl Number, y: impl Number, z: impl Number) -> Vec3 {
    Vec3 { x: x.float(), y: y.float(), z: z.float() }
}

impl Vec3 {
    /// Returns the dot product.
    ///
    /// The result is positive when both point roughly the same way, 0 at a right angle, and negative when they point apart.
    #[inline]
    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    /// Returns the cross product: a vector at a right angle to both.
    #[inline]
    pub fn cross(self, o: Vec3) -> Vec3 {
        vec3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    /// Returns the length of the vector, such as the distance `(a - b).length()`.
    #[inline]
    pub fn length(self) -> f32 {
        FloatExt::sqrt(self.dot(self))
    }
    /// Returns a vector with this direction and the length 1 (normalized).
    ///
    /// A vector of length 0 has no direction, and stays as it is.
    #[doc(alias = "normalize")]
    pub fn direction(self) -> Vec3 {
        let length = self.length();
        if length > 0.0 { self * (1.0 / length) } else { self }
    }
    /// Returns almost the same as [`direction`](Vec3::direction), more than 3 times as fast.
    ///
    /// Use it for what you only draw, such as the normals of a surface that moves. On the console, the last digits differ from those of `direction`, so a game that decides something with them can go differently in a test on your computer.
    #[doc(alias = "fast_normalize")]
    pub fn fast_direction(self) -> Vec3 {
        if self.dot(self) > 0.0 { sys::normalized(self) } else { self }
    }
    /// Returns `true` if the distance to `other` is less than `distance`, in units of the world.
    pub fn near(self, other: Vec3, distance: impl Number) -> bool {
        let gap = self - other;
        gap.dot(gap) < distance.float() * distance.float()
    }
    /// Adds `x`, `y` and `z` to the position.
    pub fn move_by(&mut self, x: impl Number, y: impl Number, z: impl Number) {
        *self += vec3(x, y, z);
    }
    /// Returns the angle in degrees that turns a model into this direction, around the vertical axis.
    ///
    /// A model with the angle 0 looks away from the viewer, along negative `z`.
    pub fn heading(self) -> f32 {
        sys::atan2(-self.x, -self.z) / RADIANS
    }
    /// Returns a position that is closer to `goal` by at most `step`, and never past it.
    pub fn move_towards(self, goal: Vec3, step: impl Number) -> Vec3 {
        let gap = goal - self;
        let (far, step) = (gap.length(), step.float());
        if far <= step { goal } else { self + gap * (step / far) }
    }
    /// Returns a point between two points.
    ///
    /// `amount` 0.0 is the point itself, 0.5 is halfway, and 1.0 is `other`.
    #[inline]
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
