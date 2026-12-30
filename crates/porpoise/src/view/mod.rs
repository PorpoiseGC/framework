//! Screens that are described and not placed: `view!(ui, <column class="p-4 gap-2">…</column>)`. A scene names its elements after every update, as it does with the rows of a menu. Porpoise finds their places, moves the focus and draws them.
pub mod class;
mod control;
mod draw;
mod focus;
mod layout;
#[cfg(test)]
mod tests;

use crate::{image::Image, sound::Sound, state::state};
use alloc::{string::String, vec::Vec};
use class::{Class, Style};
use core::{
    fmt::{Arguments, Write},
    ops::Range,
};

pub use porpoise_macros::{view, view_file};

enum Kind {
    Box,
    /// Where they are in `Ui::words`.
    Words(Range<usize>),
    Picture(Image),
    /// The small lamp of a toggle.
    Lamp(bool),
    /// How full the bar of a slider is, from 0 to 1.
    Bar(f32),
}

impl PartialEq for Kind {
    fn eq(&self, other: &Kind) -> bool {
        core::mem::discriminant(self) == core::mem::discriminant(other)
    }
}

/// One element. They are in the order of the template, so what is inside one comes right after it.
struct Node {
    kind: Kind,
    style: Style,
    /// The number of the first element that is not inside this one.
    end: usize,
    /// Which one it is of those that can be chosen, if it can be now.
    focus: Option<usize>,
    id: focus::Id,
    /// Whether left and right change it, so that they do not move the focus.
    sideways: bool,
    name: &'static str,
    start: [f32; 2],
    size: [f32; 2],
    /// In a list that is scrolled, whether it is out of sight.
    outside: bool,
    /// The list that it is in, counted from 1.
    list: usize,
    /// How far a list is scrolled, and how long it is.
    scrolled: (f32, f32),
}

impl Node {
    /// Without the padding.
    fn room(&self, axis: usize) -> f32 {
        (self.size[axis] - self.style.before[axis] - self.style.after[axis]).max(0.0)
    }
}

/// Something that can be chosen. `view!` makes it.
#[doc(hidden)]
pub struct Choice {
    /// Where in the program it is named: another number for each button.
    pub place: u32,
    pub off: bool,
    /// The controller starts here.
    pub first: bool,
}

/// The elements of a scene, in the order in which `Scene::view` names them.
#[derive(Default)]
pub struct Ui {
    nodes: Vec<Node>,
    /// All words together, so that a screen asks for no memory while it is open.
    words: String,
    open: Vec<usize>,
    focus: focus::Focus,
    /// How far each list is scrolled, so that it stays there when the focus leaves it.
    lists: Vec<f32>,
    sounds: Option<(Sound, Sound)>,
    control: Option<control::Control>,
    parts: Option<&'static Parts>,
}

/// The larger part of this module. It is only in a program that names an element, because nothing else knows where it is.
struct Parts {
    begin: fn(&mut Ui, bool),
    end: fn(&mut Ui) -> bool,
    draw: fn(&Ui),
}

impl Ui {
    /// What moving and choosing sound like.
    pub fn sounds(&mut self, step: Sound, choose: Sound) {
        self.sounds = Some((step, choose));
    }

    /// Before the scene names its elements. Those of last time are still there, and say where the controller can go.
    pub(crate) fn begin(&mut self, live: bool) {
        if let Some(parts) = self.parts {
            (parts.begin)(self, live);
            self.nodes.clear();
            self.words.clear();
        }
    }
    /// After it. True when the focus is on something else now, so that they must be named again.
    pub(crate) fn end(&mut self) -> bool {
        self.parts.is_some_and(|parts| (parts.end)(self))
    }
    pub(crate) fn draw(&self) {
        if let Some(parts) = self.parts {
            (parts.draw)(self);
        }
    }
    fn settle(&mut self) -> bool {
        let again = self.settle_focus();
        self.arrange();
        again
    }

    // What `view!` calls. A template is the way to use these.

    #[doc(hidden)]
    pub fn open(&mut self, classes: &[Class]) {
        self.add(Kind::Box, classes);
        self.open.push(self.nodes.len() - 1);
    }
    /// The same for something that can have the focus. True when A is pressed on it.
    #[doc(hidden)]
    pub fn open_button(&mut self, classes: &[Class], choice: Choice) -> bool {
        let pressed = self.open_quietly(classes, choice);
        if pressed {
            self.sound(true);
        }
        pressed
    }
    fn open_quietly(&mut self, classes: &[Class], choice: Choice) -> bool {
        let (number, id) = self.next_focus(&choice);
        let focused = number.is_some() && self.has_focus(id);
        self.add_styled(Kind::Box, classes, focused, choice.off);
        let node = self.last();
        (node.focus, node.id) = (number, id);
        self.open.push(self.nodes.len() - 1);
        focused && self.is_chosen()
    }
    /// Classes that are only there now and then, for the element that was just opened.
    #[doc(hidden)]
    pub fn also(&mut self, classes: &[Class]) {
        let at = self.nodes.len() - 1;
        let focused = self.is_focused(at);
        for class in classes {
            self.nodes[at].style.add(class, focused, false);
        }
    }
    #[doc(hidden)]
    pub fn name(&mut self, name: &'static str) {
        self.last().name = name;
    }
    #[doc(hidden)]
    pub fn close(&mut self) {
        if let Some(at) = self.open.pop() {
            self.nodes[at].end = self.nodes.len();
        }
    }
    #[doc(hidden)]
    pub fn words(&mut self, classes: &[Class], words: Arguments) {
        let start = self.words.len();
        let _ = self.words.write_fmt(words);
        self.add(Kind::Words(start..self.words.len()), classes);
    }
    #[doc(hidden)]
    pub fn picture(&mut self, classes: &[Class], image: Image) {
        self.add(Kind::Picture(image), classes);
    }

    fn add(&mut self, kind: Kind, classes: &[Class]) {
        self.add_styled(kind, classes, false, false);
    }
    fn add_styled(&mut self, kind: Kind, classes: &[Class], focused: bool, off: bool) {
        self.parts = Some(&Parts { begin: Ui::move_focus, end: Ui::settle, draw: Ui::draw_nodes });
        let mut style = self.open.last().map_or(Style::PLAIN, |around| Style::inside(&self.nodes[*around].style));
        if matches!(kind, Kind::Picture(_)) {
            style.ink = crate::color::WHITE;
        }
        for class in classes {
            style.add(class, focused, off);
        }
        let end = self.nodes.len() + 1;
        let (start, size, scrolled) = ([0.0; 2], [0.0; 2], (0.0, 0.0));
        self.nodes.push(Node {
            kind,
            style,
            end,
            focus: None,
            id: focus::Id::default(),
            sideways: false,
            name: "",
            start,
            size,
            outside: false,
            list: 0,
            scrolled,
        });
    }
    fn last(&mut self) -> &mut Node {
        self.nodes.last_mut().expect("something was added before")
    }
}

/// A part of the page.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Where the element with this name is, so that `draw` can put something of its own there: `<space name="bars" class="h-32" />`, and then `element_rect("bars")`.
pub fn element_rect(name: &str) -> Rect {
    let found = state().stage.uis().rev().find_map(|ui| ui.nodes.iter().find(|node| node.name == name));
    found.map_or(Rect::default(), |node| Rect {
        x: node.start[0],
        y: node.start[1],
        width: node.size[0],
        height: node.size[1],
    })
}
