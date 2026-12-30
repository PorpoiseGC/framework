//! Saves and loads on a memory card, and logs the results. tool/check_card.py runs this program, and damages the save between the runs.
use porpoise::{
    cards::{CardList, Slot, copy_to_other_slot, delete, read_card},
    files::Pending,
    prelude::*,
    save::{CardStatus, card_is_busy, card_status, replace_save},
    sys::argument,
};

assets!();
scenes!(Check);

/// Saves, changes the card if the script asked for that, saves again and logs the result.
#[derive(Default)]
struct Check {
    step: Step,
    list: Pending<CardList>,
    work: Pending<()>,
}

#[derive(Default)]
enum Step {
    #[default]
    Begin,
    Saved,
    EmptySlotA,
    LookInSlotB,
    FillSlotA,
    Changed,
    SavedAgain,
    End,
}

impl Scene for Check {
    fn update(&mut self) {
        match self.step {
            Step::Begin => self.begin(),
            Step::Saved if card_is_busy() => {}
            Step::Saved if argument("swap") == "after" && card_status() == CardStatus::Ready => self.change_card(),
            Step::Saved if argument("big") == "1" => {
                save("after growing", 1); // into the new, larger file, which Porpoise must still know as its own
                self.step = Step::SavedAgain;
            }
            Step::Saved => self.end(),
            // A script cannot change the card in Dolphin. So this copies the save from slot B over the one in slot A. `save` does not know about the copy, as with another card.
            Step::EmptySlotA => {
                if let Some(Ok(card)) = self.list.take() {
                    if let Some(file) = card.files.first() {
                        self.work = delete(Slot::A, file);
                    }
                    self.list = read_card(Slot::B);
                    self.step = Step::LookInSlotB;
                }
            }
            Step::LookInSlotB => {
                if let Some(Ok(card)) = self.list.take() {
                    self.work = copy_to_other_slot(Slot::B, &card.files[0]);
                    self.step = Step::FillSlotA;
                }
            }
            Step::FillSlotA => {
                if let Some(answer) = self.work.take() {
                    log!("card changed {answer:?}");
                    self.step = Step::Changed;
                }
            }
            Step::Changed => {
                save("runs", load("runs", 0) + 1);
                self.step = Step::SavedAgain;
            }
            Step::SavedAgain if !card_is_busy() => self.end(),
            _ => {}
        }
    }
    fn draw(&self) {
        title!(180, "Card check");
        center!(260, "Runs {}", load("runs", 0));
    }
}

impl Check {
    fn begin(&mut self) {
        log!("card start {:?} runs {} big {}", card_status(), load("runs", 0), load("big", Vec::<u8>::new()).len());
        // After the player loads another save, the game starts again. The card was already changed then.
        if argument("swap") == "before" && load("runs", 0) == 0 {
            return self.change_card();
        }
        save("runs", load("runs", 0) + 1);
        if argument("big") == "1" {
            save("big", vec![7u8; 20_000]);
        }
        if argument("over") == "1" {
            replace_save();
        }
        self.step = Step::Saved;
    }
    fn change_card(&mut self) {
        self.list = read_card(Slot::A);
        self.step = Step::EmptySlotA;
    }
    fn end(&mut self) {
        self.step = Step::End;
        log!("card end {:?}", card_status());
    }
}
