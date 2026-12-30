//! Puts new code into a running game.
use super::{
    Scenes,
    stage::{Layer, Stage},
};
use crate::state::state;
use alloc::{boxed::Box, vec::Vec};

/// Gives every open scene its new functions and keeps its values. If the size of a scene changed or `fresh` is true, the same scenes open again with their defaults.
pub(super) fn adopt(new: &'static Scenes, fresh: bool) {
    let stage = &mut state().stage;
    stage.trouble = None;
    stage.changes.clear();
    core::mem::forget(stage.fade.take());

    let open = core::mem::take(&mut stage.layers);
    let same_shape = |layer: &Layer| new.find(layer.name).is_some_and(|entry| entry.size == layer.size);
    if !fresh && !open.is_empty() && open.iter().all(same_shape) {
        keep_values(stage, new, open);
    } else {
        start_again(stage, new, open);
    }
}

fn keep_values(stage: &mut Stage, new: &'static Scenes, open: Vec<Layer>) {
    for old in open {
        let Some(entry) = new.find(old.name) else { continue };
        // SAFETY: the pointer comes from the box of a scene with the same name and size. tool/live.py asks for a fresh start when a type of the game changed.
        let scene = unsafe { (entry.adopt)(Box::into_raw(old.scene) as *mut ()) };
        let same = Layer {
            scene,
            name: entry.name,
            size: entry.size,
            menu: old.menu,
            ui: Default::default(),
            entered: old.entered,
        };
        stage.layers.push(same);
    }
}

/// Opens the first scene, as after switching the console on.
pub(super) fn begin_again(scenes: &'static Scenes) {
    let old = core::mem::take(&mut state().stage.layers);
    drop(old);
    adopt(scenes, true);
}

fn start_again(stage: &mut Stage, new: &'static Scenes, open: Vec<Layer>) {
    stage.bright = 0;
    let entries: Vec<_> = open.iter().filter_map(|old| new.find(old.name)).collect();
    // Two games at once may not fit in the memory. A patch goes behind the older ones, so the old code is still there to drop them.
    drop(open);
    stage.layers.extend(entries.into_iter().map(Layer::start));
    if stage.layers.is_empty() {
        stage.layers.push(Layer::start(&new.entries[0]));
    }
}
