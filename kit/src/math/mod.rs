//! Places, sizes and turns. Angles are in degrees, because people think in them.
mod matrix;
mod number;
mod place;
mod point;

pub use matrix::Matrix;
pub use number::{Decimal, Number, glide, pop};
pub use place::{Place, place};
pub use point::{Point, point};

pub(crate) const RADIANS: f32 = core::f32::consts::PI / 180.0;

/// Adding, scaling and turning around, for anything made of decimals.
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
