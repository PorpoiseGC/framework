//! Whole numbers and decimals, used alike.
use super::RADIANS;
use crate::sys;

/// A whole number or a decimal. Game code may write either.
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

const ALL_WHOLE: f32 = 8_388_608.0; // from here on an f32 has no places behind the point

/// What `core` leaves out: square roots, sines and friends.
pub trait FloatExt {
    /// The square root.
    fn sqrt(self) -> f32;
    /// The whole number at or below this: -0.5 becomes -1.
    fn floor(self) -> f32;
    /// The nearest whole number. A half goes away from 0: -0.5 becomes -1.
    fn round(self) -> f32;
    /// The sine of an angle in degrees.
    fn sin_degrees(self) -> f32;
    /// The cosine of an angle in degrees.
    fn cos_degrees(self) -> f32;
    /// Moves towards a goal by at most `step`.
    fn move_towards(self, goal: impl Number, step: impl Number) -> f32;
    /// A part of the way to a goal: 0.1 is a tenth of what is left.
    fn lerp(self, goal: impl Number, part: f32) -> f32;
    /// Runs after a goal, fast when it is far away and slowly when it is near. Call it in every update. `speed` 3 takes about a second, and 9 a third of one.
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
        // Adding 0.5 first would itself be rounded, and make 1 of the last number below a half.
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

/// Starts and stops gently. `part` goes from 0 to 1, and so does the answer.
pub fn smoothstep(part: f32) -> f32 {
    let part = part.clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// Grows from 0 to 1 and a little past it before it rests: for words and pictures that pop up. `part` goes from 0 to 1.
pub fn ease_out_back(part: f32) -> f32 {
    let back = part.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * back * back * back + 1.7 * back * back
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    /// Every half up to 2000 with the values right next to it, on both sides of 0, and then values of every size, with those that have no end and those that are no number.
    fn all_kinds() -> impl Iterator<Item = f32> {
        let halves = (0..4000).map(|i| i as f32 * 0.5).flat_map(|v| [v.next_down(), v, v.next_up()]);
        let special = [f32::INFINITY, f32::NAN, ALL_WHOLE.next_down(), ALL_WHOLE, ALL_WHOLE.next_up()];
        let sizes = (0..=u32::MAX).step_by(4_099).map(f32::from_bits);
        halves.chain(special).flat_map(|v| [v, -v]).chain(sizes)
    }

    /// Where ours is another number than Rust's. A plain `v.round()` is Rust's on the Mac, and ours on the console.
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
