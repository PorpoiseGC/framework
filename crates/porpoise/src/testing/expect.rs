//! `expect(score).to_be(3)`.
use crate::math::Number;
use alloc::{format, string::String};
use core::fmt::Debug;

/// Says what a value should be: `expect(score).to_be(3)`.
pub fn expect<T>(value: T) -> Expect<T> {
    Expect { value, not: false }
}

/// What `expect` gives you. Each check says what was wrong when it fails.
pub struct Expect<T> {
    value: T,
    not: bool,
}

impl<T> Expect<T> {
    /// The opposite of what follows.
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
    /// They are the same.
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
    /// It is more than this.
    #[track_caller]
    pub fn to_be_greater_than(self, low: impl Number) -> Self {
        let (right, value) = (self.value.float() > low.float(), format!("{:?}", self.value));
        self.check(right, value, format!("above {}", low.float()))
    }
    /// It is less than this.
    #[track_caller]
    pub fn to_be_less_than(self, high: impl Number) -> Self {
        let (right, value) = (self.value.float() < high.float(), format!("{:?}", self.value));
        self.check(right, value, format!("below {}", high.float()))
    }
    /// It is about this, for decimals.
    #[track_caller]
    pub fn to_be_close_to(self, wanted: impl Number) -> Self {
        let gap = (self.value.float() - wanted.float()).abs();
        let value = format!("{:?}", self.value);
        self.check(gap <= 0.01 + wanted.float().abs() * 0.001, value, format!("near {}", wanted.float()))
    }
}
