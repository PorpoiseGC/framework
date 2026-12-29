//! The question what to do with a save that the game has not read, because the player put the card in later. Nothing on the card changes before there is an answer.
use super::save::Answer;
use crate::{menu::Menu, shapes::dim};

const LOOK_FIRST: u8 = 30; // updates until buttons count, because the player was pressing them for the game

#[derive(Default)]
pub(super) struct Question {
    menu: Menu,
    shown: u8,
}

impl Question {
    /// The first row keeps the card as it is, so nobody loses a save by pressing A too early.
    pub fn update(&mut self) -> Option<Answer> {
        self.shown = self.shown.saturating_add(1);
        self.menu.begin(self.shown > LOOK_FIRST);
        self.menu.top(270);
        let mut answer = None;
        if self.menu.button("Keep it and play without saving") {
            answer = Some(Answer::Keep);
        }
        if self.menu.button("Load it and start again") {
            answer = Some(Answer::Load);
        }
        if self.menu.button("Replace it with this game") {
            answer = Some(Answer::Replace);
        }
        self.menu.end();
        answer
    }

    pub fn draw(&self) {
        dim(0.95);
        crate::title!(110, "Another save");
        crate::center!(196, "This memory card already has a save of this game");
        self.menu.draw();
    }
}
