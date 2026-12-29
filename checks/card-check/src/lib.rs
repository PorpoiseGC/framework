//! Checks the memory card on the console itself. Run by tool/check_card.py, which also damages the file in between.
use porpoise::{
    prelude::*,
    save::{card_status, save_over_damaged},
    sys::argument,
};

assets!();
scenes!(Check);

#[derive(Default)]
struct Check {
    asked: bool,
    told: bool,
}

impl Scene for Check {
    fn update(&mut self) {
        if !self.asked {
            self.asked = true;
            log!("card start {:?} runs {} big {}", card_status(), load("runs", 0), load("big", Vec::<u8>::new()).len());
            save("runs", load("runs", 0) + 1);
            if argument("big") == "1" {
                save("big", vec![7u8; 20_000]);
            }
            if argument("over") == "1" {
                save_over_damaged();
            }
        } else if !self.told && card_status() != porpoise::save::CardStatus::Busy && every(3) {
            self.told = true;
            log!("card end {:?}", card_status());
        }
    }
    fn draw(&self) {
        title!(180, "Card check");
        center!(260, "Runs {}", load("runs", 0));
    }
}
