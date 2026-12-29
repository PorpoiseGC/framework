//! Menus: a list of rows, and a row is one line of code. Porpoise moves, repeats, dims and draws.
use crate::{
    color::*,
    input,
    math::{Number, vec2},
    save::Setting,
    shapes::{page_width, polygon, rectangle},
    sound::{Sound, play},
    text::{SMALL, write},
};
use alloc::{string::String, vec::Vec};
use core::fmt::{Display, Write};

const HIGH: f32 = 34.0; // a row
const ARROW: f32 = 6.0;
const FIRST: f32 = 220.0; // where the first row is, unless the scene says otherwise
const EDGE: f32 = 20.0; // between the side of the chosen row and its words

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Choice,
    Off,
    Text,
}

/// Where the words of a row start and end in `Menu::words`. All rows share one text, so a menu asks for no memory while it is open.
struct Row {
    label: usize,
    value: usize,
    end: usize,
    kind: Kind,
}

/// The rows of a scene, in the order in which `Scene::menu` names them.
pub struct Menu {
    rows: Vec<Row>,
    words: String,
    chosen: usize,
    top: f32,
    /// The left side and the width, when the scene chose them. The labels then start at the left.
    column: Option<(f32, f32)>,
    /// How many rows are on the screen at once, and which one is the first of them.
    shown: usize,
    first: usize,
    sounds: Option<(Sound, Sound)>,
    /// Whether the rows listen to the controller this time.
    live: bool,
    /// Whether the menu never had rows before.
    new: bool,
    /// Left or right, and A, for the chosen row.
    side: i32,
    go: bool,
}

impl Default for Menu {
    fn default() -> Menu {
        Menu {
            rows: Vec::new(),
            words: String::new(),
            chosen: 0,
            top: FIRST,
            column: None,
            shown: usize::MAX,
            first: 0,
            sounds: None,
            live: false,
            new: true,
            side: 0,
            go: false,
        }
    }
}

impl Menu {
    /// True when A is pressed on it: `if menu.button("Play") { go(Play::default()); }`.
    pub fn button(&mut self, label: impl Display) -> bool {
        self.button_with(label, "")
    }
    /// The same with a value at the right, such as a size: `menu.button_with(&file.name, format_args!("{} KB", file.size))`.
    pub fn button_with(&mut self, label: impl Display, value: impl Display) -> bool {
        let hit = self.row(label, value, Kind::Choice) && self.go;
        if hit {
            self.sound(true);
        }
        hit
    }
    /// The same as `button`, but it can be switched off.
    pub fn button_if(&mut self, possible: bool, label: impl Display) -> bool {
        if possible {
            self.button(label)
        } else {
            self.row(label, "", Kind::Off);
            false
        }
    }
    /// On or off. True when it was changed just now. `value` is one of the scene, `&mut self.music`, or one that is kept, `MUSIC_ON`.
    pub fn toggle(&mut self, label: impl Display, mut value: impl Setting<bool>) -> bool {
        let words = |on| if on { "On" } else { "Off" };
        let on = value.now();
        let changed = self.row(label, words(on), Kind::Choice) && (self.go || self.side != 0);
        if changed {
            value.change(!on);
            self.sound(true);
            self.rename(words(!on));
        }
        changed
    }
    /// A number between two others. True when it was changed just now.
    pub fn slider(&mut self, label: impl Display, mut value: impl Setting<i32>, low: i32, high: i32) -> bool {
        let old = value.now();
        let new = (old + self.side).clamp(low, high);
        let changed = self.row(label, old, Kind::Choice) && new != old;
        if changed {
            value.change(new);
            self.sound(false);
            self.rename(new);
        }
        changed
    }
    /// One from a list. `value` is its number. True when it was changed just now.
    pub fn select(&mut self, label: impl Display, mut value: impl Setting<usize>, from: &[&str]) -> bool {
        let old = value.now() % from.len();
        let step = if self.side != 0 { self.side } else { self.go as i32 };
        let changed = self.row(label, from[old], Kind::Choice) && step != 0;
        if changed {
            let new = (old as i32 + step).rem_euclid(from.len() as i32) as usize;
            value.change(new);
            self.sound(false);
            self.rename(from[new]);
        }
        changed
    }
    /// Words that cannot be chosen.
    pub fn text(&mut self, words: impl Display) {
        self.row(words, "", Kind::Text);
    }
    /// Which row is chosen when the menu opens.
    pub fn start_at(&mut self, row: usize) {
        if self.new {
            self.chosen = row;
        }
    }
    /// How far down the first row is.
    pub fn top(&mut self, y: impl Number) {
        self.top = y.float();
    }
    /// Puts the rows in a column, with their words at its left side.
    pub fn column(&mut self, left: impl Number, width: impl Number) {
        self.column = Some((left.float(), width.float()));
    }
    /// Shows only so many rows at once. The others scroll into view.
    pub fn visible_rows(&mut self, rows: usize) {
        self.shown = rows.max(1);
    }
    /// What moving and choosing sound like.
    pub fn sounds(&mut self, step: Sound, choose: Sound) {
        self.sounds = Some((step, choose));
    }
    /// Which row is chosen, counted from 0.
    pub fn chosen(&self) -> usize {
        self.chosen
    }
    /// Adds a row, and says whether it is the chosen one and may act.
    fn row(&mut self, label: impl Display, value: impl Display, kind: Kind) -> bool {
        let start = self.words.len();
        let _ = write!(self.words, "{label}");
        let middle = self.words.len();
        let _ = write!(self.words, "{value}");
        self.rows.push(Row { label: start, value: middle, end: self.words.len(), kind });
        self.live && kind == Kind::Choice && self.rows.len() - 1 == self.chosen
    }
    /// The row that was just added has a new value.
    fn rename(&mut self, value: impl Display) {
        let Some(row) = self.rows.last_mut() else { return };
        self.words.truncate(row.value);
        let _ = write!(self.words, "{value}");
        row.end = self.words.len();
    }
    fn sound(&self, choose: bool) {
        if let Some((step, chosen)) = self.sounds {
            play(if choose { chosen } else { step });
        }
    }

