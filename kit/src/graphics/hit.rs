//! Finds out what a ray hits, by walking the same lists that the graphics chip draws.
use super::{camera::Ray, model::Model};
use crate::{
    math::*,
    sys::{Part, Piece, part},
};

const STRIP: u8 = 0x98; // any other command here is single triangles
const ONE: f32 = 16384.0; // places are sent as numbers between -2 and 2, in steps of this

impl Model {
    /// The same as `hit`, for a model that is part of something else.
    pub fn hit_on(self, whole: &Matrix, ray: Ray) -> Option<f32> {
        let middle = whole.place() - ray.from;
        let along = middle.dot(ray.way);
        let reach = self.shape.reach * self.scale.x.abs().max(self.scale.y.abs()).max(self.scale.z.abs());
        if middle.dot(middle) - along * along > reach * reach || along + reach < 0.0 {
            return None;
        }
        // Into the model's own units. The way is not made one long again, so distances stay those of the world.
        let turned = self.turned_in(whole);
        let shrink = |p: Place| place(p.x / self.scale.x, p.y / self.scale.y, p.z / self.scale.z);
        let inside = Ray { from: shrink(turned.undo(ray.from)), way: shrink(turned.turn_back(ray.way)) };
        let mut nearest = f32::MAX;
        for part in self.shape.parts {
            let list = List { part, places: self.shape.places, unit: self.shape.scale / ONE };
            list.hit(&inside, &mut nearest);
        }
        (nearest < f32::MAX).then_some(nearest)
    }
}

struct List<'a> {
    part: &'a Part,
    places: *const u8,
    unit: f32,
}

impl List<'_> {
    fn hit(&self, ray: &Ray, nearest: &mut f32) {
        let list = unsafe { core::slice::from_raw_parts(self.part.list, self.part.bytes as usize) };
        if self.part.pieces.is_empty() {
            return self.hit_commands(list, ray, nearest);
        }
        for piece in self.part.pieces.iter().filter(|piece| could_hit(piece, ray)) {
            self.hit_commands(&list[piece.start as usize..][..piece.bytes as usize], ray, nearest);
        }
    }

    fn hit_commands(&self, mut list: &[u8], ray: &Ray, nearest: &mut f32) {
        let step = self.corner_bytes();
        while let [command, high, low, rest @ ..] = list
            && *command != 0
        {
            let count = u16::from_be_bytes([*high, *low]) as usize;
            let (corners, after) = rest.split_at(count * step);
            let at = |i: usize| self.place(&corners[i * step..]);
            let next = if command & 0xF8 == STRIP { 1 } else { 3 };
            for first in (0..count.saturating_sub(2)).step_by(next) {
                if let Some(distance) = hit_triangle(ray, at(first), at(first + 1), at(first + 2)) {
                    *nearest = nearest.min(distance);
                }
            }
            list = after;
        }
    }

    fn corner_bytes(&self) -> usize {
        let has = |bit: u32| self.part.kind & bit != 0;
        let (place, colour) = if has(part::NUMBERED) { (2, 1) } else { (6, 4) };
        let normal = if has(part::NUMBERED_NORMALS) { 2 } else { 3 };
        place
            + normal * has(part::NORMALS) as usize
            + colour * has(part::COLOURS) as usize
            + 4 * has(part::TEXTURE) as usize
    }

    fn place(&self, corner: &[u8]) -> Place {
        let direct = self.part.kind & part::NUMBERED == 0;
        let bytes: [u8; 6] = if direct {
            core::array::from_fn(|i| corner[i])
        } else {
            let number = u16::from_be_bytes([corner[0], corner[1]]) as usize;
            unsafe { *(self.places.add(number * 6) as *const [u8; 6]) }
        };
        let number = |i: usize| i16::from_be_bytes([bytes[i], bytes[i + 1]]) as f32 * self.unit;
        place(number(0), number(2), number(4))
    }
}

/// Whether the ray goes through the ball around a piece.
fn could_hit(piece: &Piece, ray: &Ray) -> bool {
    let [x, y, z] = piece.middle;
    let to = place(x, y, z) - ray.from;
    let (along, long) = (to.dot(ray.way), ray.way.dot(ray.way));
    to.dot(to) * long - along * along <= piece.radius * piece.radius * long
}

/// From the front or from behind.
fn hit_triangle(ray: &Ray, a: Place, b: Place, c: Place) -> Option<f32> {
    let (p, q) = (b - a, c - a);
    let across = ray.way.cross(q);
    let size = p.dot(across);
    if size == 0.0 {
        return None;
    }
    let from = ray.from - a;
    let u = from.dot(across) / size;
    let other = from.cross(p);
    let v = ray.way.dot(other) / size;
    let distance = q.dot(other) / size;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && distance > 0.0).then_some(distance)
}

impl Ray {
    /// The same line as seen by something that was turned and moved.
    pub fn seen_from(self, thing: &Matrix) -> Ray {
        Ray { from: thing.undo(self.from), way: thing.turn_back(self.way) }
    }

    /// How far along it enters a box, given by its middle and half its size. 0 from inside, and `None` for a miss.
    pub fn enters(self, middle: Place, half: Place) -> Option<f32> {
        let from = self.from - middle;
        let sides = [(from.x, self.way.x, half.x), (from.y, self.way.y, half.y), (from.z, self.way.z, half.z)];
        let (mut enters, mut leaves) = (0.0f32, f32::MAX);
        for (from, way, half) in sides {
            if way.abs() < 1e-9 {
                if from.abs() > half {
                    return None;
                }
                continue;
            }
            let (one, other) = ((-half - from) / way, (half - from) / way);
            enters = enters.max(one.min(other));
            leaves = leaves.min(one.max(other));
        }
        (enters <= leaves).then_some(enters)
    }
}
