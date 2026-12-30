//! Build screens with tags and classes, as in HTML with Tailwind. A scene lists its elements after every update. Porpoise then calculates their positions, moves the focus and draws them.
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
    /// The range of a text in `Ui::words`.
    Words(Range<usize>),
    Picture(Image),
    /// The switch of a toggle.
    Lamp(bool),
    /// The bar of a slider, and how full it is, from 0 to 1.
    Bar(f32),
}

impl PartialEq for Kind {
    fn eq(&self, other: &Kind) -> bool {
        core::mem::discriminant(self) == core::mem::discriminant(other)
    }
}

/// One element. Elements are in the order of the template, so the children of one follow right after it.
struct Node {
    kind: Kind,
    style: Style,
    /// The number of the first element that is not inside this one.
    end: usize,
    /// Its number among those that can have the focus. `None` if it cannot have it now.
    focus: Option<usize>,
    id: focus::Id,
    /// Whether left and right change its value, so that they do not move the focus.
    sideways: bool,
    name: &'static str,
    start: [f32; 2],
    size: [f32; 2],
    /// In a list that scrolls: whether it is out of view.
    outside: bool,
    /// The list that it is in, counted from 1. 0 for none.
    list: usize,
    /// For a list: how far it is scrolled, and how long it is, in pixels.
    scrolled: (f32, f32),
}

impl Node {
    /// Returns the size without the padding.
    fn room(&self, axis: usize) -> f32 {
        (self.size[axis] - self.style.before[axis] - self.style.after[axis]).max(0.0)
    }
}

/// An element that can have the focus. `view!` makes it.
#[doc(hidden)]
pub struct Choice {
    /// The place in the code of the game that adds it: another number for each button.
    pub place: u32,
    /// Whether it is disabled.
    pub off: bool,
    /// Whether the focus starts here.
    pub first: bool,
}

/// The elements of a scene, in the order in which `Scene::view` adds them.
#[derive(Default)]
pub struct Ui {
    nodes: Vec<Node>,
    /// All texts together, so that an open screen needs no new memory.
    words: String,
    open: Vec<usize>,
    focus: focus::Focus,
    /// How far each list is scrolled, so that it stays there when the focus leaves it.
    lists: Vec<f32>,
    sounds: Option<(Sound, Sound)>,
    control: Option<control::Control>,
    parts: Option<&'static Parts>,
}

/// The larger part of this module, as functions. The compiler leaves them out of a game that has no views, because only `Ui::add_styled` names them.
struct Parts {
    begin: fn(&mut Ui, bool),
    end: fn(&mut Ui) -> bool,
    draw: fn(&Ui),
}

impl Ui {
    /// Sets the sounds for moving and for pressing A. Call it before `view!`.
    pub fn sounds(&mut self, step: Sound, choose: Sound) {
        self.sounds = Some((step, choose));
    }

    /// Runs before the scene adds its elements. Those of the last update are still there, and say where the controller can go.
    pub(crate) fn begin(&mut self, live: bool) {
        if let Some(parts) = self.parts {
            (parts.begin)(self, live);
            self.nodes.clear();
            self.words.clear();
        }
    }
    /// Runs after the scene has added its elements. Returns `true` if the focus has moved, so that the scene must add them again.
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

    // `view!` calls the functions below. Use them through a template.

    #[doc(hidden)]
    pub fn open(&mut self, classes: &[Class]) {
        self.add(Kind::Box, classes);
        self.open.push(self.nodes.len() - 1);
    }
    /// Opens an element that can have the focus. Returns `true` if the player pressed A on it.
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
    /// Adds conditional classes to the element that was opened last.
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

/// A rectangle on the screen, in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    /// The left side.
    pub x: f32,
    /// The top.
    pub y: f32,
    /// The width.
    pub width: f32,
    /// The height.
    pub height: f32,
}

/// Returns the position and size of the element with this name, so that `draw` can draw there. Write `<space name="bars" class="h-32" />`, and then `element_rect("bars")`. If no element has the name, all numbers are 0.
pub fn element_rect(name: &str) -> Rect {
    let found = state().stage.uis().rev().find_map(|ui| ui.nodes.iter().find(|node| node.name == name));
    found.map_or(Rect::default(), |node| Rect {
        x: node.start[0],
        y: node.start[1],
        width: node.size[0],
        height: node.size[1],
    })
}
