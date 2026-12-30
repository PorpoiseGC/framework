//! Vectors, matrices and functions for decimal numbers. Angles are in degrees, except for [`sin`], [`cos`], [`atan2`] and [`exp`], which are those of C.
mod exact;
mod matrix;
mod number;
mod vec2;
mod vec3;

pub use exact::{cos, sin};
pub(crate) use exact::{floor, sqrt};
pub use matrix::Matrix;
pub use number::{FloatExt, Number, ease_out_back, smoothstep};
pub use vec2::{Vec2, vec2};
pub use vec3::{Vec3, vec3};

const ALL_WHOLE: f32 = 8_388_608.0; // from this size on, every f32 is a whole number

/// Returns the angle of a direction in radians, from -π to π.
pub fn atan2(y: f32, x: f32) -> f32 {
    crate::sys::atan2(y, x)
}
/// Returns e to the power of `x`.
pub fn exp(x: f32) -> f32 {
    crate::sys::exp(x)
}
/// Returns `base` to the power of `x`.
pub fn pow(base: f32, x: f32) -> f32 {
    crate::sys::pow(base, x)
}

pub(crate) const RADIANS: f32 = core::f32::consts::PI / 180.0;

/// Implements `+`, `-`, `*` and `/` for a vector, for each of its fields.
macro_rules! arithmetic {
    ($kind:ident $make:ident $($part:ident)+) => {
        impl Add for $kind {
            type Output = $kind;
            #[inline]
            fn add(self, other: $kind) -> $kind {
                $make($(self.$part + other.$part),+)
            }
        }
        impl Sub for $kind {
            type Output = $kind;
            #[inline]
            fn sub(self, other: $kind) -> $kind {
                $make($(self.$part - other.$part),+)
            }
        }
        impl Neg for $kind {
            type Output = $kind;
            #[inline]
            fn neg(self) -> $kind {
                $make($(-self.$part),+)
            }
        }
        impl AddAssign for $kind {
            #[inline]
            fn add_assign(&mut self, other: $kind) {
                *self = *self + other;
            }
        }
        impl SubAssign for $kind {
            #[inline]
            fn sub_assign(&mut self, other: $kind) {
                *self = *self - other;
            }
        }
        impl<N: Number> Mul<N> for $kind {
            type Output = $kind;
            #[inline]
            fn mul(self, by: N) -> $kind {
                let by = by.float();
                $make($(self.$part * by),+)
            }
        }
        impl<N: Number> Div<N> for $kind {
            type Output = $kind;
            #[inline]
            fn div(self, by: N) -> $kind {
                self * (1.0 / by.float())
            }
        }
    };
}
use arithmetic;
