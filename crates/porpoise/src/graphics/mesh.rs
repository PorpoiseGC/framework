//! Build 3D shapes while the game runs, such as mazes, hills and worlds of blocks.
use super::{
    Drawable,
    color::{Color, WHITE},
    image::Image,
    model::{Model, Shape},
    queue::flush,
};
use crate::{
    math::*,
    sys::{self, part},
};
use alloc::{boxed::Box, vec::Vec};

const TRIANGLES: u8 = 0x90 | 1; // the command of the graphics chip, with the vertex layout for models
const MOST_CORNERS: usize = 60_000; // in one command, a multiple of three
const MOST_SENT: f32 = 1.9999; // the largest position that the graphics chip can read here

struct Corner {
    at: Vec3,
    normal: Vec3,
    color: Color,
    u: i16,
    v: i16,
}

/// Collects the faces of a mesh. `MeshBuilder::new()` uses plain colors, and `MeshBuilder::with(BRICKS)` an image.
pub struct MeshBuilder {
    corners: Vec<Corner>,
    image: Option<Image>,
    lit: bool,
}

/// A finished mesh. Draw it with `draw(&self.maze, position)`, or rotate it first: `self.maze.model().rotate(20.0)`.
pub struct Mesh {
    shape: Box<Shape>,
    _list: Vec<Line>,
    _whole: Box<[sys::Piece]>,
    parts: Box<[sys::Part]>,
}

#[repr(C, align(32))]
#[derive(Clone, Copy)]
struct Line([u8; 32]);

impl Default for MeshBuilder {
    fn default() -> MeshBuilder {
        MeshBuilder::new()
    }
}

impl MeshBuilder {
    /// Returns an empty mesh with plain colors.
    pub fn new() -> MeshBuilder {
        MeshBuilder { corners: Vec::new(), image: None, lit: true }
    }

    /// Returns an empty mesh whose faces show an image, or one frame of it.
    pub fn with(image: Image) -> MeshBuilder {
        MeshBuilder { image: Some(image), ..MeshBuilder::new() }
    }

    /// Shows the colors as they are, without light and shade.
    pub fn unlit(mut self) -> MeshBuilder {
        self.lit = false;
        self
    }

    /// Adds a face with four corners, counter-clockwise as seen from the front. Start at the bottom left, so that an image stands upright.
    pub fn face(&mut self, corners: [Vec3; 4], color: Color) {
        self.face_with_image(corners, color, self.image);
    }

    /// Adds a face with another image from the same sprite sheet. For one frame of `TILES`: `mesh.face_with_image(corners, WHITE, Some(TILES.frame(3, 4, 4)))`.
    ///
    /// # Panics
    ///
    /// Panics if the image is on another texture than the images before it.
    pub fn face_with_image(&mut self, corners: [Vec3; 4], color: Color, image: Option<Image>) {
        self.add(corners, [color; 4], image);
    }

    /// Adds a face with a color at each corner. The colors blend into each other, for soft shadows where walls meet.
    ///
    /// # Panics
    ///
    /// Panics if the image is on another texture than the images before it.
    pub fn face_with_colors(&mut self, corners: [Vec3; 4], colors: [Color; 4], image: Option<Image>) {
        self.add(corners, colors, image);
    }

