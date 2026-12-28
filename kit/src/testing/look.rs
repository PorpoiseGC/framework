//! What a test can see, hear and find.
use crate::{
    image::Image,
    scene::Scene,
    sound::Sound,
    state::kit,
    sys::{Texture, console},
};
use std::{
    fmt::Display,
    format,
    string::{String, ToString},
    vec::Vec,
};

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
    let playing = kit().voices.playing;
    assert!(playing == Some(tune.name), "\nThe music is {playing:?} and not \"{}\"\n", tune.name);
}

/// Every sample that ever went into a stream.
pub fn streamed() -> Vec<i16> {
    console(|c| c.stream.clone())
}

/// The name of the scene on top.
pub fn scene() -> &'static str {
    kit().stage.name()
}

/// The scene on top, to look inside: `the::<Play>().lives`.
#[track_caller]
pub fn the<S: Scene>() -> &'static S {
    let top = kit().stage.top().expect("no scene is open");
    (top as &dyn std::any::Any).downcast_ref::<S>().unwrap_or_else(|| {
        panic!("\nThe scene on top is {}, not {}\n", scene(), std::any::type_name::<S>().rsplit("::").next().unwrap())
    })
}
