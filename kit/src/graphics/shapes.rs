//! Rectangles and lines, and what holds for the whole picture.
use super::{colour::*, image::upright, queue::quad, text::WHITE_DOT};
use crate::{math::*, state::kit, sys::Blend};

/// A filled rectangle, placed by its top left corner.
pub fn rectangle(x: impl Number, y: impl Number, width: impl Number, height: impl Number, colour: Colour) {
    let start = point(x, y);
    fill(upright(start, start + point(width, height)), colour);
}

/// A straight line.
pub fn line(from: impl Into<Point>, to: impl Into<Point>, thickness: impl Number, colour: Colour) {
    let (from, to) = (from.into(), to.into());
    let along = (to - from).direction() * (thickness.float() * 0.5);
    let side = point(-along.y, along.x);
    fill([from + side, to + side, to - side, from - side], colour);
}

/// Plain colour is a stretched white dot from the sheet of letters, so boxes and words go out in one piece.
fn fill(corners: [Point; 4], colour: Colour) {
    quad(WHITE_DOT.texture, Blend::Normal, corners, WHITE_DOT.part, colour);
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
