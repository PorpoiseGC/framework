//! Models: things with depth. Their commands were made on the Mac, so the console only says where they go.
use crate::{
    colour::*,
    draw::{self, Drawable},
    math::*,
    state::kit,
    sys,
};

/// A model from the `assets` folder. `reach` is how far it goes from its middle.
#[derive(Debug)]
pub struct Shape {
    pub parts: &'static [sys::Part],
    pub reach: f32,
    pub scale: f32,
}
#[derive(Clone, Copy)]
pub struct Model {
    shape: &'static Shape,
    scale: Place,
    turn: Place,
    tint: Colour,
    blend: i32,
}

impl Model {
    pub const fn new(shape: &'static Shape) -> Model {
        Model {
            shape,
            scale: Place { x: 1.0, y: 1.0, z: 1.0 },
            turn: Place { x: 0.0, y: 0.0, z: 0.0 },
            tint: Colour(!0),
            blend: sys::SOLID,
        }
    }
    pub fn scale(mut self, by: f32) -> Model {
        self.scale = self.scale * by;
        self
    }
    /// Longer in one direction than in another.
    pub fn stretch(mut self, x: f32, y: f32, z: f32) -> Model {
        self.scale = place(self.scale.x * x, self.scale.y * y, self.scale.z * z);
        self
    }
    /// Turned about its upright axis, in degrees.
    pub fn turn(mut self, degrees: f32) -> Model {
        self.turn.y += degrees;
        self
    }
    /// Nose down.
    pub fn tilt(mut self, degrees: f32) -> Model {
        self.turn.x += degrees;
        self
    }
    pub fn roll(mut self, degrees: f32) -> Model {
        self.turn.z += degrees;
        self
    }
    pub fn tint(mut self, colour: Colour) -> Model {
        self.tint = colour;
        self
    }
    /// Less than 1 lets you see through it. Draw those last.
    pub fn fade(mut self, amount: f32) -> Model {
        self.tint = self.tint.fade(amount);
        self.blend = if amount < 1.0 { sys::NORMAL } else { sys::SOLID };
        self
    }
    pub fn glow(mut self) -> Model {
        self.blend = sys::GLOW;
        self
    }
}

/// Where the eye is, what it looks at, and the light.
#[derive(Clone, Copy)]
pub struct Camera {
    pub eye: Place,
    pub at: Place,
    pub up: Place,
    pub angle: f32,
    pub near: f32,
    pub far: f32,
    pub light: Place,
    pub sun: Colour,
    pub shade: Colour,
    pub fog: Option<(f32, f32, Colour)>,
}
impl Camera {
    pub fn new(eye: Place, at: Place) -> Camera {
        Camera {
            eye,
            at,
            up: place(0, 1, 0),
            angle: 45.0,
            near: 0.5,
            far: 200.0,
            light: place(-0.45, 0.8, 0.45),
            sun: rgb(255, 250, 235),
            shade: rgb(70, 74, 96),
            fog: None,
        }
    }
    pub fn angle(mut self, degrees: f32) -> Camera {
        self.angle = degrees;
        self
    }
    /// How near and how far things are still drawn.
    pub fn range(mut self, near: f32, far: f32) -> Camera {
        self.near = near;
        self.far = far;
        self
    }
    /// Far things turn into this colour.
    pub fn fog(mut self, from: f32, to: f32, colour: Colour) -> Camera {
        self.fog = Some((from, to, colour));
        self
    }
    /// Which way the light comes from, its colour, and the colour of the shade.
    pub fn light(mut self, from: Place, sun: Colour, shade: Colour) -> Camera {
        self.light = from;
        self.sun = sun;
        self.shade = shade;
        self
    }
}

