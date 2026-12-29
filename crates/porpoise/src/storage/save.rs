//! What stays when the console is off. Each value has a name: `save("best", 12)`, and later `load("best", 0)`.
pub use super::keep::Keep;
use crate::{
    colour::rgb,
    shapes::{page_width, rectangle},
    state::state,
    sys,
};
use alloc::{borrow::ToOwned, collections::BTreeMap, string::String, vec::Vec};

const TELL: u16 = 240; // updates that trouble stays on the screen: four seconds

/// Keeps a value under a name.
pub fn save<T: Keep>(name: &str, value: T) {
    let mut bytes = Vec::new();
    value.write(&mut bytes);
    let saved = &mut state().saved;
    if saved.values.get(name) != Some(&bytes) {
        saved.values.insert(name.to_owned(), bytes);
        saved.changed = true;
    }
}

/// The value with this name, or the second one if nothing was saved yet.
pub fn load<T: Keep>(name: &str, otherwise: T) -> T {
    state().saved.values.get(name).and_then(|bytes| T::read(&mut bytes.as_slice())).unwrap_or(otherwise)
}

/// A value that is kept, with its name and what it is before anybody saved it, in one place. `const BEST: Saved<i32> = Saved::new("best", 0);`
#[derive(Clone, Copy)]
pub struct Saved<T> {
    name: &'static str,
    otherwise: T,
}

impl<T: Keep + Clone> Saved<T> {
    /// Its name on the card, and its value until something is saved.
    pub const fn new(name: &'static str, otherwise: T) -> Saved<T> {
        Saved { name, otherwise }
    }
    /// What was saved last, or the first value.
    pub fn load(&self) -> T {
        load(self.name, self.otherwise.clone())
    }
    /// Keeps this from now on.
    pub fn save(&self, value: T) {
        save(self.name, value);
    }
}

/// What a row of a menu can change: a value of the scene, as `&mut self.speed`, or one that is kept, as `SPEED`.
pub trait Setting<T> {
    fn now(&self) -> T;
    fn change(&mut self, value: T);
}
impl<T: Copy> Setting<T> for &mut T {
    fn now(&self) -> T {
        **self
    }
    fn change(&mut self, value: T) {
        **self = value;
    }
}
impl<T: Keep + Clone> Setting<T> for Saved<T> {
    fn now(&self) -> T {
        self.load()
    }
    fn change(&mut self, value: T) {
        self.save(value);
    }
}

/// What the memory card said last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Card {
    Fine,
    #[default]
    NoSave,
    Missing,
    Full,
    Damaged,
    NotACard,
    Failed,
    Busy,
}

impl Card {
    /// What to tell the player, or nothing when all is well.
    pub fn trouble(self) -> &'static str {
        match self {
            Card::Fine | Card::NoSave | Card::Busy => "",
            Card::Missing => "No memory card in slot A. Nothing is kept",
            Card::Full => "The memory card is full. Nothing is kept",
            Card::Damaged => "The save is damaged. It is left as it is",
            Card::NotACard => "Slot A does not hold a memory card",
            Card::Failed => "The memory card did not answer. Nothing is kept",
        }
    }
}

/// Everything that is kept, and how the memory card is doing.
#[derive(Default)]
pub struct Store {
    values: BTreeMap<String, Vec<u8>>,
    card: Card,
    changed: bool,
    read_again: bool,
    over_damaged: bool,
    tell: u16,
    quiet: bool,
    label: Option<&'static Label>,
}

/// What the console shows about the save in its own menu.
pub struct Label {
    pub file: &'static str,
    pub title: &'static str,
    pub icon: Option<&'static [u8]>,
}

/// What the memory card said last. Porpoise already tells the player about trouble; ask this for a screen of your own.
pub fn card() -> Card {
    state().saved.card
}

/// Leaves telling the player to the game.
pub fn card_trouble_is_mine() {
    state().saved.quiet = true;
}

/// True while the card is being read or written, or is about to be.
pub fn card_is_busy() -> bool {
    let saved = &state().saved;
    saved.changed || saved.read_again || saved.card == Card::Busy
}

/// Tries to save again, for example after the player put a card in.
pub fn save_again() {
    state().saved.changed = true;
}

/// Reads the card again. What was not saved yet is lost.
pub fn read_again() {
    let saved = &mut state().saved;
    saved.read_again = true;
    saved.changed = false;
}

/// Writes over a damaged save. Ask the player first.
pub fn save_over_damaged() {
    state().saved.over_damaged = true;
    state().saved.changed = true;
}

pub(crate) fn read(label: &'static Label) {
    let saved = &mut state().saved;
    saved.label = Some(label);
    let mut bytes = Vec::new();
    saved.values.clear();
    saved.card = sys::card_read(label, &mut bytes);
    if saved.card == Card::Fine {
        match Keep::read(&mut bytes.as_slice()) {
            Some(values) => saved.values = values,
            None => saved.card = Card::Damaged,
        }
    }
}

/// Once each picture: listens for the card's answer, and starts the next work when it is free.
pub(crate) fn look(label: &'static Label) {
    let saved = &mut state().saved;
    if saved.card == Card::Busy {
        saved.card = sys::card_state();
        if !saved.card.trouble().is_empty() {
            saved.tell = TELL;
        }
    }
    if saved.card == Card::Busy {
        return;
    }
    if core::mem::take(&mut saved.read_again) {
        read(label);
    } else if core::mem::take(&mut saved.changed) {
        let mut bytes = Vec::new();
        saved.values.write(&mut bytes);
        sys::card_write(label, &bytes, core::mem::take(&mut saved.over_damaged));
        saved.card = Card::Busy;
    }
}

/// Before the program ends: writes what was saved a moment ago. At most one write is under way, one waits behind it, and the card may still have to be read.
pub(crate) fn finish() {
    let Some(label) = state().saved.label else { return };
    for _ in 0..3 {
        sys::card_finish();
        look(label);
    }
    sys::card_finish();
}

/// A line at the bottom for a few seconds, so trouble never passes in silence.
pub(crate) fn tell() {
    let saved = &mut state().saved;
    if saved.tell == 0 {
        return;
    }
    saved.tell -= 1;
    if !saved.quiet {
        rectangle(0, 444, page_width(), 36, rgb(150, 90, 20));
        crate::center!(449, "{}", saved.card.trouble());
    }
}
