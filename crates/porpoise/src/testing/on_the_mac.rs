//! Tests on the Mac: a pretend console, and what can be put into it.
use crate::{
    input,
    save::{self, Label},
    scene::{self, Scene},
    state::{self, state},
    sys::{self, Pretend, console},
};
use std::fmt::Display;

const LABEL: Label = Label { file: "test", title: "Test", icon: None };

/// Switches a fresh console on and shows a scene. Files and cards can be put in before this.
#[track_caller]
pub fn start(first: impl Scene) {
    console(|c| {
        if c.is_on {
            *c = Pretend::new();
        }
        c.is_on = true;
    });
    state::start();
    begin(|| first);
}

/// The save is read before the scene is made, as on the console.
#[track_caller]
fn begin<S: Scene>(first: impl FnOnce() -> S) {
    save::read(&LABEL);
    scene::begin(first());
    picture();
}

/// Draws, so that a test sees what a player would.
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

/// Everything that the loop on the console does for one frame, except drawing it.
fn frame(updates: u32) {
    state().inputs.update(&sys::pads());
    for _ in 0..updates {
        console(|c| {
            c.listening.go_on();
            c.voices.go_on();
        });
        scene::update_once();
    }
    save::look(&LABEL);
    save::wants_new_start(); // a test has no list of scenes to begin with, so the open one goes on
}

/// Lets the game run for so many updates; 60 are a second. A slow game, with more than one `updates_per_frame`, finishes its last frame.
#[track_caller]
pub fn wait(updates: u32) {
    let in_a_frame = console(|c| c.updates_per_frame).max(1);
    for _ in 0..updates.div_ceil(in_a_frame) {
        frame(in_a_frame);
    }
    picture();
}

/// Switches the console off and on again: `restart(Title::default)`. What was saved is still there. The scene is made after that, so it knows nothing else.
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

/// The screen must look like the approved picture with this name. Only a test in Dolphin has a screen, so here it does nothing.
pub fn matches_screenshot(_: &str) {}

/// What happens next, as a line under a film. Only a test in Dolphin is filmed.
pub fn caption(_: impl Display) {}

/// What the pretend console can do and a real one cannot.
pub(super) fn only_on_the_mac(_: &str) {}
