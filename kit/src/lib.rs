//! The kit: everything a game can use. A game starts with `use kit::prelude::*;`.
#![cfg_attr(target_os = "none", no_std)]
extern crate alloc;
#[cfg(test)]
extern crate self as kit;

pub mod cards;
mod colour;
pub mod draw;
pub mod files;
pub mod grid;
pub mod input;
mod list;
pub mod math;
pub mod menu;
pub mod mesh;
pub mod model;
pub mod net;
pub mod picture;
pub mod random;
pub mod save;
pub mod scene;
pub mod sound;
pub mod sparks;
mod state;
pub mod stream;
pub mod sys;
#[cfg(not(target_os = "none"))]
pub mod testing;
pub mod text;

/// Brings in the names of everything in the `assets` folder.
#[macro_export]
macro_rules! assets {
    () => {
        include!(concat!(env!("OUT_DIR"), "/assets.rs"));
    };
}

pub mod prelude {
    pub use crate::colour::*;
    pub use crate::draw::{Drawable, Image, Sprite, background, dim, draw, line, rectangle, scroll};
    pub use crate::files::{NoFile, Reading, read_file, read_folder, write_file};
    pub use crate::grid::{Grid, Touch};
    pub use crate::input::{
        Button, Button::*, c_stick, connected, held, menu_x, menu_y, pressed, rumble, stick, trigger_left,
        trigger_right,
    };
    pub use crate::list::List;
    pub use crate::math::*;
    pub use crate::menu::Menu;
    pub use crate::mesh::{Mesh, Solid};
    pub use crate::model::{Camera, Model, camera, on_screen};
    pub use crate::picture::Picture;
    pub use crate::random::{chance, random, random_seed};
    pub use crate::save::{load, save};
    pub use crate::scene::{Scene, close, every, fade_to, go, open, time};
    pub use crate::sound::{Sound, music, music_volume, play, sound_volume, stop_music};
    pub use crate::sparks::Sparks;
    pub use crate::text::{BIG, Font, SMALL, ink};
    pub use crate::{assets, center, log, right, scenes, text, title};
    pub use alloc::{
        borrow::ToOwned,
        boxed::Box,
        collections::{BTreeMap, VecDeque},
        format,
        string::{String, ToString},
        vec,
        vec::Vec,
    };
}
