//! The open scenes, and the changes between them.
use super::{Entry, Scene, quit};
use crate::{math::Vec2, menu::Menu, queue::flush, save, shapes::dim, state::state, text::Pen, view::Ui};
use alloc::{boxed::Box, string::String, vec::Vec};

const FADE_UPDATES: u8 = 15; // each way: 0.25 s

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
    /// The scene that opens when the screen is black, and the updates left until then.
    pub(super) fade: Option<(Layer, u8)>,
    /// The updates left until a new scene is fully bright.
    pub(super) bright: u8,
    /// The player pressed Reset, and the scene does not know it yet.
    pub(super) reset: bool,
    /// Why the game crashed, in a debug build.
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

    /// Asks the scene for its menu and its view. They read the controller only if `live` is true.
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
    /// Calls `enter` once, before anything else of a new scene. Its menu is then there in the first frame.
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
    pub(crate) fn describe(&self) -> String {
        self.layers.last().map_or_else(String::new, |layer| layer.scene.describe())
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

    /// Fades out by one update. Opens the new scene when the screen is black.
    fn darken(&mut self) {
        let Some((next, left)) = self.fade.take() else { return };
        if left > 1 {
            self.fade = Some((next, left - 1));
        } else {
            self.changes.clear();
            self.changes.push(Change::Go(next));
            self.bright = FADE_UPDATES;
        }
    }

    /// How dark the screen is, from 0.0 (not at all) to 1.0 (black).
    fn darkness(&self) -> f32 {
        let dark = self.fade.as_ref().map_or(self.bright, |(_, left)| FADE_UPDATES - left);
        dark as f32 / FADE_UPDATES as f32
    }
}

/// Puts a scene on top. Its `enter` runs first, and can call every function of Porpoise, so nothing here may hold the state meanwhile.
fn push(mut layer: Layer) {
    layer.enter();
    state().stage.layers.push(layer);
}

/// Opens the first scene of a test.
#[cfg(watched)]
pub(crate) fn begin(first: impl Scene) {
    push(Layer::of(first));
}

/// Passes a press of the Reset button on to the scene on top, in the next update. After a crash, no code of the game runs, so the program ends.
pub(crate) fn press_reset() {
    if state().stage.trouble.is_some() {
        quit();
    }
    state().stage.reset = true;
}

/// Tells the scene on top that the player pressed Reset. Returns `true` if the scene changes because of it. During a fade, the press waits, because a second `fade_to` would be lost.
fn tell_reset() -> bool {
    let stage = &mut state().stage;
    if stage.fade.is_some() || !core::mem::take(&mut stage.reset) {
        return false;
    }
    stage.layers.iter_mut().for_each(Layer::enter);
    if let Some(top) = stage.layers.last_mut() {
        top.scene.reset();
    }
    !state().stage.changes.is_empty()
}

/// Runs one update: 1/60 of a second of the game.
pub(crate) fn update_once() {
    crate::sound::update();
    state().inputs.step();
    let is_leaving = tell_reset();
    if !is_leaving && save::ask() {
        return state().inputs.settle();
    }
    let stage = &mut state().stage;
    stage.updates = stage.updates.wrapping_add(1);
    if stage.fade.is_some() {
        stage.darken();
    } else {
        stage.bright = stage.bright.saturating_sub(1);
        if !is_leaving {
            stage.layers.iter_mut().for_each(Layer::enter); // scenes from `scenes!` were not entered yet
            if let Some(top) = stage.layers.last_mut() {
                top.update();
            }
        }
    }
    make_changes();
    state().inputs.settle();
}

/// Opens and closes scenes. It runs after the update, so that a scene is not dropped while its own code runs.
fn make_changes() {
    for change in core::mem::take(&mut state().stage.changes) {
        let stage = &mut state().stage;
        match change {
            Change::Go(next) => {
                let old = (core::mem::take(&mut stage.layers), stage.fade.take());
                drop(old); // can run the game's own code too
                crate::sound::drop_paused();
                push(next);
            }
            Change::Open(next) => push(next),
            Change::Close if stage.layers.len() > 1 => {
                let closed = stage.layers.pop();
                drop(closed);
                if let Some(top) = state().stage.layers.last_mut() {
                    top.scene.resume();
                }
            }
            Change::Close => {}
            Change::Fade(next) => {
                stage.fade.get_or_insert((next, FADE_UPDATES));
            }
        }
    }
}

pub(crate) fn draw_all() {
    let layers = state().stage.layers.as_slice();
    let lowest = layers.iter().rposition(|layer| !layer.scene.is_overlay()).unwrap_or(0);
    for layer in &layers[lowest..] {
        layer.draw();
    }
    let darkness = state().stage.darkness();
    if darkness > 0.0 {
        dim(darkness);
    }
    flush();
}
