//! Which scenes are open, and how one gives way to another.
use super::{Entry, Scene};
use crate::{math::Vec2, menu::Menu, queue::flush, save, shapes::dim, state::state, text::Pen, view::Ui};
use alloc::{boxed::Box, string::String, vec::Vec};

const DARK: u8 = 15; // updates that a fade takes each way: a quarter of a second

/// An open scene with what Porpoise remembers about it.
pub(super) struct Layer {
    pub scene: Box<dyn Scene>,
    pub name: &'static str,
    pub size: usize,
    pub menu: Menu,
    pub ui: Ui,
    pub entered: bool,
}

pub(super) enum Change {
    Go(Layer),
    Open(Layer),
    Close,
    Fade(Layer),
}

#[derive(Default)]
pub struct Stage {
    pub(super) layers: Vec<Layer>,
    pub(super) changes: Vec<Change>,
    pub(crate) updates: u32,
    /// The scene that comes after the dark, and how many updates are left until then.
    pub(super) fade: Option<(Layer, u8)>,
    /// How many updates are left until a new scene is fully bright.
    pub(super) bright: u8,
    /// Why the game's code stopped, in a development build.
    pub(super) trouble: Option<String>,
}

impl Layer {
    pub fn new(scene: Box<dyn Scene>, name: &'static str, size: usize) -> Layer {
        Layer { scene, name, size, menu: Menu::default(), ui: Ui::default(), entered: false }
    }
    pub fn of<S: Scene>(scene: S) -> Layer {
        let name = core::any::type_name::<S>().rsplit("::").next().unwrap_or("");
        Layer::new(Box::new(scene), name, size_of::<S>())
    }
    pub fn start(entry: &Entry) -> Layer {
        Layer::new((entry.start)(), entry.name, entry.size)
    }

    /// Asks the scene for the rows of its menu. Only a live menu listens to the controller.
    fn rows(&mut self, live: bool) {
        self.menu.begin(live);
        self.scene.menu(&mut self.menu);
        self.menu.end();
        self.elements(live);
    }
    fn elements(&mut self, live: bool) {
        self.ui.begin(live);
        self.scene.view(&mut self.ui);
        if self.ui.end() {
            self.ui.begin(false);
            self.scene.view(&mut self.ui);
            self.ui.end();
        }
    }
    /// Before anything else is asked of a new scene. Its menu is there from the first picture on.
    pub fn enter(&mut self) {
        if !self.entered {
            self.entered = true;
            self.scene.enter();
            self.rows(false);
        }
    }
    fn update(&mut self) {
        self.scene.update();
        if state().stage.changes.is_empty() {
            self.rows(true);
        }
    }
    fn draw(&self) {
        fresh_pen();
        self.ui.draw();
        self.scene.draw();
        fresh_pen();
        self.menu.draw();
    }
}

fn fresh_pen() {
    state().pen = Pen::default();
    state().scroll = Vec2::default();
}

impl Stage {
    pub fn name(&self) -> &'static str {
        self.layers.last().map_or("", |layer| layer.name)
    }
    pub(crate) fn uis(&self) -> impl DoubleEndedIterator<Item = &Ui> {
        self.layers.iter().map(|layer| &layer.ui)
    }
    #[cfg(watched)]
    pub fn top_mut(&mut self) -> Option<&mut dyn Scene> {
        self.layers.last_mut().map(|layer| &mut *layer.scene)
    }
    #[cfg(watched)]
    pub fn top(&self) -> Option<&dyn Scene> {
        self.layers.last().map(|layer| &*layer.scene)
    }

    /// Puts a scene on top.
    fn push(&mut self, mut layer: Layer) {
        layer.enter();
        self.layers.push(layer);
    }

    /// Takes one more step into the dark. The new scene comes when it is complete.
    fn darken(&mut self) {
        let Some((next, left)) = self.fade.take() else { return };
        if left > 1 {
            self.fade = Some((next, left - 1));
        } else {
            self.changes.clear();
            self.changes.push(Change::Go(next));
            self.bright = DARK;
        }
    }

    /// How dark the picture is: 0 not at all, 1 black.
    fn darkness(&self) -> f32 {
        let dark = self.fade.as_ref().map_or(self.bright, |(_, left)| DARK - left);
        dark as f32 / DARK as f32
    }
}

/// The first scene of a test.
#[cfg(watched)]
pub(crate) fn begin(first: impl Scene) {
    state().stage.push(Layer::of(first));
}

/// One sixtieth of a second of play.
pub(crate) fn update_once() {
    state().inputs.step();
    if save::ask() {
        return state().inputs.settle();
    }
    let stage = &mut state().stage;
    stage.updates = stage.updates.wrapping_add(1);
    if stage.fade.is_some() {
        stage.darken(); // nothing moves meanwhile
    } else {
        stage.bright = stage.bright.saturating_sub(1);
        stage.layers.iter_mut().for_each(Layer::enter); // after a start or new code, nobody has yet
        if let Some(top) = stage.layers.last_mut() {
            top.update();
        }
    }
    make_changes();
    state().inputs.settle();
}

/// Changes wait until the update is over, so a scene is never taken away while its own code runs.
fn make_changes() {
    for change in core::mem::take(&mut state().stage.changes) {
        let stage = &mut state().stage;
        match change {
            Change::Go(next) => {
                stage.layers.clear();
                stage.fade = None;
                stage.push(next);
            }
            Change::Open(next) => stage.push(next),
            Change::Close if stage.layers.len() > 1 => {
                stage.layers.pop();
                if let Some(top) = stage.layers.last_mut() {
                    top.scene.resume();
                }
            }
            Change::Close => {}
            Change::Fade(next) => {
                stage.fade.get_or_insert((next, DARK));
            }
        }
    }
}

pub(crate) fn draw_all() {
    let stage = &state().stage;
    let lowest = stage.layers.iter().rposition(|layer| !layer.scene.is_overlay()).unwrap_or(0);
    for layer in &stage.layers[lowest..] {
        layer.draw();
    }
    let darkness = stage.darkness();
    if darkness > 0.0 {
        dim(darkness);
    }
    flush();
}
