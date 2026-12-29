//! The loop that runs everything on the console.
use super::{
    Scenes,
    reload::adopt,
    screen_words,
    stage::{draw_all, update_once},
    still,
};
use crate::{
    colour::{Colour, rgb},
    files,
    input::{self, Button},
    queue::flush,
    save,
    shapes::{page_width, rectangle},
    sound,
    state::{self, Counts, state},
    sys,
};

const UPDATES: i32 = 60; // in a second, on every TV
const MOST_STEPS: i32 = 6; // in one picture; a game that is slower than that slows down
const BROKEN: Colour = rgb(70, 16, 24);

pub fn run(mut scenes: &'static Scenes) -> ! {
    state::start();
    roll_dice();
    screen_words::begin();
    still::begin();
    save::read(&scenes.label);
    adopt(scenes, true);
    sys::tv(); // forgets the pictures that went by while everything loaded
    let mut clock = Clock { owed: UPDATES };
    loop {
        if let Some((new, fresh)) = sys::new_code() {
            scenes = new;
            sound::hush();
            adopt(scenes, fresh);
        }
        state().counts = Counts::default();
        sys::frame_begin();
        let (mut steps, mut pads) = (clock.steps(), Some(sys::pads()));
        if sys::wants_to_leave() {
            super::quit();
        }
        if state().still.is_wanted() {
            pads = pads.and_then(|pads| state().still.next(&pads));
            steps = pads.is_some() as i32;
        }
        if let Some(pads) = &pads {
            state().inputs.update(pads);
        }
        if state().stage.trouble.is_none() {
            play(steps);
        } else {
            (0..steps).for_each(|_| state().inputs.step()); // so that a controller stops shaking
        }
        if let Some(problem) = &state().stage.trouble {
            explain(problem, scenes);
        }
        save::look(&scenes.label);
        tell_player();
        screen_words::tell();
        report();
        sys::frame_end(if state().stage.trouble.is_some() { BROKEN } else { state().background });
    }
}

/// Turns the TV's pictures, 50 or 60 a second, into updates, which are always 60 a second.
struct Clock {
    owed: i32,
}
impl Clock {
    fn steps(&mut self) -> i32 {
        let (hz, shown) = sys::tv();
        self.owed = (self.owed + shown.max(1) * UPDATES).min(hz * MOST_STEPS + hz - 1);
        let steps = self.owed / hz;
        self.owed -= steps * hz;
        steps
    }
}

/// Every game is different, but a script can ask for the same chance every time.
fn roll_dice() {
    let seed = sys::argument("seed").parse().unwrap_or_else(|_| sys::microseconds() as u32);
    state().dice = (state().dice ^ seed) | 1;
}

/// Runs the game's own code. A mistake in it ends here, as words for the screen.
fn play(steps: i32) {
    let result = sys::attempt(&mut || {
        sys::zone(c"update", true);
        for _ in 0..steps {
            update_once();
        }
        sys::zone(c"update", false);
        sys::zone(c"draw", true);
        draw_all();
        sys::zone(c"draw", false);
    });
    if let Err(problem) = result {
        let state = state();
        state.queue.clear();
        state.stage.changes.clear();
        state.stage.trouble = Some(problem);
    }
}

fn explain(problem: &str, scenes: &'static Scenes) {
    crate::title!(90, "The code broke");
    for (row, line) in problem.lines().enumerate() {
        crate::center!(190 + 28 * row, "{line}");
    }
    crate::center!(360, "Save a repair, or press START to begin again");
    if input::pressed(Button::START) {
        adopt(scenes, true);
    }
}

/// What Porpoise itself has to say, on top of everything.
fn tell_player() {
    save::tell();
    input::tell();
    files::tell();
    let words = sys::note(); // from the Mac, for example that the new code has a mistake in it
    if !words.is_empty() {
        rectangle(0, 444, page_width(), 36, rgb(150, 30, 40));
        crate::text!(24, 450, "{words}");
    }
    flush();
}

/// Numbers for `porpoise perf`.
fn report() {
    let counts = state().counts;
    sys::count(c"batches", counts.batches);
    sys::count(c"corners", counts.corners);
    sys::count(c"triangles", counts.triangles);
    sys::count(c"models", counts.models);
    sys::count(c"hidden", counts.hidden);
    sys::count(c"sound_late", sound::newly_late());
    sys::count(c"memory", sys::asked());
}
