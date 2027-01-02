//! Set where the camera is, what it looks at and what lights the world.
use super::{
    color::{Color, rgb},
    queue::flush,
    shapes::page_width,
};
use crate::{math::*, state::state, sys};

const CHIP_FAR: f32 = 4.0; // times the far distance of the camera. The depth buffer stays as exact, because almost only `near` counts there

#[derive(Clone, Copy)]
enum From {
    /// The direction that the light comes from everywhere, as from the sun.
    Far(Vec3),
    /// A position in the world.
    Near(Vec3),
    /// The position of the camera.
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

/// A camera: its position, what it looks at, and the light.
#[derive(Clone, Copy)]
pub struct Camera {
    /// The position of the camera.
    pub eye: Vec3,
    /// The position that it looks at.
    pub at: Vec3,
    /// The direction that is up on the screen. The default is (0, 1, 0).
    pub up: Vec3,
    /// The angle that it sees from top to bottom, in degrees.
    pub fov: f32,
    /// The nearest distance that is drawn.
    pub near: f32,
    /// The farthest distance that is drawn.
    pub far: f32,
    lamps: [Lamp; sys::MOST_LAMPS],
    lamp_count: usize,
    /// The color of what no light reaches.
    pub shade: Color,
    /// The distance where the fog starts, the distance where it hides everything, and its color.
    pub fog: Option<(f32, f32, Color)>,
    /// The point on the screen where the position that it looks at appears.
    pub screen_center: Vec2,
}

impl Camera {
    /// Returns a camera at one position that looks at another, with one white sun.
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
    /// Sets the angle that the camera sees from top to bottom, in degrees. A smaller angle zooms in. The default is 45.
    pub fn fov(mut self, degrees: f32) -> Camera {
        self.fov = degrees;
        self
    }
    /// Sets the nearest and the farthest distance that is drawn. The defaults are 0.5 and 200.
    ///
    /// `far` is not an exact edge. Porpoise leaves out a model, or a piece of a large model, that is clearly beyond `far`, and draws the others completely. The graphics chip cuts everything at four times `far`.
    ///
    /// Triangles that cross `near` are slow: choose a `near` that no detailed model reaches.
    pub fn range(mut self, near: f32, far: f32) -> Camera {
        self.near = near;
        self.far = far;
        self
    }
    /// Sets the point on the screen where the position that the camera looks at appears. The default is the middle. Use it to leave space for text.
    pub fn screen_center(mut self, at: Vec2) -> Camera {
        self.screen_center = at;
        self
    }
    /// Adds fog, which starts at the distance `from` and hides everything from the distance `to`.
    pub fn fog(mut self, from: f32, to: f32, color: Color) -> Camera {
        self.fog = Some((from, to, color));
        self
    }
    /// Replaces all lights with one sun. `from` is the direction that its light comes from, and `shade` the color of what it does not reach.
    pub fn light(self, from: Vec3, sun: Color, shade: Color) -> Camera {
        self.ambient(shade).sun(from, sun)
    }
    /// Removes all lights and sets the color of the shade. Add up to three lights after it.
    pub fn ambient(mut self, shade: Color) -> Camera {
        self.shade = shade;
        self.lamp_count = 0;
        self
    }
    /// Adds a light that comes from one direction everywhere. A camera has at most three lights, and more are ignored.
    pub fn sun(self, from: Vec3, color: Color) -> Camera {
        self.add(From::Far(from), color)
    }
    /// Adds a light at a position in the world. It does not get weaker with distance. Porpoise calculates light at each vertex, so divide large faces near a lamp. A camera has at most three lights, and more are ignored.
    pub fn lamp(self, at: Vec3, color: Color) -> Camera {
        self.add(From::Near(at), color)
    }
    /// Adds a light at the position of the camera. A camera has at most three lights, and more are ignored.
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
    /// Returns the ray from this camera through a point on the screen. The function `ray_through` does this for the camera in use.
    pub fn ray_through(&self, at: Vec2) -> Ray {
        View::of(self).ray_through(at)
    }

