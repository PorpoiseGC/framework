//! Rectangles and lines, and what holds for the whole picture.
use super::{
    color::*,
    image::upright,
    queue::{flush, push_quad, push_quad_of},
    text::WHITE_DOT,
};
use crate::{
    math::*,
    state::state,
    sys::{self, Blend},
};

const MOST_SIDES: usize = 48; // of a circle; more cannot be seen at 640 dots

/// A filled rectangle, placed by its top left corner.
pub fn rectangle(x: impl Number, y: impl Number, width: impl Number, height: impl Number, color: Color) {
    let start = vec2(x, y);
    fill(upright(start, start + vec2(width, height)), color);
}

/// A rectangle that goes from one color at the top to another at the bottom.
pub fn gradient(x: impl Number, y: impl Number, width: impl Number, height: impl Number, top: Color, bottom: Color) {
    let start = vec2(x, y);
    let corners = upright(start, start + vec2(width, height));
    push_quad_of(WHITE_DOT.texture, Blend::Normal, corners, WHITE_DOT.part, [top, top, bottom, bottom]);
}

/// Any shape with four corners, given clockwise or the other way round.
pub fn quad(corners: [Vec2; 4], color: Color) {
    fill(corners, color);
}

/// A filled shape with any number of corners, given in order. It may not have dents.
pub fn polygon(corners: &[Vec2], color: Color) {
    let Some((first, rest)) = corners.split_first() else { return };
    // Quads that all start at the first corner. The last one may be a triangle, with a corner used twice.
    for at in (0..rest.len().saturating_sub(1)).step_by(2) {
        let last = rest.get(at + 2).unwrap_or(&rest[at + 1]);
        fill([*first, rest[at], rest[at + 1], *last], color);
    }
}

/// A filled circle.
pub fn circle(middle: impl Into<Vec2>, radius: impl Number, color: Color) {
    let (middle, radius) = (middle.into(), radius.float());
    let sides = ((radius.abs() * 2.0) as usize / 4 * 2).clamp(8, MOST_SIDES);
    let turn = 360.0 / sides as f32;
    let corners: [Vec2; MOST_SIDES] = core::array::from_fn(|i| middle + vec2(radius, 0).rotated(turn * i as f32));
    polygon(&corners[..sides], color);
}

/// The same with a color at each corner, which flow into each other.
pub fn quad_gradient(corners: [Vec2; 4], colors: [Color; 4]) {
    push_quad_of(WHITE_DOT.texture, Blend::Normal, corners, WHITE_DOT.part, colors);
}

/// What is drawn in here goes behind everything with depth that is there already. For a background this is quicker than drawing it first, because what is covered costs nothing.
pub fn draw_behind(draw: impl FnOnce()) {
    flush();
    sys::draw_behind(true);
    draw();
    flush();
    sys::draw_behind(false);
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
pub fn line(from: impl Into<Vec2>, to: impl Into<Vec2>, thickness: impl Number, color: Color) {
    let (from, to) = (from.into(), to.into());
    let along = (to - from).direction() * (thickness.float() * 0.5);
    let side = vec2(-along.y, along.x);
    fill([from + side, to + side, to - side, from - side], color);
}

/// Plain color is a stretched white dot from the sheet of letters, so boxes and words go out in one piece.
fn fill(corners: [Vec2; 4], color: Color) {
    push_quad(WHITE_DOT.texture, Blend::Normal, corners, WHITE_DOT.part, color);
}

/// Moves everything flat that is drawn after this: `scroll(self.view)` puts this place in the top left corner. Go back to `scroll((0, 0))` for the words on top. It starts at 0 for every scene.
pub fn scroll(to: impl Into<Vec2>) {
    state().scroll = to.into();
}

/// Darkens everything drawn so far, for a pause menu: 0 not at all, 1 to black.
pub fn dim(amount: f32) {
    rectangle(0, 0, page_width(), 480, BLACK.fade(amount));
}

/// The program's own color, for titles and the chosen row of a menu, until it is changed again. It is gold at first. Use it elsewhere as `ACCENT`, or as `text-accent` in a view.
pub fn accent(color: Color) {
    state().accent = color;
}

/// The color behind everything, until it is changed again.
pub fn background(color: Color) {
    state().background = color;
}
