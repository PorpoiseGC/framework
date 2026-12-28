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
pub trait Decimal {
    /// The square root.
    fn root(self) -> f32;
    /// The whole number at or below this: -0.5 becomes -1.
    fn floor(self) -> f32;
    /// The nearest whole number.
    fn round(self) -> f32;
    /// The sine of an angle in degrees.
    fn sine(self) -> f32;
    /// The cosine of an angle in degrees.
    fn cosine(self) -> f32;
    /// Moves towards a goal by at most `step`.
    fn towards(self, goal: impl Number, step: impl Number) -> f32;
    /// A part of the way to a goal: 0.1 is a tenth of what is left.
    fn ease(self, goal: impl Number, part: f32) -> f32;
    /// Runs after a goal, fast when it is far away and slowly when it is near. Call it in every update. `speed` 3 takes about a second, and 9 a third of one.
    fn follow(self, goal: impl Number, speed: f32) -> f32;
    /// e to the power of this: for things that grow or fade by the same share all the time.
    fn growth(self) -> f32;
}

impl Decimal for f32 {
    #[inline]
    fn root(self) -> f32 {
        sys::sqrt(self)
    }
    fn floor(self) -> f32 {
        if self.abs() >= ALL_WHOLE {
            return self;
        }
        let whole = self as i32 as f32;
        if whole > self { whole - 1.0 } else { whole }
    }
    #[inline]
    fn round(self) -> f32 {
        Decimal::floor(self + 0.5)
    }
    #[inline]
    fn sine(self) -> f32 {
        sys::sin(self * RADIANS)
    }
    #[inline]
    fn cosine(self) -> f32 {
        sys::cos(self * RADIANS)
    }
    fn towards(self, goal: impl Number, step: impl Number) -> f32 {
        let (goal, step) = (goal.float(), step.float());
        if self < goal { (self + step).min(goal) } else { (self - step).max(goal) }
    }
    fn ease(self, goal: impl Number, part: f32) -> f32 {
        self + (goal.float() - self) * part
    }
    fn follow(self, goal: impl Number, speed: f32) -> f32 {
        self.ease(goal, 1.0 - (-speed / 60.0).growth())
    }
    #[inline]
    fn growth(self) -> f32 {
        sys::exp(self)
    }
}

/// Starts and stops gently. `part` goes from 0 to 1, and so does the answer.
pub fn glide(part: f32) -> f32 {
    let part = part.clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

/// Grows from 0 to 1 and a little past it before it rests: for words and pictures that pop up. `part` goes from 0 to 1.
pub fn pop(part: f32) -> f32 {
    let back = part.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * back * back * back + 1.7 * back * back
}
