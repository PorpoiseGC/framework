//! Particles: many small pictures, such as sparks, that fly apart and fade.

use super::{color::Color, draw, image::Image};
use crate::{math::*, random::random};

use alloc::vec::Vec;

struct Particle {
    at: Vec2,
    speed: Vec2,
    left: f32,
    life: f32,
    tint: Color,
}

/// Holds all particles of a scene. Update and draw it once.
pub struct Particles {
    image: Image,
    particles: Vec<Particle>,
    gravity: f32,
}

impl Particles {
    const MOST: usize = 512;

    /// No particles yet. Each one will be this picture.
    pub fn new(image: Image) -> Particles {
        Particles { image, particles: Vec::with_capacity(128), gravity: 0.12 }
    }
    /// How hard they fall. 0 lets them float.
    pub fn gravity(mut self, gravity: f32) -> Particles {
        self.gravity = gravity;
        self
    }
    /// So many at once, in all directions.
    pub fn burst(&mut self, many: usize, at: impl Into<Vec2>, tint: Color) {
        let at = at.into();
        let many = many.min(Particles::MOST.saturating_sub(self.particles.len()));
        for _ in 0..many {
            let life = random(20.0, 45.0);
            self.particles.push(Particle {
                at,
                speed: vec2(random(1.0, 5.0), 0).rotated(random(0.0, 360.0)),
                left: life,
                life,
                tint,
            });
        }
    }
    /// Moves them. Call it once in `update`.
    pub fn update(&mut self) {
        for s in &mut self.particles {
            s.at += s.speed;
            s.speed = s.speed * 0.95;
            s.speed.y += self.gravity;
            s.left -= 1.0;
        }
        self.particles.retain(|s| s.left > 0.0);
    }
    /// Shows them. Call it once in `draw`.
    pub fn draw(&self) {
        for s in &self.particles {
            let part = s.left / s.life;
            draw(self.image.scale(0.3 + part * 0.7).tint(s.tint).fade(part).glow(), s.at);
        }
    }
    /// How many there are now.
    pub fn count(&self) -> usize {
        self.particles.len()
    }
}
