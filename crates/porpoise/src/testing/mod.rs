//! Tests that read like the game. A test starts a scene, presses buttons, and looks at the screen.
//!
//! ```ignore
//! it!("pauses", { start(Play::default()); press(START); see("Paused"); });
//! ```

mod expect;
mod hands;
#[cfg(target_os = "none")]
mod in_dolphin;
mod look;
#[cfg(not(target_os = "none"))]
mod on_the_mac;
#[cfg(test)]
mod tests;
mod world;

pub use crate::save::CardStatus;
pub use expect::{Expect, expect};
pub use hands::*;
#[cfg(target_os = "none")]
pub use in_dolphin::*;
pub use look::*;
#[cfg(not(target_os = "none"))]
pub use on_the_mac::*;
pub use porpoise_macros::it;
pub use world::*;
