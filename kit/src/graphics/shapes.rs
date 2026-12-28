//! Rectangles and lines, and what holds for the whole picture.
use super::{
    colour::*,
    image::upright,
    queue::{flush, quad, quad_of},
    text::WHITE_DOT,
};
use crate::{
    math::*,
    state::kit,
    sys::{self, Blend},
};

/// A filled rectangle, placed by its top left corner.
pub fn rectangle(x: impl Number, y: impl Number, width: impl Number, height: impl Number, colour: Colour) {
    let start = point(x, y);
    fill(upright(start, start + point(width, height)), colour);
}

/// A rectangle that goes from one colour at the top to another at the bottom.
pub fn gradient(x: impl Number, y: impl Number, width: impl Number, height: impl Number, top: Colour, bottom: Colour) {
    let start = point(x, y);
    let corners = upright(start, start + point(width, height));
    quad_of(WHITE_DOT.texture, Blend::Normal, corners, WHITE_DOT.part, [top, top, bottom, bottom]);
}

/// Any shape with four corners, given clockwise or the other way round.
pub fn shape(corners: [Point; 4], colour: Colour) {
    fill(corners, colour);
}

/// The same with a colour at each corner, which flow into each other.
pub fn blend(corners: [Point; 4], colours: [Colour; 4]) {
    quad_of(WHITE_DOT.texture, Blend::Normal, corners, WHITE_DOT.part, colours);
}

/// What is drawn in here goes behind everything with depth that is there already. For a background this is quicker than drawing it first, because what is covered costs nothing.
pub fn behind(draw: impl FnOnce()) {
    flush();
    sys::behind(true);
    draw();
    flush();
    sys::behind(false);
}

/// For a wide TV, which makes the picture a third wider. From here on the page is 853 wide and not 640, and everything keeps its shape.
pub fn wide_screen(wide: bool) {
    if kit().wide != wide {
        flush();
        kit().wide = wide;
        sys::page(page_width());
    }
}

/// 640, or 853 on a wide screen.
pub fn page_width() -> f32 {
    if kit().wide { 640.0 * 4.0 / 3.0 } else { 640.0 }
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
    rectangle(0, 0, page_width(), 480, BLACK.fade(amount));
}

/// The colour behind everything, until it is changed again.
pub fn background(colour: Colour) {
    kit().background = colour;
}
