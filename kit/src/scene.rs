//! Scenes: the title, the game, the pause menu. One is on top, and only that one is updated.
use crate::{colour::*, draw, state::{self, Counts, kit}, sys};
use alloc::{boxed::Box, string::String, vec::Vec};
use core::any::Any;

/// A screen of the game. `update` runs 60 times for each second of play, on every TV; `draw` shows the result.
pub trait Scene: Any {
    fn update(&mut self) {}
    fn draw(&self);
    /// See-through scenes, such as a pause menu, are drawn over the one below.
    fn see_through(&self) -> bool { false }
}

/// One line of `scenes!`: a name, how to start it, and how to pick it up again after new code arrived.
pub struct Entry { pub name: &'static str, pub size: usize, pub start: fn() -> Box<dyn Scene>, pub adopt: unsafe fn(*mut ()) -> Box<dyn Scene> }
pub struct Scenes { pub entries: &'static [Entry] }

struct Layer { scene: Box<dyn Scene>, name: &'static str, size: usize }
enum Change { Go(Layer), Open(Layer), Close }
#[derive(Default)]
pub struct Stage { layers: Vec<Layer>, changes: Vec<Change>, updates: u32, trouble: Option<String> }

fn layer<S: Scene>(scene: S) -> Layer { Layer { scene: Box::new(scene), name: short(core::any::type_name::<S>()), size: size_of::<S>() } }
fn short(name: &'static str) -> &'static str { name.rsplit("::").next().unwrap_or(name) }

/// Goes to another scene, after this update. What was open before is gone.
pub fn go(scene: impl Scene) { kit().stage.changes.push(Change::Go(layer(scene))); }
/// Opens a scene on top. The one below waits.
pub fn open(scene: impl Scene) { kit().stage.changes.push(Change::Open(layer(scene))); }
/// Closes the scene on top, and the one below goes on.
pub fn close() { kit().stage.changes.push(Change::Close); }
/// True once in so many updates: `every(60)` is once a second.
pub fn every(updates: u32) -> bool { kit().stage.updates.is_multiple_of(updates.max(1)) }
/// How many updates there have been.
pub fn time() -> u32 { kit().stage.updates }

impl Stage {
    pub fn name(&self) -> &'static str { self.layers.last().map_or("", |l| l.name) }
    pub fn top(&self) -> Option<&dyn Scene> { self.layers.last().map(|l| &*l.scene) }
}
fn settle() {
    for change in core::mem::take(&mut kit().stage.changes) {
        let layers = &mut kit().stage.layers;
        match change { Change::Go(new) => { layers.clear(); layers.push(new); } Change::Open(new) => layers.push(new), Change::Close => { if layers.len() > 1 { layers.pop(); } } }
    }
}

pub(crate) fn update_once() {
    let stage = &mut kit().stage;
    stage.updates = stage.updates.wrapping_add(1);
    if let Some(top) = stage.layers.last_mut() { let scene: *mut dyn Scene = &mut *top.scene; unsafe { (*scene).update() } }
    settle();
    kit().inputs.settle();
}
pub(crate) fn draw_all() {
    let layers = &kit().stage.layers;
    let first = layers.iter().rposition(|l| !l.scene.see_through()).unwrap_or(0);
    for layer in &layers[first..] { kit().pen.colour = None; layer.scene.draw(); }
    kit().pen.colour = None;
    draw::flush();
}
pub(crate) fn begin(first: Box<dyn Scene>, name: &'static str, size: usize) { let stage = &mut kit().stage; stage.changes.clear(); stage.layers.clear(); stage.layers.push(Layer { scene: first, name, size }); }

/// The list of scenes; the first one is where the game starts. Each needs `Default` or `#[derive(Default)]`.
#[macro_export] macro_rules! scenes { ($($scene:ident),+ $(,)?) => {
    #[unsafe(no_mangle)] pub static game_scenes: $crate::scene::Scenes = $crate::scene::Scenes { entries: &[$($crate::scene::Entry {
        name: ::core::stringify!($scene), size: ::core::mem::size_of::<$scene>(),
        start: || $crate::prelude::Box::new(<$scene as ::core::default::Default>::default()),
        adopt: |old| unsafe { $crate::prelude::Box::from_raw(old as *mut $scene) },
    }),+] };
} }

/// New code: every open scene keeps its values and gets its new functions, unless its shape changed.
fn adopt(new: &'static Scenes, fresh: bool) {
    let stage = &mut kit().stage;
    stage.trouble = None; stage.changes.clear();
    let known = !fresh && stage.layers.iter().all(|l| new.entries.iter().any(|e| e.name == l.name && e.size == l.size));
    if known && !stage.layers.is_empty() {
        for old in core::mem::take(&mut stage.layers) {
            let entry = new.entries.iter().find(|e| e.name == old.name).unwrap();
            let scene = unsafe { (entry.adopt)(Box::into_raw(old.scene) as *mut ()) };
            stage.layers.push(Layer { scene, name: entry.name, size: entry.size });
        }
    } else {
        for old in core::mem::take(&mut stage.layers) { core::mem::forget(old.scene); }        // its clean-up belongs to code that may be gone
        let first = &new.entries[0]; begin((first.start)(), first.name, first.size);
    }
}

const MOST_STEPS: i32 = 6;

/// The loop that runs everything on the console.
pub fn run(mut scenes: &'static Scenes) -> ! {
    state::start();
    kit().dice ^= sys::microseconds() as u32 | 1;
    adopt(scenes, true);
    sys::tv();
    let mut owed = 60;
    loop {
        if let Some((new, fresh)) = sys::new_code() { scenes = new; crate::sound::hush(); adopt(scenes, fresh); }
        kit().counts = Counts::default();
        sys::frame_begin();
        if kit().stage.trouble.is_none() {
            let (hz, shown) = sys::tv();
            owed = (owed + shown.max(1) * 60).min(hz * MOST_STEPS + hz - 1);
            let steps = owed / hz; owed -= steps * hz;
            kit().inputs.update(&sys::pads());
            if let Err(problem) = sys::attempt(&mut || {
                sys::zone("update", true); for _ in 0..steps { update_once(); } sys::zone("update", false);
                sys::zone("draw", true); draw_all(); sys::zone("draw", false);
            }) { let kit = kit(); kit.queue.used = 0; kit.stage.changes.clear(); kit.stage.trouble = Some(problem); }
        } else { sys::tv(); kit().inputs.update(&sys::pads()); }
        if let Some(problem) = &kit().stage.trouble { explain(problem, scenes); }
        note();
        let counts = kit().counts;
        sys::count("batches", counts.batches); sys::count("corners", counts.corners); sys::count("models", counts.models); sys::count("hidden", counts.hidden); sys::count("memory", sys::asked());
        sys::frame_end(if kit().stage.trouble.is_some() { rgb(70, 16, 24) } else { kit().background });
    }
}

fn explain(problem: &str, scenes: &'static Scenes) {
    crate::title!(90, "The code broke");
    for (row, line) in problem.lines().enumerate() { crate::center!(190 + 28 * row, "{line}"); }
    crate::center!(360, "Save a repair, or press START to begin again");
    draw::flush();
    if crate::input::pressed(crate::input::Button::START) { adopt(scenes, true); }
}
/// What the Mac has to say, for example that the new code has a mistake in it.
fn note() {
    let words = sys::note();
    if words.is_empty() { return; }
    draw::rectangle(0, 444, 640, 36, rgb(150, 30, 40)); crate::text!(24, 450, "{words}"); draw::flush();
}
