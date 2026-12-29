//! Memory cards as they are: every file of every game. For saves of your own use `save` and `load`.
use super::files::{Pending, lines};
use crate::sys::{self, CardWork};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

/// The two slots for memory cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    A,
    B,
}

/// One file on a card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardFile {
    pub name: String,
    pub game: String,
    pub blocks: u32,
    pub title: String,
    pub about: String,
}

/// What is on a card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardList {
    pub blocks: u32,
    pub free: u32,
    pub files: Vec<CardFile>,
}

/// Starts reading what is on a card.
pub fn read_card(slot: Slot) -> Pending<CardList> {
    Pending::new(sys::card_start(CardWork::List, slot.letter()), understand)
}
/// Copies a file to the other slot. It fails if a file with this name is there already.
pub fn copy_to_other_slot(slot: Slot, file: &CardFile) -> Pending<()> {
    Pending::new(sys::card_start(CardWork::Copy, &file.address(slot)), |_| ())
}
/// Deletes a file for good. Ask the player first.
pub fn delete(slot: Slot, file: &CardFile) -> Pending<()> {
    Pending::new(sys::card_start(CardWork::Delete, &file.address(slot)), |_| ())
}

impl Slot {
    fn letter(self) -> &'static str {
        match self {
            Slot::A => "A",
            Slot::B => "B",
        }
    }
}
impl CardFile {
    /// How `engine/cards.c` wants to hear which file: the slot, six letters for the game, and the name.
    fn address(&self, slot: Slot) -> String {
        format!("{}{}{}", slot.letter(), self.game, self.name)
    }
}

/// The engine writes one line for the card and one for each file, with tabs between the parts.
fn understand(answer: Vec<u8>) -> CardList {
    let mut list = CardList::default();
    for line in lines(&answer) {
        let parts: Vec<&str> = line.split('\t').map(str::trim).collect();
        let number = |part: &str| part.parse().unwrap_or(0);
        match parts[..] {
            [blocks, free] => (list.blocks, list.free) = (number(blocks), number(free)),
            [game, name, blocks, title, about] => list.files.push(CardFile {
                name: name.to_string(),
                game: game.to_string(),
                blocks: number(blocks),
                title: title.to_string(),
                about: about.to_string(),
            }),
            _ => {}
        }
    }
    list
}
