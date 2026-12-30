//! Elements that change a value: `<toggle>`, `<slider>` and `<select>`. The text inside is the label, and the value follows it.
use super::{
    Choice, Kind, Ui,
    class::{Along, Class, Place, Size},
};
use crate::save::Setting;
use core::{fmt::Write, ops::Range};

const NUMBER: f32 = 34.0; // the width of a slider's number in pixels, so that the bar does not move

/// What the open element shows at its end.
pub(super) enum Control {
    Toggle(bool),
    Slider {
        now: i32,
        full: f32,
    },
    /// The range of its text in `Ui::words`.
    Select(Range<usize>),
}

impl Ui {
    /// Opens a toggle. Returns `true` if its value has just changed.
    #[doc(hidden)]
    pub fn open_toggle(&mut self, classes: &[Class], choice: Choice, mut value: impl Setting<bool>) -> bool {
        let (pressed, side) = self.open_control(classes, choice);
        let changed = pressed || side != 0;
        if changed {
            value.change(!value.now());
            self.sound(true);
        }
        self.control = Some(Control::Toggle(value.now()));
        changed
    }

    /// Opens a slider. Returns `true` if its value has just changed.
    #[doc(hidden)]
    pub fn open_slider(
        &mut self, classes: &[Class], choice: Choice, mut value: impl Setting<i32>, min: i32, max: i32,
    ) -> bool {
        let (_, side) = self.open_control(classes, choice);
        let (old, max) = (value.now(), max.max(min));
        let now = (old + side).clamp(min, max);
        let changed = side != 0 && now != old;
        if changed {
            value.change(now);
            self.sound(false);
        }
        self.control = Some(Control::Slider { now, full: (now - min) as f32 / (max - min).max(1) as f32 });
        changed
    }

    /// Opens a select. Returns `true` if its value has just changed.
    #[doc(hidden)]
    pub fn open_select(
        &mut self, classes: &[Class], choice: Choice, mut value: impl Setting<usize>, options: &[&str],
    ) -> bool {
        let (pressed, side) = self.open_control(classes, choice);
        let step = if side != 0 { side } else { pressed as i32 };
        let count = options.len().max(1);
        let old = value.now() % count;
        let now = (old as i32 + step).rem_euclid(count as i32) as usize;
        if now != old {
            value.change(now);
            self.sound(false);
        }
        let start = self.words.len();
        let _ = write!(self.words, "<  {}  >", options.get(now).unwrap_or(&""));
        self.control = Some(Control::Select(start..self.words.len()));
        now != old
    }

    /// Opens the element. Returns whether the player pressed A on it, and -1 for left or 1 for right.
    fn open_control(&mut self, classes: &[Class], choice: Choice) -> (bool, i32) {
        let pressed = self.open_quietly(classes, choice);
        self.last().sideways = true;
        let focused = self.is_focused(self.nodes.len() - 1);
        (pressed, if focused { self.sideways() } else { 0 })
    }

    /// Adds the value after the label, and closes the element.
    #[doc(hidden)]
    pub fn close_control(&mut self) {
        const ROW: &[Class] = &[Class::Along(Along::Row), Class::Gap(10.0), Class::Items(Place::Middle)];
        const RIGHT: &[Class] = &[Class::Width(Size::Dots(NUMBER)), Class::Words(Place::End)];
        self.open(ROW);
        match self.control.take() {
            Some(Control::Toggle(on)) => {
                self.words(&[], format_args!("{}", if on { "On" } else { "Off" }));
                self.add(Kind::Lamp(on), &[]);
            }
            Some(Control::Slider { now, full }) => {
                self.add(Kind::Bar(full), &[]);
                self.words(RIGHT, format_args!("{now}"));
            }
            Some(Control::Select(range)) => self.add(Kind::Words(range), &[]),
            None => {}
        }
        self.close();
        self.close();
    }
}