    /// Returns the point on the screen where this camera shows a position, or `None` if it is behind the camera. The function `world_to_screen` does this for the camera in use.
    pub fn world_to_screen(&self, at: Vec3) -> Option<Vec2> {
        View::of(self).world_to_screen(at)
    }
}

/// A camera as the numbers that drawing needs, calculated once.
#[derive(Clone, Copy)]
pub struct View {
    /// Turns positions in the world into positions as seen from the camera.
    pub matrix: Matrix,
    /// The size in pixels of something that is as large as its distance.
    zoom: Vec2,
    screen_center: Vec2,
    /// The four sides of the view, as directions that point outwards. The camera is at 0.
    pub(super) sides: [Vec3; 4],
    near: f32,
    pub(super) far: f32,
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

/// Sets the camera for the models that you draw after this call.
pub fn camera(camera: Camera) {
    flush();
    let view = View::of(&camera);
    let lamps = camera.lamps.map(|lamp| lamp.seen(&view.matrix));
    sys::space(&view.projection(), &lamps[..camera.lamp_count], camera.shade.0);
    if let Some((from, to, color)) = camera.fog {
        sys::fog(from, to, view.near, view.chip_far(), color.0);
    }
    state().view = view;
}

impl View {
    pub fn of(camera: &Camera) -> View {
        let half = camera.fov / 2.0;
        let zoom = 240.0 * half.cos_degrees() / half.sin_degrees();
        // A wide TV stretches the page, so a pixel of the page is as wide as it is high there too.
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

    /// Returns the far distance for the graphics chip. A small triangle that crosses it takes about 80 times as long as another one, so it is behind everything that Porpoise sends: models and pieces that start beyond `far` are left out.
    fn chip_far(&self) -> f32 {
        self.far * CHIP_FAR
    }

    /// Returns the projection for the graphics chip. There, the depth goes from -1 at `near` to 0 at the far distance.
    fn projection(&self) -> [[f32; 4]; 4] {
        let (near, far) = (self.near, self.chip_far());
        let (zoom, middle) = self.in_halves();
        let depth = far - near;
        [
            [zoom.x, 0.0, -middle.x, 0.0],
            [0.0, zoom.y, -middle.y, 0.0],
            [0.0, 0.0, -near / depth, -far * near / depth],
            [0.0, 0.0, -1.0, 0.0],
        ]
    }

    /// Returns the zoom and the middle in the units of the graphics chip. There, -1 and 1 are the edges of the screen, and up is positive.
    fn in_halves(&self) -> (Vec2, Vec2) {
        let wide = page_width() / 2.0;
        (
            vec2(self.zoom.x / wide, self.zoom.y / 240.0),
            vec2(self.screen_center.x / wide - 1.0, 1.0 - self.screen_center.y / 240.0),
        )
    }

    /// Returns the point on the screen for a position as seen from the camera, in front of it.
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

    /// Returns whether a ball can be in view. `at` is its middle, as seen from the camera.
    pub(crate) fn sees(&self, at: Vec3, reach: f32) -> bool {
        let ahead = -at.z;
        ahead + reach > self.near && ahead - reach < self.far && self.sides.iter().all(|side| at.dot(*side) < reach)
    }
}

/// Stops the game if `camera` was not called yet, because nothing in the world would show. A debug build names the line of the game that draws.
#[cfg_attr(debug_assertions, track_caller)]
pub(super) fn need_camera() {
    if !state().view.ready {
        let at = core::panic::Location::caller();
        sys::stop("No camera is set. Call `camera` before you draw in 3D", at.file(), at.line());
    }
}

/// Returns the point on the screen for a position in the world, or `None` if it is behind the camera. The point can be outside the screen.
pub fn world_to_screen(at: Vec3) -> Option<Vec2> {
    state().view.world_to_screen(at)
}

/// A straight line from a position into the world, such as the path of a shot.
#[derive(Clone, Copy, Debug)]
pub struct Ray {
    /// The position where it starts.
    pub origin: Vec3,
    /// The direction, with a length of 1.
    pub direction: Vec3,
}

/// Returns the ray from the camera through a point on the screen, to find what is under a pointer.
pub fn ray_through(at: Vec2) -> Ray {
    state().view.ray_through(at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        color::WHITE,
        graphics::{draw, image::Image, mesh::MeshBuilder},
        testing::*,
    };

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

    it!("keeps the slow far edge of the graphics chip behind a model that reaches past the far distance", {
        let view = View::of(&Camera::new(vec3(0, 0, 0), vec3(0, 0, -1)).range(0.5, 48.0));
        let depth_at = |ahead: f32| {
            let [.., [_, _, by, plus], _] = view.projection();
            (by * -ahead + plus) / ahead
        };
        expect(depth_at(0.5)).to_be_close_to(-1);
        expect(depth_at(48.0 + 2.0 * 14.0)).to_be_less_than(0.0); // a chunk of 16 blocks that starts just before 48
    });

    /// Draws in a scene that never calls `camera`.
    fn draw_without_a_camera(with: fn()) {
        struct World(fn());
        impl crate::scene::Scene for World {
            fn draw(&self) {
                self.0();
            }
        }
        start(World(with));
    }

    // The message ends with the line of the game, which is in this file.
    #[test]
    #[should_panic(
        expected = "No camera is set. Call `camera` before you draw in 3D (crates/porpoise/src/graphics/camera.rs line"
    )]
    fn names_the_missing_camera_for_a_billboard() {
        static TREE: sys::Texture = sys::Texture::PLAIN;
        draw_without_a_camera(|| {
            let tree = Image { texture: &TREE, size: (8, 8), part: [0; 4] };
            draw(tree.billboard(1.0), vec3(0, 0, 0));
        });
    }
    #[test]
    #[should_panic(
        expected = "No camera is set. Call `camera` before you draw in 3D (crates/porpoise/src/graphics/camera.rs line"
    )]
    fn names_the_missing_camera_for_a_mesh() {
        draw_without_a_camera(|| {
            let mut mesh = MeshBuilder::new();
            mesh.block(vec3(0, 0, 0), vec3(1, 1, 1), WHITE);
            draw(&mesh.build(), vec3(0, 0, 0));
        });
    }
}
