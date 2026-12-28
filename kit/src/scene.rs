//! Scenes: the title, the game, the pause menu. One is on top, and only that one is updated.
use crate::{
    colour::*,
    draw,
    math::Point,
    menu::Menu,
    save::Label,
    state::{self, Counts, kit},
    sys,
};
use alloc::{boxed::Box, string::String, vec::Vec};
use core::any::Any;

/// A screen of the game. `update` runs 60 times for each second of play, on every TV; `draw` shows the result.
pub trait Scene: Any {
    /// Once, when the scene opens.
    fn enter(&mut self) {}
    fn update(&mut self) {}
    fn draw(&self);
    /// The rows of a menu, if this scene has one: `if menu.button("Play") { … }`.
    fn menu(&mut self, menu: &mut Menu) {
        let _ = menu;
    }
    /// See-through scenes, such as a pause menu, are drawn over the one below.
    fn see_through(&self) -> bool {
        false
    }
}

/// One line of `scenes!`: a name, how to start it, and how to pick it up again after new code arrived.
pub struct Entry {
    pub name: &'static str,
    pub size: usize,
    pub start: fn() -> Box<dyn Scene>,
    pub adopt: unsafe fn(*mut ()) -> Box<dyn Scene>,
}
pub struct Scenes {
    pub entries: &'static [Entry],
    pub label: Label,
}

struct Layer {
    scene: Box<dyn Scene>,
    name: &'static str,
    size: usize,
    menu: Menu,
    entered: bool,
}
impl Layer {
    fn rows(&mut self, live: bool) {
        self.menu.begin(live);
        self.scene.menu(&mut self.menu);
        self.menu.end();
    }
}
enum Change {
    Go(Layer),
    Open(Layer),
    Close,
    Fade(Layer),
}
#[derive(Default)]
pub struct Stage {
    layers: Vec<Layer>,
    changes: Vec<Change>,
    updates: u32,
    fade: Option<(Layer, u8)>,
    bright: u8,
    trouble: Option<String>,
}

fn layer<S: Scene>(scene: S) -> Layer {
    Layer {
        scene: Box::new(scene),
        name: short(core::any::type_name::<S>()),
        size: size_of::<S>(),
        menu: Menu::default(),
        entered: false,
    }
}
fn short(name: &'static str) -> &'static str {
    name.rsplit("::").next().unwrap_or(name)
}

/// Goes to another scene, after this update. What was open before is gone.
pub fn go(scene: impl Scene) {
    kit().stage.changes.push(Change::Go(layer(scene)));
}
/// The same, but the picture goes dark in between.
pub fn fade_to(scene: impl Scene) {
    kit().stage.changes.push(Change::Fade(layer(scene)));
}
/// Opens a scene on top. The one below waits.
pub fn open(scene: impl Scene) {
    kit().stage.changes.push(Change::Open(layer(scene)));
}
/// Closes the scene on top, and the one below goes on.
pub fn close() {
    kit().stage.changes.push(Change::Close);
}
/// True once in so many updates: `every(60)` is once a second.
pub fn every(updates: u32) -> bool {
    kit().stage.updates.is_multiple_of(updates.max(1))
}
/// How many updates there have been.
pub fn time() -> u32 {
    kit().stage.updates
}

impl Stage {
    pub fn name(&self) -> &'static str {
        self.layers.last().map_or("", |l| l.name)
    }
    pub fn top(&self) -> Option<&dyn Scene> {
        self.layers.last().map(|l| &*l.scene)
    }
}
fn settle() {
    for change in core::mem::take(&mut kit().stage.changes) {
        let stage = &mut kit().stage;
        match change {
            Change::Go(new) => {
                stage.layers.clear();
                stage.layers.push(new);
                stage.fade = None;
            }
            Change::Open(new) => stage.layers.push(new),
            Change::Close => {
                if stage.layers.len() > 1 {
                    stage.layers.pop();
                }
            }
            Change::Fade(new) => {
                if stage.fade.is_none() {
                    stage.fade = Some((new, DARK));
                }
                continue;
            }
        }
        if let Some(top) = kit().stage.layers.last_mut() {
            let top: *mut Layer = top;
            unsafe { (*top).rows(false) }
        }
    }
}

