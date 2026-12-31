//! Runs tests on the Mac, with a simulated console.
use crate::{
    input,
    save::{self, Label},
    scene::{self, Scene},
    state::{self, state},
    sys::{self, Pretend, console},
};
use std::fmt::Display;

const LABEL: Label = Label { file: "test", title: "Test", icon: None };

/// Starts the test: opens a scene, and draws it. The memory card has only what the test saved before this call.
///
/// Set up cards, files and the network before this call. In a test that calls `start` again, the console and its card are new. Give the scene the state that the test needs.
///
/// # Examples
/// ```ignore
/// #[derive(Default)]
/// struct Play {
///     lives: i32,
/// }
///
/// impl Scene for Play {
///     fn draw(&self) {
///         text!(40, 30, "Lives: {}", self.lives);
///     }
/// }
///
/// fn shows_the_lives() {
///     use porpoise::testing::*;
///
///     start(Play { lives: 3 });
///     see("Lives: 3");
/// }
/// ```
#[track_caller]
pub fn start(first: impl Scene) {
    let early = if console(|c| c.is_on) { None } else { save::take_early() };
    console(|c| {
        if c.is_on {
            *c = Pretend::new();
        }
        c.is_on = true;
        if let Some(early) = early {
            c.card = early;
        }
    });
    state::start();
    begin(|| first);
}

/// Reads the save before it creates the scene, as on the console.
#[track_caller]
fn begin<S: Scene>(first: impl FnOnce() -> S) {
    save::read(&LABEL);
    scene::begin(first());
    picture();
}

/// Draws a frame, so that `see` finds what a player would see.
fn picture() {
    console(|c| {
        c.words.clear();
        c.pictures.clear();
        c.models.clear();
        c.sent.clear();
    });
    scene::draw_all();
    save::tell();
    input::tell();
}

/// Does what the main loop on the console does for one frame, except for the drawing.
fn frame(updates: u32) {
    state().inputs.update(&sys::pads());
    for _ in 0..updates {
        console(|c| {
            c.listening.go_on();
            c.voices.go_on();
            c.tracks.iter_mut().flatten().for_each(sys::Track::go_on);
        });
        scene::update_once();
    }
    save::look(&LABEL);
    save::wants_new_start(); // a test has no list of scenes, so the open scene stays
}

/// Runs the game for a number of updates, and then draws a frame. One second of the game is 60 updates.
///
/// After [`updates_per_frame`], the game finishes its last frame, so up to 5 more updates can run.
#[track_caller]
pub fn wait(updates: u32) {
    let in_a_frame = console(|c| c.updates_per_frame).max(1);
    for _ in 0..updates.div_ceil(in_a_frame) {
        frame(in_a_frame);
    }
    picture();
}

/// Switches the console off and on again, and opens a scene: `restart(Title::default)`.
///
/// Only saved values are left. `first` creates the scene after the save was read.
#[track_caller]
pub fn restart<S: Scene>(first: impl FnOnce() -> S) {
    let card = console(|c| core::mem::take(&mut c.card));
    console(|c| {
        let state = c.card_state;
        *c = Pretend::new();
        c.card = card;
        c.card_state = state;
    });
    state::start();
    begin(first);
}

/// Fails the test if the screen differs from the approved screenshot with this name.
///
/// Use it in a test with `in_dolphin`. In other tests, it does nothing. Accept new screenshots with `porpoise approve`.
pub fn matches_screenshot(_: &str) {}

/// Sets the text below the film that `porpoise film` makes, from this moment on. Does nothing in other runs.
pub fn caption(_: impl Display) {}

/// Does nothing here. In Dolphin, it fails tests that need the simulated console.
pub(super) fn only_on_the_mac(_: &str) {}
