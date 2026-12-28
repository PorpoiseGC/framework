//! Menus: a list of rows, and a row is one line of code. The kit moves, repeats, dims and draws.
use crate::{
    colour::*,
    input,
    math::Number,
    sound::{Sound, play},
};
use alloc::{string::String, vec::Vec};
use core::fmt::Write;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Choice,
    Off,
    Note,
}
struct Row {
    label: usize,
    value: usize,
    end: usize,
    kind: Kind,
}

/// The rows of a scene, in the order in which `Scene::menu` names them.
#[derive(Default)]
pub struct Menu {
    chosen: usize,
    words: String,
    rows: Vec<Row>,
    live: bool,
    side: i32,
    go: bool,
    top: f32,
    sounds: Option<(Sound, Sound)>,
    dead: bool,
    fresh: bool,
}

impl Menu {
    fn row(&mut self, label: impl core::fmt::Display, value: impl core::fmt::Display, kind: Kind) -> bool {
        let start = self.words.len();
        let _ = write!(self.words, "{label}");
        let middle = self.words.len();
        let _ = write!(self.words, "{value}");
        self.rows.push(Row { label: start, value: middle, end: self.words.len(), kind });
        self.live && kind == Kind::Choice && self.rows.len() - 1 == self.chosen
    }
    fn sound(&self, choose: bool) {
        if let Some((step, chosen)) = self.sounds {
            play(if choose { chosen } else { step });
        }
    }
    /// True when A is pressed on it: `if menu.button("Play") { go(Play::default()); }`.
    pub fn button(&mut self, label: impl core::fmt::Display) -> bool {
        let hit = self.row(label, "", Kind::Choice) && self.go;
        if hit {
            self.sound(true);
        }
        hit
    }
    /// The same, but it can be switched off.
    pub fn button_if(&mut self, possible: bool, label: impl core::fmt::Display) -> bool {
        if possible {
            self.button(label)
        } else {
            self.row(label, "", Kind::Off);
            false
        }
    }
    /// On or off. True when it was changed just now.
    pub fn toggle(&mut self, label: impl core::fmt::Display, value: &mut bool) -> bool {
        let changed = self.row(label, if *value { "On" } else { "Off" }, Kind::Choice) && (self.go || self.side != 0);
        if changed {
            *value = !*value;
            self.sound(true);
            self.rename(if *value { "On" } else { "Off" });
        }
        changed
    }
    /// A number between two others. True when it was changed just now.
    pub fn slide(&mut self, label: impl core::fmt::Display, value: &mut i32, low: i32, high: i32) -> bool {
        let new = (*value + self.side).clamp(low, high);
        let changed = self.row(label, *value, Kind::Choice) && new != *value;
        if changed {
            *value = new;
            self.sound(false);
            self.rename(new);
        }
        changed
    }
    /// One from a list. `value` is its number. True when it was changed just now.
    pub fn pick(&mut self, label: impl core::fmt::Display, value: &mut usize, from: &[&str]) -> bool {
        let step = if self.side != 0 { self.side } else { self.go as i32 };
        let changed = self.row(label, from[*value % from.len()], Kind::Choice) && step != 0;
        if changed {
            *value = (*value as i32 + step).rem_euclid(from.len() as i32) as usize;
            self.sound(false);
            self.rename(from[*value]);
        }
        changed
    }
    /// Words that cannot be chosen.
    pub fn note(&mut self, words: impl core::fmt::Display) {
        self.row(words, "", Kind::Note);
    }
    /// Which row is chosen when the menu opens.
    pub fn start_at(&mut self, row: usize) {
        if !self.live && self.fresh {
            self.chosen = row;
        }
    }
    /// How far down the first row is.
    pub fn top(&mut self, y: impl Number) {
        self.top = y.float();
    }
    /// What moving and choosing sound like.
    pub fn sounds(&mut self, step: Sound, choose: Sound) {
        self.sounds = Some((step, choose));
    }
    /// Which row is chosen, counted from 0.
    pub fn chosen(&self) -> usize {
        self.chosen
    }
    fn rename(&mut self, value: impl core::fmt::Display) {
        let row = self.rows.last_mut().unwrap();
        self.words.truncate(row.value);
        let _ = write!(self.words, "{value}");
        row.end = self.words.len();
    }

    pub(crate) fn begin(&mut self, live: bool) {
        let many = self.rows.len();
        self.fresh = many == 0;
        self.side = 0;
        self.go = false;
        self.live = live;
        if live && many > 0 {
            let step = input::menu_y();
            let can = |row: &Row| row.kind == Kind::Choice;
            if self.rows.iter().any(can) {
                let was = self.chosen;
                if step != 0 {
                    loop {
                        self.chosen = (self.chosen as i32 + step).rem_euclid(many as i32) as usize;
                        if can(&self.rows[self.chosen]) {
                            break;
                        }
                    }
                }
                while self.chosen >= many || !can(&self.rows[self.chosen]) {
                    self.chosen = (self.chosen + 1) % many;
                }
                if self.chosen != was {
                    self.sound(false);
                }
            }
            self.side = input::menu_x();
            self.go = input::pressed(input::Button::A);
        }
        self.rows.clear();
        self.words.clear();
        if self.top == 0.0 {
            self.top = 220.0;
        }
    }
    pub(crate) fn end(&mut self) {
        self.dead = !self.rows.iter().any(|r| r.kind == Kind::Choice);
        if let Some(first) = self.rows.iter().position(|r| r.kind == Kind::Choice)
            && self.rows.get(self.chosen).is_none_or(|r| r.kind != Kind::Choice)
        {
            self.chosen = first;
        }
    }
    pub(crate) fn draw(&self) {
        for (number, row) in self.rows.iter().enumerate() {
            let y = self.top + 34.0 * number as f32;
            let (label, value) = (&self.words[row.label..row.value], &self.words[row.value..row.end]);
            let chosen = number == self.chosen && !self.dead;
            let colour = match row.kind {
                Kind::Choice if chosen => GOLD,
                Kind::Choice => WHITE,
                Kind::Off => GREY.fade(0.6),
                Kind::Note => GREY,
            };
            if chosen {
                crate::draw::rectangle(120, y - 3.0, 400, 32, WHITE.fade(0.1));
            }
            if value.is_empty() {
                crate::text::write(320, y, 0.5, &crate::text::SMALL, colour, format_args!("{label}"));
            } else {
                crate::text::write(140, y, 0.0, &crate::text::SMALL, colour, format_args!("{label}"));
                crate::text::write(500, y, 1.0, &crate::text::SMALL, colour, format_args!("{value}"));
            }
        }
    }
}