    /// Before the scene names its rows. The rows of last time are still there, and say where the controller can go.
    pub(crate) fn begin(&mut self, live: bool) {
        self.live = live;
        self.side = 0;
        self.go = false;
        if live && self.rows.iter().any(|row| row.kind == Kind::Choice) {
            self.move_by(input::menu_y());
            self.side = input::menu_x();
            self.go = input::just_pressed(input::Button::A);
        }
        self.rows.clear();
        self.words.clear();
    }

    /// Goes to the next row that can be chosen, and from the last one to the first.
    fn move_by(&mut self, step: i32) {
        if step == 0 {
            return;
        }
        let before = self.chosen;
        loop {
            self.chosen = (self.chosen as i32 + step).rem_euclid(self.rows.len() as i32) as usize;
            if self.rows[self.chosen].kind == Kind::Choice {
                break;
            }
        }
        if self.chosen != before {
            self.sound(false);
        }
    }

    /// After the scene named its rows. The chosen one may have gone, or have been switched off.
    pub(crate) fn end(&mut self) {
        self.new &= self.rows.is_empty(); // rows may come later, from a file
        if !self.is_choice(self.chosen) {
            self.chosen = self.nearest_choice();
        }
        self.scroll();
    }
    /// The next one above, and when there is none, the first one below.
    fn nearest_choice(&self) -> usize {
        let above = self.chosen.min(self.rows.len());
        let choice = |row: &Row| row.kind == Kind::Choice;
        self.rows[..above].iter().rposition(choice).or_else(|| self.rows.iter().position(choice)).unwrap_or(0)
    }
    /// Keeps the chosen row on the screen, with the next one beside it where there is one.
    fn scroll(&mut self) {
        let last_first = self.rows.len().saturating_sub(self.shown);
        let beside = (self.shown > 2) as usize;
        let lowest = (self.chosen + beside + 1).saturating_sub(self.shown);
        let highest = self.chosen.saturating_sub(beside);
        self.first = self.first.max(lowest).min(highest).min(last_first);
    }
    fn is_choice(&self, number: usize) -> bool {
        self.rows.get(number).is_some_and(|row| row.kind == Kind::Choice)
    }

    /// Small arrows say that there are more rows above or below.
    fn draw_arrows(&self, middle: f32) {
        let arrow = |y: f32, towards: f32| {
            let tip = vec2(middle, y + towards * ARROW);
            polygon(&[tip, vec2(middle + ARROW, y), vec2(middle - ARROW, y)], GRAY);
        };
        if self.first > 0 {
            arrow(self.top - 6.0, -1.0);
        }
        if self.first + self.shown < self.rows.len() {
            arrow(self.top + HIGH * self.shown as f32 - 2.0, 1.0);
        }
    }

