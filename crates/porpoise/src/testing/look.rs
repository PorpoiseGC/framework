//! Checks of the screen, the sound and the open scene.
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

/// Returns all text on the screen, with one line for each piece.
pub fn screen() -> String {
    let words = console(|c| c.words.clone());
    if words.is_empty() {
        "  (no text)".into()
    } else {
        words.iter().map(|w| format!("  {w}")).collect::<Vec<_>>().join("\n")
    }
}
fn is_on_screen(words: &str) -> bool {
    console(|c| c.words.iter().any(|line| line.contains(words)))
}

/// Fails the test if no text on the screen contains `words`.
///
/// It checks that the text was drawn. It does not notice when the text is hidden, outside the screen or in the color of the background.
#[track_caller]
pub fn see(words: impl Display) {
    let words = words.to_string();
    if !is_on_screen(&words) {
        panic!("\n\"{words}\" is not on the screen. This is:\n{}\n", screen());
    }
}
/// Fails the test if a text on the screen contains `words`.
///
/// First check with [`see`] that the text can appear. Otherwise a spelling mistake passes too.
#[track_caller]
pub fn dont_see(words: impl Display) {
    let words = words.to_string();
    if is_on_screen(&words) {
        panic!("\n\"{words}\" is on the screen, and should not be:\n{}\n", screen());
    }
}

/// Returns how many times an image was drawn in this frame: `count(HEART)`.
pub fn count(image: Image) -> usize {
    let texture = image.texture as *const Texture as usize;
    console(|c| c.pictures.iter().filter(|(t, part, _)| *t == texture && *part == image.part).count())
}

/// Fails the test if a sound was not played since `start`, or only with volume 0.
#[track_caller]
pub fn hear(sound: Sound) {
    let played = console(|c| c.sounds.clone());
    if !played.iter().any(|(name, volume)| *name == sound.name && *volume > 0.0) {
        let names: Vec<_> = played.iter().map(|(name, _)| name).collect();
        panic!("\nThe sound \"{}\" was not played. These were: {names:?}\n", sound.name);
    }
}

/// Returns how many times a sound was played since `start`, also with volume 0.
pub fn times_heard(sound: Sound) -> usize {
    console(|c| c.sounds.iter().filter(|(name, _)| *name == sound.name).count())
}

/// Fails the test if this music is not playing.
#[track_caller]
pub fn hear_music(tune: Sound) {
    let playing = state().voices.playing;
    let now = playing.map_or("nothing", |playing| playing.name);
    assert!(now == tune.name, "\nExpected the music \"{}\". Playing: {now}\n", tune.name);
}

/// Returns every sample that the program pushed into a stream, only the left side. Does not work in Dolphin.
#[track_caller]
pub fn streamed() -> Vec<i16> {
    super::only_on_the_mac("streamed");
    console(|c| c.stream.clone())
}

/// Returns the name of the scene on top, such as `"Play"`.
pub fn scene_name() -> &'static str {
    state().stage.name()
}

/// Returns the scene on top, to read its fields: `current_scene::<Play>().lives`.
///
/// # Panics
/// Panics if the scene on top has another type.
#[track_caller]
pub fn current_scene<S: Scene>() -> &'static S {
    let top = state().stage.top().expect("no scene is open. Call `start` first");
    // Not `unwrap_or_else`: with a closure, the message names this file and not the test.
    match (top as &dyn core::any::Any).downcast_ref() {
        Some(scene) => scene,
        None => wrong_scene::<S>(),
    }
}

/// Returns the scene on top, to change its fields: `current_scene_mut::<Play>().lives = 1`.
///
/// # Panics
/// Panics if the scene on top has another type.
#[track_caller]
pub fn current_scene_mut<S: Scene>() -> &'static mut S {
    let top = state().stage.top_mut().expect("no scene is open. Call `start` first");
    // Not `unwrap_or_else`: with a closure, the message names this file and not the test.
    match (top as &mut dyn core::any::Any).downcast_mut() {
        Some(scene) => scene,
        None => wrong_scene::<S>(),
    }
}

#[track_caller]
fn wrong_scene<S>() -> ! {
    panic!("\nThe scene on top is {}, not {}\n", scene_name(), core::any::type_name::<S>().rsplit("::").next().unwrap())
}
