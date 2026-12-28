//! Screens that are described and not placed: `view!(ui, <column class="p-4 gap-2">…</column>)`. A scene names its elements after every update, as it does with the rows of a menu. The kit finds their places, moves the focus and draws them.
pub mod class;
mod draw;
mod focus;
mod layout;
#[cfg(test)]
mod tests;

use crate::{image::Image, sound::Sound, state::kit};
use alloc::{string::String, vec::Vec};
use class::{Class, Style};
use core::{
    fmt::{Arguments, Write},
    ops::Range,
};

pub use kit_macros::{view, view_file};

enum Kind {
    Box,
    /// Where they are in `Ui::words`.
    Words(Range<usize>),
    Picture(Image),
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
    /// Which one it is of those that can have the focus.
    focus: Option<usize>,
    name: &'static str,
    start: [f32; 2],
    size: [f32; 2],
    /// In a list that is scrolled, whether it is out of sight.
    outside: bool,
    /// How far a list is scrolled, and how long it is.
    scrolled: (f32, f32),
}

impl Node {
    /// Without the padding.
    fn room(&self, axis: usize) -> f32 {
        (self.size[axis] - self.style.before[axis] - self.style.after[axis]).max(0.0)
    }
}

/// The elements of a scene, in the order in which `Scene::view` names them.
#[derive(Default)]
pub struct Ui {
    nodes: Vec<Node>,
    /// All words together, so that a screen asks for no memory while it is open.
    words: String,
    open: Vec<usize>,
    focus: focus::Focus,
    sounds: Option<(Sound, Sound)>,
}

impl Ui {
    /// What moving and choosing sound like.
    pub fn sounds(&mut self, step: Sound, choose: Sound) {
        self.sounds = Some((step, choose));
    }

    /// Before the scene names its elements. Those of last time are still there, and say where the controller can go.
    pub(crate) fn begin(&mut self, live: bool) {
        self.move_focus(live);
        self.nodes.clear();
        self.words.clear();
    }
    /// After it. True when the focus is on something else now, so that they must be named again.
    pub(crate) fn end(&mut self) -> bool {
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
    pub fn open_button(&mut self, classes: &[Class], off: bool, first: bool) -> bool {
        let number = self.next_focus(off, first);
        let focused = number.is_some_and(|number| number == self.focus.at);
        self.add_styled(Kind::Box, classes, focused, off);
        self.last().focus = number;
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
        let mut style = self.open.last().map_or(Style::PLAIN, |around| Style::inside(&self.nodes[*around].style));
        if matches!(kind, Kind::Picture(_)) {
            style.ink = crate::colour::PLAIN;
        }
        for class in classes {
            style.add(class, focused, off);
        }
        let end = self.nodes.len() + 1;
        let (start, size, scrolled) = ([0.0; 2], [0.0; 2], (0.0, 0.0));
        self.nodes.push(Node { kind, style, end, focus: None, name: "", start, size, outside: false, scrolled });
    }
    fn last(&mut self) -> &mut Node {
        self.nodes.last_mut().expect("something was added before")
    }
}

/// A part of the page.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Where the element with this name is, so that `draw` can put something of its own there: `<space name="bars" class="h-32" />`, and then `area("bars")`.
pub fn area(name: &str) -> Area {
    let found = kit().stage.uis().rev().find_map(|ui| ui.nodes.iter().find(|node| node.name == name));
    found.map_or(Area::default(), |node| Area {
        x: node.start[0],
        y: node.start[1],
        width: node.size[0],
        height: node.size[1],
    })
}
