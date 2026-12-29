//! Everything that ends up in the picture.
pub mod antialias;
pub mod billboard;
pub mod camera;
pub mod canvas;
pub mod color;
mod hit;
pub mod image;
pub mod mesh;
pub mod model;
pub mod morph;
pub mod particles;
pub(crate) mod queue;
pub mod shapes;
pub mod text;
mod visible;

/// Whatever `draw` can put on the screen.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be drawn",
    note = "draw a picture or a model from the `assets` folder, such as `draw(SHIP, vec2(320, 240))`"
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
