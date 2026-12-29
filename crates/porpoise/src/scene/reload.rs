//! New code for a game that is running.
use super::{
    Scenes,
    stage::{Layer, Stage},
};
use crate::state::state;
use alloc::{boxed::Box, vec::Vec};

/// Every open scene keeps its values and gets its new functions. When the shape of a scene changed, its values cannot stay: then the same scenes open again, each from its start.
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
        // The size and the types were compared, so the old bytes are a scene of the new code too.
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

/// From the first scene, as after switching the console on.
pub(super) fn begin_again(scenes: &'static Scenes) {
    state().stage.layers.clear();
    adopt(scenes, true);
}

fn start_again(stage: &mut Stage, new: &'static Scenes, open: Vec<Layer>) {
    stage.bright = 0;
    for old in open {
        if let Some(entry) = new.find(old.name) {
            stage.layers.push(Layer::start(entry));
        }
        core::mem::forget(old.scene); // its clean-up belongs to code that may be gone
    }
    if stage.layers.is_empty() {
        stage.layers.push(Layer::start(&new.entries[0]));
    }
}
