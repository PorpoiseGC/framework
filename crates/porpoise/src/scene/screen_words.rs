//! Sends the text on the screen to a script on the Mac, so that the script can wait for it. A script turns this on with the setting `see`.
use crate::{state::state, sys};
use alloc::{format, string::String};

/// The text of a frame, with one line for each piece. One `String` keeps its memory, so nothing is allocated while a game is measured.
#[derive(Default)]
pub struct ScreenWords {
    wanted: bool,
    now: String,
    before: String,
}

pub(super) fn begin() {
    state().screen_words.wanted = !sys::argument("see").is_empty();
}

#[cfg(not(watched))] // tests use sys/watched.rs
pub(crate) fn note(words: core::fmt::Arguments) {
    use core::fmt::Write;

    let screen = &mut state().screen_words;
    if screen.wanted {
        let _ = writeln!(screen.now, "{words}");
    }
}

/// Sends the text of this frame if it changed. Call it once for each frame. `tool/game_session.py` reads it.
pub(super) fn tell() {
    let screen = &mut state().screen_words;
    if screen.wanted && screen.now != screen.before {
        sys::say(&format!("@see scene {}", state().stage.name()));
        screen.now.lines().for_each(|words| sys::say(&format!("@see words {words}")));
        sys::say("@see end");
        core::mem::swap(&mut screen.now, &mut screen.before);
    }
    screen.now.clear();
}
