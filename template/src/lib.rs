//! TITLE
use porpoise::prelude::*;

#[cfg(test)]
mod tests;

assets!(); // names each file in assets/: ship.png is SHIP, coin.wav is COIN
scenes!(Play); // the screens of your game, first the one that it starts with

struct Play {
    ship: Vec2,
    star: Vec2,
    score: i32,
}

impl Default for Play {
    fn default() -> Self {
        Play { ship: vec2(320, 400), star: vec2(320, 200), score: 0 }
    }
}

impl Scene for Play {
    /// Decides what happens. Porpoise calls it 60 times a second.
    fn update(&mut self) {
        self.ship += stick() * 5;
        self.ship.keep_on_screen();

        if self.star.near(self.ship, 28) {
            self.score += 1;
            play(COIN);
            self.star = vec2(random(40, 600), random(120, 380));
        }
    }

    /// Draws the result.
    fn draw(&self) {
        title!(40, "TITLE");
        draw(STAR, self.star);
        draw(SHIP, self.ship);
        center!(430, "Fly to the star. Score: {}", self.score);
    }
}
