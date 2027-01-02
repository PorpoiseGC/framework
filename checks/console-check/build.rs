use porpoise_build::{Geometry, Sound, Triangle, pack_samples};
use std::f32::consts::{PI, TAU};
use std::path::Path;

const ROUND: usize = 24;
const HIGH: usize = 12;
const MANY: usize = 270; // more than the 256 copies that Porpoise keeps in sound memory
const RATE: usize = 32_000;

fn main() {
    porpoise_build::assets_with(|assets| {
        for number in 0..MANY {
            assets.sound(&format!("MANY_{number}"), short_tone(number))?;
        }
        assets.model("BALL", ball())?;
        assets.model("STONE", in_one_color(ball()))?;
        assets.poses("BENT", &[ball(), flatter(ball())])
    });
    let names: Vec<String> = (0..MANY).map(|number| format!("MANY_{number}")).collect();
    let file = Path::new(&std::env::var("OUT_DIR").unwrap()).join("many.rs");
    std::fs::write(file, format!("static MANY: [Sound; {MANY}] = [{}];", names.join(", "))).unwrap();
}

/// Returns a tone of 40 milliseconds. Each number has another pitch.
fn short_tone(number: usize) -> Sound {
    let wave = |i: usize| ((i as f32 * (300 + number) as f32 / RATE as f32 * TAU).sin() * 8000.0) as i16;
    let samples: Vec<i16> = (0..RATE / 25).map(wave).collect();
    Sound { length: samples.len(), rate: RATE as u32, loop_start: None, channels: vec![pack_samples(&samples, 0)] }
}

/// Its color lets half of the light through, which `transparent` and `reflection_from_alpha` use.
fn in_one_color(mut shape: Geometry) -> Geometry {
    shape.triangles.iter_mut().for_each(|triangle| triangle.color = 0);
    shape.colors = vec![[200, 130, 90, 140]];
    shape
}

fn flatter(mut shape: Geometry) -> Geometry {
    for place in shape.triangles.iter_mut().flat_map(|triangle| &mut triangle.places) {
        place[1] *= 0.4;
    }
    shape
}

/// Returns a ball with a dent, in patches of four colors. It has more than 500 faces, so Porpoise cuts it into pieces and leaves out the pieces that face away from the camera.
fn ball() -> Geometry {
    let place = |round: usize, high: usize| {
        let (across, up) = (round as f32 / ROUND as f32 * TAU, high as f32 / HIGH as f32 * PI);
        let size = if up.cos() > 0.6 { 0.7 } else { 1.0 };
        [up.sin() * across.cos() * size, up.cos() * size, up.sin() * across.sin() * size]
    };
    let mut triangles = Vec::new();
    for high in 0..HIGH {
        for round in 0..ROUND {
            let color = ((round / 4 + high / 3) % 4) as u8;
            let [a, b, c, d] = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(right, down)| place(round + right, high + down));
            for places in [[a, b, c], [a, c, d]] {
                triangles.push(Triangle { places, normals: places, uvs: [[0.0; 2]; 3], color });
            }
        }
    }
    let colors = vec![[230, 80, 70, 255], [240, 200, 80, 255], [80, 170, 230, 255], [240, 240, 240, 255]];
    Geometry { triangles, colors }
}
