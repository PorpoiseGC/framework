//! Models: things with depth. Their commands were made on the Mac, so the console only says where they go and leaves out what nobody can see.
use super::{
    Drawable,
    camera::Ray,
    color::{Color, WHITE},
    queue::flush,
    visible,
};
use crate::{
    math::*,
    state::state,
    sys::{self, Blend, Depth, Texture},
};

include!(concat!(env!("OUT_DIR"), "/environment.rs"));

/// The data of a model. `reach` is how far it goes from its middle.
#[derive(Debug)]
pub struct Shape {
    pub parts: &'static [sys::Part],
    pub places: *const u8,
    /// Only for shapes that bend.
    pub normals: *const u8,
    pub reach: f32,
    pub scale: f32,
}

unsafe impl Sync for Shape {}

/// Other colors for a model, in the order of its own. They are made in the game's `build.rs`.
#[derive(Clone, Copy, Debug)]
pub struct Colors(pub &'static [u8]);

/// What shines on things: a room seen from its middle, once sharp and once out of focus, for surfaces that are dull. Each is a round picture of all directions, with straight ahead in its middle.
#[derive(Debug)]
pub struct EnvironmentMap {
    pub sharp: &'static Texture,
    pub dull: &'static Texture,
}

static ENVIRONMENT: EnvironmentMap = EnvironmentMap { sharp: &ENVIRONMENT_TEXTURE, dull: &ENVIRONMENT_TEXTURE };

/// A model from the `assets` folder, and how it looks this time: `SHIP.rotate(90.0).tint(RED)`.
#[derive(Clone, Copy)]
pub struct Model {
    pub(super) shape: &'static Shape,
    pub(super) scale: Vec3,
    rotation: Vec3,
    tint: Color,
    highlight: Color,
    environment: &'static EnvironmentMap,
    reflection: f32,
    reflection_from_alpha: bool,
    blend: Blend,
    depth: Depth,
    colors: Option<Colors>,
}

impl Model {
    pub const fn new(shape: &'static Shape) -> Model {
        Model {
            shape,
            scale: Vec3 { x: 1.0, y: 1.0, z: 1.0 },
            rotation: Vec3 { x: 0.0, y: 0.0, z: 0.0 },
            tint: WHITE,
            highlight: Color(0),
            environment: &ENVIRONMENT,
            reflection: 0.0,
            reflection_from_alpha: false,
            blend: Blend::Solid,
            depth: Depth::Solid,
            colors: None,
        }
    }
    /// Larger or smaller: 2.0 is twice as large.
    pub fn scale(mut self, by: f32) -> Model {
        self.scale = self.scale * by;
        self
    }
    /// Longer in one direction than in another.
    pub fn stretch(mut self, x: f32, y: f32, z: f32) -> Model {
        self.scale = vec3(self.scale.x * x, self.scale.y * y, self.scale.z * z);
        self
    }
    /// Turned about its upright axis, in degrees.
    pub fn rotate(mut self, degrees: f32) -> Model {
        self.rotation.y += degrees;
        self
    }
    /// Nose down.
    pub fn tilt(mut self, degrees: f32) -> Model {
        self.rotation.x += degrees;
        self
    }
    /// Tipped over to its side.
    pub fn roll(mut self, degrees: f32) -> Model {
        self.rotation.z += degrees;
        self
    }
    /// Its colors times this one, so only darker or more of one color.
    pub fn tint(mut self, color: Color) -> Model {
        self.tint = color;
        self
    }
    /// Mixes a color in, also a lighter one: `.highlight(OFF_WHITE.fade(0.5))` for something that was hit.
    pub fn highlight(mut self, color: Color) -> Model {
        self.highlight = color;
        self
    }
    /// How much a room shows on it: 0.1 for plastic, 0.5 for metal, 1 for a mirror.
    pub fn reflection(mut self, amount: f32) -> Model {
        self.reflection = amount;
        self
    }
    /// Other surroundings to reflect.
    pub fn environment(mut self, environment: &'static EnvironmentMap) -> Model {
        self.environment = environment;
        self
    }
    /// Each color has its own gloss: in `colors`, the fourth number says how much, and not how solid it is. Plastic is about 40 of 255, and metal 215.
    pub fn reflection_from_alpha(mut self) -> Model {
        self.reflection_from_alpha = true;
        self
    }
    /// Its own colors, exchanged for others.
    pub fn colors(mut self, colors: Colors) -> Model {
        self.colors = Some(colors);
        self
    }
    /// Less than 1 lets you see through it. Draw those last.
    pub fn fade(mut self, amount: f32) -> Model {
        self.tint = self.tint.fade(amount);
        if amount < 1.0 { self.transparent() } else { self }
    }
    /// For a model whose own colors or picture let you see through it. Draw those last.
    pub fn transparent(mut self) -> Model {
        self.blend = Blend::Normal;
        self.depth = Depth::SeeThrough;
        self
    }
    /// Less than 1 lets you see through it, but not to its own inside: for something that goes away as a whole.
    pub fn fade_whole(mut self, amount: f32) -> Model {
        self.tint = self.tint.fade(amount);
        self.blend = Blend::Normal;
        self
    }
    /// Adds its light to what is behind it. Draw those last.
    pub fn glow(mut self) -> Model {
        self.blend = Blend::Glow;
        self.depth = Depth::SeeThrough;
        self
    }
    /// Only drawn where something else hides it, to show where it is. Draw it after what is in front.
    pub fn only_where_hidden(mut self) -> Model {
        self.depth = Depth::Hidden;
        self
    }

    /// Where it stands when it is part of something else: `WHEEL.draw_on(&car)`, where `car` turns and moves the car.
    pub fn draw_on(self, whole: &Matrix) {
        #[cfg(watched)]
        sys::note_model(self.shape as *const Shape as usize, whole.position());
        let state = state();
        if !state.view.ready {
            sys::stop("There is no camera yet. Call camera(…) before drawing models", file!(), line!());
        }
        let Vec3 { x, y, z } = self.scale;
        let reach = self.shape.reach * x.abs().max(y.abs()).max(z.abs());
        if !state.view.sees(state.view.matrix.transform_point(whole.position()), reach) {
            state.counts.hidden += 1;
            return;
        }
        flush();
        state.counts.models += self.shape.parts.len() as u32;
        let rotated = state.view.matrix.after(&self.rotated_in(whole));
        let places = rotated.scaled(self.scale * self.shape.scale);
        let normals = rotated.scaled(vec3(1.0 / x, 1.0 / y, 1.0 / z)); // so they stay one long: the chip does not do that by itself
        sys::model(&places.0, &normals.0, &self.look());
        let eye = visible::Eye::new(&rotated, self.scale, &state.view.sides);
        for part in self.shape.parts {
            let (palette, color) = self.colors_of(part);
            let surface = sys::Surface {
                texture: part.texture,
                places: self.shape.places,
                normals: self.shape.normals,
                palette,
                color,
                kind: part.kind,
            };
            visible::each_run(part, &eye, |runs| sys::part(&surface, runs));
        }
    }

    /// The list of colors that the corners point into. A part with only one has no list, and says its color by itself.
    fn colors_of(&self, part: &sys::Part) -> (*const u8, u32) {
        match self.colors {
            Some(Colors(others)) if part.palette.is_null() => {
                (part.palette, others.first_chunk().map_or(part.color, |first| u32::from_be_bytes(*first)))
            }
            Some(Colors(others)) => (others.as_ptr(), part.color),
            None => (part.palette, part.color),
        }
    }

    /// Its own turn, inside of what it is a part of.
    pub(super) fn rotated_in(&self, whole: &Matrix) -> Matrix {
        let Vec3 { x, y, z } = self.rotation;
        if (x, y, z) == (0.0, 0.0, 0.0) {
            return *whole;
        }
        whole.after(&Matrix::rotated(x, y, z, vec3(0, 0, 0)))
    }

    fn look(&self) -> sys::Look {
        let reflection = (WHITE.0 & 255) | (((self.reflection * 255.0) as u32).min(255) * 0x0101_0100);
        sys::Look {
            tint: self.tint.0,
            highlight: self.highlight.0,
            environment: if self.reflection_from_alpha || self.reflection > 0.0 {
                self.environment.sharp
            } else {
                core::ptr::null()
            },
            dull: if self.reflection_from_alpha { self.environment.dull } else { core::ptr::null() },
            reflection,
            blend: self.blend,
            depth: self.depth,
        }
    }

    /// How far along a ray this model is hit, when it is drawn at this place. `None` for a miss.
    pub fn raycast(self, at: impl Into<Vec3>, ray: Ray) -> Option<f32> {
        self.hit_on(&Matrix::rotated(0.0, 0.0, 0.0, at.into()), ray)
    }
}

impl Drawable for Model {
    type At = Vec3;
    fn draw_at(self, at: Vec3) {
        let Vec3 { x, y, z } = self.rotation;
        let mut plain = self;
        plain.rotation = vec3(0, 0, 0);
        plain.draw_on(&Matrix::rotated(x, y, z, at));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    static WINTER: Colors = Colors(&[230, 240, 255, 255]);

    fn part(palette: *const u8) -> sys::Part {
        sys::Part {
            list: core::ptr::null(),
            bytes: 0,
            texture: core::ptr::null(),
            palette,
            color: 0x3c96_46ff,
            kind: 0,
            pieces: &[],
        }
    }

    it!("exchanges the colors of a model with many, and of one with a single color", {
        static SHAPE: Shape =
            Shape { parts: &[], places: core::ptr::null(), normals: core::ptr::null(), reach: 1.0, scale: 1.0 };
        let model = Model::new(&SHAPE);
        let own = [0u8; 8];

        expect(model.colors_of(&part(core::ptr::null())).1).to_be(0x3c96_46ff);
        expect(model.colors(WINTER).colors_of(&part(core::ptr::null())).1).to_be(0xe6f0_ffff);
        expect(model.colors(WINTER).colors_of(&part(own.as_ptr())).0).to_be(WINTER.0.as_ptr());
    });
}