const DARK: u8 = 15; // a quarter of a second each way

pub(crate) fn update_once() {
    let stage = &mut kit().stage;
    stage.updates = stage.updates.wrapping_add(1);
    if let Some((_, left)) = &mut stage.fade {
        // nothing moves while it goes dark
        *left -= 1;
        if *left == 0 {
            let (new, _) = stage.fade.take().unwrap();
            stage.changes.clear();
            stage.changes.push(Change::Go(new));
            stage.bright = DARK;
        }
    } else {
        stage.bright = stage.bright.saturating_sub(1);
        if let Some(top) = stage.layers.last_mut() {
            let top: *mut Layer = top;
            unsafe {
                if !(*top).entered {
                    (*top).entered = true;
                    (*top).scene.enter();
                }
                (*top).scene.update();
                if kit().stage.changes.is_empty() {
                    (*top).rows(true);
                }
            }
        }
    }
    settle();
    kit().inputs.settle();
}
pub(crate) fn draw_all() {
    let layers = &kit().stage.layers;
    let first = layers.iter().rposition(|l| !l.scene.see_through()).unwrap_or(0);
    for layer in &layers[first..] {
        kit().pen.colour = None;
        kit().scroll = Point::default();
        layer.scene.draw();
        kit().pen.colour = None;
        kit().scroll = Point::default();
        layer.menu.draw();
    }
    let stage = &kit().stage;
    let dark = stage.fade.as_ref().map_or(stage.bright, |(_, left)| DARK - left);
    if dark > 0 {
        draw::rectangle(0, 0, 640, 480, BLACK.fade(dark as f32 / DARK as f32));
    }
    draw::flush();
}
pub(crate) fn begin(first: Box<dyn Scene>, name: &'static str, size: usize) {
    let stage = &mut kit().stage;
    stage.changes.clear();
    stage.layers.clear();
    stage.fade = None;
    stage.bright = 0;
    let mut new = Layer { scene: first, name, size, menu: Menu::default(), entered: false };
    new.rows(false);
    stage.layers.push(new);
}

/// The list of scenes; the first one is where the game starts. Each needs `Default` or `#[derive(Default)]`.
#[macro_export]
macro_rules! scenes { ($($scene:ident),+ $(,)?) => {
    #[unsafe(no_mangle)] pub static game_scenes: $crate::scene::Scenes = $crate::scene::Scenes { label: $crate::save::Label { file: ::core::env!("CARGO_PKG_NAME"), title: ::core::env!("CARGO_PKG_NAME"), icon: CARD_ICON }, entries: &[$($crate::scene::Entry {
        name: ::core::stringify!($scene), size: ::core::mem::size_of::<$scene>(),
        start: || $crate::prelude::Box::new(<$scene as ::core::default::Default>::default()),
        adopt: |old| unsafe { $crate::prelude::Box::from_raw(old as *mut $scene) },
    }),+] };
} }

