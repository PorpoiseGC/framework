//! The eye: where it is, what it looks at, and what can be seen from there.
use super::{
    color::{Color, rgb},
    queue::flush,
    shapes::page_width,
};
use crate::{math::*, state::state, sys};

#[derive(Clone, Copy)]
enum From {
    /// Far away, so its light comes from one direction everywhere.
    Far(Vec3),
    /// A place in the world.
    Near(Vec3),
    /// Where the eye is.
    Eye,
}

#[derive(Clone, Copy)]
struct Lamp {
    from: From,
    color: Color,
}

impl Lamp {
    const FAR: f32 = 1e4;

    fn seen(&self, matrix: &Matrix) -> sys::Lamp {
        let Vec3 { x, y, z } = match self.from {
            From::Far(way) => matrix.rotate(way.direction()) * Lamp::FAR,
            From::Near(at) => matrix.transform_point(at),
            From::Eye => vec3(0, 0, Lamp::FAR),
        };
        sys::Lamp { place: [x, y, z], color: self.color.0 }
    }
}

/// Where the eye is, what it looks at, and the light.
#[derive(Clone, Copy)]
pub struct Camera {
    pub eye: Vec3,
    pub at: Vec3,
    pub up: Vec3,
    pub fov: f32,
    pub near: f32,
    pub far: f32,
    lamps: [Lamp; sys::MOST_LAMPS],
    lamp_count: usize,
    pub shade: Color,
    pub fog: Option<(f32, f32, Color)>,
    pub screen_center: Vec2,
}

impl Camera {
    /// An eye at one place that looks at another.
    pub fn new(eye: Vec3, at: Vec3) -> Camera {
        Camera {
            eye,
            at,
            up: vec3(0, 1, 0),
            fov: 45.0,
            near: 0.5,
            far: 200.0,
            lamps: [Lamp { from: From::Far(vec3(-0.45, 0.8, 0.45)), color: rgb(255, 250, 235) }; sys::MOST_LAMPS],
            lamp_count: 1,
            shade: rgb(70, 74, 96),
            fog: None,
            screen_center: vec2(page_width() / 2.0, 240),
        }
    }
    /// How much it sees from top to bottom, in degrees. Less brings things nearer, like a zoom.
    pub fn fov(mut self, degrees: f32) -> Camera {
        self.fov = degrees;
        self
    }
    /// How near and how far things are still drawn.
    pub fn range(mut self, near: f32, far: f32) -> Camera {
        self.near = near;
        self.far = far;
        self
    }
    /// Where on the screen the place it looks at is, for a picture that leaves room for words.
    pub fn screen_center(mut self, at: Vec2) -> Camera {
        self.screen_center = at;
        self
    }
    /// Far things turn into this color.
    pub fn fog(mut self, from: f32, to: f32, color: Color) -> Camera {
        self.fog = Some((from, to, color));
        self
    }
    /// Which way the light comes from, its color, and the color of the shade.
    pub fn light(self, from: Vec3, sun: Color, shade: Color) -> Camera {
        self.ambient(shade).sun(from, sun)
    }
    /// No light yet, only the color of the shade. Then up to three of the lights below.
    pub fn ambient(mut self, shade: Color) -> Camera {
        self.shade = shade;
        self.lamp_count = 0;
        self
    }
    /// A light from far away, which comes from this direction everywhere.
    pub fn sun(self, from: Vec3, color: Color) -> Camera {
        self.add(From::Far(from), color)
    }
    /// A light at a place in the world. Across a large face it falls off.
    pub fn lamp(self, at: Vec3, color: Color) -> Camera {
        self.add(From::Near(at), color)
    }
    /// A light that comes from the eye.
    pub fn headlight(self, color: Color) -> Camera {
        self.add(From::Eye, color)
    }
    fn add(mut self, from: From, color: Color) -> Camera {
        if self.lamp_count < sys::MOST_LAMPS {
            self.lamps[self.lamp_count] = Lamp { from, color };
            self.lamp_count += 1;
        }
        self
    }
}

impl Camera {
    /// The line from the eye through a point on the screen. `ray_through` does this for the camera that is in use.
    pub fn ray_through(&self, at: Vec2) -> Ray {
        View::of(self).ray_through(at)
    }

    /// Where this camera shows a place in the world. `world_to_screen` does this for the camera that is in use.
    pub fn world_to_screen(&self, at: Vec3) -> Option<Vec2> {
        View::of(self).world_to_screen(at)
    }
}

/// The camera as numbers, worked out once.
#[derive(Clone, Copy)]
pub struct View {
    pub matrix: Matrix,
    /// How many pixels something is wide and high that is as large as it is far away.
    zoom: Vec2,
    screen_center: Vec2,
    /// The four sides of what can be seen, as directions that point outwards. The eye is at 0.
    pub(super) sides: [Vec3; 4],
    near: f32,
    far: f32,
    pub(super) ready: bool,
}

