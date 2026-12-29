//! Porpoise: everything a game can use. A game starts with `use porpoise::prelude::*;`.
#![cfg_attr(target_os = "none", no_std)]
extern crate alloc;
#[cfg(any(test, feature = "in_dolphin"))]
extern crate self as porpoise;

mod graphics;
pub mod grid;
pub mod input;
pub mod list;
pub mod math;
pub mod menu;
pub mod net;
pub mod prelude;
pub mod random;
pub mod scene;
pub mod sound;
mod state;
mod storage;
pub mod sys;
#[cfg(watched)]
pub mod testing;
pub mod view;

pub(crate) use graphics::queue;
pub use graphics::{antialias, billboard, camera, canvas, color, image, mesh, model, morph, particles, shapes, text};
pub use sound::stream;
pub use storage::{cards, files, programs, save};

/// Brings in the names of everything in the `assets` folder.
#[macro_export]
macro_rules! assets {
    () => {
        #[allow(clippy::all)]
        mod made {
            include!(concat!(env!("OUT_DIR"), "/assets.rs"));
        }
        pub use made::*;
    };
}
