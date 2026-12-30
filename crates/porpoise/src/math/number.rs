//! Functions for decimal numbers, and a trait that accepts integers and decimals.
use super::RADIANS;
use crate::sys;

/// An integer or an `f32`. A function that takes a `Number` accepts both, such as `vec2(320, 0.5)`.
#[diagnostic::on_unimplemented(message = "a number is needed here, not `{Self}`")]
pub trait Number: Copy {
    fn float(self) -> f32;
}

macro_rules! numbers {
    ($($kind:ty)+) => {
        $(impl Number for $kind {
            #[inline(always)]
            fn float(self) -> f32 {
                self as f32
            }
        })+
    };
}

numbers!(f32 i32 u32 usize u8 i8 i16 u16 i64);

const ALL_WHOLE: f32 = 8_388_608.0; // from this size on, every f32 is a whole number

/// Functions for `f32`: movement towards a goal, and the math that Rust has only in its standard library.
///
/// The GameCube has no standard library. These functions are in the prelude, so `x.sqrt()` works as usual.
///
/// # Examples
/// ```ignore
/// let mut x: f32 = 0.0;
/// x = x.move_towards(100, 2); // 2.0
/// x = x.follow(100, 5.0);
/// ```
pub trait FloatExt {
    /// Returns the square root.
    fn sqrt(self) -> f32;
    /// Rounds down to a whole number: 1.7 becomes 1.0, and -0.5 becomes -1.0.
    fn floor(self) -> f32;
    /// Rounds to the nearest whole number. A half is rounded away from 0: 0.5 becomes 1.0, and -0.5 becomes -1.0.
    fn round(self) -> f32;
    /// Returns the sine of an angle in degrees, from -1.0 to 1.0.
    fn sin_degrees(self) -> f32;
    /// Returns the cosine of an angle in degrees, from -1.0 to 1.0.
    fn cos_degrees(self) -> f32;
    /// Returns a number that is closer to `goal` by at most `step`, and never past it.
    ///
    /// Call it in every update for a constant speed: `x = x.move_towards(goal, 2)`.
    fn move_towards(self, goal: impl Number, step: impl Number) -> f32;
    /// Returns the number between this one and `goal`. `part` 0.0 is this number, 0.5 is halfway, and 1.0 is the goal.
    ///
    /// A `part` below 0.0 or above 1.0 goes past the ends.
    fn lerp(self, goal: impl Number, part: f32) -> f32;
    /// Returns a number that is closer to `goal`, with smaller steps the nearer it is.
    ///
    /// Call it in every update: `x = x.follow(goal, 5.0)`. With a `speed` of 3.0, 95% of the way takes a second. With 9.0, it takes a third of a second.
    fn follow(self, goal: impl Number, speed: f32) -> f32;
}

impl FloatExt for f32 {
    #[inline]
    fn sqrt(self) -> f32 {
        sys::sqrt(self)
    }
    fn floor(self) -> f32 {
        if self.is_nan() || self.abs() >= ALL_WHOLE {
            return self;
        }
        let whole = self as i32 as f32;
        if whole > self { whole - 1.0 } else { whole.copysign(self) }
    }
    fn round(self) -> f32 {
        if self.is_nan() || self.abs() >= ALL_WHOLE {
            return self;
        }
        // Do not add 0.5 and round down: that sum is itself rounded, so the largest number below 0.5 would become 1.
        let whole = self as i32 as f32;
        let up = if (self - whole).abs() >= 0.5 { 1.0 } else { 0.0 };
        (whole.abs() + up).copysign(self)
    }
    #[inline]
    fn sin_degrees(self) -> f32 {
        sys::sin(self * RADIANS)
    }
    #[inline]
    fn cos_degrees(self) -> f32 {
        sys::cos(self * RADIANS)
    }
    fn move_towards(self, goal: impl Number, step: impl Number) -> f32 {
        let (goal, step) = (goal.float(), step.float());
        if self < goal { (self + step).min(goal) } else { (self - step).max(goal) }
    }
    fn lerp(self, goal: impl Number, part: f32) -> f32 {
        self + (goal.float() - self) * part
    }
    fn follow(self, goal: impl Number, speed: f32) -> f32 {
        self.lerp(goal, 1.0 - sys::exp(-speed / 60.0))
    }
}

/// Returns a curve from 0.0 to 1.0 that starts and stops gently.
///
/// `part` is how much of the animation is over, from 0.0 to 1.0. Values outside are moved to the nearest end.
pub fn smoothstep(part: f32) -> f32 {
    let part = part.clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// Returns a curve from 0.0 to 1.0 that first goes a little past 1.0.
///
/// Use it for things that pop up. The highest value is about 1.1. `part` is how much of the animation is over, from 0.0 to 1.0. Values outside are moved to the nearest end.
///
/// # Examples
/// ```ignore
/// draw(STAR.scale(ease_out_back(0.5)), vec2(320, 240));
/// ```
pub fn ease_out_back(part: f32) -> f32 {
    let back = part.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * back * back * back + 1.7 * back * back
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    /// Returns every half up to 2000 with its two neighbours, positive and negative, and then values of every size with infinity and NaN.
    fn all_kinds() -> impl Iterator<Item = f32> {
        let halves = (0..4000).map(|i| i as f32 * 0.5).flat_map(|v| [v.next_down(), v, v.next_up()]);
        let special = [f32::INFINITY, f32::NAN, ALL_WHOLE.next_down(), ALL_WHOLE, ALL_WHOLE.next_up()];
        let sizes = (0..=u32::MAX).step_by(4_099).map(f32::from_bits);
        halves.chain(special).flat_map(|v| [v, -v]).chain(sizes)
    }

    /// Returns the first value for which the two functions differ. In a test, a plain `v.round()` is the one from the standard library.
    fn first_difference(ours: fn(f32) -> f32, rusts: fn(f32) -> f32) -> Option<f32> {
        let same = |v: f32| ours(v).to_bits() == rusts(v).to_bits() || ours(v).is_nan() && rusts(v).is_nan();
        all_kinds().find(|v| !same(*v))
    }

    it!("rounds as Rust does on the Mac", {
        expect(first_difference(<f32 as FloatExt>::round, f32::round)).to_be(None);
    });
    it!("finds the whole number below as Rust does on the Mac", {
        expect(first_difference(<f32 as FloatExt>::floor, f32::floor)).to_be(None);
    });
}
