//! Rectangles and lines, and what holds for the whole picture.
use super::{
    colour::*,
    image::upright,
    queue::{flush, quad, quad_of},
    text::WHITE_DOT,
};
use crate::{
    math::*,
    state::state,
    sys::{self, Blend},
};

const MOST_SIDES: usize = 48; // of a circle; more cannot be seen at 640 dots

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

/// A filled shape with any number of corners, given in order. It may not have dents.
pub fn polygon(corners: &[Point], colour: Colour) {
    let Some((first, rest)) = corners.split_first() else { return };
    // Quads that all start at the first corner. The last one may be a triangle, with a corner used twice.
    for at in (0..rest.len().saturating_sub(1)).step_by(2) {
        let last = rest.get(at + 2).unwrap_or(&rest[at + 1]);
        fill([*first, rest[at], rest[at + 1], *last], colour);
    }
}

/// A filled circle.
pub fn circle(middle: impl Into<Point>, radius: impl Number, colour: Colour) {
    let (middle, radius) = (middle.into(), radius.float());
    let sides = ((radius.abs() * 2.0) as usize / 4 * 2).clamp(8, MOST_SIDES);
    let turn = 360.0 / sides as f32;
    let corners: [Point; MOST_SIDES] = core::array::from_fn(|i| middle + point(radius, 0).turned(turn * i as f32));
    polygon(&corners[..sides], colour);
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
    if state().wide != wide {
        flush();
        state().wide = wide;
        sys::page(page_width());
    }
}

/// 640, or 853 on a wide screen.
pub fn page_width() -> f32 {
    if state().wide { 640.0 * 4.0 / 3.0 } else { 640.0 }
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
    state().scroll = to.into();
}

/// Darkens everything drawn so far, for a pause menu: 0 not at all, 1 to black.
pub fn dim(amount: f32) {
    rectangle(0, 0, page_width(), 480, BLACK.fade(amount));
}

/// The program's own colour, for titles and the chosen row of a menu, until it is changed again. It is gold at first. Use it elsewhere as `ACCENT`, or as `text-accent` in a view.
pub fn accent(colour: Colour) {
    state().accent = colour;
}

/// The colour behind everything, until it is changed again.
pub fn background(colour: Colour) {
    state().background = colour;
}
