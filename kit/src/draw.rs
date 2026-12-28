//! Flat drawing: pictures, rectangles and lines. Everything with the same picture and blend goes out in one piece.
use crate::{
    colour::*,
    math::*,
    state::{Queue, kit},
    sys,
};

/// A picture from the `assets` folder.
#[derive(Clone, Copy, Debug)]
pub struct Image {
    pub texture: &'static sys::Texture,
    pub size: (u16, u16),
    pub part: [u16; 4],
}

/// A picture with a size, a turn and a tint: `SHIP.scale(2).turn(45)`.
#[derive(Clone, Copy)]
pub struct Sprite {
    image: Image,
    size: Point,
    turn: f32,
    tint: Colour,
    blend: i32,
    anchor: Point,
}

impl From<Image> for Sprite {
    fn from(image: Image) -> Sprite {
        Sprite { image, size: point(1, 1), turn: 0.0, tint: Colour(!0), blend: 0, anchor: point(0.5, 0.5) }
    }
}
macro_rules! looks { ($($(#[$about:meta])* $name:ident($($value:ident: $kind:ty),*) $change:expr;)+) => {
    impl Image { $($(#[$about])* pub fn $name(self, $($value: $kind),*) -> Sprite { Sprite::from(self).$name($($value),*) })+ }
    impl Sprite { $($(#[$about])* pub fn $name(mut self, $($value: $kind),*) -> Sprite { let change: fn(&mut Sprite, $($kind),*) = $change; change(&mut self, $($value),*); self })+ }
} }
looks! {
    /// Larger or smaller: 2.0 is twice as large.
    scale(by: f32) |s, by| s.size = s.size * by;
    /// Turned clockwise, in degrees.
    turn(degrees: f32) |s, degrees| s.turn += degrees;
    /// Coloured. White changes nothing.
    tint(colour: Colour) |s, colour| s.tint = colour;
    /// More or less see-through: 0 is gone, 1 is solid.
    fade(amount: f32) |s, amount| s.tint = s.tint.fade(amount);
    /// Adds its light to what is behind it, for sparks and fire.
    glow() |s| s.blend = sys::GLOW;
    /// Seen in a mirror, left for right.
    mirror() |s| s.size.x = -s.size.x;
    /// Placed by its top left corner, and not by its middle.
    corner() |s| s.anchor = Point { x: 0.0, y: 0.0 };
    /// Exactly this large, in pixels.
    size(width: f32, height: f32) |s, width, height| s.size = Point { x: width / s.image.size.0 as f32, y: height / s.image.size.1 as f32 };
}
impl Image {
    pub fn width(self) -> f32 {
        self.size.0 as f32
    }
    pub fn height(self) -> f32 {
        self.size.1 as f32
    }
    /// One square of a sheet of equal pictures, counted from the top left.
    pub fn frame(self, number: impl Number, across: u16, down: u16) -> Image {
        let n = number.float() as u16 % (across * down);
        let [left, top, right, bottom] = self.part;
        let (w, h) = ((right - left) / across, (bottom - top) / down);
        let (x, y) = (left + n % across * w, top + n / across * h);
        Image { texture: self.texture, size: (self.size.0 / across, self.size.1 / down), part: [x, y, x + w, y + h] }
    }
}

/// Whatever `draw` can put on the screen.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be drawn",
    note = "draw a picture or a model from the `assets` folder, such as `draw(SHIP, point(320, 240))`"
)]
pub trait Drawable {
    type At;
    fn draw_at(self, at: Self::At);
}
/// Draws a picture at a point, or a model at a place.
#[inline]
pub fn draw<D: Drawable>(what: D, at: impl Into<D::At>) {
    what.draw_at(at.into())
}

impl Drawable for Image {
    type At = Point;
    fn draw_at(self, at: Point) {
        let (w, h) = (self.size.0 as f32 * 0.5, self.size.1 as f32 * 0.5);
        #[cfg(not(target_os = "none"))]
        sys::note_picture(&self, at);
        quad(
            self.texture,
            0,
            [
                point(at.x - w, at.y - h),
                point(at.x + w, at.y - h),
                point(at.x + w, at.y + h),
                point(at.x - w, at.y + h),
            ],
            self.part,
            !0,
        );
    }
}
/// A picture that stands in the world and always looks at you: `draw(TREE.standing(3), place(…))` is 3 high, with its foot on the place.
#[derive(Clone, Copy)]
pub struct Standing {
    sprite: Sprite,
    high: f32,
}
impl Image {
    pub fn standing(self, high: impl Number) -> Standing {
        Sprite::from(self).standing(high)
    }
}
impl Sprite {
    pub fn standing(self, high: impl Number) -> Standing {
        Standing { sprite: self, high: high.float() }
    }
}
impl Drawable for Standing {
    type At = crate::math::Place;
    fn draw_at(self, at: crate::math::Place) {
        #[cfg(not(target_os = "none"))]
        sys::note_model(self.sprite.image.texture as *const sys::Texture as usize, at);
        let s = self.sprite;
        let high = self.high * s.size.y;
        let wide = high * s.image.size.0 as f32 * s.size.x / (s.image.size.1 as f32 * s.size.y);
        let kit = kit();
        let foot = kit.view.matrix.apply(at);
        let up = kit.view.matrix.turn(crate::math::place(0, high, 0));
        if !kit.view.sees(foot + up * 0.5, high.max(wide.abs())) {
            kit.counts.hidden += 1;
            return;
        }
        flush();
        kit.counts.batches += 1;
        let half = wide * 0.5;
        let top = foot + up;
        sys::board(
            &[
                [top.x - half, top.y, top.z],
                [top.x + half, top.y, top.z],
                [foot.x + half, foot.y, foot.z],
                [foot.x - half, foot.y, foot.z],
            ],
            &s.image.part,
            s.image.texture,
            s.tint.0,
            s.blend,
        );
    }
}
impl Drawable for Sprite {
    type At = Point;
    fn draw_at(self, at: Point) {
        #[cfg(not(target_os = "none"))]
        sys::note_picture(&self.image, at);
        let (w, h) = (self.image.size.0 as f32 * self.size.x, self.image.size.1 as f32 * self.size.y);
        let (s, c) = if self.turn == 0.0 { (0.0, 1.0) } else { (self.turn.sine(), self.turn.cosine()) };
        let (left, top) = (-w * self.anchor.x, -h * self.anchor.y);
        let corner = |x: f32, y: f32| point(at.x + x * c - y * s, at.y + x * s + y * c);
        quad(
            self.image.texture,
            self.blend,
            [corner(left, top), corner(left + w, top), corner(left + w, top + h), corner(left, top + h)],
            self.image.part,
            self.tint.0,
        );
    }
}

/// A filled rectangle, placed by its top left corner.
pub fn rectangle(x: impl Number, y: impl Number, width: impl Number, height: impl Number, colour: Colour) {
    let (x, y) = (x.float(), y.float());
    let (right, bottom) = (x + width.float(), y + height.float());
    let white = &crate::text::WHITE_DOT;
    quad(
        white.texture,
        0,
        [point(x, y), point(right, y), point(right, bottom), point(x, bottom)],
        white.part,
        colour.0,
    );
}
/// A straight line.
pub fn line(from: impl Into<Point>, to: impl Into<Point>, thickness: impl Number, colour: Colour) {
    let (from, to) = (from.into(), to.into());
    let along = (to - from).direction() * (thickness.float() * 0.5);
    let side = point(-along.y, along.x);
    let white = &crate::text::WHITE_DOT;
    quad(white.texture, 0, [from + side, to + side, to - side, from - side], white.part, colour.0);
}
/// Moves everything flat that is drawn after this: `scroll(self.view)` puts this place in the top left corner. Go back to `scroll((0, 0))` for the words on top. It starts at 0 for every scene.
pub fn scroll(to: impl Into<Point>) {
    kit().scroll = to.into();
}
/// Darkens everything drawn so far, for a pause menu: 0 not at all, 1 to black.
pub fn dim(amount: f32) {
    rectangle(0, 0, 640, 480, BLACK.fade(amount));
}
/// The colour behind everything, until it is changed again.
pub fn background(colour: Colour) {
    kit().background = colour;
}

pub(crate) fn quad(
    texture: &'static sys::Texture, blend: i32, at: [Point; 4], [left, top, right, bottom]: [u16; 4], colour: u32,
) {
    let kit = kit();
    let shift = kit.scroll;
    let queue = &mut kit.queue;
    if !core::ptr::eq(queue.texture, texture) || queue.blend != blend || queue.used == Queue::MOST {
        flush();
        queue.texture = texture;
        queue.blend = blend;
    }
    let ends = [(left, top), (right, top), (right, bottom), (left, bottom)];
    for (slot, (at, (u, v))) in queue.corners[queue.used..queue.used + 4].iter_mut().zip(at.into_iter().zip(ends)) {
        *slot = sys::Corner { x: ((at.x - shift.x) * 16.0) as i16, y: ((at.y - shift.y) * 16.0) as i16, colour, u, v };
    }
    queue.used += 4;
}
/// Sends what is waiting if it still needs this picture, because the picture is going away.
pub(crate) fn forget(texture: *const sys::Texture) {
    let queue = &mut kit().queue;
    if core::ptr::eq(queue.texture, texture) {
        flush();
        kit().queue.texture = core::ptr::null();
    }
}
/// Sends what is waiting. The kit does this whenever something else is drawn.
pub(crate) fn flush() {
    let kit = kit();
    if kit.queue.used == 0 {
        return;
    }
    kit.counts.batches += 1;
    kit.counts.corners += kit.queue.used as u32;
    sys::flat(kit.queue.texture, &kit.queue.corners[..kit.queue.used], kit.queue.blend);
    kit.queue.used = 0;
}
