//! Smooth edges. Every picture is moved by less than a pixel and mixed with those before it. Once nothing moves, sixteen pictures are averaged, and from then on the result is shown again without drawing anything.
use super::{
    camera::{Camera, View, camera},
    queue::flush,
    shapes::page_width,
};
use crate::{math::*, state::state, sys};
use alloc::vec::Vec;

const ENOUGH: u32 = 16; // pictures in the average
const STILL: f32 = 0.03; // pixels; less than this is no movement
const KEPT: f32 = 0.68; // of the past, when things hardly move

#[derive(Default)]
pub struct Antialias {
    /// The picture that everything is mixed with, or nothing when there was no memory for it.
    kept: Option<*mut u8>,
    asked: bool,
    before: Option<Before>,
    still: u32,
    pictures: u32,
    /// For measuring: what stands still is drawn all the same.
    always: bool,
}

struct Before {
    view: View,
    moved: Vec<f32>,
    state: Vec<i32>,
    update: u32,
}

/// Draws the part of the picture with depth, with smooth edges. What `draw` draws must not depend on anything that is not in the other three, or it will not be seen:
///
/// - `eye`: the camera. `draw` needs no other.
/// - `moved`: everything that moves by itself, each as a number of pixels. The faster it goes, the less of the past is kept, or it would leave a trail.
/// - `state`: everything else, such as what is chosen. When it changes, the past is dropped.
pub fn antialias(eye: Camera, moved: &[f32], state: &[i32], draw: impl FnOnce()) {
    flush();
    let Some(kept) = memory() else {
        camera(eye);
        return draw();
    };
    let share = match share_of_the_past(&eye, moved, state) {
        Past::Enough => return sys::show_picture(kept, 255),
        Past::Share(share) => share,
    };
    camera(eye.screen_center(eye.screen_center + shake()));
    draw();
    flush();
    if share > 0 {
        sys::show_picture(kept, share);
    }
    sys::keep_picture(kept);
}

fn memory() -> Option<*mut u8> {
    let antialias = &mut state().antialias;
    if !antialias.asked {
        antialias.asked = true;
        antialias.always = !sys::argument("perf").is_empty();
        antialias.kept = sys::try_memory(sys::picture_bytes());
    }
    antialias.kept
}

enum Past {
    /// Nothing moved for so long that the average is as good as it gets.
    Enough,
    /// How much of the past goes into the next picture, of 255.
    Share(u8),
}

fn share_of_the_past(eye: &Camera, moved: &[f32], numbers: &[i32]) -> Past {
    let state = state();
    let update = state.stage.updates;
    let antialias = &mut state.antialias;
    let now = Before { view: View::of(eye), moved: moved.to_vec(), state: numbers.to_vec(), update };
    antialias.pictures = antialias.pictures.wrapping_add(1);

    let seen_lately = |before: &Before| update.wrapping_sub(before.update) < 12;
    let Some(before) = antialias.before.as_mut().filter(|before| before.state == numbers && seen_lately(before)) else {
        antialias.before = Some(now);
        antialias.still = 0;
        return Past::Share(0);
    };
    let far = distance(before, &now, eye);
    if far < STILL {
        before.update = update; // the rest stays, so that a very slow movement is noticed in the end
        antialias.still += 1;
        if antialias.still > ENOUGH && !antialias.always {
            if antialias.still == ENOUGH + 1 {
                sys::mark(c"settled");
            }
            return Past::Enough;
        }
        let averaged = antialias.still.min(ENOUGH - 1);
        return Past::Share((255 * averaged / (averaged + 1)) as u8);
    }
    antialias.before = Some(now);
    antialias.still = 1;
    let share = KEPT / (1.0 + 0.6 * far);
    Past::Share(if share < 0.08 { 0 } else { (255.0 * share) as u8 })
}

