//! Roots, sines and rounding from plain sums, so that the console and your computer get the same numbers. The C library of the console calculates them in long loops, or through memory.
use super::ALL_WHOLE;

const ROUNDS: f64 = 6_755_399_441_055_744.0; // 1.5 * 2^52: a number added to it loses everything behind the point
const HALF_TURN: f64 = core::f64::consts::PI;

/// Returns the nearest whole number, for numbers of up to 2 billion.
#[inline(always)]
fn whole(x: f64) -> f64 {
    (x + ROUNDS) - ROUNDS
}

/// Returns the square root, and 0.0 for a negative number.
#[inline]
pub fn sqrt(x: f32) -> f32 {
    if x < f32::MIN_POSITIVE {
        return if x.is_nan() { x } else { 0.0 };
    }
    if x == f32::INFINITY {
        return x;
    }
    // One divided by the root: a first guess from the bits of the number, and each step doubles the digits that are right.
    let mut part = f32::from_bits(0x5F37_59DF - (x.to_bits() >> 1));
    let half = x * 0.5;
    for _ in 0..3 {
        part *= 1.5 - half * part * part;
    }
    let root = x * part;
    root + 0.5 * part * (x - root * root)
}

/// Returns the sine of an angle in radians. The error is below 0.000001, for angles of up to a million.
#[inline]
pub fn sin(x: f32) -> f32 {
    sine(x as f64)
}

/// Returns the cosine of an angle in radians. The error is below 0.000001, for angles of up to a million.
#[inline]
pub fn cos(x: f32) -> f32 {
    sine(x as f64 + HALF_TURN * 0.5)
}

#[inline]
fn sine(x: f64) -> f32 {
    let turns = whole(x * (1.0 / HALF_TURN));
    let odd = turns - 2.0 * whole(turns * 0.5);
    let sign = (1.0 - 2.0 * odd * odd) as f32; // the sine of every other half turn is negative
    let rest = (x - turns * HALF_TURN) as f32;
    let square = rest * rest;
    let bend = -0.166_666_67
        + square * (0.008_333_331 + square * (-0.000_198_408_74 + square * (2.752_556_2e-6 - 2.388_985_9e-8 * square)));
    sign * (rest + rest * square * bend)
}

#[inline]
pub fn floor(x: f32) -> f32 {
    if x.is_nan() || x.abs() >= ALL_WHOLE {
        return x;
    }
    let near = whole(x as f64) as f32;
    (if near > x { near - 1.0 } else { near }).copysign(x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    /// Numbers of all sizes up to `most`, and their negatives.
    fn many(most: f32) -> impl Iterator<Item = f32> {
        (0..200_000).map(move |i| {
            let size = most * (i as f32 / 200_000.0).powi(5);
            if i % 2 == 0 { size } else { -size }
        })
    }

    it!("calculates sines and cosines to a millionth", {
        for x in many(100_000.0) {
            let (sin_error, cos_error) =
                ((sin(x) as f64 - (x as f64).sin()).abs(), (cos(x) as f64 - (x as f64).cos()).abs());
            assert!(sin_error < 1e-6 && cos_error < 1e-6, "{x}: {sin_error} {cos_error}");
        }
    });
    it!("calculates roots, and whole roots of squares", {
        for x in many(1e30).filter(|x| *x > 0.0) {
            assert!((sqrt(x) / x.sqrt() - 1.0).abs() < 2e-7, "{x}: {} and not {}", sqrt(x), x.sqrt());
        }
        for side in 0..2000 {
            assert_eq!(sqrt((side * side) as f32), side as f32);
        }
        assert_eq!((sqrt(-1.0), sqrt(f32::INFINITY)), (0.0, f32::INFINITY));
    });
    it!("rounds down as Rust does", {
        for x in many(9e6).flat_map(|x| [x, x.round()]) {
            assert_eq!(floor(x).to_bits(), x.floor().to_bits(), "{x}");
        }
    });
}
