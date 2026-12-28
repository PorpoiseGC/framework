//! Turning and moving in one.
use super::{Decimal, Place};

/// A turn and a move: three rows of four, as the graphics chip wants them.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Matrix(pub [[f32; 4]; 3]);

impl Matrix {
    pub const STILL: Matrix = Matrix([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);
    /// First `other`, then this.
    pub fn after(&self, other: &Matrix) -> Matrix {
        let (a, b) = (&self.0, &other.0);
        Matrix(core::array::from_fn(|r| {
            core::array::from_fn(|c| {
                a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c] + if c == 3 { a[r][3] } else { 0.0 }
            })
        }))
    }
    /// Where a place comes to.
    pub fn apply(&self, p: Place) -> Place {
        let row = |r: &[f32; 4]| r[0] * p.x + r[1] * p.y + r[2] * p.z + r[3];
        Place { x: row(&self.0[0]), y: row(&self.0[1]), z: row(&self.0[2]) }
    }
    /// Only the turn, for directions.
    pub fn turn(&self, p: Place) -> Place {
        let row = |r: &[f32; 4]| r[0] * p.x + r[1] * p.y + r[2] * p.z;
        Place { x: row(&self.0[0]), y: row(&self.0[1]), z: row(&self.0[2]) }
    }
    /// The opposite of `apply`, for a matrix that only turns and moves.
    pub fn undo(&self, p: Place) -> Place {
        self.turn_back(p - self.place())
    }
    /// The opposite of `turn`.
    pub fn turn_back(&self, p: Place) -> Place {
        let [a, b, c] = &self.0;
        let column = |i: usize| a[i] * p.x + b[i] * p.y + c[i] * p.z;
        Place { x: column(0), y: column(1), z: column(2) }
    }
    /// Where it moves things to.
    pub fn place(&self) -> Place {
        Place { x: self.0[0][3], y: self.0[1][3], z: self.0[2][3] }
    }
    /// From a turn as four numbers, as 3D programs write it.
    pub fn from_quaternion([x, y, z, w]: [f32; 4], to: Place) -> Matrix {
        Matrix([
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w), to.x],
            [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w), to.y],
            [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y), to.z],
        ])
    }
    /// Turns about z, then x, then y, in degrees, and then moves.
    pub fn turned(x: f32, y: f32, z: f32, to: Place) -> Matrix {
        let ((sx, cx), (sy, cy), (sz, cz)) = ((x.sine(), x.cosine()), (y.sine(), y.cosine()), (z.sine(), z.cosine()));
        Matrix([
            [cy * cz + sy * sx * sz, sy * sx * cz - cy * sz, sy * cx, to.x],
            [cx * sz, cx * cz, -sx, to.y],
            [cy * sx * sz - sy * cz, sy * sz + cy * sx * cz, cy * cx, to.z],
        ])
    }
    /// The world as an eye sees it, from a place to another. `up` is what is up for it.
    pub fn looking(from: Place, at: Place, up: Place) -> Matrix {
        let back = (from - at).direction();
        let right = up.cross(back).direction();
        let up = back.cross(right);
        let row = |axis: Place| [axis.x, axis.y, axis.z, -axis.dot(from)];
        Matrix([row(right), row(up), row(back)])
    }
    /// Makes things larger along each axis before they are turned.
    pub fn stretched(&self, by: Place) -> Matrix {
        Matrix(self.0.map(|row| [row[0] * by.x, row[1] * by.y, row[2] * by.z, row[3]]))
    }
}
