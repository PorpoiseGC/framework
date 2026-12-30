//! Draw many small images that fly apart and fade, such as sparks.

use super::{color::Color, draw, image::Image};
use crate::{math::*, random::random};

use alloc::vec::Vec;

struct Particle {
    at: Vec2,
    speed: Vec2,
    // updates that remain
    left: f32,
    // updates in all
    life: f32,
    tint: Color,
}

/// All particles that use one image. Keep it in your scene, and call `update` and `draw` once each.
pub struct Particles {
    image: Image,
    particles: Vec<Particle>,
    gravity: f32,
}

impl Particles {
    // more cost too much time
    const MOST: usize = 512;

    /// Returns an empty set of particles. Each particle will show this image.
    pub fn new(image: Image) -> Particles {
        Particles { image, particles: Vec::with_capacity(128), gravity: 0.12 }
    }
    /// Sets how fast the particles fall, in pixels per update, added in each update. The default is 0.12. With 0 they do not fall.
    pub fn gravity(mut self, gravity: f32) -> Particles {
        self.gravity = gravity;
        self
    }
    /// Adds `many` particles that fly from a position in all directions. Each lives for 20 to 45 updates. At most 512 exist at once, and the rest are left out.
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
    /// Moves the particles. Call it once in `update`.
    pub fn update(&mut self) {
        for s in &mut self.particles {
            s.at += s.speed;
            s.speed = s.speed * 0.95;
            s.speed.y += self.gravity;
            s.left -= 1.0;
        }
        self.particles.retain(|s| s.left > 0.0);
    }
    /// Draws the particles. Call it once in `draw`.
    pub fn draw(&self) {
        for s in &self.particles {
            let part = s.left / s.life;
            draw(self.image.scale(0.3 + part * 0.7).tint(s.tint).fade(part).glow(), s.at);
        }
    }
    /// Returns how many particles are alive.
    pub fn count(&self) -> usize {
        self.particles.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{color::RED, image::Image, sys::Texture, testing::*};

    fn particles() -> Particles {
        static DOT: Texture = Texture::PLAIN;
        Particles::new(Image { texture: &DOT, part: [0; 4], size: (8, 8) })
    }

    it!("ends all particles after three quarters of a second", {
        let mut particles = particles();
        particles.burst(30, vec2(100, 100), RED);
        (0..20).for_each(|_| particles.update());
        expect(particles.count()).to_be(30);
        (0..25).for_each(|_| particles.update());
        expect(particles.count()).to_be(0);
    });
    it!("has at most 512 particles", {
        let mut particles = particles();
        (0..3).for_each(|_| particles.burst(300, vec2(100, 100), RED));
        expect(particles.count()).to_be(512);
    });
    it!("falls as hard as the game says", {
        let lowest = |gravity: f32| {
            let mut particles = particles().gravity(gravity);
            particles.burst(30, vec2(0, 0), RED);
            (0..19).for_each(|_| particles.update());
            particles.particles.iter().map(|particle| particle.at.y).sum::<f32>() / 30.0
        };
        expect(lowest(1.0) > lowest(0.0) + 50.0).to_be(true);
    });
}
