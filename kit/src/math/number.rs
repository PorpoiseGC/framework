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
        sys::sqrt(self)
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
}

/// Grows from 0 to 1 and a little past it before it rests: for words and pictures that pop up. `part` goes from 0 to 1.
pub fn pop(part: f32) -> f32 {
    let back = part.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * back * back * back + 1.7 * back * back
}
