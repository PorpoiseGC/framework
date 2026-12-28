//! Models: things with depth. Their commands were made on the Mac, so the console only says where they go.
use super::{Drawable, colour::Colour, queue::flush};
use crate::{
    math::*,
    state::kit,
    sys::{self, Blend},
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
    blend: Blend,
}

impl Model {
    pub const fn new(shape: &'static Shape) -> Model {
        Model {
            shape,
            scale: Place { x: 1.0, y: 1.0, z: 1.0 },
            turn: Place { x: 0.0, y: 0.0, z: 0.0 },
            tint: Colour::PLAIN,
            blend: Blend::Solid,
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
        self.blend = if amount < 1.0 { Blend::Normal } else { Blend::Solid };
        self
    }
    pub fn glow(mut self) -> Model {
        self.blend = Blend::Glow;
        self
    }
}

impl Drawable for Model {
    type At = Place;
    fn draw_at(self, at: Place) {
        #[cfg(not(target_os = "none"))]
        sys::note_model(self.shape as *const Shape as usize, at);
        let kit = kit();
        if !kit.view.ready {
            sys::stop("There is no camera yet. Call camera(…) before drawing models", file!(), line!());
        }
        let Place { x, y, z } = self.scale;
        let reach = self.shape.reach * x.abs().max(y.abs()).max(z.abs());
        if !kit.view.sees(kit.view.matrix.apply(at), reach) {
            kit.counts.hidden += 1;
            return;
        }
        flush();
        kit.counts.models += self.shape.parts.len() as u32;
        let turned = kit.view.matrix.after(&Matrix::turned(self.turn.x, self.turn.y, self.turn.z, at));
        let places = turned.stretched(self.scale * self.shape.scale);
        let normals = turned.stretched(place(1.0 / x, 1.0 / y, 1.0 / z)); // so they stay one long: the chip does not do that by itself
        sys::parts(&places.0, &normals.0, self.shape.parts, self.tint.0, self.blend);
    }
}
