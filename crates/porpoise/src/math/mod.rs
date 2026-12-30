//! Vectors, matrices and functions for decimal numbers. All angles are in degrees.
mod matrix;
mod number;
mod vec2;
mod vec3;

pub use matrix::Matrix;
pub use number::{FloatExt, Number, ease_out_back, smoothstep};
pub use vec2::{Vec2, vec2};
pub use vec3::{Vec3, vec3};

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
