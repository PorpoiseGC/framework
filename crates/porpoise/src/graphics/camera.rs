//! The eye: where it is, what it looks at, and what can be seen from there.
use super::{
    colour::{Colour, rgb},
    queue::flush,
    shapes::page_width,
};
use crate::{math::*, state::state, sys};

#[derive(Clone, Copy)]
enum From {
    /// Far away, so its light comes from one direction everywhere.
    Far(Place),
    /// A place in the world.
    Near(Place),
    /// Where the eye is.
    Eye,
}

#[derive(Clone, Copy)]
struct Lamp {
    from: From,
    colour: Colour,
}

impl Lamp {
    const FAR: f32 = 1e4;

    fn seen(&self, matrix: &Matrix) -> sys::Lamp {
        let Place { x, y, z } = match self.from {
            From::Far(way) => matrix.turn(way.direction()) * Lamp::FAR,
            From::Near(at) => matrix.apply(at),
            From::Eye => place(0, 0, Lamp::FAR),
        };
        sys::Lamp { place: [x, y, z], colour: self.colour.0 }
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
    lamps: [Lamp; sys::MOST_LAMPS],
    lamp_count: usize,
    pub shade: Colour,
    pub fog: Option<(f32, f32, Colour)>,
    pub middle: Point,
}

impl Camera {
    /// An eye at one place that looks at another.
    pub fn new(eye: Place, at: Place) -> Camera {
        Camera {
            eye,
            at,
            up: place(0, 1, 0),
            angle: 45.0,
            near: 0.5,
            far: 200.0,
            lamps: [Lamp { from: From::Far(place(-0.45, 0.8, 0.45)), colour: rgb(255, 250, 235) }; sys::MOST_LAMPS],
            lamp_count: 1,
            shade: rgb(70, 74, 96),
            fog: None,
            middle: point(page_width() / 2.0, 240),
        }
    }
    /// How much it sees from top to bottom, in degrees. Less brings things nearer, like a zoom.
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
    /// Where on the screen the place it looks at is, for a picture that leaves room for words.
    pub fn middle(mut self, at: Point) -> Camera {
        self.middle = at;
        self
    }
    /// Far things turn into this colour.
    pub fn fog(mut self, from: f32, to: f32, colour: Colour) -> Camera {
        self.fog = Some((from, to, colour));
        self
    }
    /// Which way the light comes from, its colour, and the colour of the shade.
    pub fn light(self, from: Place, sun: Colour, shade: Colour) -> Camera {
        self.dark(shade).sun(from, sun)
    }
    /// No light yet, only the colour of the shade. Then up to three of the lights below.
    pub fn dark(mut self, shade: Colour) -> Camera {
        self.shade = shade;
        self.lamp_count = 0;
        self
    }
    /// A light from far away, which comes from this direction everywhere.
    pub fn sun(self, from: Place, colour: Colour) -> Camera {
        self.add(From::Far(from), colour)
    }
    /// A light at a place in the world. Across a large face it falls off.
    pub fn lamp(self, at: Place, colour: Colour) -> Camera {
        self.add(From::Near(at), colour)
    }
    /// A light that comes from the eye.
    pub fn headlight(self, colour: Colour) -> Camera {
        self.add(From::Eye, colour)
    }
    fn add(mut self, from: From, colour: Colour) -> Camera {
        if self.lamp_count < sys::MOST_LAMPS {
            self.lamps[self.lamp_count] = Lamp { from, colour };
            self.lamp_count += 1;
        }
        self
    }
}

impl Camera {
    /// The line from the eye through a point on the screen. `ray_through` does this for the camera that is in use.
    pub fn ray_through(&self, at: Point) -> Ray {
        View::of(self).ray_through(at)
    }

