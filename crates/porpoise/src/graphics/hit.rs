//! Finds what a ray hits. Reads the same lists of triangles that the graphics chip draws.
use super::{camera::Ray, model::Model};
use crate::{
    math::*,
    sys::{Part, Piece, part},
};

const STRIP: u8 = 0x98; // the command for a strip. Any other command here has single triangles
const ONE: f32 = 16384.0; // positions are sent as numbers between -2 and 2, in steps of 1/16384

const ROUNDING: f32 = 1e-6; // how wrong a position on a ray can be, as a share of its distance

impl Model {
    /// Returns the distance along a ray to a model that is part of something else. Returns `None` if the ray misses. `whole` is what you give to [`Model::draw_on`].
    pub fn hit_on(self, whole: &Matrix, ray: Ray) -> Option<f32> {
        let middle = whole.position() - ray.origin;
        let along = middle.dot(ray.direction);
        let reach = self.shape.reach * self.scale.x.abs().max(self.scale.y.abs()).max(self.scale.z.abs());
        // The part of `middle` across the ray. The difference of two squares would be wrong far away, where both are large.
        let across = middle - ray.direction * along;
        let reach = reach + along.abs() * ROUNDING;
        if across.dot(across) > reach * reach || along + reach < 0.0 {
            return None;
        }
        // Into the model's own units. The direction keeps its changed length, so distances stay those of the world.
        let rotated = self.rotated_in(whole);
        let shrink = |p: Vec3| vec3(p.x / self.scale.x, p.y / self.scale.y, p.z / self.scale.z);
        let inside = Ray {
            origin: shrink(rotated.inverse_transform_point(ray.origin)),
            direction: shrink(rotated.inverse_rotate(ray.direction)),
        };
        let inside = Aim::new(inside);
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
    fn hit(&self, aim: &Aim, nearest: &mut f32) {
        // SAFETY: the list of a part is `bytes` long, and stays in memory as long as the model.
        let list = unsafe { core::slice::from_raw_parts(self.part.list, self.part.bytes as usize) };
        if self.part.pieces.is_empty() {
            return self.hit_commands(list, aim, nearest);
        }
        for piece in self.part.pieces.iter().filter(|piece| could_hit(piece, &aim.ray)) {
            self.hit_commands(&list[piece.start as usize..][..piece.bytes as usize], aim, nearest);
        }
    }

    fn hit_commands(&self, mut list: &[u8], aim: &Aim, nearest: &mut f32) {
        let step = self.corner_bytes();
        while let [command, high, low, rest @ ..] = list
            && *command != 0
        {
            let count = u16::from_be_bytes([*high, *low]) as usize;
            let (corners, after) = rest.split_at(count * step);
            let at = |i: usize| self.place(&corners[i * step..]);
            let next = if command & 0xF8 == STRIP { 1 } else { 3 };
            for first in (0..count.saturating_sub(2)).step_by(next) {
                if let Some(distance) = aim.hit_triangle(at(first), at(first + 1), at(first + 2)) {
                    *nearest = nearest.min(distance);
                }
            }
            list = after;
        }
    }

    fn corner_bytes(&self) -> usize {
        let has = |bit: u32| self.part.kind & bit != 0;
        let (place, color) = if has(part::NUMBERED) { (2, 1) } else { (6, 4) };
        let normal = if has(part::NUMBERED_NORMALS) { 2 } else { 3 };
        place
            + normal * has(part::NORMALS) as usize
            + color * has(part::COLORS) as usize
            + 4 * has(part::TEXTURE) as usize
    }

    fn place(&self, corner: &[u8]) -> Vec3 {
        let direct = self.part.kind & part::NUMBERED == 0;
        let bytes: [u8; 6] = if direct {
            core::array::from_fn(|i| corner[i])
        } else {
            let number = u16::from_be_bytes([corner[0], corner[1]]) as usize;
            // SAFETY: the build only writes numbers of positions that the table has.
            unsafe { *(self.places.add(number * 6) as *const [u8; 6]) }
        };
        let number = |i: usize| i16::from_be_bytes([bytes[i], bytes[i + 1]]) as f32 * self.unit;
        vec3(number(0), number(2), number(4))
    }
}

/// Returns whether the ray goes through the ball around a piece.
fn could_hit(piece: &Piece, ray: &Ray) -> bool {
    let [x, y, z] = piece.middle;
    let to = vec3(x, y, z) - ray.origin;
    let (along, long) = (to.dot(ray.direction), ray.direction.dot(ray.direction));
    let across = to - ray.direction * (along / long);
    let far = to.x.abs() + to.y.abs() + to.z.abs(); // at least the distance, without a square root
    let radius = piece.radius + far * ROUNDING;
    across.dot(across) <= radius * radius
}

/// A ray, and what turns the world so that the ray starts at 0 and looks along one axis. Every triangle is then flat, and the ray hits it if 0 is inside. After Woop, Benthin and Wald, "Watertight Ray/Triangle Intersection", 2013.
struct Aim {
    ray: Ray,
    longest: Axis,
    /// How far the ray goes to each side for one step along its longest axis.
    lean: (f32, f32),
}

#[derive(Clone, Copy)]
enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    /// Returns the coordinates in the order of the ray: the two short axes, and then the longest.
    #[inline(always)]
    fn last(self, p: Vec3) -> (f32, f32, f32) {
        match self {
            Axis::X => (p.y, p.z, p.x),
            Axis::Y => (p.z, p.x, p.y),
            Axis::Z => (p.x, p.y, p.z),
        }
    }
}

