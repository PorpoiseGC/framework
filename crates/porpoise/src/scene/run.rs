//! The loop that runs everything on the console.
use super::{
    Scenes,
    reload::{adopt, begin_again},
    screen_words,
    stage::{draw_all, press_reset, update_once},
    still,
};
use crate::{
    color::{Color, rgb},
    files,
    input::{self, Button},
    performance,
    queue::flush,
    random::set_random_seed,
    save,
    shapes::{page_width, rectangle},
    sound,
    state::{self, Counts, state},
    sys,
};

const UPDATES_PER_SECOND: i32 = 60; // on every TV
const MOST_UPDATES_PER_FRAME: i32 = 6; // below 10 frames a second, the game plays in slow motion
const CRASH_BACKGROUND: Color = rgb(70, 16, 24);

pub fn run(mut scenes: &'static Scenes) -> ! {
    state::start();
    roll_dice();
    screen_words::begin();
    still::begin();
    sys::name_game(scenes.label.file);
    save::read(&scenes.label);
    adopt(scenes, true);
    sys::tv(); // resets its count of frames, or the first update would catch up on the loading time
    let mut clock = Clock::new();
    loop {
        if let Some((new, fresh)) = sys::new_code() {
            scenes = new;
            sound::hush();
            adopt(scenes, fresh);
        }
        state().counts = Counts::default();
        sys::frame_begin();
        sys::frame_update(true);
        let tv = sys::tv();
        let (mut steps, mut pads) = (clock.steps(tv), Some(sys::pads()));
        if sys::reset_was_pressed() {
            press_reset();
        }
        if state().still.is_wanted() {
            pads = pads.and_then(|pads| state().still.next(&pads));
            steps = pads.is_some() as i32;
        }
        if let Some(pads) = &pads {
            state().inputs.update(pads);
        }
        if state().stage.trouble.is_none() {
            play(steps, tv.0);
        } else {
            (0..steps).for_each(|_| state().inputs.step()); // so that a rumble ends
        }
        sys::frame_show(); // after a crash in the update
        if let Some(problem) = &state().stage.trouble {
            explain(problem, scenes);
        }
        save::look(&scenes.label);
        if save::wants_new_start() {
            begin_again(scenes);
        }
        performance::tell();
        tell_player();
        screen_words::tell();
        report();
        sys::frame_end(if state().stage.trouble.is_some() { CRASH_BACKGROUND } else { state().background });
        if !state().performance.overlaps {
            sys::frame_show();
        }
    }
}

/// Turns the frames of the TV, 50 or 60 a second, into updates, which are always 60 a second.
struct Clock {
    owed: i32,
}
impl Clock {
    /// Returns a clock that gives the first frame an update, also on a TV with 50 frames a second.
    fn new() -> Clock {
        Clock { owed: UPDATES_PER_SECOND }
    }
    /// Returns the number of updates before the next frame. The TV shows `hz` frames a second, and has shown `shown` frames since the last call.
    fn steps(&mut self, (hz, shown): (i32, i32)) -> i32 {
        self.owed = (self.owed + shown.max(1) * UPDATES_PER_SECOND).min(hz * MOST_UPDATES_PER_FRAME + hz - 1);
        let steps = self.owed / hz;
        self.owed -= steps * hz;
        steps
    }
}

/// Sets the random seed from the clock, or from the setting `seed` of a script.
fn roll_dice() {
    set_random_seed(sys::argument("seed").parse().unwrap_or_else(|_| sys::microseconds() as u32));
}

/// Runs the game's own code. In a debug build, a crash in it ends here and becomes a message.
fn play(steps: i32, hz: i32) {
    let result = sys::attempt(&mut || {
        sys::zone(c"update", true);
        for _ in 0..steps {
            update_once();
        }
        sys::zone(c"update", false);
        sys::frame_update(false);
        sys::frame_show(); // the last frame, when frames overlap
        performance::frame(hz);
        sys::frame_draw();
        sys::zone(c"draw", true);
        draw_all();
        sys::zone(c"draw", false);
    });
    if let Err(problem) = result {
        let state = state();
        state.queue.clear();
        crate::gx::reset(); // the crash may have been inside of `gx::draw`
        state.stage.changes.clear();
        state.stage.reset = false;
        state.stage.trouble = Some(problem);
    }
}

fn explain(problem: &str, scenes: &'static Scenes) {
    crate::title!(90, "The game crashed");
    for (row, line) in problem.lines().enumerate() {
        crate::center!(190 + 28 * row, "{line}");
    }
    crate::center!(360, "Fix the code and save, or press START to restart");
    if input::just_pressed(Button::START) {
        adopt(scenes, true);
    }
}

/// Draws Porpoise's own messages, on top of everything.
fn tell_player() {
    save::tell();
    input::tell();
    files::tell();
    let words = sys::note(); // from the Mac, for example that the new code does not compile
    if !words.is_empty() {
        rectangle(0, 444, page_width(), 36, rgb(150, 30, 40));
        crate::text!(24, 450, "{words}");
    }
    flush();
}

/// Reports the counts of this frame to `porpoise perf`.
fn report() {
    let counts = state().counts;
    sys::count(c"batches", counts.batches);
    sys::count(c"all_vertices", counts.corners);
    sys::count(c"triangles", counts.triangles);
    sys::count(c"models", counts.models);
    sys::count(c"hidden", counts.hidden);
    sys::count(c"sound_late", sound::newly_late());
    sys::count(c"memory", sys::asked());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use std::vec::Vec;

    /// Returns the number of updates before each of these frames.
    fn updates(hz: i32, shown: impl IntoIterator<Item = i32>) -> Vec<i32> {
        let mut clock = Clock::new();
        shown.into_iter().map(|shown| clock.steps((hz, shown))).collect()
    }

    it!("has 60 updates a second on every TV, however slow the game draws", {
        for hz in [50, 60] {
            for shown in 1..=5 {
                let frames = hz * 10 / shown;
                let total: i32 = updates(hz, core::iter::repeat_n(shown, frames as usize)).iter().sum();
                let right = frames * shown * 60 / hz + 1; // and one for the first frame
                assert!(
                    (total - right).abs() <= 1,
                    "{total} updates and not {right} at {hz} Hz, {shown} on the TV each"
                );
            }
        }
    });
    it!("spreads the updates evenly", {
        assert!(updates(60, [1; 60])[1..].iter().all(|steps| *steps == 1));
        assert!(updates(60, [2; 60])[1..].iter().all(|steps| *steps == 2));
        // On a TV with 50 frames a second, every fifth has two updates.
        let doubles: Vec<_> = (1..50).filter(|i| updates(50, [1; 50])[*i] == 2).collect();
        assert!(doubles.windows(2).all(|two| two[1] - two[0] == 5), "two updates in {doubles:?}");
    });
    it!("makes up for a frame that took longer", {
        expect(updates(60, [1, 3, 1])[1..].to_vec()).to_be([3, 1]);
    });
    it!("skips the time of a long stop, except for six updates", {
        for hz in [50, 60] {
            let steps = updates(hz, [1, 10_000, 1, 1, 1]);
            expect(steps[1]).to_be(6);
            assert!(steps[2..].iter().all(|steps| *steps <= 2), "{steps:?} at {hz} Hz");
        }
    });
}
