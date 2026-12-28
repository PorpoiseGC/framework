//! A pretend console. Every test thread has its own, and it writes down what a player would see and hear.

mod listening;
mod still;
mod storage;

pub use listening::*;
pub use still::*;
pub use storage::*;

use super::{Pad, Texture};
use crate::{
    files::NoFile,
    image::Image,
    math::{Place, Point},
    save::Card,
};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    fmt::Arguments,
    string::{String, ToString},
    vec::Vec,
};

/// What goes into this console, and what comes out of it.
#[derive(Default)]
pub struct Pretend {
    /// Whether it was switched on. What is put in before that stays.
    pub is_on: bool,
    pub pads: [Pad; 4],
    pub motor: [bool; 4],

    pub words: Vec<String>,
    /// The texture, the part of it, and the place on the screen.
    pub pictures: Vec<(usize, [u16; 4], Point)>,
    pub models: Vec<(usize, Place)>,
    /// The name and how loud.
    pub sounds: Vec<(&'static str, f32)>,
    /// All samples that ever went into a stream, and the stream that is open.
    pub stream: Vec<i16>,
    pub listening: Listening,
    pub log: Vec<String>,
    /// The program that this one started, and the one that ran before it.
    pub started: Option<String>,
    pub last_program: String,

    /// The save on the memory card, how the card is, and what it says next.
    pub card: Vec<u8>,
    pub card_state: Card,
    pub card_answer: Card,
    /// Whole cards, for `kit::cards`.
    pub cards: [Option<PretendCard>; 2],
    /// What was copied or deleted, and why the next work fails.
    pub card_work: Vec<String>,
    pub card_work_fails: Option<NoFile>,
    pub files: Option<BTreeMap<String, Vec<u8>>>,

    /// What browsers ask, what they were sent, and what is out there on the network.
    pub visits: Vec<String>,
    pub pages: Vec<String>,
    pub web: BTreeMap<String, Vec<u8>>,
    pub without_network: bool,
}

std::thread_local! { static CONSOLE: RefCell<Pretend> = RefCell::new(Pretend::new()); }

impl Pretend {
    pub fn new() -> Pretend {
        Pretend {
            card_state: Card::Fine,
            pads: [Pad { connected: 1, ..Pad::default() }, Pad::default(), Pad::default(), Pad::default()],
            ..Pretend::default()
        }
    }
}

pub fn console<R>(with: impl FnOnce(&mut Pretend) -> R) -> R {
    CONSOLE.with(|c| with(&mut c.borrow_mut()))
}

pub fn note_words(words: Arguments) {
    console(|c| c.words.push(words.to_string()));
}

pub fn note_picture(image: &Image, at: Point) {
    console(|c| c.pictures.push((image.texture as *const Texture as usize, image.part, at)));
}

pub fn note_model(shape: usize, at: Place) {
    console(|c| c.models.push((shape, at)));
}

pub fn note_sound(name: &'static str, volume: f32) {
    console(|c| c.sounds.push((name, volume)));
}

pub fn sin(x: f32) -> f32 {
    x.sin()
}

pub fn cos(x: f32) -> f32 {
    x.cos()
}

pub fn atan2(y: f32, x: f32) -> f32 {
    y.atan2(x)
}

pub fn exp(x: f32) -> f32 {
    x.exp()
}

pub fn sqrt(x: f32) -> f32 {
    x.sqrt()
}

pub fn pads() -> [Pad; 4] {
    console(|c| c.pads)
}

pub fn motor(port: usize, on: bool) {
    console(|c| c.motor[port] = on);
}

pub fn site_visit() -> Option<String> {
    console(|c| (!c.visits.is_empty()).then(|| c.visits.remove(0)))
}

pub fn site_answer(data: &[u8]) {
    let page = String::from_utf8_lossy(data).into_owned();
    console(|c| c.pages.push(page));
}

pub fn say(line: &str) {
    console(|c| c.log.push(line.to_string()));
}

#[track_caller]
pub fn stop(message: &str, file: &str, line: u32) -> ! {
    panic!("{message} ({file} line {line})")
}

pub fn attempt(work: &mut dyn FnMut()) -> Result<(), String> {
    work();
    Ok(())
}
