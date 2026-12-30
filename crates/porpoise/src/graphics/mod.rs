//! Draw images, shapes, text and 3D models.
pub mod antialias;
pub mod billboard;
pub mod camera;
pub mod canvas;
pub mod color;
pub mod gx;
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

/// Implemented by everything that `draw` can put on the screen: images, sprites, canvases, models, meshes and billboards.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be drawn",
    note = "`draw` takes an image, sprite or model, such as `SHIP` from `assets/ship.png`"
)]
pub trait Drawable {
    /// The type of the position: [`Vec2`](crate::math::Vec2) in 2D, [`Vec3`](crate::math::Vec3) in 3D.
    type At;
    /// Draws this thing at a position. Call [`draw`] instead.
    #[cfg_attr(debug_assertions, track_caller)]
    fn draw_at(self, at: Self::At);
}

/// Draws an image or a model at a position. An image has its middle there. The position is on the screen for an image, and in the world for a model.
///
/// # Panics
/// Panics for a model, a mesh or a billboard if `camera` was not called before.
#[inline]
#[cfg_attr(debug_assertions, track_caller)]
pub fn draw<D: Drawable>(what: D, at: impl Into<D::At>) {
    what.draw_at(at.into())
}
