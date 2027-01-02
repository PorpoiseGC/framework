//! Animate a model by blending between poses, for a flag or a walking person.
use super::{
    model::{Model, Shape},
    queue::flush,
};
use crate::sys;
use alloc::{boxed::Box, vec::Vec};

/// The poses of a model, from `assets.poses` in your `build.rs`.
pub struct Poses {
    /// The model, whose corners all poses share.
    pub shape: Shape,
    /// For each pose, three numbers for each position.
    pub places: &'static [&'static [i16]],
    /// For each pose, three numbers for each direction that a corner faces.
    pub normals: &'static [&'static [i8]],
}

// SAFETY: nothing writes through the pointers in `shape`. They point to data of the program.
unsafe impl Sync for Poses {}

/// A model between two poses. Two things in different poses need one each.
pub struct Morph {
    poses: &'static Poses,
    // The graphics chip reads these two.
    places: Vec<Line<i16, 16>>,
    normals: Vec<Line<i8, 32>>,
    shape: Box<Shape>,
    now: f32,
}

#[repr(C, align(32))]
#[derive(Clone, Copy)]
struct Line<T, const N: usize>([T; N]);

fn numbers<T, const N: usize>(lines: &mut [Line<T, N>]) -> &mut [T] {
    // SAFETY: a line is exactly its N numbers, and its 32 bytes leave no gap to the next one.
    unsafe { core::slice::from_raw_parts_mut(lines.as_mut_ptr() as *mut T, lines.len() * N) }
}

impl Morph {
    /// Returns the first pose, such as `Morph::new(&FLAG)`.
    pub fn new(poses: &'static Poses) -> Morph {
        let places = alloc::vec![Line([0; 16]); poses.places[0].len().div_ceil(16)];
        let normals = alloc::vec![Line([0; 32]); poses.normals[0].len().div_ceil(32)];
        let shape = Box::new(Shape {
            places: places.as_ptr() as *const u8,
            normals: normals.as_ptr() as *const u8,
            ..poses.shape
        });
        let mut new = Morph { poses, places, normals, shape, now: -1.0 };
        new.pose(0.0);
        new
    }

    /// Blends to a pose: 0 is the first, 1 the second, and 0.5 is halfway between them. Values outside the poses use the first or the last. Call it in `update`.
    pub fn pose(&mut self, pose: f32) {
        let last = self.poses.places.len() - 1;
        let pose = pose.max(0.0).min(last as f32);
        if pose == self.now {
            return;
        }
        self.now = pose;
        let first = (pose as usize).min(last.saturating_sub(1));
        let part = ((pose - first as f32) * 256.0) as i32;
        let second = (first + 1).min(last);
        flush();
        let [from, to] = [first, second].map(|i| (self.poses.places[i], self.poses.normals[i]));
        sys::pose(from, to, part, numbers(&mut self.places), numbers(&mut self.normals));
    }

    /// Returns the model in its current pose: `draw(self.flag.model(), vec3(0, 1, 0))`.
    pub fn model(&self) -> Model {
        // SAFETY: the shape is in a box that never moves, and the frame is finished before a scene and its morphs are removed.
        Model::new(unsafe { &*(&*self.shape as *const Shape) })
    }
}

impl Drop for Morph {
    fn drop(&mut self) {
        flush();
        sys::wait_graphics();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    static FLAG: Poses = Poses {
        shape: Shape { parts: &[], places: core::ptr::null(), normals: core::ptr::null(), reach: 1.0, scale: 1.0 },
        places: &[&[0, 100, -32000], &[256, -100, 32000], &[0, 0, 0]],
        normals: &[&[-64, 0, 64], &[64, 0, -64], &[0, 0, 0]],
    };

    it!("blends the positions and the normals of the two nearest poses", {
        let mut flag = Morph::new(&FLAG);
        for (pose, places, normals) in [
            (0.0, [0, 100, -32000], [-64, 0, 64]),
            (0.5, [128, 0, 0], [0, 0, 0]),
            (1.0, [256, -100, 32000], [64, 0, -64]),
            (1.5, [128, -50, 16000], [32, 0, -32]),
            (9.0, [0, 0, 0], [0, 0, 0]),
        ] {
            flag.pose(pose);
            expect(numbers(&mut flag.places)[..3] == places).to_be(true);
            expect(numbers(&mut flag.normals)[..3] == normals).to_be(true);
        }
    });
}