    fn add(&mut self, corners: [Vec3; 4], colors: [Color; 4], image: Option<Image>) {
        if let (Some(own), Some(other)) = (self.image, image) {
            assert!(
                core::ptr::eq(own.texture, other.texture),
                "a mesh can use one texture. Images over 256 pixels get their own: put these parts in one PNG"
            );
        }
        let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]).fast_direction();
        let in_picture = image.map_or([(0, 0); 4], corners_in_picture);
        for i in [0, 1, 2, 0, 2, 3] {
            let (u, v) = in_picture[i];
            self.corners.push(Corner { at: corners[i], normal, color: colors[i], u, v });
        }
    }

    /// Adds a face whose corners each have a color and a position on the texture. On the texture, 1 is the full width or height. More than 1 repeats a texture that was made with `repeat`.
    pub fn face_with_uvs(&mut self, corners: [(Vec3, Color, Vec2); 4]) {
        let places = corners.map(|(at, ..)| at);
        let normal = (places[1] - places[0]).cross(places[2] - places[0]).fast_direction();
        let to_chip = |v: f32| (v * 1024.0) as i16;
        for (at, color, spot) in [0, 1, 2, 0, 2, 3].map(|i| corners[i]) {
            self.corners.push(Corner { at, normal, color, u: to_chip(spot.x), v: to_chip(spot.y) });
        }
    }

    /// Adds a box between two opposite corners.
    pub fn block(&mut self, low: Vec3, high: Vec3, color: Color) {
        let (left, right) = (low.x, high.x);
        let (floor, top) = (low.y, high.y);
        let (back, front) = (low.z, high.z);
        let sides = [
            [(left, floor, front), (right, floor, front), (right, top, front), (left, top, front)],
            [(right, floor, back), (left, floor, back), (left, top, back), (right, top, back)],
            [(right, floor, front), (right, floor, back), (right, top, back), (right, top, front)],
            [(left, floor, back), (left, floor, front), (left, top, front), (left, top, back)],
            [(left, top, front), (right, top, front), (right, top, back), (left, top, back)],
            [(left, floor, back), (right, floor, back), (right, floor, front), (left, floor, front)],
        ];
        for side in sides {
            self.face(side.map(|(x, y, z)| vec3(x, y, z)), color);
        }
    }

    /// Returns `true` if the mesh has no faces.
    pub fn is_empty(&self) -> bool {
        self.corners.is_empty()
    }

    /// Turns the faces into a list that the graphics chip can read. This takes time, so do not call it in every update.
    ///
    /// Rounds each position, by up to 0.001 in a mesh whose coordinates are at most 60, and by more in a larger one. When two meshes of different size share an edge, a thin gap can show there. Multiples of 1/16 are kept exactly up to 2000, so use them for a shared edge.
    pub fn build(self) -> Mesh {
        let largest = |most: f32, c: &Corner| most.max(c.at.x.abs()).max(c.at.y.abs()).max(c.at.z.abs());
        let scale = scale_for(self.corners.iter().fold(0.0, largest));
        let reach = self.corners.iter().map(|c| c.at.length()).fold(0.0, f32::max);
        let list = in_lines(&self.commands(scale));
        sys::flush_memory(list.as_ptr() as *const u8, size_of_val(&*list));

        let corners = self.corners.len() as u32;
        // One piece with everything, so that `porpoise perf` counts it.
        let whole: Box<[sys::Piece]> = Box::new([sys::Piece {
            start: 0,
            bytes: size_of_val(&*list) as u32,
            corners,
            triangles: corners / 3,
            axis: [0.0; 3],
            near: 0.0,
            lean: 2.0, // more than 1: always drawn, whichever way its faces look
            middle: [0.0; 3],
            radius: reach,
        }]);

        let texture = self.image.map(|image| image.texture);
        let kind =
            part::COLORS | if self.lit { part::NORMALS } else { 0 } | if texture.is_some() { part::TEXTURE } else { 0 };
        let part = sys::Part {
            list: list.as_ptr() as *const u8,
            bytes: size_of_val(&*list) as u32,
            texture: texture.map_or(core::ptr::null(), |t| t as *const _),
            palette: core::ptr::null(),
            color: WHITE.0,
            kind,
            // SAFETY: this `Mesh` holds the box, which never moves.
            pieces: unsafe { &*(&*whole as *const [sys::Piece]) },
        };
        let parts: Box<[sys::Part]> = if self.is_empty() { Box::new([]) } else { Box::new([part]) };
        // SAFETY: the shape points to the parts, and the parts to the list. This `Mesh` holds all three in boxes that never move.
        let shape = Box::new(Shape {
            parts: unsafe { &*(&*parts as *const [sys::Part]) },
            places: core::ptr::null(),
            normals: core::ptr::null(),
            reach,
            scale,
        });
        Mesh { shape, _list: list, _whole: whole, parts }
    }

    fn commands(&self, scale: f32) -> Vec<u8> {
        let to_chip = |v: f32| (nearest(v / scale * 16384.0) as i16).to_be_bytes();
        let mut out = Vec::with_capacity(self.corners.len() * 17 + 64);
        for some in self.corners.chunks(MOST_CORNERS) {
            out.push(TRIANGLES);
            out.extend((some.len() as u16).to_be_bytes());
            // The graphics chip takes clockwise as the front, so swap the last two corners.
            for corner in some.chunks_exact(3).flat_map(|three| [&three[0], &three[2], &three[1]]) {
                out.extend([corner.at.x, corner.at.y, corner.at.z].map(to_chip).as_flattened());
                if self.lit {
                    out.extend([corner.normal.x, corner.normal.y, corner.normal.z].map(|v| (v * 64.0) as i8 as u8));
                }
                out.extend(corner.color.0.to_be_bytes());
                if self.image.is_some() {
                    out.extend(corner.u.to_be_bytes());
                    out.extend(corner.v.to_be_bytes());
                }
            }
        }
        out
    }
}

/// Returns the number to divide positions by, because they are sent as numbers between -2 and 2. It is always a power of two. Meshes of about the same size that touch then round their corners to the same position, and no gap shows between them. When one mesh is more than twice as large as the other, that is certain only for positions that need no rounding. A larger step for all meshes would close that gap, and would bend small meshes.
fn scale_for(largest: f32) -> f32 {
    let mut scale = 1.0 / 1024.0;
    while scale * MOST_SENT < largest {
        scale *= 2.0;
    }
    scale
}

