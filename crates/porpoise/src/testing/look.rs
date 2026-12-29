//! What a test can see, hear and find.
use crate::{
    image::Image,
    scene::Scene,
    sound::Sound,
    state::state,
    sys::{Texture, console},
};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt::Display;

/// All words on the screen, one line each.
pub fn screen() -> String {
    let words = console(|c| c.words.clone());
    if words.is_empty() {
        "  (no words)".into()
    } else {
        words.iter().map(|w| format!("  {w}")).collect::<Vec<_>>().join("\n")
    }
}
fn is_on_screen(words: &str) -> bool {
    console(|c| c.words.iter().any(|line| line.contains(words)))
}

/// These words are on the screen.
#[track_caller]
pub fn see(words: impl Display) {
    let words = words.to_string();
    if !is_on_screen(&words) {
        panic!("\n\"{words}\" is not on the screen. This is:\n{}\n", screen());
    }
}
/// These words are not on the screen.
#[track_caller]
pub fn dont_see(words: impl Display) {
    let words = words.to_string();
    if is_on_screen(&words) {
        panic!("\n\"{words}\" is on the screen, and should not be:\n{}\n", screen());
    }
}

/// How many of this picture are on the screen.
pub fn count(image: Image) -> usize {
    let texture = image.texture as *const Texture as usize;
    console(|c| c.pictures.iter().filter(|(t, part, _)| *t == texture && *part == image.part).count())
}

/// This sound was played.
#[track_caller]
pub fn hear(sound: Sound) {
    let played = console(|c| c.sounds.clone());
    if !played.iter().any(|(name, volume)| *name == sound.name && *volume > 0.0) {
        let names: Vec<_> = played.iter().map(|(name, _)| name).collect();
        panic!("\nThe sound \"{}\" was not played. These were: {names:?}\n", sound.name);
    }
}

/// How often a sound was played, loud or not.
pub fn times_heard(sound: Sound) -> usize {
    console(|c| c.sounds.iter().filter(|(name, _)| *name == sound.name).count())
}

/// This tune is playing now.
#[track_caller]
pub fn hear_music(tune: Sound) {
    let playing = state().voices.playing;
    assert!(playing == Some(tune.name), "\nThe music is {playing:?} and not \"{}\"\n", tune.name);
}

/// Every sample that ever went into a stream.
#[track_caller]
pub fn streamed() -> Vec<i16> {
    super::only_on_the_mac("streamed");
    console(|c| c.stream.clone())
}

/// The name of the scene on top.
pub fn scene_name() -> &'static str {
    state().stage.name()
}

/// The scene on top, to look inside: `current_scene::<Play>().lives`.
#[track_caller]
pub fn current_scene<S: Scene>() -> &'static S {
    let top = state().stage.top().expect("no scene is open");
    (top as &dyn core::any::Any).downcast_ref().unwrap_or_else(|| wrong_scene::<S>())
}

/// The scene on top, to change something in the middle of a test: `current_scene_mut::<Play>().lives = 1`.
#[track_caller]
pub fn current_scene_mut<S: Scene>() -> &'static mut S {
    let top = state().stage.top_mut().expect("no scene is open");
    (top as &mut dyn core::any::Any).downcast_mut().unwrap_or_else(|| wrong_scene::<S>())
}

#[track_caller]
fn wrong_scene<S>() -> ! {
    panic!("\nThe scene on top is {}, not {}\n", scene_name(), core::any::type_name::<S>().rsplit("::").next().unwrap())
}
