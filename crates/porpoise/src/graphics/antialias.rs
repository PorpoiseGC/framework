//! Smooth the edges of a 3D scene. Porpoise moves each frame by less than a pixel and blends it with the frames before it. When nothing moves, it averages sixteen frames, and then shows that result again without drawing.
use super::{
    camera::{Camera, View, camera},
    queue::flush,
    shapes::page_width,
};
use crate::{math::*, state::state, sys};
use alloc::vec::Vec;

const ENOUGH: u32 = 16; // then the average is finished
const STILL: f32 = 0.03; // in pixels. Less than this is no movement
const KEPT: f32 = 0.68; // share of the past in a frame, when things hardly move

#[derive(Default)]
pub struct Antialias {
    /// The frame that all others are blended with. `None` if there was no memory for it.
    kept: Option<*mut u8>,
    asked: bool,
    before: Option<Before>,
    still: u32,
    pictures: u32,
    /// For measuring: draws also when nothing moves.
    always: bool,
}

struct Before {
    view: View,
    moved: Vec<f32>,
    state: Vec<i32>,
    update: u32,
}

/// Draws a 3D scene with smooth edges. Everything that changes what `draw` shows must be in the other arguments, or the screen will not show the change:
///
/// - `eye`: the camera. Do not call `camera` in `draw`.
/// - `moved`: everything that moves, each as a number of pixels. The faster it moves, the less Porpoise blends, or it would leave a trail.
/// - `state`: everything else, such as what is chosen. When it changes, blending starts again.
pub fn antialias(eye: Camera, moved: &[f32], state: &[i32], draw: impl FnOnce()) {
    flush();
    let Some(kept) = memory() else {
        camera(eye);
        return draw();
    };
    let share = match share_of_the_past(&eye, moved, state) {
        Past::Enough => return show(kept, 255),
        Past::Share(share) => share,
    };
    camera(eye.screen_center(eye.screen_center + shake()));
    draw();
    flush();
    if share > 0 {
        show(kept, share);
    }
    sys::keep_picture(kept);
}

/// Draws the frame that was kept over the whole screen.
fn show(kept: *const u8, share: u8) {
    let state = state();
    state.counts.batches += 1;
    state.counts.corners += 4;
    state.vertex_inputs.forget();
    sys::show_picture(kept, share);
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
    /// Nothing has moved for so many frames that the average is finished.
    Enough,
    /// How much of the past goes into this frame, of 255.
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
        before.update = update; // the rest stays, so that a very slow movement adds up and is noticed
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

/// Returns about how many pixels the scene has moved. Looks at `moved` and at a few points near the middle of the view.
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

/// Returns an offset of less than a pixel, another one for each frame, and evenly spread wherever it stops.
fn shake() -> Vec2 {
    let antialias = &state().antialias;
    let number = if antialias.still > 0 { antialias.still } else { antialias.pictures } % ENOUGH + 1;
    vec2(-spread(number, 2) * page_width() / 640.0, spread(number, 3))
}

/// Returns 1/2, 1/4, 3/4, 1/8 and so on, minus a half.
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

    /// Counts how many times it is drawn.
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
    /// Returns how much of the earlier frames went into the last one, from 0 to 255.
    fn blended() -> Option<u8> {
        sys::console(|c| c.blended.last().copied())
    }

    it!("stops drawing once nothing moved for sixteen frames, and shows the average", {
        start(Shown::default());
        expect(blended()).to_be(None); // there is no earlier frame yet
        frames(1);
        expect(blended()).to_be(Some(127)); // one half
        frames(1);
        expect(blended()).to_be(Some(170)); // two thirds
        frames(40);
        expect(drawn()).to_be(ENOUGH + 1);
        expect(blended()).to_be(Some(255));
    });
    it!("lets `porpoise::gx` send the inputs of the vertices again after a frame that it shows again", {
        use crate::gx::{Attribute, Input};
        let place = [(Attribute::Position, Input::Direct)];
        state().vertex_inputs.change(&place);
        show(core::ptr::null(), 255);
        expect(state().vertex_inputs.change(&place)).to_be(true);
    });
    it!("counts the vertices of the frame that it blends in", {
        start(Shown::default());
        expect(state().counts.corners).to_be(0); // the first frame blends nothing, and this scene draws nothing else
        frames(1);
        expect(state().counts.corners).to_be(4);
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
        expect(sum.0.abs() < 1.0 && sum.1.abs() < 1.0).to_be(true); // less than 1/16 of a pixel for each frame
    });
}