    /// Where this camera shows a place in the world. `on_screen` does this for the camera that is in use.
    pub fn on_screen(&self, at: Place) -> Option<Point> {
        View::of(self).on_screen(at)
    }
}

/// The camera as numbers, worked out once.
#[derive(Clone, Copy)]
pub struct View {
    pub matrix: Matrix,
    /// How many pixels something is wide and high that is as large as it is far away.
    zoom: Point,
    middle: Point,
    /// The four sides of what can be seen, as directions that point outwards. The eye is at 0.
    pub(super) sides: [Place; 4],
    near: f32,
    far: f32,
    pub(super) ready: bool,
}

impl Default for View {
    fn default() -> View {
        View {
            matrix: Matrix::STILL,
            zoom: point(320, 240),
            middle: point(320, 240),
            sides: [place(0, 0, 0); 4],
            near: 0.5,
            far: 200.0,
            ready: false,
        }
    }
}

/// Looks into the world. Models drawn after this are seen from here.
pub fn camera(camera: Camera) {
    flush();
    let view = View::of(&camera);
    let View { near, far, .. } = view;
    let (zoom, middle) = view.in_halves();
    let depth = far - near;
    let projection = [
        [zoom.x, 0.0, -middle.x, 0.0],
        [0.0, zoom.y, -middle.y, 0.0],
        [0.0, 0.0, -near / depth, -far * near / depth],
        [0.0, 0.0, -1.0, 0.0],
    ];
    let lamps = camera.lamps.map(|lamp| lamp.seen(&view.matrix));
    sys::space(&projection, &lamps[..camera.lamp_count], camera.shade.0);
    if let Some((from, to, colour)) = camera.fog {
        sys::fog(from, to, near, far, colour.0);
    }
    state().view = view;
}

impl View {
    pub fn of(camera: &Camera) -> View {
        let half = camera.angle / 2.0;
        let zoom = 240.0 * half.cosine() / half.sine();
        // A wide TV stretches the page back, so there a pixel of the page is as wide as it is high too.
        let mut view = View {
            matrix: Matrix::looking(camera.eye, camera.at, camera.up),
            zoom: point(zoom, zoom),
            middle: camera.middle,
            sides: [place(0, 0, 0); 4],
            near: camera.near,
            far: camera.far,
            ready: true,
        };
        let (zoom, middle) = view.in_halves();
        view.sides = [
            place(zoom.x, 0, 1.0 - middle.x),
            place(-zoom.x, 0, 1.0 + middle.x),
            place(0, zoom.y, 1.0 - middle.y),
            place(0, -zoom.y, 1.0 + middle.y),
        ]
        .map(Place::direction);
        view
    }

    /// The zoom and the middle as the chip wants them: -1 and 1 are the edges of the screen, and up is positive.
    fn in_halves(&self) -> (Point, Point) {
        let wide = page_width() / 2.0;
        (point(self.zoom.x / wide, self.zoom.y / 240.0), point(self.middle.x / wide - 1.0, 1.0 - self.middle.y / 240.0))
    }

    /// Where on the screen something is that is already seen from the camera, and in front of it.
    pub(super) fn project(&self, seen: Place) -> Point {
        self.middle + point(-seen.x / seen.z * self.zoom.x, seen.y / seen.z * self.zoom.y)
    }

    fn on_screen(&self, at: Place) -> Option<Point> {
        let seen = self.matrix.apply(at);
        (seen.z < -self.near).then(|| self.project(seen))
    }

    fn ray_through(&self, at: Point) -> Ray {
        let from_middle = at - self.middle;
        let seen = place(from_middle.x / self.zoom.x, -from_middle.y / self.zoom.y, -1.0);
        Ray { from: self.matrix.undo(place(0, 0, 0)), way: self.matrix.turn_back(seen).direction() }
    }

    /// Whether a ball could be in the picture. `at` is already seen from the camera.
    pub(crate) fn sees(&self, at: Place, reach: f32) -> bool {
        let ahead = -at.z;
        ahead + reach > self.near && ahead - reach < self.far && self.sides.iter().all(|side| at.dot(*side) < reach)
    }
}

/// Where a place in the world is on the screen, or `None` when it is behind the eye.
pub fn on_screen(at: Place) -> Option<Point> {
    state().view.on_screen(at)
}

/// A straight line from somewhere into the world: what a shot or a pointer goes along. `way` is one long.
#[derive(Clone, Copy, Debug)]
pub struct Ray {
    pub from: Place,
    pub way: Place,
}

/// The line from the eye through a point on the screen, to find out what is under a pointer.
pub fn ray_through(at: Point) -> Ray {
    state().view.ray_through(at)
}
