//! Flat pictures that stand in the world: trees, enemies, signs.
use super::{
    Drawable,
    image::{Image, Sprite},
    queue::flush,
};
use crate::{math::*, state::state, sys};

/// A picture that stands in the world and always looks at you: `draw(TREE.billboard(3), vec3(…))` is 3 high, with its foot on the place.
#[derive(Clone, Copy)]
pub struct Billboard {
    sprite: Sprite,
    high: f32,
}

impl Image {
    /// Stands in the world, this high, and always faces the camera: `draw(TREE.billboard(2.0), vec3(0, 0, -5))`.
    pub fn billboard(self, high: impl Number) -> Billboard {
        Sprite::from(self).billboard(high)
    }
}

impl Sprite {
    /// Stands in the world, this high, and always faces the camera: `draw(TREE.billboard(2.0), vec3(0, 0, -5))`.
    pub fn billboard(self, high: impl Number) -> Billboard {
        Billboard { sprite: self, high: high.float() }
    }
}

impl Drawable for Billboard {
    type At = Vec3;
    fn draw_at(self, foot: Vec3) {
        let sprite = self.sprite;
        #[cfg(watched)]
        sys::note_model(sprite.image.texture as *const sys::Texture as usize, foot);
        let high = self.high * sprite.size.y;
        let half_wide = self.high * sprite.size.x * sprite.image.width() / sprite.image.height() * 0.5;

        // It stands upright in the world, and its width always lies across the screen.
        let state = state();
        let foot = state.view.matrix.transform_point(foot);
        let up = state.view.matrix.rotate(vec3(0, high, 0));
        if !state.view.sees(foot + up * 0.5, high.max(half_wide.abs() * 2.0)) {
            state.counts.hidden += 1;
            return;
        }
        flush();
        state.counts.batches += 1;
        let (top, side) = (foot + up, vec3(half_wide, 0, 0));
        let corners = [top - side, top + side, foot + side, foot - side].map(|corner| [corner.x, corner.y, corner.z]);
        sys::board(&corners, &sprite.image.part, sprite.image.texture, sprite.tint.0, sprite.blend);
    }
}
