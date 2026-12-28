//! Shapes built while the game runs: mazes, hills, worlds of blocks. Build them once, and draw them like a model.
use crate::{
    colour::Colour,
    draw::{self, Drawable, Image},
    math::*,
    model::{Model, Shape},
    sys,
};
use alloc::{boxed::Box, vec::Vec};

struct Corner {
    at: Place,
    normal: Place,
    colour: Colour,
    u: i16,
    v: i16,
}
/// Collects faces. `Mesh::new()` has plain colours, `Mesh::with(BRICKS)` a picture.
pub struct Mesh {
    corners: Vec<Corner>,
    image: Option<Image>,
    lit: bool,
}
/// A finished shape. It is drawn with `draw(&self.maze, place)`, or as `self.maze.model().turn(20)`.
pub struct Solid {
    shape: Box<Shape>,
    _list: Vec<Line>,
    parts: Box<[sys::Part]>,
}
#[repr(C, align(32))]
#[derive(Clone, Copy)]
struct Line([u8; 32]);

impl Default for Mesh {
    fn default() -> Mesh {
        Mesh::new()
    }
}
impl Mesh {
    pub fn new() -> Mesh {
        Mesh { corners: Vec::new(), image: None, lit: true }
    }
    /// Faces show a picture, or a part of one.
    pub fn with(image: Image) -> Mesh {
        Mesh { image: Some(image), ..Mesh::new() }
    }
    /// Shows colours as they are, without light and shade.
    pub fn unlit(mut self) -> Mesh {
        self.lit = false;
        self
    }
    /// A face with four corners, counter-clockwise as seen from its front. The picture stands upright when they start at the bottom left.
    pub fn face(&mut self, corners: [Place; 4], colour: Colour) {
        self.face_with(corners, colour, self.image);
    }
    /// The same with another part of the same sheet: `mesh.face_with(…, WHITE, Some(TILES.frame(3, 4, 4)))`.
    pub fn face_with(&mut self, corners: [Place; 4], colour: Colour, image: Option<Image>) {
        let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]).direction();
        let [left, top, right, bottom] = image.map_or([0; 4], |i| i.part.map(|v| (v / 32) as i16)); // from 32768 to 1024 for a whole texture
        let inside = if image.is_some() { 1 } else { 0 };
        let (left, top, right, bottom) = (left + inside, top + inside, right - inside, bottom - inside);
        let uv = [(left, bottom), (right, bottom), (right, top), (left, top)];
        for i in [0, 1, 2, 0, 2, 3] {
            self.corners.push(Corner { at: corners[i], normal, colour, u: uv[i].0, v: uv[i].1 });
        }
    }
    /// A box between two opposite corners.
    pub fn block(&mut self, low: Place, high: Place, colour: Colour) {
        let p = |x: bool, y: bool, z: bool| {
            place(if x { high.x } else { low.x }, if y { high.y } else { low.y }, if z { high.z } else { low.z })
        };
        for face in [
            [p(false, false, true), p(true, false, true), p(true, true, true), p(false, true, true)],
            [p(true, false, false), p(false, false, false), p(false, true, false), p(true, true, false)],
            [p(true, false, true), p(true, false, false), p(true, true, false), p(true, true, true)],
            [p(false, false, false), p(false, false, true), p(false, true, true), p(false, true, false)],
            [p(false, true, true), p(true, true, true), p(true, true, false), p(false, true, false)],
            [p(false, false, false), p(true, false, false), p(true, false, true), p(false, false, true)],
        ] {
            self.face(face, colour);
        }
    }
    pub fn is_empty(&self) -> bool {
        self.corners.is_empty()
    }
    /// Turns the faces into a list that the graphics chip reads by itself. This costs some time, so not in every update.
    pub fn build(self) -> Solid {
        let most =
            self.corners.iter().flat_map(|c| [c.at.x.abs(), c.at.y.abs(), c.at.z.abs()]).fold(0.001f32, f32::max);
        let scale = most / 1.9999;
        let grow = 16384.0 / scale;
        let reach = self.corners.iter().map(|c| c.at.dot(c.at)).fold(0.0f32, f32::max).root();
        let texture = self.image.map(|i| i.texture);
        let each = 6 + if self.lit { 3 } else { 0 } + 4 + if texture.is_some() { 4 } else { 0 };
        let mut bytes = Vec::with_capacity(self.corners.len() * each + 64);
        for some in self.corners.chunks(60_000) {
            bytes.push(0x91);
            bytes.extend((some.len() as u16).to_be_bytes());
            for three in some.chunks_exact(3) {
                for c in [&three[0], &three[2], &three[1]] {
                    for v in [c.at.x, c.at.y, c.at.z] {
                        bytes.extend(((v * grow) as i16).to_be_bytes());
                    }
                    if self.lit {
                        for v in [c.normal.x, c.normal.y, c.normal.z] {
                            bytes.push((v * 64.0) as i8 as u8);
                        }
                    }
                    bytes.extend(c.colour.0.to_be_bytes());
                    if texture.is_some() {
                        bytes.extend(c.u.to_be_bytes());
                        bytes.extend(c.v.to_be_bytes());
                    }
                }
            }
        }
        let list: Vec<Line> = bytes
            .chunks(32)
            .map(|some| {
                let mut line = Line([0; 32]);
                line.0[..some.len()].copy_from_slice(some);
                line
            })
            .collect();
        sys::flush_memory(list.as_ptr() as *const u8, list.len() * 32);
        let part = sys::Part {
            list: list.as_ptr() as *const u8,
            bytes: (list.len() * 32) as u32,
            texture: texture.map_or(core::ptr::null(), |t| t as *const _),
            colour: !0,
            kind: 2 | self.lit as u32 | if texture.is_some() { 4 } else { 0 },
        };
        let parts: Box<[sys::Part]> = if self.corners.is_empty() { Box::new([]) } else { Box::new([part]) };
        let shape = Box::new(Shape { parts: unsafe { &*(&*parts as *const [sys::Part]) }, reach, scale }); // the parts live as long as the shape: both are in this Solid
        Solid { shape, _list: list, parts }
    }
}
impl Solid {
    pub fn model(&self) -> Model {
        Model::new(unsafe { &*(&*self.shape as *const Shape) })
    }
    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }
}
impl Drop for Solid {
    fn drop(&mut self) {
        draw::flush();
        sys::wait_graphics();
    }
}
impl Drawable for &Solid {
    type At = Place;
    fn draw_at(self, at: Place) {
        if !self.is_empty() {
            self.model().draw_at(at)
        }
    }
}