fn nearest(v: f32) -> i32 {
    (v + if v < 0.0 { -0.5 } else { 0.5 }) as i32
}

/// Returns the corners of an image on its texture, counter-clockwise from the bottom left. They are one step inside the edge, so that no neighbor on the sheet shows.
fn corners_in_picture(image: Image) -> [(i16, i16); 4] {
    let [left, top, right, bottom] = image.part.map(|v| (v / 32) as i16); // a full texture is 32768 there, and 1024 in models
    let (left, top, right, bottom) = (left + 1, top + 1, right - 1, bottom - 1);
    [(left, bottom), (right, bottom), (right, top), (left, top)]
}

/// Splits the list into lines of 32 bytes, as the graphics chip reads it. The chip skips zeros at the end.
fn in_lines(bytes: &[u8]) -> Vec<Line> {
    let line = |some: &[u8]| {
        let mut line = Line([0; 32]);
        line.0[..some.len()].copy_from_slice(some);
        line
    };
    bytes.chunks(32).map(line).collect()
}

impl Mesh {
    /// Returns the mesh as a model, to rotate, tint or scale it.
    pub fn model(&self) -> Model {
        // SAFETY: the shape is in a box that never moves, and the frame is finished before a scene and its meshes are removed.
        Model::new(unsafe { &*(&*self.shape as *const Shape) })
    }
    /// Returns `true` if the mesh has no faces.
    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }
}

impl Drop for Mesh {
    fn drop(&mut self) {
        flush();
        sys::wait_graphics();
    }
}

impl Drawable for &Mesh {
    type At = Vec3;
    fn draw_at(self, at: Vec3) {
        if !self.is_empty() {
            self.model().draw_at(at)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{prelude::*, state::state, testing::*};

    /// Returns the corners as the chip gets them: read from the finished list and multiplied by the scale.
    fn sent(mesh: &Mesh) -> Vec<Vec3> {
        let list = unsafe { core::slice::from_raw_parts(mesh.parts[0].list, mesh.parts[0].bytes as usize) };
        let count = u16::from_be_bytes([list[1], list[2]]) as usize;
        let bytes_of_a_corner = 6 + 3 + 4; // position, normal and color
        let place = |corner: &[u8]| {
            let number = |i: usize| i16::from_be_bytes([corner[i], corner[i + 1]]) as f32 * mesh.shape.scale / 16384.0;
            vec3(number(0), number(2), number(4))
        };
        list[3..].chunks_exact(bytes_of_a_corner).take(count).map(place).collect()
    }
    fn block(low: f32, high: f32) -> Mesh {
        let mut mesh = MeshBuilder::new();
        mesh.block(vec3(low, low, low), vec3(high, high, high), WHITE);
        mesh.build()
    }

    it!("sends every corner of a block to where it belongs", {
        let corners = sent(&block(-7.1, 3.0));

        expect(corners.len()).to_be(36);
        for corner in corners {
            for v in [corner.x, corner.y, corner.z] {
                expect((v + 7.1).abs().min((v - 3.0).abs())).to_be_less_than(0.001);
            }
        }
    });
    it!("counts the vertices and triangles of a mesh in what a frame costs", {
        struct World(Mesh);
        impl Scene for World {
            fn draw(&self) {
                camera(Camera::new(vec3(0, 2, 6), vec3(0, 0, 0)));
                draw(&self.0, vec3(0, 0, 0));
            }
        }
        start(World(block(-1.0, 1.0)));

        let counts = state().counts;
        expect((counts.corners, counts.triangles)).to_be((36, 12)); // six sides of two triangles
    });
    it!("keeps a multiple of a sixteenth exactly, in a small mesh and in one of 2000 units", {
        let edge = 3.0 + 1.0 / 16.0;
        for far in [4.0, 100.0, 2000.0] {
            expect(sent(&block(edge, far)).contains(&vec3(edge, edge, edge))).to_be(true);
        }
    });
    it!("moves any other corner by less than 0.001 in a mesh of up to 60 units", {
        for edge in [0.1, 3.3, 7.77, 41.239] {
            let nearest = sent(&block(edge, 60.0)).into_iter().map(|c| (c - vec3(edge, edge, edge)).length());
            expect(nearest.fold(f32::MAX, f32::min)).to_be_less_than(0.0017); // 0.001 on each of the three axes
        }
    });
    it!("sends the shared corner of two meshes to the same spot", {
        let shared = |mesh: Mesh, v: f32| sent(&mesh).into_iter().find(|corner| corner.near(vec3(v, v, v), 0.01));

        let below = shared(block(0.0, 16.3), 16.3).unwrap();
        let above = shared(block(16.3, 24.0), 16.3).unwrap();
        expect(below).to_be(above);

        let small = shared(block(0.0, 0.25), 0.25).unwrap();
        let large = shared(block(0.25, 40.0), 0.25).unwrap();
        expect(small).to_be(large);
    });
}
