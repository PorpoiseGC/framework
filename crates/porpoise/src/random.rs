//! Chance. In tests it always starts the same way, so a test always gives the same result.
use crate::{math::Number, state::state};

fn next() -> u32 {
    let dice = &mut state().dice;
    *dice ^= *dice << 13;
    *dice ^= *dice >> 17;
    *dice ^= *dice << 5;
    *dice
}

/// Starts chance again from a number, so that the same game can be played twice.
pub fn random_seed(seed: u32) {
    state().dice = seed | 1;
}

/// A number from `low` up to `high`: whole numbers give a whole one and may reach `high`, decimals give a decimal.
pub fn random<N: Range>(low: N, high: N) -> N {
    N::pick(low, high, next())
}
/// True about once in `times` calls.
pub fn chance(times: u32) -> bool {
    next().is_multiple_of(times.max(1))
}

pub trait Range: Number {
    fn pick(low: Self, high: Self, dice: u32) -> Self;
}
impl Range for i32 {
    fn pick(low: i32, high: i32, dice: u32) -> i32 {
        low + ((dice as u64 * (high - low + 1).max(1) as u64) >> 32) as i32
    }
}
impl Range for usize {
    fn pick(low: usize, high: usize, dice: u32) -> usize {
        low + ((dice as u64 * (high.saturating_sub(low) + 1) as u64) >> 32) as usize
    }
}
impl Range for f32 {
    fn pick(low: f32, high: f32, dice: u32) -> f32 {
        low + (high - low) * ((dice >> 8) as f32 / 16_777_216.0)
    }
}
