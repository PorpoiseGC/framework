//! TITLE
use porpoise::prelude::*;

#[cfg(test)]
mod tests;

assets!(); // everything in assets/, by name: star.png is STAR
scenes!(Play); // your screens; the game starts with the first one

struct Play {
    star: Point,
    jumps: i32,
}

impl Default for Play {
    fn default() -> Self {
        Play { star: point(320, 240), jumps: 0 }
    }
}

impl Scene for Play {
    /// Runs 60 times a second: what happens.
    fn update(&mut self) {
        self.star += stick() * 5;
        self.star.keep_on_screen();

        if pressed(A) {
            self.star = point(random(40, 600), random(120, 380));
            self.jumps += 1;
            play(COIN);
        }
    }

    /// What it looks like.
    fn draw(&self) {
        title!(40, "TITLE");
        draw(STAR, self.star);
        center!(420, "Move with the stick, jump with A. Jumps: {}", self.jumps);
    }
}
