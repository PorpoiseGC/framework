//! Shapes that bend: a flag, a cable, somebody who walks. The Mac makes a few poses with the same corners, and the console mixes the two nearest.
use super::{
    model::{Model, Shape},
    queue::flush,
};
use crate::sys;
use alloc::{boxed::Box, vec::Vec};

/// The poses, from a game's `build.rs`.
pub struct Poses {
    pub shape: Shape,
    /// For each pose, three numbers for each corner.
    pub places: &'static [&'static [i16]],
    pub normals: &'static [&'static [i8]],
}

unsafe impl Sync for Poses {}

/// One thing in a pose of its own. Two that differ need two of these.
pub struct Morph {
    poses: &'static Poses,
    /// The graphics chip reads these two.
    places: Vec<Line<i16, 16>>,
    normals: Vec<Line<i8, 32>>,
    shape: Box<Shape>,
    now: f32,
}

#[repr(C, align(32))]
#[derive(Clone, Copy)]
struct Line<T, const N: usize>([T; N]);

impl Morph {
    /// In the first pose: `Morph::new(&FLAG)`.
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

    /// 0 is the first pose, 1 the second, and 0.5 is halfway between them. Call it in `update`.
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
        mix(
            self.poses.places[first],
            self.poses.places[second],
            part,
            self.places.iter_mut().flat_map(|line| &mut line.0),
        );
        mix(
            self.poses.normals[first],
            self.poses.normals[second],
            part,
            self.normals.iter_mut().flat_map(|line| &mut line.0),
        );
        sys::flush_memory(self.places.as_ptr() as *const u8, size_of_val(&*self.places));
        sys::flush_memory(self.normals.as_ptr() as *const u8, size_of_val(&*self.normals));
    }

    /// The shape as it is now, to draw it: `draw(self.flag.model(), vec3(0, 1, 0))`.
    pub fn model(&self) -> Model {
        // The shape is in a box that never moves, and the picture is finished before anything of this scene goes away.
        Model::new(unsafe { &*(&*self.shape as *const Shape) })
    }
}

/// `part` is how much of the second there is, of 256.
fn mix<'a, T: Copy + Into<i32> + TryFrom<i32> + 'a>(
    first: &[T], second: &[T], part: i32, out: impl Iterator<Item = &'a mut T>,
) {
    for ((slot, a), b) in out.zip(first).zip(second) {
        let (a, b): (i32, i32) = ((*a).into(), (*b).into());
        if let Ok(mixed) = T::try_from(a + (((b - a) * part) >> 8)) {
            *slot = mixed;
        }
    }
}

impl Drop for Morph {
    fn drop(&mut self) {
        flush();
        sys::wait_graphics();
    }
}
