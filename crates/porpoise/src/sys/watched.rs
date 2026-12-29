//! What a test puts into a console, and what a player would see and hear. The pretend console on the Mac works with all of it. In Dolphin the console is real, so there it is only for the controllers, for how the memory card is, and for looking.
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

/// What goes into this console, and what comes out of it.
#[derive(Default)]
pub struct Pretend {
    /// Whether it was switched on. What is put in before that stays.
    pub is_on: bool,
    pub pads: [Pad; 4],
    pub motor: [bool; 4],
    /// How many updates a slow game does before it draws. 0 counts as 1.
    pub updates_per_frame: u32,

    pub words: Vec<String>,
    /// The texture, the part of it, and the place on the screen.
    pub pictures: Vec<(usize, [u16; 4], Vec2)>,
    pub models: Vec<(usize, Vec3)>,
    /// What the graphics chip was sent, in the order in which it was: the texture and the corners of the rectangles.
    #[cfg(not(target_os = "none"))]
    pub sent: Vec<(usize, Vec<super::Corner>)>,
    /// How much of the frames before went into each frame with smooth edges, of 255.
    #[cfg(not(target_os = "none"))]
    pub blended: Vec<u8>,
    /// The name and how loud.
    pub sounds: Vec<(&'static str, f32)>,
    /// All samples that ever went into a stream, and the stream that is open.
    pub stream: Vec<i16>,
    #[cfg(not(target_os = "none"))]
    pub listening: super::Listening,
    #[cfg(not(target_os = "none"))]
    pub voices: super::Voices,
    pub log: Vec<String>,
    /// What the code said when it stopped, in Dolphin.
    pub trouble: String,
    /// The program that this one started, and the one that ran before it.
    pub started: Option<String>,
    pub last_program: String,

    /// The save on the memory card, how the card is, and what it says next.
    pub card: Vec<u8>,
    pub card_state: CardStatus,
    pub card_answer: CardStatus,
    /// What this program read from the card or wrote on it last, and whether it could do nothing with that.
    pub known_save: Option<Vec<u8>>,
    pub save_is_rejected: bool,
    /// In Dolphin: whether a test has saved something, and whether it said how the card is. Then the real one is left alone.
    pub has_saved: bool,
    pub card_is_pretended: bool,
    /// Whole cards, for `porpoise::cards`.
    pub cards: [Option<PretendCard>; 2],
    /// What was copied or deleted, and why the next work fails.
    pub card_operations: Vec<String>,
    pub card_work_fails: Option<FileError>,
    pub files: Option<BTreeMap<String, Vec<u8>>>,

    /// What browsers ask, what they were sent, and what is out there on the network.
    pub requests: Vec<String>,
    pub pages: Vec<String>,
    pub web: BTreeMap<String, Vec<u8>>,
    pub without_network: bool,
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

/// A whole memory card. `files` has the lines that the engine would write: game, name, blocks, title and comment, with tabs between.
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
