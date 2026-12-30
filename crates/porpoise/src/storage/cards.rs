//! List, copy and delete the files on a memory card, of every game. For the progress of your own game, use `save` and `load`.
use super::files::{Pending, lines};
use crate::sys::{self, CardWork};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

/// One of the two slots for memory cards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// The left slot. `save` uses this one.
    A,
    /// The right slot.
    B,
}

/// A file on a memory card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardFile {
    /// The name of the file. The player does not see it in the console's own menu.
    pub name: String,
    /// The code of the game: four characters for the game and two for its publisher.
    pub game: String,
    /// The size in blocks. A block is usually 8 KB.
    pub blocks: u32,
    /// The first line of text that the console's own menu shows.
    pub title: String,
    /// The second line of text that the console's own menu shows.
    pub about: String,
}

/// The size and the files of a memory card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardList {
    /// The size of the card in blocks.
    pub blocks: u32,
    /// The number of free blocks.
    pub free: u32,
    /// Every file on the card.
    pub files: Vec<CardFile>,
}

/// Starts to list the files on a memory card. Take the result from the [`Pending`] in later updates.
///
/// # Errors
/// The result is `NoCard` if the slot has no memory card, and `Failed` if the card cannot be read.
pub fn read_card(slot: Slot) -> Pending<CardList> {
    Pending::new(sys::card_start(CardWork::List, slot.letter()), understand)
}
/// Starts to copy a file to the card in the other slot.
///
/// `slot` is the slot that the file is in. Two cards with blocks of different sizes cannot be used together.
///
/// # Errors
/// The result is `AlreadyExists` if the other card has this file, `StorageFull` if it has no room, and `NoCard` if a card is missing. After an error, the other card keeps no part of the file.
pub fn copy_to_other_slot(slot: Slot, file: &CardFile) -> Pending<()> {
    Pending::new(sys::card_start(CardWork::Copy, &file.address(slot)), |_| ())
}
/// Starts to delete a file. The player cannot get it back, so ask first.
///
/// # Errors
/// The result is `NotFound` if the file is not on the card, and `NoCard` if the slot has no memory card.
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
    /// Returns what `engine/cards.c` expects: the slot, six characters for the game, and the name.
    fn address(&self, slot: Slot) -> String {
        format!("{}{}{}", slot.letter(), self.game, self.name)
    }
}

/// Reads the list from the engine: one line for the card and one for each file, with tabs between the parts.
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
