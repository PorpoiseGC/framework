//! Places in the world.
use super::{Decimal, Number, RADIANS, arithmetic};
use crate::sys;
use core::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

/// A place in the world: x to the right, y up, z towards you.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// A place in the world, from whole numbers or decimals.
#[inline]
pub fn place(x: impl Number, y: impl Number, z: impl Number) -> Place {
    Place { x: x.float(), y: y.float(), z: z.float() }
}

impl Place {
    /// How far one goes along the other, times how long that is.
    pub fn dot(self, o: Place) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    /// The direction that is square to both.
    pub fn cross(self, o: Place) -> Place {
        place(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    /// How far it is from the middle of the world.
    pub fn length(self) -> f32 {
        self.dot(self).root()
    }
    /// The same direction, one long.
    pub fn direction(self) -> Place {
        let length = self.length();
        if length > 0.0 { self * (1.0 / length) } else { self }
    }
    /// Whether two places are closer than this.
    pub fn near(self, other: Place, distance: impl Number) -> bool {
        let gap = self - other;
        gap.dot(gap) < distance.float() * distance.float()
    }
    /// Moves it, by so much each way.
    pub fn move_by(&mut self, x: impl Number, y: impl Number, z: impl Number) {
        *self += place(x, y, z);
    }
    /// How far to turn a model so that it looks this way. Models look away from you, along -z.
    pub fn heading(self) -> f32 {
        sys::atan2(-self.x, -self.z) / RADIANS
    }
    /// Moves towards a goal by at most `step`.
    pub fn towards(self, goal: Place, step: impl Number) -> Place {
        let gap = goal - self;
        let (far, step) = (gap.length(), step.float());
        if far <= step { goal } else { self + gap * (step / far) }
    }
    /// Part of the way to another place: 0 is this one, 1 is the other.
    pub fn mix(self, other: Place, amount: f32) -> Place {
        self + (other - self) * amount
    }
}

arithmetic!(Place place x y z);

impl From<&Place> for Place {
    fn from(at: &Place) -> Place {
        *at
    }
}