/// The camera as numbers, worked out once.
#[derive(Clone, Copy)]
pub struct View {
    pub matrix: Matrix,
    zoom: Point,
    edges: [Point; 2],
    near: f32,
    far: f32,
    ready: bool,
}
impl Default for View {
    fn default() -> View {
        View { matrix: Matrix::STILL, zoom: point(1, 1), edges: [point(0, 0); 2], near: 0.5, far: 200.0, ready: false }
    }
}

/// Looks into the world. Models drawn after this are seen from here.
pub fn camera(c: Camera) {
    draw::flush();
    let (sine, cosine) = ((c.angle / 2.0).sine(), (c.angle / 2.0).cosine());
    let y = cosine / sine;
    let x = y * 480.0 / 640.0;
    let matrix = Matrix::looking(c.eye, c.at, c.up);
    let depth = c.far - c.near;
    let side = |zoom: f32| point(zoom, 1.0) / (zoom * zoom + 1.0).root(); // how far something is from the edge of the picture
    kit().view = View { matrix, zoom: point(x, y), edges: [side(x), side(y)], near: c.near, far: c.far, ready: true };
    let light = matrix.turn(c.light.direction());
    sys::space(
        &[
            [x, 0.0, 0.0, 0.0],
            [0.0, y, 0.0, 0.0],
            [0.0, 0.0, -c.near / depth, -c.far * c.near / depth],
            [0.0, 0.0, -1.0, 0.0],
        ],
        &sys::Light { direction: [light.x, light.y, light.z], colour: c.sun.0, ambient: c.shade.0 },
    );
    if let Some((from, to, colour)) = c.fog {
        sys::fog(from, to, c.near, c.far, colour.0);
    }
}

impl View {
    /// Whether a ball could be in the picture. `at` is already seen from the camera.
    pub(crate) fn sees(&self, at: Place, reach: f32) -> bool {
        let ahead = -at.z;
        ahead + reach > self.near
            && ahead - reach < self.far
            && at.x.abs() * self.edges[0].x - ahead * self.edges[0].y < reach
            && at.y.abs() * self.edges[1].x - ahead * self.edges[1].y < reach
    }
}
/// Where a place in the world is on the screen, or `None` when it is behind the eye.
pub fn on_screen(at: Place) -> Option<Point> {
    let view = &kit().view;
    let seen = view.matrix.apply(at);
    (seen.z < -view.near)
        .then(|| point(320.0 - seen.x / seen.z * view.zoom.x * 320.0, 240.0 + seen.y / seen.z * view.zoom.y * 240.0))
}

impl Drawable for Model {
    type At = Place;
    fn draw_at(self, at: Place) {
        #[cfg(not(target_os = "none"))]
        sys::note_model(self.shape as *const Shape as usize, at);
        let kit = kit();
        let s = self.scale;
        if !kit.view.ready {
            sys::stop("There is no camera yet. Call camera(…) before drawing models", file!(), line!());
        }
        let middle = kit.view.matrix.apply(at);
        if !kit.view.sees(middle, self.shape.reach * s.x.abs().max(s.y.abs()).max(s.z.abs())) {
            kit.counts.hidden += 1;
            return;
        }
        draw::flush();
        let turned = kit.view.matrix.after(&Matrix::turned(self.turn.x, self.turn.y, self.turn.z, at));
        let widen = |by: Place| {
            Matrix(core::array::from_fn(|r| {
                let row = turned.0[r];
                [row[0] * by.x, row[1] * by.y, row[2] * by.z, row[3]]
            }))
        };
        let size = self.shape.scale;
        let place = widen(point3(s.x * size, s.y * size, s.z * size));
        let normals = widen(point3(1.0 / s.x, 1.0 / s.y, 1.0 / s.z)); // so they stay one long: the chip does not do that by itself
        kit.counts.models += self.shape.parts.len() as u32;
        sys::parts(&place.0, &normals.0, self.shape.parts, self.tint.0, self.blend);
    }
}
fn point3(x: f32, y: f32, z: f32) -> Place {
    Place { x, y, z }
}
