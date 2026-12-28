//! The eye: where it is, what it looks at, and what can be seen from there.
use super::{
    colour::{Colour, rgb},
    queue::flush,
};
use crate::{math::*, state::kit, sys};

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
    pub(super) ready: bool,
}

impl Default for View {
    fn default() -> View {
        View { matrix: Matrix::STILL, zoom: point(1, 1), edges: [point(0, 0); 2], near: 0.5, far: 200.0, ready: false }
    }
}

/// Looks into the world. Models drawn after this are seen from here.
pub fn camera(camera: Camera) {
    flush();
    let Camera { near, far, .. } = camera;
    let half = camera.angle / 2.0;
    let zoom_y = half.cosine() / half.sine();
    let zoom_x = zoom_y * 480.0 / 640.0;
    let matrix = Matrix::looking(camera.eye, camera.at, camera.up);
    kit().view =
        View { matrix, zoom: point(zoom_x, zoom_y), edges: [edge(zoom_x), edge(zoom_y)], near, far, ready: true };

    let depth = far - near;
    let projection = [
        [zoom_x, 0.0, 0.0, 0.0],
        [0.0, zoom_y, 0.0, 0.0],
        [0.0, 0.0, -near / depth, -far * near / depth],
        [0.0, 0.0, -1.0, 0.0],
    ];
    let light = matrix.turn(camera.light.direction());
    let direction = [light.x, light.y, light.z];
    sys::space(&projection, &sys::Light { direction, colour: camera.sun.0, ambient: camera.shade.0 });
    if let Some((from, to, colour)) = camera.fog {
        sys::fog(from, to, near, far, colour.0);
    }
}

/// The slope of one edge of the picture, one long. With it, `sees` knows how far outside something is.
fn edge(zoom: f32) -> Point {
    point(zoom, 1.0) / (zoom * zoom + 1.0).root()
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
