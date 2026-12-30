//! Asks the player what to do with a save that the game has not read, because the player changed the card. Porpoise writes nothing to the card before the answer.
use super::save::Answer;
use crate::{menu::Menu, shapes::dim};

const LOOK_FIRST: u8 = 30; // updates before a button counts, because the player pressed buttons for the game until now

#[derive(Default)]
pub(super) struct Question {
    menu: Menu,
    shown: u8,
}

impl Question {
    /// Returns the answer once the player chose one. The first row changes nothing on the card, so a press of A by mistake loses no save.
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
