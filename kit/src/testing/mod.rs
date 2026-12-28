//! Tests that read like the game. A test starts a scene, presses buttons, and looks at the screen.
//!
//! ```ignore
//! it!("pauses", { start(Play::default()); press(START); see("Paused"); });
//! ```

mod expect;
mod look;

pub use crate::save::Card;
pub use expect::{Expect, expect};
pub use kit_macros::it;
pub use look::*;

use crate::{
    cards::Slot,
    input::{self, Button},
    math::Number,
    save::{self, Label},
    scene::{self, Scene},
    state::{self, kit},
    sys::{self, Pretend, console},
};
use std::{
    format,
    string::{String, ToString},
};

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
    begin(first);
}

#[track_caller]
fn begin(first: impl Scene) {
    save::read(&LABEL);
    scene::begin(first);
    picture();
}

/// Draws, so that a test sees what a player would.
fn picture() {
    console(|c| {
        c.words.clear();
        c.pictures.clear();
        c.models.clear();
    });
    scene::draw_all();
    save::tell();
    input::tell();
}

fn step() {
    kit().inputs.update(&sys::pads());
    scene::update_once();
    save::look(&LABEL);
}

/// Lets the game run for so many updates; 60 are a second.
#[track_caller]
pub fn wait(updates: u32) {
    for _ in 0..updates {
        step();
    }
    picture();
}

/// Presses a button and lets go again.
#[track_caller]
pub fn press(button: Button) {
    hold(button);
    wait(2);
    release(button);
    wait(2);
}

pub fn hold(button: Button) {
    console(|c| c.pads[0].held |= button as i32);
}

pub fn release(button: Button) {
    console(|c| c.pads[0].held &= !(button as i32));
}

/// Holds the stick: `push_stick(1, 0)` is all the way to the right, and up is negative.
pub fn push_stick(x: impl Number, y: impl Number) {
    console(|c| {
        c.pads[0].x = (x.float() * 100.0) as i8;
        c.pads[0].y = (y.float() * -100.0) as i8;
    });
}

/// Holds the C-stick, in the same way.
pub fn push_c_stick(x: impl Number, y: impl Number) {
    console(|c| {
        c.pads[0].cx = (x.float() * 100.0) as i8;
        c.pads[0].cy = (y.float() * -100.0) as i8;
    });
}

/// Squeezes the shoulder buttons, each from 0 to 1.
pub fn pull_triggers(left: impl Number, right: impl Number) {
    console(|c| {
        c.pads[0].l = (left.float() * 255.0) as u8;
        c.pads[0].r = (right.float() * 255.0) as u8;
    });
}

/// Switches the console off and on again. What was saved is still there.
#[track_caller]
pub fn restart(first: impl Scene) {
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

/// The memory card is not there, or full, or damaged: `with_card(Card::Full)`.
pub fn with_card(card: Card) {
    console(|c| c.card_state = card);
}

/// Puts a file on the SD card. Without any, there is no card.
pub fn with_file(path: &str, bytes: &[u8]) {
    console(|c| {
        c.files.get_or_insert_default().insert(path.to_string(), bytes.to_vec());
    });
}

/// What is on a memory card, for programs that use `kit::cards`.
pub fn with_card_files(slot: Slot, blocks: u32, free: u32, files: &[(&str, &str, u32, &str)]) {
    let mut text = format!("{blocks}\t{free}\n");
    for (game, name, size, title) in files {
        text += &format!("{game}\t{name}\t{size}\t{title}\t-\n");
    }
    console(|c| c.cards[slot as usize] = Some(text.into_bytes()));
}

/// Somebody opens a page of the console's own site. Look at the answer with `page()`.
pub fn visit(path: &str) {
    console(|c| c.visits.push(format!("GET {path} HTTP/1.1\r\n\r\n")));
}

/// The last page that was sent.
pub fn page() -> String {
    console(|c| c.pages.last().cloned().unwrap_or_default())
}

/// What an address on the network answers.
pub fn with_page(address: &str, bytes: &[u8]) {
    console(|c| {
        c.web.insert(address.to_string(), bytes.to_vec());
    });
}

/// Pulls the controller out.
pub fn without_controller() {
    console(|c| c.pads[0].connected = 0);
}

/// Another program ran before this one, for launchers.
pub fn came_back_from(path: &str) {
    console(|c| c.last_program = path.to_string());
}
/// The program that was started with `start_program`.
pub fn started_program() -> Option<String> {
    console(|c| c.started.clone())
}
