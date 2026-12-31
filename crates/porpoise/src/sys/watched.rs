//! What a test puts into the console, and what a player would see and hear. The simulated console on the Mac uses all of it. In Dolphin, tests use it only for the controllers, the state of the memory card, and for what was drawn and played.
use super::{Pad, Texture, console};
use crate::{
    files::FileError,
    image::Image,
    math::{Vec2, Vec3},
    save::CardStatus,
};
use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt::Arguments;

/// The input and the output of the console in a test.
#[derive(Default)]
pub struct Pretend {
    /// Whether `start` was called. What a test sets up before that stays.
    pub is_on: bool,
    pub pads: [Pad; 4],
    pub motor: [bool; 4],
    /// How many updates the game runs for each frame. 0 counts as 1.
    pub updates_per_frame: u32,

    pub words: Vec<String>,
    /// The texture, the part of it, and the position on the screen.
    pub pictures: Vec<(usize, [u16; 4], Vec2)>,
    pub models: Vec<(usize, Vec3)>,
    /// What was sent to the graphics chip, in this order: the texture and the corners of the rectangles.
    #[cfg(not(target_os = "none"))]
    pub sent: Vec<(usize, Vec<super::Corner>)>,
    /// How much of the earlier frames went into each frame with smooth edges, from 0 to 255.
    #[cfg(not(target_os = "none"))]
    pub blended: Vec<u8>,
    /// The name and the volume.
    pub sounds: Vec<(&'static str, f32)>,
    /// Every sample that went into a stream, and the stream that is open.
    pub stream: Vec<i16>,
    #[cfg(not(target_os = "none"))]
    pub listening: super::Listening,
    #[cfg(not(target_os = "none"))]
    pub voices: super::Voices,
    #[cfg(not(target_os = "none"))]
    pub tracks: [Option<super::Track>; 4],
    pub log: Vec<String>,
    pub times: super::FrameTimes,
    /// The message of the panic, in Dolphin.
    pub trouble: String,
    /// The program that this one started, and the one that ran before it.
    pub started: Option<String>,
    pub last_program: String,

    /// The save on the memory card, the state of the card, and its next answer.
    pub card: Vec<u8>,
    pub card_state: CardStatus,
    pub card_answer: CardStatus,
    /// The save that this program read or wrote last.
    pub known_save: Option<Vec<u8>>,
    /// Whether the program could not use that save.
    pub save_is_rejected: bool,
    /// In Dolphin: whether a test saved something, and whether `with_card` replaced the real card, which is then not used.
    pub has_saved: bool,
    pub card_is_pretended: bool,
    /// The cards in both slots, for `porpoise::cards`.
    pub cards: [Option<PretendCard>; 2],
    /// What was copied or deleted, and the error for the next copies and deletes.
    pub card_operations: Vec<String>,
    pub card_work_fails: Option<FileError>,
    pub files: Option<BTreeMap<String, Vec<u8>>>,

    /// The requests of browsers, the answers to them, and the pages on the network.
    pub requests: Vec<String>,
    pub pages: Vec<String>,
    pub web: BTreeMap<String, Vec<u8>>,
    pub without_network: bool,
    /// Whether there is no memory for a thread.
    #[cfg(not(target_os = "none"))]
    pub has_no_threads: bool,
}

impl Pretend {
    pub fn new() -> Pretend {
        Pretend {
            card_state: CardStatus::Ready,
            pads: [Pad { connected: 1, ..Pad::default() }, Pad::default(), Pad::default(), Pad::default()],
            ..Pretend::default()
        }
    }
}

/// A memory card with its files. `files` has the lines that the engine would write: game, name, blocks, title and comment, separated by tabs.
pub struct PretendCard {
    pub blocks: u32,
    pub free: u32,
    pub files: Vec<String>,
}

pub fn note_words(words: Arguments) {
    console(|c| c.words.push(words.to_string()));
}

pub fn note_picture(image: &Image, at: Vec2) {
    console(|c| c.pictures.push((image.texture as *const Texture as usize, image.part, at)));
}

pub fn note_model(shape: usize, at: Vec3) {
    console(|c| c.models.push((shape, at)));
}

pub fn note_sound(name: &'static str, volume: f32) {
    console(|c| c.sounds.push((name, volume)));
}
