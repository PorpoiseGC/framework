//! Checks of values: `expect(score).to_be(3)`.
use crate::math::Number;
use alloc::{format, string::String};
use core::fmt::Debug;

/// Starts a check of a value: `expect(score).to_be(3)`.
///
/// Checks can follow each other. A check that fails ends the test.
///
/// # Examples
/// ```ignore
/// use porpoise::testing::expect;
///
/// expect(score).to_be_greater_than(-1).to_be_less_than(10);
/// expect(score).not().to_be(3);
/// ```
pub fn expect<T>(value: T) -> Expect<T> {
    Expect { value, not: false }
}

/// A value to check. Get it from [`expect`].
pub struct Expect<T> {
    value: T,
    not: bool,
}

impl<T> Expect<T> {
    /// Turns all checks after it around: `expect(score).not().to_be(3)`.
    #[allow(clippy::should_implement_trait)]
    pub fn not(mut self) -> Self {
        self.not = !self.not;
        self
    }
    #[track_caller]
    fn check(self, right: bool, value: String, words: String) -> Self {
        if right == self.not {
            panic!("\nExpected {value} {}to be {words}\n", if self.not { "not " } else { "" });
        }
        self
    }
}

impl<T: Debug> Expect<T> {
    /// Passes if the value equals `wanted`. For decimals, [`Expect::to_be_close_to`] is safer.
    #[track_caller]
    pub fn to_be<U: Debug>(self, wanted: U) -> Self
    where
        T: PartialEq<U>,
    {
        let (right, value) = (self.value == wanted, format!("{:?}", self.value));
        self.check(right, value, format!("{wanted:?}"))
    }
}

impl<T: Number + Debug> Expect<T> {
    /// Passes if the value is greater than `low`.
    #[track_caller]
    pub fn to_be_greater_than(self, low: impl Number) -> Self {
        let (right, value) = (self.value.float() > low.float(), format!("{:?}", self.value));
        self.check(right, value, format!("greater than {}", low.float()))
    }
    /// Passes if the value is less than `high`.
    #[track_caller]
    pub fn to_be_less_than(self, high: impl Number) -> Self {
        let (right, value) = (self.value.float() < high.float(), format!("{:?}", self.value));
        self.check(right, value, format!("less than {}", high.float()))
    }
    /// Passes if the value differs from `wanted` by at most 0.01 plus 0.1% of `wanted`. Use it for decimals.
    #[track_caller]
    pub fn to_be_close_to(self, wanted: impl Number) -> Self {
        let gap = (self.value.float() - wanted.float()).abs();
        let value = format!("{:?}", self.value);
        self.check(gap <= 0.01 + wanted.float().abs() * 0.001, value, format!("close to {}", wanted.float()))
    }
}
