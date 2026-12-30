//! Chance. In tests it always starts the same way, so a test always gives the same result.
use crate::{
    math::Number,
    state::{DICE, state},
};

fn next() -> u32 {
    let dice = &mut state().dice;
    if *dice == 0 {
        *dice = DICE; // the steps below would stay at 0 for ever
        return 0;
    }
    *dice ^= *dice << 13;
    *dice ^= *dice >> 17;
    *dice ^= *dice << 5;
    *dice
}

/// Starts chance again from a number, so that the same game can be played twice.
pub fn set_random_seed(seed: u32) {
    state().dice = scrambled(seed);
}

/// Spreads a seed over all bits, so that 2 and 3 have nothing in common. No two seeds become the same number: every step can be undone. These are the last steps of MurmurHash3, after an addition so that it is not seed 0 that becomes 0.
fn scrambled(seed: u32) -> u32 {
    let mut bits = seed.wrapping_add(0x9E37_79B9);
    bits = (bits ^ (bits >> 16)).wrapping_mul(0x85EB_CA6B);
    bits = (bits ^ (bits >> 13)).wrapping_mul(0xC2B2_AE35);
    bits ^ (bits >> 16)
}

/// A number from `low` up to `high`: whole numbers give a whole one and may reach `high`, decimals give a decimal.
pub fn random<N: Range>(low: N, high: N) -> N {
    N::pick(low, high, next())
}
/// True about once in `times` calls.
pub fn one_in(times: u32) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use alloc::vec::Vec;

    fn sequence(seed: u32) -> Vec<i32> {
        set_random_seed(seed);
        (0..20).map(|_| random(0, 999)).collect()
    }

    it!("gives nearby seeds different first numbers", {
        let mut firsts: Vec<i32> = (0..8).map(|seed| sequence(seed)[0]).collect();
        firsts.sort();
        firsts.dedup();
        expect(firsts.len()).to_be(8);
    });
    it!("plays the same game again for the same seed", {
        let first = sequence(7);
        expect(sequence(7)).to_be(first);
    });
    it!("plays another game for each of the first hundred seeds", {
        let mut games: Vec<_> = (0..100).map(sequence).collect();
        games.sort();
        games.dedup();
        expect(games.len()).to_be(100);
    });
    it!("reaches both ends of a range, and every number between them", {
        set_random_seed(1);
        let mut found: Vec<i32> = (0..200).map(|_| random(-2, 3)).collect();
        found.sort();
        found.dedup();
        expect(found).to_be([-2, -1, 0, 1, 2, 3]);

        let mut found: Vec<usize> = (0..200).map(|_| random(4, 6)).collect();
        found.sort();
        found.dedup();
        expect(found).to_be([4, 5, 6]);
    });
    it!("spreads decimals over the whole range", {
        set_random_seed(1);
        let found: Vec<f32> = (0..1000).map(|_| random(-1.0, 1.0)).collect();
        let lowest = found.iter().copied().fold(f32::MAX, f32::min);
        let highest = found.iter().copied().fold(f32::MIN, f32::max);
        expect(lowest).not().to_be_less_than(-1);
        expect(highest).to_be_less_than(1);
        expect(lowest).to_be_less_than(-0.98);
        expect(highest).to_be_greater_than(0.98);
    });
    it!("says yes about once in so many times", {
        for times in [2, 6, 50] {
            set_random_seed(1);
            let yes = (0..times * 1000).filter(|_| one_in(times)).count() as i32;
            assert!(
                (900..1100).contains(&yes),
                "{yes} times and not about 1000 of {}, for one in {times}",
                times * 1000
            );
        }
        expect((0..100).all(|_| one_in(1))).to_be(true);
    });
    it!("goes on after the one seed that becomes 0", {
        let numbers = sequence(0u32.wrapping_sub(0x9E37_79B9));
        expect(numbers.iter().filter(|number| **number == 0).count() as i32).to_be_less_than(3);
    });
}
