//! Memory cards as they are: every file of every game. For saves of your own use `save` and `load`.
use crate::{
    files::{NoFile, Reading, lines},
    sys,
};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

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
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardList {
    pub blocks: u32,
    pub free: u32,
    pub files: Vec<CardFile>,
}

fn at(slot: Slot, file: Option<&CardFile>) -> String {
    let slot = if slot == Slot::A { 'A' } else { 'B' };
    match file {
        Some(f) => format!("{slot}{}{}", f.game, f.name),
        None => slot.to_string(),
    }
}
/// Starts reading what is on a card. Hand the answer to `card_list`.
pub fn read_card(slot: Slot) -> Reading {
    Reading::of(sys::card_start(10, &at(slot, None)))
}
/// Copies a file to the other slot. It fails if a file with this name is there already.
pub fn copy_to_other_slot(slot: Slot, file: &CardFile) -> Reading {
    Reading::of(sys::card_start(11, &at(slot, Some(file))))
}
/// Deletes a file for good. Ask the player first.
pub fn delete(slot: Slot, file: &CardFile) -> Reading {
    Reading::of(sys::card_start(12, &at(slot, Some(file))))
}
/// Makes sense of the answer of `read_card`.
pub fn card_list(answer: Result<Vec<u8>, NoFile>) -> Result<CardList, NoFile> {
    let all = lines(&answer?);
    let mut rows = all.iter().map(|l| l.split('\t').map(|w| w.trim().to_string()).collect::<Vec<_>>());
    let number = |w: &str| w.parse().unwrap_or(0);
    let head = rows.next().ok_or(NoFile::Failed)?;
    Ok(CardList {
        blocks: number(&head[0]),
        free: head.get(1).map_or(0, |w| number(w)),
        files: rows
            .filter(|r| r.len() >= 5)
            .map(|r| CardFile {
                game: r[0].clone(),
                name: r[1].clone(),
                blocks: number(&r[2]),
                title: r[3].clone(),
                about: r[4].clone(),
            })
            .collect(),
    })
}
