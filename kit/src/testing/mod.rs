//! Tests that read like the game. A test starts a scene, presses buttons, and looks at the screen.
//!
//! ```ignore
//! it!("pauses", { start(Play::default()); press(START); see("Paused"); });
//! ```

mod expect;
mod hands;
mod look;

pub use crate::save::Card;
pub use expect::{Expect, expect};
pub use hands::*;
pub use kit_macros::it;
pub use look::*;

use crate::{
    cards::Slot,
    files::NoFile,
    input,
    save::{self, Label},
    scene::{self, Scene},
    state::{self, kit},
    sys::{self, Pretend, PretendCard, console},
};
use std::{
    format,
    string::{String, ToString},
    vec::Vec,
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
    });
    scene::draw_all();
    save::tell();
    input::tell();
}

fn step() {
    kit().inputs.update(&sys::pads());
    console(|c| c.listening.go_on());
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
    let line = |(game, name, size, title): &(&str, &str, u32, &str)| format!("{game}\t{name}\t{size}\t{title}\t-");
    let files = files.iter().map(line).collect();
    console(|c| c.cards[slot as usize] = Some(PretendCard { blocks, free, files }));
}

/// From now on copies and deletes on memory cards fail.
pub fn with_card_work_failing(why: NoFile) {
    console(|c| c.card_work_fails = Some(why));
}

/// What the program asked the cards to do, such as `Copy ADKITHBkites`: the slot, the game and the name.
pub fn card_work() -> Vec<String> {
    console(|c| c.card_work.clone())
}

/// Somebody opens a page of the console's own site. Look at the answer with `page()`.
pub fn visit(path: &str) {
    console(|c| c.visits.push(format!("GET {path} HTTP/1.1\r\n\r\n")));
}

/// Somebody sends a form on a page: `send_form("/message", "words=Hello")`.
pub fn send_form(path: &str, form: &str) {
    console(|c| c.visits.push(format!("POST {path} HTTP/1.1\r\nContent-Length: {}\r\n\r\n{form}", form.len())));
}

/// No network is found.
pub fn without_network() {
    console(|c| c.without_network = true);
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

/// Another program ran before this one, for launchers.
pub fn came_back_from(path: &str) {
    console(|c| c.last_program = path.to_string());
}
/// The program that was started with `start_program`.
pub fn started_program() -> Option<String> {
    console(|c| c.started.clone())
}
