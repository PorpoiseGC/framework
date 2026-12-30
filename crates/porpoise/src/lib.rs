//! Make games and tools for the GameCube.
//!
//! Start each game with `use porpoise::prelude::*;`. The guide is at <https://gamecube.guide/porpoise/docs/>.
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
pub mod performance;
pub mod prelude;
pub mod random;
pub mod scene;
pub mod sound;
mod state;
mod storage;
pub mod sys;
pub mod task;
#[cfg(watched)]
pub mod testing;
pub mod view;

pub(crate) use graphics::queue;
pub use graphics::{
    antialias, billboard, camera, canvas, color, gx, image, mesh, model, morph, particles, shapes, text,
};
pub use sound::stream;
pub use storage::{cards, files, programs, save};

/// Makes a constant for each file in the folder `assets`: `ship.png` becomes `SHIP`.
///
/// Write it once, at the top of `lib.rs`. The `build.rs` of the game must call `porpoise_build::assets()`.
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
