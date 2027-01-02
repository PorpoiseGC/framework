//! A rotation and a move in one value.
use super::{FloatExt, Vec3};
use crate::sys;

/// A rotation and a move in a 3D world: three rows of four numbers.
///
/// The first three columns are the rotation, and the last one is the move. The graphics chip uses this layout.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Matrix(pub [[f32; 4]; 3]);

impl Matrix {
    /// The matrix that changes nothing (identity).
    pub const STILL: Matrix = Matrix([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);
    /// Returns a matrix that applies `other` first, and then this one.
    pub fn after(&self, other: &Matrix) -> Matrix {
        let (a, b) = (&self.0, &other.0);
        Matrix(core::array::from_fn(|r| {
            core::array::from_fn(|c| {
                a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c] + if c == 3 { a[r][3] } else { 0.0 }
            })
        }))
    }
    /// Returns the position to which the matrix moves the point `p`.
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        let row = |r: &[f32; 4]| r[0] * p.x + r[1] * p.y + r[2] * p.z + r[3];
        Vec3 { x: row(&self.0[0]), y: row(&self.0[1]), z: row(&self.0[2]) }
    }
    /// Moves many points at once, about 3 times as fast as [`transform_point`](Matrix::transform_point) for each one.
    ///
    /// Use it for points that you only draw. On the console, the last digits differ from those of `transform_point`, so a game that decides something with them can go differently in a test on your computer.
    pub fn transform_points(&self, points: &mut [Vec3]) {
        sys::points(&self.0, points);
    }
    /// The same as [`after`](Matrix::after), for a matrix that is only used for drawing. It is faster, and the last digits can differ.
    pub(crate) fn after_to_draw(&self, other: &Matrix) -> Matrix {
        Matrix(sys::product(&self.0, &other.0))
    }
    /// Rotates a direction, without the move.
    pub fn rotate(&self, p: Vec3) -> Vec3 {
        let row = |r: &[f32; 4]| r[0] * p.x + r[1] * p.y + r[2] * p.z;
        Vec3 { x: row(&self.0[0]), y: row(&self.0[1]), z: row(&self.0[2]) }
    }
    /// Undoes [`transform_point`](Matrix::transform_point). Works only for a matrix without a scale.
    pub fn inverse_transform_point(&self, p: Vec3) -> Vec3 {
        self.inverse_rotate(p - self.position())
    }
    /// Undoes [`rotate`](Matrix::rotate). Works only for a matrix without a scale.
    pub fn inverse_rotate(&self, p: Vec3) -> Vec3 {
        let [a, b, c] = &self.0;
        let column = |i: usize| a[i] * p.x + b[i] * p.y + c[i] * p.z;
        Vec3 { x: column(0), y: column(1), z: column(2) }
    }
    /// Returns the move, which is the position of an object with this matrix.
    pub fn position(&self) -> Vec3 {
        Vec3 { x: self.0[0][3], y: self.0[1][3], z: self.0[2][3] }
    }
    /// Makes a matrix from a quaternion `[x, y, z, w]` of length 1, and a move to `to`.
    pub fn from_quaternion([x, y, z, w]: [f32; 4], to: Vec3) -> Matrix {
        Matrix([
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w), to.x],
            [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w), to.y],
            [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y), to.z],
        ])
    }
    /// Makes a matrix that rotates around the z axis, then x, then y, and then moves to `to`. The angles are in degrees.
    pub fn rotated(x: f32, y: f32, z: f32, to: Vec3) -> Matrix {
        let ((sx, cx), (sy, cy), (sz, cz)) = (
            (x.sin_degrees(), x.cos_degrees()),
            (y.sin_degrees(), y.cos_degrees()),
            (z.sin_degrees(), z.cos_degrees()),
        );
        Matrix([
            [cy * cz + sy * sx * sz, sy * sx * cz - cy * sz, sy * cx, to.x],
            [cx * sz, cx * cz, -sx, to.y],
            [cy * sx * sz - sy * cz, sy * sz + cy * sx * cz, cy * cx, to.z],
        ])
    }
    /// Makes the view matrix of a camera at `from` that looks at `at`. `up` is the direction that is up in the image.
    pub fn look_at(from: Vec3, at: Vec3, up: Vec3) -> Matrix {
        let back = (from - at).direction();
        let right = up.cross(back).direction();
        let up = back.cross(right);
        let row = |axis: Vec3| [axis.x, axis.y, axis.z, -axis.dot(from)];
        Matrix([row(right), row(up), row(back)])
    }
    /// Returns a matrix that scales along each axis first, and then does what this one does.
    pub fn scaled(&self, by: Vec3) -> Matrix {
        Matrix(self.0.map(|row| [row[0] * by.x, row[1] * by.y, row[2] * by.z, row[3]]))
    }
}
