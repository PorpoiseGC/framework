//! Tells the scripts on the Mac which words are on the screen, so that they can wait for some. Only when a script asked for it at the start.
use crate::{state::state, sys};
use alloc::{format, string::String};

/// The words of a picture in one text, a line for each. So nothing asks for memory while a game is measured.
#[derive(Default)]
pub struct ScreenWords {
    wanted: bool,
    now: String,
    before: String,
}

pub(super) fn begin() {
    state().screen_words.wanted = !sys::argument("see").is_empty();
}

#[cfg(not(watched))] // tests have a list of their own
pub(crate) fn note(words: core::fmt::Arguments) {
    use core::fmt::Write;

    let screen = &mut state().screen_words;
    if screen.wanted {
        let _ = writeln!(screen.now, "{words}");
    }
}

/// Once for each picture. The same words are not sent again. `tool/game_session.py` listens.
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
