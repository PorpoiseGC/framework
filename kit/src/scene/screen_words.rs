//! Tells the scripts on the Mac which words are on the screen, so that they can wait for some. Only when a script asked for it at the start.
use crate::{state::kit, sys};
use alloc::{format, string::String, vec::Vec};

#[derive(Default)]
pub struct ScreenWords {
    wanted: bool,
    now: Vec<String>,
    before: Vec<String>,
}

pub(super) fn begin() {
    kit().screen_words.wanted = !sys::argument("see").is_empty();
}

#[cfg(target_os = "none")] // tests have a list of their own
pub(crate) fn note(words: core::fmt::Arguments) {
    let screen = &mut kit().screen_words;
    if screen.wanted {
        screen.now.push(format!("{words}").replace('\n', " "));
    }
}

/// Once for each picture. The same words are not sent again. `tool/game_session.py` listens.
pub(super) fn tell() {
    let screen = &mut kit().screen_words;
    if screen.wanted && screen.now != screen.before {
        sys::say(&format!("@see scene {}", kit().stage.name()));
        screen.now.iter().for_each(|words| sys::say(&format!("@see words {words}")));
        sys::say("@see end");
        core::mem::swap(&mut screen.now, &mut screen.before);
    }
    screen.now.clear();
}