impl Aim {
    fn new(ray: Ray) -> Aim {
        let (x, y, z) = (ray.direction.x.abs(), ray.direction.y.abs(), ray.direction.z.abs());
        let longest = if x > y && x > z {
            Axis::X
        } else if y > z {
            Axis::Y
        } else {
            Axis::Z
        };
        let (right, up, along) = longest.last(ray.direction);
        Aim { ray, longest, lean: (right / along, up / along) }
    }

    /// Returns the distance to a triangle, from the front or from behind.
    fn hit_triangle(&self, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
        // A corner gives the same result in every triangle that has it.
        let flat = |corner: Vec3| {
            let (right, up, along) = self.longest.last(corner - self.ray.origin);
            (right - self.lean.0 * along, up - self.lean.1 * along, along)
        };
        let (a, b, c) = (flat(a), flat(b), flat(c));
        // The side of an edge that 0 is on. Two f32 multiplied fit into an f64 without rounding, so the triangle on the other side of the edge gets exactly the opposite, and one of the two is hit.
        let side =
            |from: (f32, f32, f32), to: (f32, f32, f32)| from.0 as f64 * to.1 as f64 - from.1 as f64 * to.0 as f64;
        let (u, v, w) = (side(b, c), side(c, a), side(a, b));
        if (u < 0.0 || v < 0.0 || w < 0.0) && (u > 0.0 || v > 0.0 || w > 0.0) {
            return None;
        }
        let whole = u + v + w;
        if whole == 0.0 {
            return None; // seen exactly from the side
        }
        let along = (u * a.2 as f64 + v * b.2 as f64 + w * c.2 as f64) / whole;
        let distance = along as f32 / self.longest.last(self.ray.direction).2;
        (distance > 0.0).then_some(distance)
    }
}

impl Ray {
    /// Returns this ray as seen from something that is rotated and moved by `thing`.
    pub fn seen_from(self, thing: &Matrix) -> Ray {
        Ray { origin: thing.inverse_transform_point(self.origin), direction: thing.inverse_rotate(self.direction) }
    }