impl Default for View {
    fn default() -> View {
        View {
            matrix: Matrix::STILL,
            zoom: vec2(320, 240),
            screen_center: vec2(320, 240),
            sides: [vec3(0, 0, 0); 4],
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
    if let Some((from, to, color)) = camera.fog {
        sys::fog(from, to, near, far, color.0);
    }
    state().view = view;
}

impl View {
    pub fn of(camera: &Camera) -> View {
        let half = camera.fov / 2.0;
        let zoom = 240.0 * half.cos_degrees() / half.sin_degrees();
        // A wide TV stretches the page back, so there a pixel of the page is as wide as it is high too.
        let mut view = View {
            matrix: Matrix::look_at(camera.eye, camera.at, camera.up),
            zoom: vec2(zoom, zoom),
            screen_center: camera.screen_center,
            sides: [vec3(0, 0, 0); 4],
            near: camera.near,
            far: camera.far,
            ready: true,
        };
        let (zoom, middle) = view.in_halves();
        view.sides = [
            vec3(zoom.x, 0, 1.0 - middle.x),
            vec3(-zoom.x, 0, 1.0 + middle.x),
            vec3(0, zoom.y, 1.0 - middle.y),
            vec3(0, -zoom.y, 1.0 + middle.y),
        ]
        .map(Vec3::direction);
        view
    }

    /// The zoom and the middle as the chip wants them: -1 and 1 are the edges of the screen, and up is positive.
    fn in_halves(&self) -> (Vec2, Vec2) {
        let wide = page_width() / 2.0;
        (
            vec2(self.zoom.x / wide, self.zoom.y / 240.0),
            vec2(self.screen_center.x / wide - 1.0, 1.0 - self.screen_center.y / 240.0),
        )
    }

    /// Where on the screen something is that is already seen from the camera, and in front of it.
    pub(super) fn project(&self, seen: Vec3) -> Vec2 {
        self.screen_center + vec2(-seen.x / seen.z * self.zoom.x, seen.y / seen.z * self.zoom.y)
    }

    fn world_to_screen(&self, at: Vec3) -> Option<Vec2> {
        let seen = self.matrix.transform_point(at);
        (seen.z < -self.near).then(|| self.project(seen))
    }

    fn ray_through(&self, at: Vec2) -> Ray {
        let from_middle = at - self.screen_center;
        let seen = vec3(from_middle.x / self.zoom.x, -from_middle.y / self.zoom.y, -1.0);
        Ray {
            origin: self.matrix.inverse_transform_point(vec3(0, 0, 0)),
            direction: self.matrix.inverse_rotate(seen).direction(),
        }
    }

    /// Whether a ball could be in the picture. `at` is already seen from the camera.
    pub(crate) fn sees(&self, at: Vec3, reach: f32) -> bool {
        let ahead = -at.z;
        ahead + reach > self.near && ahead - reach < self.far && self.sides.iter().all(|side| at.dot(*side) < reach)
    }
}

/// Where a place in the world is on the screen, or `None` when it is behind the eye.
pub fn world_to_screen(at: Vec3) -> Option<Vec2> {
    state().view.world_to_screen(at)
}

/// A straight line from somewhere into the world: what a shot or a pointer goes along. `direction` is one long.
#[derive(Clone, Copy, Debug)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

/// The line from the eye through a point on the screen, to find out what is under a pointer.
pub fn ray_through(at: Vec2) -> Ray {
    state().view.ray_through(at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    it!("looks up through the upper half of the screen, and to the right through the right half", {
        let camera = Camera::new(vec3(0, 0, 10), vec3(0, 0, 0)).fov(90.0);
        let way = |x: i32, y: i32| camera.ray_through(vec2(x, y)).direction;
        expect(way(320, 240).z).to_be_close_to(-1);
        let half = 0.5f32.sqrt();
        expect(way(320, 0).y).to_be_close_to(half);
        expect(way(320, 480).y).to_be_close_to(-half);
        expect(way(560, 240).x).to_be_close_to(half);
        expect(way(80, 240).x).to_be_close_to(-half);
    });

    it!("finds each place again through the point of the screen where it shows", {
        let camera = Camera::new(vec3(3, 5, 12), vec3(1, 0, -2)).screen_center(vec2(200, 300));
        for place in [vec3(0, 0, 0), vec3(2, 3, -4), vec3(-3, -1, 5)] {
            let Ray { origin, direction } = camera.ray_through(camera.world_to_screen(place).unwrap());
            let found = origin + direction * (place - origin).length();
            expect((found - place).length()).to_be_close_to(0);
        }
        expect(camera.world_to_screen(vec3(5, 10, 26)).is_none()).to_be(true);
    });
}
