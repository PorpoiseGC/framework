//! Draw rectangles, circles, lines and gradients, and set what applies to the whole screen.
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

const MOST_SIDES: usize = 48; // of a circle. More make no visible difference at 640 pixels

/// Draws a filled rectangle. `x` and `y` are its top left corner, in pixels.
pub fn rectangle(x: impl Number, y: impl Number, width: impl Number, height: impl Number, color: Color) {
    let start = vec2(x, y);
    fill(upright(start, start + vec2(width, height)), color);
}

/// Draws a rectangle that changes from one color at the top to another at the bottom.
pub fn gradient(x: impl Number, y: impl Number, width: impl Number, height: impl Number, top: Color, bottom: Color) {
    let start = vec2(x, y);
    let corners = upright(start, start + vec2(width, height));
    push_quad_of(WHITE_DOT.texture, Blend::Normal, corners, WHITE_DOT.part, [top, top, bottom, bottom]);
}

/// Draws a filled shape with four corners. List the corners in order around the shape, in either direction.
pub fn quad(corners: [Vec2; 4], color: Color) {
    fill(corners, color);
}

/// Draws a filled shape with any number of corners, listed in order. It must be convex: no corner may point inwards.
pub fn polygon(corners: &[Vec2], color: Color) {
    let Some((first, rest)) = corners.split_first() else { return };
    // Quads that all start at the first corner. The last one may be a triangle, with a corner used twice.
    for at in (0..rest.len().saturating_sub(1)).step_by(2) {
        let last = rest.get(at + 2).unwrap_or(&rest[at + 1]);
        fill([*first, rest[at], rest[at + 1], *last], color);
    }
}

/// Draws a filled circle. `radius` is in pixels.
pub fn circle(middle: impl Into<Vec2>, radius: impl Number, color: Color) {
    let (middle, radius) = (middle.into(), radius.float());
    let sides = ((radius.abs() * 2.0) as usize / 4 * 2).clamp(8, MOST_SIDES);
    let turn = 360.0 / sides as f32;
    let corners: [Vec2; MOST_SIDES] = core::array::from_fn(|i| middle + vec2(radius, 0).rotated(turn * i as f32));
    polygon(&corners[..sides], color);
}

/// Draws a shape with four corners and a color at each. The colors blend into each other.
pub fn quad_gradient(corners: [Vec2; 4], colors: [Color; 4]) {
    push_quad_of(WHITE_DOT.texture, Blend::Normal, corners, WHITE_DOT.part, colors);
}

/// Draws 2D images and shapes behind the 3D models that are already on the screen. This is faster than drawing a background first, because the console skips the pixels that a model covers.
pub fn draw_behind(draw: impl FnOnce()) {
    flush();
    sys::draw_behind(true);
    draw();
    flush();
    sys::draw_behind(false);
}

/// Sets the page to 853 pixels wide for a 16:9 TV, or back to 640. A wide TV stretches the image by a third, so everything keeps its shape there.
pub fn wide_screen(wide: bool) {
    if state().wide != wide {
        flush();
        state().wide = wide;
        sys::page(page_width());
    }
}

/// Returns the width of the page in pixels: 640, or 853.33 after `wide_screen(true)`.
pub fn page_width() -> f32 {
    if state().wide { 640.0 * 4.0 / 3.0 } else { 640.0 }
}

/// Draws a straight line. `thickness` is in pixels.
pub fn line(from: impl Into<Vec2>, to: impl Into<Vec2>, thickness: impl Number, color: Color) {
    let (from, to) = (from.into(), to.into());
    let along = (to - from).direction() * (thickness.float() * 0.5);
    let side = vec2(-along.y, along.x);
    fill([from + side, to + side, to - side, from - side], color);
}

/// Fills a shape with the white pixel on the font sheet. Shapes and text then go to the graphics chip in one batch.
fn fill(corners: [Vec2; 4], color: Color) {
    push_quad(WHITE_DOT.texture, Blend::Normal, corners, WHITE_DOT.part, color);
}

/// Moves everything in 2D that you draw after this call. The position `to` is then at the top left of the screen. Call `scroll((0, 0))` before you draw the score. Each scene starts at (0, 0).
pub fn scroll(to: impl Into<Vec2>) {
    state().scroll = to.into();
}

/// Darkens everything drawn so far, for a pause menu. 0 changes nothing, and 1 is black.
pub fn dim(amount: f32) {
    rectangle(0, 0, page_width(), 480, BLACK.fade(amount));
}

/// Sets the accent color, for titles and the chosen row of a menu, until you change it again. The default is `GOLD`. Use the color as [`ACCENT`], or as `text-accent` in a view.
pub fn accent(color: Color) {
    state().accent = color;
}

/// Sets the color behind everything, until you change it again. The default is `NIGHT`.
pub fn background(color: Color) {
    state().background = color;
}
