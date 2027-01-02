//! Draw images that stand in a 3D world and face the camera, such as trees and signs.
use super::{
    Drawable,
    camera::need_camera,
    image::{Image, Sprite},
    queue::flush,
};
use crate::{math::*, state::state, sys};

/// An image in the world that always faces the camera. [`Image::billboard`] makes it.
#[derive(Clone, Copy)]
pub struct Billboard {
    sprite: Sprite,
    high: f32,
}

impl Image {
    /// Returns the image as something that stands in the world and faces the camera. `high` is its height in units of the world, and the position is its foot: `draw(TREE.billboard(2.0), vec3(0, 0, -5))`.
    pub fn billboard(self, high: impl Number) -> Billboard {
        Sprite::from(self).billboard(high)
    }
}

impl Sprite {
    /// Returns the sprite as something that stands in the world and faces the camera. `high` is its height in units of the world, and the position is its foot: `draw(TREE.billboard(2.0), vec3(0, 0, -5))`.
    pub fn billboard(self, high: impl Number) -> Billboard {
        Billboard { sprite: self, high: high.float() }
    }
}

impl Drawable for Billboard {
    type At = Vec3;
    fn draw_at(self, foot: Vec3) {
        need_camera();
        let sprite = self.sprite;
        #[cfg(watched)]
        sys::note_model(sprite.image.texture as *const sys::Texture as usize, foot);
        let high = self.high * sprite.size.y;
        let half_wide = self.high * sprite.size.x * sprite.image.width() / sprite.image.height() * 0.5;

        // Upright in the world, with its width always across the screen.
        let state = state();
        let foot = state.view.matrix.transform_point(foot);
        let up = state.view.matrix.rotate(vec3(0, high, 0));
        if !state.view.sees(foot + up * 0.5, high.max(half_wide.abs() * 2.0)) {
            state.counts.hidden += 1;
            return;
        }
        flush();
        state.counts.batches += 1;
        state.counts.corners += 4;
        state.counts.triangles += 2;
        let (top, side) = (foot + up, vec3(half_wide, 0, 0));
        let corners = [top - side, top + side, foot + side, foot - side].map(|corner| [corner.x, corner.y, corner.z]);
        state.vertex_inputs.forget();
        sys::board(
            &corners,
            &sprite.image.part,
            sprite.image.texture,
            sprite.color().or_accent(state.accent).0,
            sprite.blend,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{prelude::*, testing::*};

    fn tree() -> Image {
        static TREE: sys::Texture = sys::Texture::PLAIN;
        Image { texture: &TREE, size: (8, 8), part: [0; 4] }
    }

    it!("counts the vertices and triangles of a billboard in what a frame costs", {
        struct Forest;
        impl Scene for Forest {
            fn draw(&self) {
                camera(Camera::new(vec3(0, 2, 6), vec3(0, 0, 0)));
                draw(tree().billboard(1.0), vec3(0, 0, 0));
                draw(tree().billboard(1.0), vec3(1, 0, 0));
            }
        }
        start(Forest);

        let counts = state().counts;
        expect((counts.corners, counts.triangles)).to_be((8, 4));
    });
}