/// New code: every open scene keeps its values and gets its new functions, unless its shape changed.
fn adopt(new: &'static Scenes, fresh: bool) {
    let stage = &mut kit().stage;
    stage.trouble = None;
    stage.changes.clear();
    core::mem::forget(stage.fade.take());
    let known = !fresh && stage.layers.iter().all(|l| new.entries.iter().any(|e| e.name == l.name && e.size == l.size));
    if known && !stage.layers.is_empty() {
        for old in core::mem::take(&mut stage.layers) {
            let entry = new.entries.iter().find(|e| e.name == old.name).unwrap();
            let scene = unsafe { (entry.adopt)(Box::into_raw(old.scene) as *mut ()) };
            let mut new = Layer { scene, name: entry.name, size: entry.size, menu: old.menu, entered: old.entered };
            new.rows(false);
            stage.layers.push(new);
        }
    } else {
        // Values that changed shape cannot stay, but the same scenes open again, each from its start. The old ones' clean-up belongs to code that may be gone.
        let open: Vec<&'static str> = core::mem::take(&mut stage.layers)
            .into_iter()
            .map(|old| {
                core::mem::forget(old.scene);
                old.name
            })
            .collect();
        let mut again: Vec<&Entry> =
            open.iter().filter_map(|name| new.entries.iter().find(|e| e.name == *name)).collect();
        if again.is_empty() {
            again.push(&new.entries[0]);
        }
        let first = again.remove(0);
        begin((first.start)(), first.name, first.size);
        for entry in again {
            let mut layer = Layer {
                scene: (entry.start)(),
                name: entry.name,
                size: entry.size,
                menu: Menu::default(),
                entered: false,
            };
            layer.rows(false);
            kit().stage.layers.push(layer);
        }
    }
}

const MOST_STEPS: i32 = 6;

/// The loop that runs everything on the console.
pub fn run(mut scenes: &'static Scenes) -> ! {
    state::start();
    match sys::argument("seed").parse::<u32>() {
        Ok(seed) => kit().dice ^= seed,
        _ => kit().dice ^= sys::microseconds() as u32,
    } // a script gets the same chance every time
    kit().dice |= 1;
    crate::save::read(&scenes.label);
    adopt(scenes, true);
    sys::tv();
    let mut owed = 60;
    loop {
        if let Some((new, fresh)) = sys::new_code() {
            scenes = new;
            crate::sound::hush();
            adopt(scenes, fresh);
        }
        kit().counts = Counts::default();
        sys::frame_begin();
        if kit().stage.trouble.is_none() {
            let (hz, shown) = sys::tv();
            owed = (owed + shown.max(1) * 60).min(hz * MOST_STEPS + hz - 1);
            let steps = owed / hz;
            owed -= steps * hz;
            kit().inputs.update(&sys::pads());
            if let Err(problem) = sys::attempt(&mut || {
                sys::zone("update", true);
                for _ in 0..steps {
                    update_once();
                }
                sys::zone("update", false);
                sys::zone("draw", true);
                draw_all();
                sys::zone("draw", false);
            }) {
                let kit = kit();
                kit.queue.used = 0;
                kit.stage.changes.clear();
                kit.stage.trouble = Some(problem);
            }
        } else {
            sys::tv();
            kit().inputs.update(&sys::pads());
        }
        if let Some(problem) = &kit().stage.trouble {
            explain(problem, scenes);
        }
        crate::save::look(&scenes.label);
        crate::save::tell();
        crate::input::tell();
        note();
        draw::flush();
        let counts = kit().counts;
        sys::count("batches", counts.batches);
        sys::count("corners", counts.corners);
        sys::count("models", counts.models);
        sys::count("hidden", counts.hidden);
        sys::count("memory", sys::asked());
        sys::frame_end(if kit().stage.trouble.is_some() { rgb(70, 16, 24) } else { kit().background });
    }
}

fn explain(problem: &str, scenes: &'static Scenes) {
    crate::title!(90, "The code broke");
    for (row, line) in problem.lines().enumerate() {
        crate::center!(190 + 28 * row, "{line}");
    }
    crate::center!(360, "Save a repair, or press START to begin again");
    draw::flush();
    if crate::input::pressed(crate::input::Button::START) {
        adopt(scenes, true);
    }
}
/// What the Mac has to say, for example that the new code has a mistake in it.
fn note() {
    let words = sys::note();
    if words.is_empty() {
        return;
    }
    draw::rectangle(0, 444, 640, 36, rgb(150, 30, 40));
    crate::text!(24, 450, "{words}");
    draw::flush();
}