/// How far the picture has moved, in pixels, about: whatever moves by itself, and a few points near the middle of the view.
fn distance(before: &Before, now: &Before, eye: &Camera) -> f32 {
    let by_itself = before.moved.iter().zip(&now.moved).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
    let size = (eye.eye - eye.at).length();
    let around = [(0.0, 0.0, 0.0), (0.18, 0.0, 0.0), (-0.18, 0.0, 0.0), (0.0, 0.14, 0.12), (0.0, -0.1, -0.12)];
    let points = around.map(|(x, y, z)| eye.at + vec3(x, y, z) * size);
    let spot = |view: &View, at: Vec3| {
        let mut seen = view.matrix.transform_point(at);
        seen.z = seen.z.min(-4.0);
        view.project(seen)
    };
    let step = |at: Vec3| {
        let by = spot(&before.view, at) - spot(&now.view, at);
        by.x.abs().max(by.y.abs())
    };
    points.into_iter().map(step).fold(by_itself, f32::max)
}

/// Less than a pixel, another way each time, and evenly spread wherever it stops.
fn shake() -> Vec2 {
    let antialias = &state().antialias;
    let number = if antialias.still > 0 { antialias.still } else { antialias.pictures } % ENOUGH + 1;
    vec2(-spread(number, 2) * page_width() / 640.0, spread(number, 3))
}

/// 1/2, 1/4, 3/4, 1/8 and so on, less a half.
fn spread(mut number: u32, base: u32) -> f32 {
    let (mut part, mut sum) = (1.0, 0.0);
    while number > 0 {
        part /= base as f32;
        sum += part * (number % base) as f32;
        number /= base;
    }
    sum - 0.5
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{scene::Scene, testing::*};

    /// Counts how often it is really drawn.
    #[derive(Default)]
    struct Shown {
        moves: bool,
        place: f32,
        chosen: i32,
        drawn: core::cell::Cell<u32>,
    }
    impl Scene for Shown {
        fn update(&mut self) {
            self.place += self.moves as i32 as f32;
        }
        fn draw(&self) {
            let eye = Camera::new(vec3(0, 0, 10), vec3(0, 0, 0));
            antialias(eye, &[self.place], &[self.chosen], || self.drawn.set(self.drawn.get() + 1));
        }
    }
    /// `wait` draws only once, at its end.
    fn frames(many: u32) {
        (0..many).for_each(|_| wait(1));
    }
    fn drawn() -> u32 {
        current_scene::<Shown>().drawn.get()
    }
    /// What went into the last frame from those before it.
    fn blended() -> Option<u8> {
        sys::console(|c| c.blended.last().copied())
    }

    it!("stops drawing once nothing moved for sixteen frames, and shows the average", {
        start(Shown::default());
        expect(blended()).to_be(None); // there is no past yet
        frames(1);
        expect(blended()).to_be(Some(127)); // half of each
        frames(1);
        expect(blended()).to_be(Some(170)); // two parts of three
        frames(40);
        expect(drawn()).to_be(ENOUGH + 1);
        expect(blended()).to_be(Some(255));
    });
    it!("draws again when something moves, and keeps less of the past then", {
        start(Shown::default());
        frames(40);
        let before = drawn();
        current_scene_mut::<Shown>().moves = true;
        frames(5);
        expect(drawn()).to_be(before + 5);
        expect(blended()).to_be(Some(108));
    });
    it!("drops the past when something else changes", {
        start(Shown::default());
        frames(40);
        let before = (drawn(), sys::console(|c| c.blended.len()));
        current_scene_mut::<Shown>().chosen = 1;
        frames(1);
        expect((drawn(), sys::console(|c| c.blended.len()))).to_be((before.0 + 1, before.1));
    });
    it!("moves each of the sixteen frames another way, by at most half a pixel, and all together by nothing", {
        let ways: alloc::vec::Vec<_> = (1..=ENOUGH).map(|number| (spread(number, 2), spread(number, 3))).collect();
        for (i, way) in ways.iter().enumerate() {
            expect(way.0.abs() <= 0.5 && way.1.abs() <= 0.5).to_be(true);
            expect(ways[..i].contains(way)).to_be(false);
        }
        let sum = ways.iter().fold((0.0, 0.0), |sum, way| (sum.0 + way.0, sum.1 + way.1));
        expect(sum.0.abs() < 1.0 && sum.1.abs() < 1.0).to_be(true); // less than a sixteenth of a pixel for each
    });
}
