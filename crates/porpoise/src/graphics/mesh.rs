//! Shapes built while the game runs: mazes, hills, worlds of blocks. Build them once, and draw them like a model.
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

const TRIANGLES: u8 = 0x90 | 1; // the chip's command, with the layout for models
const MOST_CORNERS: usize = 60_000; // in one command; a multiple of three
const MOST_SENT: f32 = 1.9999; // as a number for the chip

struct Corner {
    at: Vec3,
    normal: Vec3,
    color: Color,
    u: i16,
    v: i16,
}

/// Collects faces. `MeshBuilder::new()` has plain colors, `MeshBuilder::with(BRICKS)` a picture.
pub struct MeshBuilder {
    corners: Vec<Corner>,
    image: Option<Image>,
    lit: bool,
}

/// A finished shape. It is drawn with `draw(&self.maze, place)`, or as `self.maze.model().rotate(20)`.
pub struct Mesh {
    shape: Box<Shape>,
    _list: Vec<Line>,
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
    /// An empty mesh with plain colors.
    pub fn new() -> MeshBuilder {
        MeshBuilder { corners: Vec::new(), image: None, lit: true }
    }

    /// Faces show a picture, or a part of one.
    pub fn with(image: Image) -> MeshBuilder {
        MeshBuilder { image: Some(image), ..MeshBuilder::new() }
    }

    /// Shows colors as they are, without light and shade.
    pub fn unlit(mut self) -> MeshBuilder {
        self.lit = false;
        self
    }

    /// A face with four corners, counter-clockwise as seen from its front. The picture stands upright when they start at the bottom left.
    pub fn face(&mut self, corners: [Vec3; 4], color: Color) {
        self.face_with_image(corners, color, self.image);
    }

    /// The same with another part of the same sheet: `mesh.face_with_image(…, OFF_WHITE, Some(TILES.frame(3, 4, 4)))`.
    pub fn face_with_image(&mut self, corners: [Vec3; 4], color: Color, image: Option<Image>) {
        self.add(corners, [color; 4], image);
    }

    /// A face with a color at each corner, which flow into each other: for soft shadows where walls meet.
    pub fn face_with_colors(&mut self, corners: [Vec3; 4], colors: [Color; 4], image: Option<Image>) {
        self.add(corners, colors, image);
    }

    fn add(&mut self, corners: [Vec3; 4], colors: [Color; 4], image: Option<Image>) {
        if let (Some(own), Some(other)) = (self.image, image) {
            assert!(core::ptr::eq(own.texture, other.texture), "all pictures of a mesh must be on the same sheet");
        }
        let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]).direction();
        let in_picture = image.map_or([(0, 0); 4], corners_in_picture);
        for i in [0, 1, 2, 0, 2, 3] {
            let (u, v) = in_picture[i];
            self.corners.push(Corner { at: corners[i], normal, color: colors[i], u, v });
        }
    }

    /// A face whose corners each have a color and a spot on the picture, where 1 is its whole width. More than 1 repeats it, if its sides are 2, 4, 8, 16 and so on.
    pub fn face_with_uvs(&mut self, corners: [(Vec3, Color, Vec2); 4]) {
        let places = corners.map(|(at, ..)| at);
        let normal = (places[1] - places[0]).cross(places[2] - places[0]).direction();
        let to_chip = |v: f32| (v * 1024.0) as i16;
        for (at, color, spot) in [0, 1, 2, 0, 2, 3].map(|i| corners[i]) {
            self.corners.push(Corner { at, normal, color, u: to_chip(spot.x), v: to_chip(spot.y) });
        }
    }

    /// A box between two opposite corners.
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

    /// Nothing was put into it.
    pub fn is_empty(&self) -> bool {
        self.corners.is_empty()
    }

    /// Turns the faces into a list that the graphics chip reads by itself. This costs some time, so not in every update.
    pub fn build(self) -> Mesh {
        let largest = |most: f32, c: &Corner| most.max(c.at.x.abs()).max(c.at.y.abs()).max(c.at.z.abs());
        let scale = scale_for(self.corners.iter().fold(0.0, largest));
        let reach = self.corners.iter().map(|c| c.at.length()).fold(0.0, f32::max);
        let list = in_lines(&self.commands(scale));
        sys::flush_memory(list.as_ptr() as *const u8, size_of_val(&*list));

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
            pieces: &[],
        };
        let parts: Box<[sys::Part]> = if self.is_empty() { Box::new([]) } else { Box::new([part]) };
        // The shape points at the parts and the parts at the list. All three are in this Mesh, in boxes that never move.
        let shape = Box::new(Shape {
            parts: unsafe { &*(&*parts as *const [sys::Part]) },
            places: core::ptr::null(),
            normals: core::ptr::null(),
            reach,
            scale,
        });
        Mesh { shape, _list: list, parts }
    }

    fn commands(&self, scale: f32) -> Vec<u8> {
        let to_chip = |v: f32| (nearest(v / scale * 16384.0) as i16).to_be_bytes();
        let mut out = Vec::with_capacity(self.corners.len() * 17 + 64);
        for some in self.corners.chunks(MOST_CORNERS) {
            out.push(TRIANGLES);
            out.extend((some.len() as u16).to_be_bytes());
            // The chip takes clockwise as the front, so the last two corners change places.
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

/// Places are sent as numbers between -2 and 2, so they are divided by this. Only powers of two: then meshes of about the same size that touch round their corners to the same spot, and no gap shows between them. When one is more than twice as large, that is only sure for places such as 3 or 0.25, which need no rounding.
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

/// From the bottom left, counter-clockwise. One step inside the edge, so that no neighbour on the sheet shines through.
fn corners_in_picture(image: Image) -> [(i16, i16); 4] {
    let [left, top, right, bottom] = image.part.map(|v| (v / 32) as i16); // a whole texture is 32768 there, and 1024 in models
    let (left, top, right, bottom) = (left + 1, top + 1, right - 1, bottom - 1);
    [(left, bottom), (right, bottom), (right, top), (left, top)]
}

/// The chip reads lists in lines of 32 bytes, and skips zeros at the end.
fn in_lines(bytes: &[u8]) -> Vec<Line> {
    let line = |some: &[u8]| {
        let mut line = Line([0; 32]);
        line.0[..some.len()].copy_from_slice(some);
        line
    };
    bytes.chunks(32).map(line).collect()
}

impl Mesh {
    /// The same as a model, so that it can be turned, tinted and scaled.
    pub fn model(&self) -> Model {
        Model::new(unsafe { &*(&*self.shape as *const Shape) })
    }
    /// Nothing was put into it.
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
    use crate::testing::*;

    /// The corners as the chip gets them: read from the finished list and multiplied by the scale.
    fn sent(mesh: &Mesh) -> Vec<Vec3> {
        let list = unsafe { core::slice::from_raw_parts(mesh.parts[0].list, mesh.parts[0].bytes as usize) };
        let count = u16::from_be_bytes([list[1], list[2]]) as usize;
        let bytes_of_a_corner = 6 + 3 + 4; // place, normal and color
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
