//! Calculates the room that shiny models reflect. It is one small image, looked up by the direction that a surface faces.
use crate::{
    out,
    picture::Picture,
    texture::{self, Format, Options},
};
use std::fs;

const SIZE: usize = 64;

/// Writes `ENVIRONMENT_TEXTURE`. Porpoise uses it for its own reflections.
pub fn environment() {
    let mut picture = Picture::blank(SIZE, SIZE);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let across = |i: usize| (i as f32 + 0.5) / SIZE as f32 * 2.0 - 1.0;
            picture.rgba[y * SIZE + x] = dot_of(across(x), -across(y));
        }
    }
    let mut code = String::new();
    texture::write(&mut code, "ENVIRONMENT", &picture, Format::Rgb565, Options::default())
        .expect("cannot write the room");
    fs::write(out().join("environment.rs"), code.replace("::porpoise::", "crate::")).expect("cannot write to OUT_DIR");
}

/// Returns a pixel of the room. It is dim, with a warm window up on the left, a cool strip of light on the right, and a bright rim, because everything reflects more when you see it from the side.
fn dot_of(x: f32, y: f32) -> [u8; 4] {
    let out = (x * x + y * y).min(1.0);
    let ahead = (1.0 - out).sqrt();
    let (from_x, from_y) = (2.0 * x * ahead, 2.0 * y * ahead); // where the reflected light comes from
    let up = (from_y * 0.5 + 0.5).clamp(0.0, 1.0);
    let lamp = |middle: (f32, f32), half: (f32, f32), soft: f32| {
        let inside = |v: f32, middle: f32, half: f32| ((half - (v - middle).abs()) * soft).clamp(0.0, 1.0);
        inside(from_x, middle.0, half.0) * inside(from_y, middle.1, half.1)
    };
    let window = lamp((-0.48, 0.62), (0.44, 0.26), 6.0);
    let strip = lamp((0.93, 0.1), (0.09, 0.7), 8.0);
    let rim = out.powi(4);
    let mix = |dark: f32, light: f32, window_part: f32, strip_part: f32, rim_part: f32| {
        let room = dark + (light - dark) * up * up;
        let all = room + window * window_part + strip * strip_part + rim * rim_part;
        (all.clamp(0.0, 1.0) * 255.0) as u8
    };
    [mix(0.03, 0.2, 1.0, 0.74, 0.3), mix(0.02, 0.21, 0.93, 0.8, 0.31), mix(0.06, 0.24, 0.82, 0.95, 0.38), 255]
}
