//! Models: things with depth. Their commands were made on the Mac, so the console only says where they go and leaves out what nobody can see.
use super::{
    Drawable,
    camera::Ray,
    colour::{Colour, PLAIN},
    queue::flush,
    visible,
};
use crate::{
    math::*,
    state::state,
    sys::{self, Blend, Depth, Texture},
};

include!(concat!(env!("OUT_DIR"), "/room.rs"));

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

/// Other colours for a model, in the order of its own. They are made in the game's `build.rs`.
#[derive(Clone, Copy, Debug)]
pub struct Colours(pub &'static [u8]);

/// What shines on things: a room seen from its middle, once sharp and once out of focus, for surfaces that are dull. Each is a round picture of all directions, with straight ahead in its middle.
#[derive(Debug)]
pub struct Room {
    pub sharp: &'static Texture,
    pub dull: &'static Texture,
}

static ROOM: Room = Room { sharp: &ROOM_TEXTURE, dull: &ROOM_TEXTURE };

/// A model from the `assets` folder, and how it looks this time: `SHIP.turn(90.0).tint(RED)`.
#[derive(Clone, Copy)]
pub struct Model {
    pub(super) shape: &'static Shape,
    pub(super) scale: Place,
    turn: Place,
    tint: Colour,
    highlight: Colour,
    room: &'static Room,
    shine: f32,
    glossy: bool,
    blend: Blend,
    depth: Depth,
    colours: Option<Colours>,
}

impl Model {
    pub const fn new(shape: &'static Shape) -> Model {
        Model {
            shape,
            scale: Place { x: 1.0, y: 1.0, z: 1.0 },
            turn: Place { x: 0.0, y: 0.0, z: 0.0 },
            tint: PLAIN,
            highlight: Colour(0),
            room: &ROOM,
            shine: 0.0,
            glossy: false,
            blend: Blend::Solid,
            depth: Depth::Solid,
            colours: None,
        }
    }
    /// Larger or smaller: 2.0 is twice as large.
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
    /// Tipped over to its side.
    pub fn roll(mut self, degrees: f32) -> Model {
        self.turn.z += degrees;
        self
    }
    /// Its colours times this one, so only darker or more of one colour.
    pub fn tint(mut self, colour: Colour) -> Model {
        self.tint = colour;
        self
    }
    /// Mixes a colour in, also a lighter one: `.highlight(WHITE.fade(0.5))` for something that was hit.
    pub fn highlight(mut self, colour: Colour) -> Model {
        self.highlight = colour;
        self
    }
    /// How much a room shows on it: 0.1 for plastic, 0.5 for metal, 1 for a mirror.
    pub fn shine(mut self, amount: f32) -> Model {
        self.shine = amount;
        self
    }
    /// Another room to shine on it.
    pub fn room(mut self, room: &'static Room) -> Model {
        self.room = room;
        self
    }
    /// Each colour has its own gloss: in `colours`, the fourth number says how much, and not how solid it is. Plastic is about 40 of 255, and metal 215.
    pub fn glossy(mut self) -> Model {
        self.glossy = true;
        self
    }
    /// Its own colours, exchanged for others.
    pub fn colours(mut self, colours: Colours) -> Model {
        self.colours = Some(colours);
        self
    }
    /// Less than 1 lets you see through it. Draw those last.
    pub fn fade(mut self, amount: f32) -> Model {
        self.tint = self.tint.fade(amount);
        if amount < 1.0 { self.see_through() } else { self }
    }
    /// For a model whose own colours or picture let you see through it. Draw those last.
    pub fn see_through(mut self) -> Model {
        self.blend = Blend::Normal;
        self.depth = Depth::SeeThrough;
        self
    }
    /// Less than 1 lets you see through it, but not to its own inside: for something that goes away as a whole.
    pub fn dissolve(mut self, amount: f32) -> Model {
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
    pub fn where_hidden(mut self) -> Model {
        self.depth = Depth::Hidden;
        self
    }

    /// Where it stands when it is part of something else: `WHEEL.draw_on(&car)`, where `car` turns and moves the car.
    pub fn draw_on(self, whole: &Matrix) {
        #[cfg(watched)]
        sys::note_model(self.shape as *const Shape as usize, whole.place());
        let state = state();
        if !state.view.ready {
            sys::stop("There is no camera yet. Call camera(…) before drawing models", file!(), line!());
        }
        let Place { x, y, z } = self.scale;
        let reach = self.shape.reach * x.abs().max(y.abs()).max(z.abs());
        if !state.view.sees(state.view.matrix.apply(whole.place()), reach) {
            state.counts.hidden += 1;
            return;
        }
        flush();
        state.counts.models += self.shape.parts.len() as u32;
        let turned = state.view.matrix.after(&self.turned_in(whole));
        let places = turned.stretched(self.scale * self.shape.scale);
        let normals = turned.stretched(place(1.0 / x, 1.0 / y, 1.0 / z)); // so they stay one long: the chip does not do that by itself
        sys::model(&places.0, &normals.0, &self.look());
        let eye = visible::Eye::new(&turned, self.scale, &state.view.sides);
        for part in self.shape.parts {
            let (palette, colour) = self.colours_of(part);
            let surface = sys::Surface {
                texture: part.texture,
                places: self.shape.places,
                normals: self.shape.normals,
                palette,
                colour,
                kind: part.kind,
            };
            visible::each_run(part, &eye, |runs| sys::part(&surface, runs));
        }
    }

    /// The list of colours that the corners point into. A part with only one has no list, and says its colour by itself.
    fn colours_of(&self, part: &sys::Part) -> (*const u8, u32) {
        match self.colours {
            Some(Colours(others)) if part.palette.is_null() => {
                (part.palette, others.first_chunk().map_or(part.colour, |first| u32::from_be_bytes(*first)))
            }
            Some(Colours(others)) => (others.as_ptr(), part.colour),
            None => (part.palette, part.colour),
        }
    }

    /// Its own turn, inside of what it is a part of.
    pub(super) fn turned_in(&self, whole: &Matrix) -> Matrix {
        let Place { x, y, z } = self.turn;
        if (x, y, z) == (0.0, 0.0, 0.0) {
            return *whole;
        }
        whole.after(&Matrix::turned(x, y, z, place(0, 0, 0)))
    }

    fn look(&self) -> sys::Look {
        let shine = (PLAIN.0 & 255) | (((self.shine * 255.0) as u32).min(255) * 0x0101_0100);
        sys::Look {
            tint: self.tint.0,
            highlight: self.highlight.0,
            room: if self.glossy || self.shine > 0.0 { self.room.sharp } else { core::ptr::null() },
            dull: if self.glossy { self.room.dull } else { core::ptr::null() },
            shine,
            blend: self.blend,
            depth: self.depth,
        }
    }

    /// How far along a ray this model is hit, when it is drawn at this place. `None` for a miss.
    pub fn hit(self, at: impl Into<Place>, ray: Ray) -> Option<f32> {
        self.hit_on(&Matrix::turned(0.0, 0.0, 0.0, at.into()), ray)
    }
}

impl Drawable for Model {
    type At = Place;
    fn draw_at(self, at: Place) {
        let Place { x, y, z } = self.turn;
        let mut plain = self;
        plain.turn = place(0, 0, 0);
        plain.draw_on(&Matrix::turned(x, y, z, at));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    static WINTER: Colours = Colours(&[230, 240, 255, 255]);

    fn part(palette: *const u8) -> sys::Part {
        sys::Part {
            list: core::ptr::null(),
            bytes: 0,
            texture: core::ptr::null(),
            palette,
            colour: 0x3c96_46ff,
            kind: 0,
            pieces: &[],
        }
    }

    it!("exchanges the colours of a model with many, and of one with a single colour", {
        static SHAPE: Shape =
            Shape { parts: &[], places: core::ptr::null(), normals: core::ptr::null(), reach: 1.0, scale: 1.0 };
        let model = Model::new(&SHAPE);
        let own = [0u8; 8];

        expect(model.colours_of(&part(core::ptr::null())).1).to_be(0x3c96_46ff);
        expect(model.colours(WINTER).colours_of(&part(core::ptr::null())).1).to_be(0xe6f0_ffff);
        expect(model.colours(WINTER).colours_of(&part(own.as_ptr())).0).to_be(WINTER.0.as_ptr());
    });
}