    pub(crate) fn draw(&self) {
        let (left, width) = self.column.unwrap_or((120.0, 400.0));
        self.draw_arrows(left + width / 2.0);
        let (start, end) = (left + EDGE, left + width - EDGE);
        for (number, row) in self.rows.iter().enumerate().skip(self.first).take(self.shown) {
            let y = self.top + HIGH * (number - self.first) as f32;
            let (label, value) = (&self.words[row.label..row.value], &self.words[row.value..row.end]);
            let chosen = number == self.chosen && row.kind == Kind::Choice;
            let color = match row.kind {
                Kind::Choice if chosen => ACCENT,
                Kind::Choice => OFF_WHITE,
                Kind::Off => GRAY.fade(0.6),
                Kind::Text => GRAY,
            };
            if chosen {
                rectangle(left, y - 3.0, width, HIGH - 2.0, OFF_WHITE.fade(0.1));
            }
            if value.is_empty() && self.column.is_none() {
                write(page_width() / 2.0, y, 0.5, &SMALL, color, format_args!("{label}"));
            } else {
                write(start, y, 0.0, &SMALL, color, format_args!("{label}"));
                write(end, y, 1.0, &SMALL, color, format_args!("{value}"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{prelude::*, testing::*};

    /// Rows of every kind, and one that comes and goes.
    #[derive(Default)]
    struct Options {
        start_at: usize,
        said: &'static str,
        no_load: bool,
        no_quit: bool,
        music: bool,
        speed: i32,
        level: usize,
        changes: i32,
        chosen: usize,
    }
    impl Scene for Options {
        fn menu(&mut self, menu: &mut Menu) {
            menu.start_at(self.start_at);
            menu.text("Options");
            if menu.button("Play") {
                self.said = "play";
            }
            if menu.button_if(!self.no_load, "Load") {
                self.said = "load";
            }
            let changes = [
                menu.toggle("Music", &mut self.music),
                menu.slider("Speed", &mut self.speed, -1, 2),
                menu.select("Level", &mut self.level, &["Easy", "Normal", "Hard"]),
            ];
            self.changes += changes.iter().filter(|changed| **changed).count() as i32;
            if !self.no_quit && menu.button("Quit") {
                self.said = "quit";
            }
            self.chosen = menu.chosen();
        }
        fn draw(&self) {}
    }
    fn chosen() -> usize {
        current_scene::<Options>().chosen
    }
    fn options() -> &'static Options {
        current_scene::<Options>()
    }

    it!("starts on the first row that can be chosen", {
        start(Options::default());
        wait(1);
        expect(chosen()).to_be(1);
        press(A);
        expect(options().said).to_be("play");
    });
    it!("starts on the row that the scene names, and only at the start", {
        start(Options { start_at: 3, ..Options::default() });
        wait(1);
        expect(chosen()).to_be(3);
        press(DOWN);
        expect(chosen()).to_be(4);
    });
    it!("passes words and rows that are switched off", {
        start(Options { no_load: true, ..Options::default() });
        see("Load");
        press(DOWN);
        expect(chosen()).to_be(3);
        press(UP);
        expect(chosen()).to_be(1);
    });
    it!("goes from the last row to the first, and back", {
        start(Options::default());
        press(UP);
        expect(chosen()).to_be(6);
        press(A);
        expect(options().said).to_be("quit");
        press(DOWN);
        expect(chosen()).to_be(1);
    });
    it!("goes to a row above when the chosen one is gone or switched off", {
        start(Options { start_at: 6, ..Options::default() });
        press(A);
        current_scene_mut::<Options>().no_quit = true;
        wait(2);
        expect(chosen()).to_be(5);

        start(Options { start_at: 2, ..Options::default() });
        wait(1);
        current_scene_mut::<Options>().no_load = true;
        press(A);
        expect((chosen(), options().said)).to_be((1, ""));
    });
    it!("switches with A, left and right, and says so once for each", {
        start(Options { start_at: 3, ..Options::default() });
        see("Off");
        for (button, words) in [(A, "On"), (LEFT, "Off"), (RIGHT, "On")] {
            press(button);
            see(words);
        }
        expect(options().changes).to_be(3);
    });
    it!("keeps a number between its limits", {
        start(Options { start_at: 4, ..Options::default() });
        for speed in [1, 2, 2] {
            press(RIGHT);
            expect(options().speed).to_be(speed);
        }
        for speed in [1, 0, -1, -1] {
            press(LEFT);
            expect(options().speed).to_be(speed);
        }
        press(A); // only left and right change a number
        expect((options().speed, options().changes)).to_be((-1, 5));
    });
    it!("goes through a list in both directions and around", {
        start(Options { start_at: 5, ..Options::default() });
        for (button, level) in [(LEFT, "Hard"), (LEFT, "Normal"), (RIGHT, "Hard"), (A, "Easy")] {
            press(button);
            see(level);
        }
    });

    #[derive(Default)]
    struct Songs {
        start_at: usize,
    }
    impl Scene for Songs {
        fn menu(&mut self, menu: &mut Menu) {
            menu.visible_rows(3);
            menu.start_at(self.start_at);
            for number in 1..=9 {
                menu.button(format_args!("Song {number}"));
            }
        }
        fn draw(&self) {}
    }
    /// The numbers of the songs on the screen.
    fn songs() -> String {
        screen().chars().filter(|c| c.is_ascii_digit()).collect()
    }

    it!("scrolls so that the chosen row and the one after it are on the screen", {
        start(Songs::default());
        expect(songs()).to_be("123");
        press(DOWN);
        expect(songs()).to_be("123");
        press(DOWN);
        expect(songs()).to_be("234");
        press(UP);
        press(UP);
        press(UP);
        expect(songs()).to_be("789");
        press(DOWN);
        expect(songs()).to_be("123");
    });
    it!("opens at the chosen row of a long list", {
        start(Songs { start_at: 5 });
        expect(songs()).to_be("567");
    });
}
