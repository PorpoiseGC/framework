//! Draw 3D models, and rotate, scale and tint them. The build turns a model into a list of commands, so the console only sets its position and leaves out the parts that are out of view.
use super::{
    Drawable,
    camera::{Ray, need_camera},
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

/// The data of a model.
#[derive(Debug)]
pub struct Shape {
    /// One part for each material.
    pub parts: &'static [sys::Part],
    /// The positions of the corners.
    pub places: *const u8,
    /// The directions that the corners face. Only a morph has them here.
    pub normals: *const u8,
    /// The distance from the middle to the farthest corner.
    pub reach: f32,
    /// What to multiply the stored positions by.
    pub scale: f32,
}

// SAFETY: nothing writes through the pointers. A `Mesh` or a `Morph` keeps what they point to in memory.
unsafe impl Sync for Shape {}

/// Other colors for a model, in the same order as its own. Your `build.rs` makes them with `assets.colors`.
#[derive(Clone, Copy, Debug)]
pub struct Colors(pub &'static [u8]);

/// The surroundings that a model reflects: a sharp image, and a blurred one for dull surfaces. Each is a round image of all directions, with straight ahead in its middle.
#[derive(Debug)]
pub struct EnvironmentMap {
    /// For strong reflections.
    pub sharp: &'static Texture,
    /// For weak reflections.
    pub dull: &'static Texture,
}

static ENVIRONMENT: EnvironmentMap = EnvironmentMap { sharp: &ENVIRONMENT_TEXTURE, dull: &ENVIRONMENT_TEXTURE };

/// A model from the `assets` folder, and how to draw it: `SHIP.rotate(90.0).tint(RED)`.
#[derive(Clone, Copy)]
pub struct Model {
    pub(super) shape: &'static Shape,
    pub(super) scale: Vec3,
    rotation: Vec3,
    tint: Color,
    fade: f32,
    highlight: Color,
    environment: &'static EnvironmentMap,
    reflection: f32,
    reflection_from_alpha: bool,
    blend: Blend,
    depth: Depth,
    colors: Option<Colors>,
}

impl Model {
    /// Returns a model that shows this data. `assets!` calls it for your files.
    pub const fn new(shape: &'static Shape) -> Model {
        Model {
            shape,
            scale: Vec3 { x: 1.0, y: 1.0, z: 1.0 },
            rotation: Vec3 { x: 0.0, y: 0.0, z: 0.0 },
            tint: WHITE,
            fade: 1.0,
            highlight: Color(0),
            environment: &ENVIRONMENT,
            reflection: 0.0,
            reflection_from_alpha: false,
            blend: Blend::Solid,
            depth: Depth::Solid,
            colors: None,
        }
    }
    /// Multiplies the size: 2.0 is twice as large.
    pub fn scale(mut self, by: f32) -> Model {
        self.scale = self.scale * by;
        self
    }
    /// Multiplies the size in each direction of the model separately.
    pub fn stretch(mut self, x: f32, y: f32, z: f32) -> Model {
        self.scale = vec3(self.scale.x * x, self.scale.y * y, self.scale.z * z);
        self
    }
    /// Rotates the model about its vertical axis, in degrees. A positive number turns it to its left.
    pub fn rotate(mut self, degrees: f32) -> Model {
        self.rotation.y += degrees;
        self
    }
    /// Rotates the model about its x axis, in degrees. A positive number lifts the front.
    pub fn tilt(mut self, degrees: f32) -> Model {
        self.rotation.x += degrees;
        self
    }
    /// Rotates the model about its z axis, in degrees. A positive number leans it to its left.
    pub fn roll(mut self, degrees: f32) -> Model {
        self.rotation.z += degrees;
        self
    }
    /// Multiplies the colors by this color, so the model only gets darker. Replaces an earlier `tint`, and keeps a `fade`.
    pub fn tint(mut self, color: Color) -> Model {
        self.tint = color;
        self
    }
    /// Mixes in a color, which can be lighter. The opacity of the color says how much: `.highlight(OFF_WHITE.fade(0.5))` for something that was hit.
    pub fn highlight(mut self, color: Color) -> Model {
        self.highlight = color;
        self
    }
    /// Reflects a room on the model: 0.1 looks like plastic, 0.5 like metal, and 1 like a mirror. The default is 0.
    pub fn reflection(mut self, amount: f32) -> Model {
        self.reflection = amount;
        self
    }
    /// Sets the surroundings that the model reflects. The default is a room.
    pub fn environment(mut self, environment: &'static EnvironmentMap) -> Model {
        self.environment = environment;
        self
    }
    /// Uses the fourth number of each color as its reflection, and not as its opacity. About 40 looks like plastic, and 215 like metal.
    pub fn reflection_from_alpha(mut self) -> Model {
        self.reflection_from_alpha = true;
        self
    }
    /// Draws the model with another set of colors, such as `WINTER` from `assets.colors`.
    pub fn colors(mut self, colors: Colors) -> Model {
        self.colors = Some(colors);
        self
    }
    /// Multiplies the opacity: 0 is invisible, and 1 changes nothing. You also see the other side of the model through it. Draw transparent models last.
    pub fn fade(mut self, amount: f32) -> Model {
        self.fade *= amount.clamp(0.0, 1.0);
        if amount < 1.0 { self.transparent() } else { self }
    }
    /// Uses the opacity of the model's own colors and textures. Draw transparent models last.
    pub fn transparent(self) -> Model {
        self.blended().tests_depth()
    }
    /// Multiplies the opacity of the model as a whole, so that its own inside stays hidden. For something that disappears. Draw it last.
    pub fn fade_whole(mut self, amount: f32) -> Model {
        self.fade *= amount.clamp(0.0, 1.0);
        self.blended()
    }
    /// Adds the colors to what is behind the model. Draw it last.
    pub fn glow(mut self) -> Model {
        self.blend = Blend::Glow;
        self.tests_depth()
    }
    /// Draws the model only where something else hides it, to show where it is. Draw it after what is in front.
    pub fn only_where_hidden(mut self) -> Model {
        self.depth = Depth::Hidden;
        self
    }
    /// Mixes the model with what is behind it. A model that glows does so already.
    fn blended(mut self) -> Model {
        if self.blend == Blend::Solid {
            self.blend = Blend::Normal;
        }
        self
    }
    /// Stops the model from hiding what is behind it. `only_where_hidden` stays.
    fn tests_depth(mut self) -> Model {
        if self.depth == Depth::Solid {
            self.depth = Depth::SeeThrough;
        }
        self
    }

    /// Draws the model as a part of something else: `WHEEL.draw_on(&car)`, where `car` holds the rotation and position of the car.
    ///
    /// # Panics
    /// Panics if `camera` was not called before.
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn draw_on(self, whole: &Matrix) {
        #[cfg(watched)]
        sys::note_model(self.shape as *const Shape as usize, whole.position());
        need_camera();
        let state = state();
        let Vec3 { x, y, z } = self.scale;
        let reach = self.shape.reach * x.abs().max(y.abs()).max(z.abs());
        if !state.view.sees(state.view.matrix.transform_point(whole.position()), reach) {
            state.counts.hidden += 1;
            return;
        }
        flush();
        state.counts.models += self.shape.parts.len() as u32;
        let rotated = state.view.matrix.after_to_draw(&self.rotated_in(whole));
        let places = rotated.scaled(self.scale * self.shape.scale);
        let normals = rotated.scaled(vec3(1.0 / x, 1.0 / y, 1.0 / z)); // The graphics chip does not normalize normals, so divide by the scale here.
        state.vertex_inputs.forget();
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

    /// Returns the table of colors for a part. A part with only one color has no table.
    fn colors_of(&self, part: &sys::Part) -> (*const u8, u32) {
        match self.colors {
            Some(Colors(others)) if part.palette.is_null() => {
                (part.palette, others.first_chunk().map_or(part.color, |first| u32::from_be_bytes(*first)))
            }
            Some(Colors(others)) => (others.as_ptr(), part.color),
            None => (part.palette, part.color),
        }
    }

    /// Combines the rotation of this model with that of the thing it is a part of.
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
            tint: self.tint.fade(self.fade).0,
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

    /// Returns the distance along a ray to this model at a position, or `None` if the ray misses. Give it the position, rotation and scale that you draw with.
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

    fn plain() -> Model {
        static SHAPE: Shape =
            Shape { parts: &[], places: core::ptr::null(), normals: core::ptr::null(), reach: 1.0, scale: 1.0 };
        Model::new(&SHAPE)
    }
    /// Returns what the graphics chip gets: the tint, how it blends, and how it uses the depth.
    fn look(model: Model) -> (Color, Blend, Depth) {
        let look = model.look();
        (Color(look.tint), look.blend, look.depth)
    }

    it!("fades a tinted model, whether the tint or the fade comes first", {
        let red = Color(0xFF00_00FF);
        let faded = (Color(0xFF00_007F), Blend::Normal, Depth::SeeThrough);
        expect(look(plain().tint(red).fade(0.5))).to_be(faded);
        expect(look(plain().fade(0.5).tint(red))).to_be(faded);
    });
    it!("keeps the glow of a model that fades, in either order", {
        let glowing = (Color(0xFFFF_FF7F), Blend::Glow, Depth::SeeThrough);
        expect(look(plain().fade(0.5).glow())).to_be(glowing);
        expect(look(plain().glow().fade(0.5))).to_be(glowing);
        expect(look(plain().glow().fade_whole(0.5))).to_be(glowing);
    });
    it!("shows a transparent model only where it is hidden, in either order", {
        let hidden = (Color(0xFFFF_FF7F), Blend::Normal, Depth::Hidden);
        expect(look(plain().fade(0.5).only_where_hidden())).to_be(hidden);
        expect(look(plain().only_where_hidden().fade(0.5))).to_be(hidden);
        expect(look(plain().only_where_hidden().glow()).2).to_be(Depth::Hidden);
    });
}