    /// Returns the distance at which the ray enters a box, or `None` if it misses. `middle` is the middle of the box, and `half` is half its size. From inside, returns 0.
    pub fn enters(self, middle: Vec3, half: Vec3) -> Option<f32> {
        let from = self.origin - middle;
        let sides = [
            (from.x, self.direction.x, half.x),
            (from.y, self.direction.y, half.y),
            (from.z, self.direction.z, half.z),
        ];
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{graphics::model::Shape, random::random, testing::*};
    use alloc::{boxed::Box, vec::Vec};

    const TRIANGLES: u8 = 0x90;

    /// Makes a model of single triangles, three corners for each, with positions between -2 and 2.
    fn model(corners: &[Vec3]) -> Model {
        let mut list = alloc::vec![TRIANGLES, 0, corners.len() as u8];
        for v in corners.iter().flat_map(|c| [c.x, c.y, c.z]) {
            list.extend(((v * ONE) as i16).to_be_bytes());
        }
        let list: &'static [u8] = Vec::leak(list);
        let part = Part {
            list: list.as_ptr(),
            bytes: list.len() as u32,
            texture: core::ptr::null(),
            palette: core::ptr::null(),
            color: 0,
            kind: 0,
            pieces: &[],
        };
        let parts = Box::leak(Box::new([part]));
        let (places, normals) = (core::ptr::null(), core::ptr::null());
        Model::new(Box::leak(Box::new(Shape { parts, places, normals, reach: 4.0, scale: 1.0 })))
    }

    fn anywhere(reach: f32) -> Vec3 {
        vec3(random(-reach, reach), random(-reach, reach), random(-reach, reach))
    }

    /// Returns the nearest position that a model can store, in even steps, so that half of it can be stored too.
    fn on_a_step(p: Vec3) -> Vec3 {
        let step = |v: f32| (v * ONE / 2.0) as i32 as f32 * 2.0 / ONE;
        vec3(step(p.x), step(p.y), step(p.z))
    }

    fn straight_down(x: f32, z: f32) -> Ray {
        Ray { origin: vec3(x, 5, z), direction: vec3(0, -1, 0) }
    }

    fn floor() -> Model {
        model(&[vec3(-1, 0, -1), vec3(1, 0, -1), vec3(-1, 0, 1)])
    }

    it!("lets no ray through where two triangles meet", {
        let mut missed = 0;
        for _ in 0..20_000 {
            // Two sides of one flat piece, with the edge from `a` to `b` between them.
            let (a, b, side) = (on_a_step(anywhere(1.0)), on_a_step(anywhere(1.0)), on_a_step(anywhere(0.4)));
            let half = (a + b) * 0.5;
            let flat = (b - a).cross(side).direction();
            let from = anywhere(10.0);
            let way = (a.lerp(b, random(0.1, 0.9)) - from).direction();
            if flat.dot(way).abs() < 0.05 {
                continue; // seen from the side, there is nothing to hit
            }
            let halves = model(&[a, b, half + side, b, a, half - side]);
            missed += halves.raycast(Vec3::default(), Ray { origin: from, direction: way }).is_none() as i32;
        }
        expect(missed).to_be(0);
    });
    it!("says how far away a triangle is", {
        expect(floor().raycast(Vec3::default(), straight_down(-0.5, -0.5)).unwrap()).to_be_close_to(5);
    });
    it!("hits a triangle from behind", {
        let up = Ray { origin: vec3(-0.5, -3, -0.5), direction: vec3(0, 1, 0) };
        expect(floor().raycast(Vec3::default(), up).unwrap()).to_be_close_to(3);
    });
    it!("misses beside a triangle", {
        expect(floor().raycast(Vec3::default(), straight_down(0.5, 0.5))).to_be(None);
    });
    it!("does not hit what is behind the ray", {
        let away = Ray { origin: vec3(-0.5, 1, -0.5), direction: vec3(0, 1, 0) };
        expect(floor().raycast(Vec3::default(), away)).to_be(None);
    });
    it!("hits the nearest of two triangles, in either order", {
        let at = |y: f32| [vec3(-1, y, -1), vec3(1, y, -1), vec3(-1, y, 1)];
        for corners in [[at(0.0), at(1.0)], [at(1.0), at(0.0)]] {
            let both = model(corners.as_flattened());
            expect(both.raycast(Vec3::default(), straight_down(-0.5, -0.5)).unwrap()).to_be_close_to(4);
        }
    });

    /// Returns a model with eight sides, whose six corners are 1 away from its middle. Its `reach` and its only piece end there too.
    fn octahedron() -> Model {
        let mut corners = Vec::new();
        for i in 0..8 {
            let side = |bit: i32| if i & bit == 0 { 1 } else { -1 };
            corners.extend([vec3(side(1), 0, 0), vec3(0, side(2), 0), vec3(0, 0, side(4))]);
        }
        let Part { list, bytes, .. } = model(&corners).shape.parts[0];
        let piece = Piece {
            start: 0,
            bytes,
            corners: 24,
            triangles: 8,
            axis: [0.0; 3],
            near: 0.0,
            lean: 2.0,
            middle: [0.0; 3],
            radius: 1.0,
        };
        let (texture, palette) = (core::ptr::null(), core::ptr::null());
        let parts = Box::leak(Box::new([Part {
            list,
            bytes,
            texture,
            palette,
            color: 0,
            kind: 0,
            pieces: Box::leak(Box::new([piece])),
        }]));
        let (places, normals) = (core::ptr::null(), core::ptr::null());
        Model::new(Box::leak(Box::new(Shape { parts, places, normals, reach: 1.0, scale: 1.0 })))
    }

    it!("hits the outline of a model from far away, and nothing beside it", {
        let model = octahedron().scale(2.0).rotate(30.0);
        for far in [10.0, 1000.0, 10_000.0] {
            let (mut missed, mut wrong) = (0, 0);
            for _ in 0..1000 {
                let direction = vec3(random(-1.0, 1.0), random(-0.2, 0.2), random(-1.0, 1.0)).direction();
                let through = |y: f32| Ray { origin: vec3(0, y, 0) - direction * far, direction };
                let level = Vec3 { y: 0.0, ..direction }.direction();
                let above = Ray { origin: vec3(0, 2.02, 0) - level * far, direction: level };
                missed += model.raycast(Vec3::default(), through(1.98)).is_none() as i32; // the top is at 2
                wrong += model.raycast(Vec3::default(), above).is_some() as i32;
            }
            expect((far, missed, wrong)).to_be((far, 0, 0));
        }
    });
}
