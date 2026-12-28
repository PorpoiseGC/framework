//! Sparks: many small pictures that fly apart and fade.

use super::{colour::Colour, draw, image::Image};
use crate::{math::*, random::random};

use alloc::vec::Vec;

struct Spark {
    at: Point,
    speed: Point,
    left: f32,
    life: f32,
    tint: Colour,
}

/// Holds all sparks of a scene. Update and draw it once.
pub struct Sparks {
    image: Image,
    sparks: Vec<Spark>,
    pull: f32,
}

impl Sparks {
    const MOST: usize = 512;

    /// No sparks yet. Each one will be this picture.
    pub fn new(image: Image) -> Sparks {
        Sparks { image, sparks: Vec::with_capacity(128), pull: 0.12 }
    }
    /// How hard they fall. 0 lets them float.
    pub fn pull(mut self, pull: f32) -> Sparks {
        self.pull = pull;
        self
    }
    /// So many at once, in all directions.
    pub fn burst(&mut self, many: usize, at: impl Into<Point>, tint: Colour) {
        let at = at.into();
        let many = many.min(Sparks::MOST.saturating_sub(self.sparks.len()));
        for _ in 0..many {
            let life = random(20.0, 45.0);
            self.sparks.push(Spark {
                at,
                speed: point(random(1.0, 5.0), 0).turned(random(0.0, 360.0)),
                left: life,
                life,
                tint,
            });
        }
    }
    /// Moves them. Call it once in `update`.
    pub fn update(&mut self) {
        for s in &mut self.sparks {
            s.at += s.speed;
            s.speed = s.speed * 0.95;
            s.speed.y += self.pull;
            s.left -= 1.0;
        }
        self.sparks.retain(|s| s.left > 0.0);
    }
    /// Shows them. Call it once in `draw`.
    pub fn draw(&self) {
        for s in &self.sparks {
            let part = s.left / s.life;
            draw(self.image.scale(0.3 + part * 0.7).tint(s.tint).fade(part).glow(), s.at);
        }
    }
    /// How many there are now.
    pub fn count(&self) -> usize {
        self.sparks.len()
    }
}
