//! Sounds and music.
pub mod stream;

use crate::{state::kit, sys};

const MUSIC: i32 = 0; // which voice of the sound chip plays it
const SOUNDS: core::ops::Range<i32> = 1..15; // voice 15 belongs to `Stream`
const LOUD: f32 = 200.0; // of 255, so many sounds together do not crackle

/// A sound from the `assets` folder.
#[derive(Clone, Copy, Debug)]
pub struct Sound {
    pub samples: &'static [u8],
    pub rate: u32,
    pub name: &'static str,
}

pub struct Voices {
    pub sound: f32,
    pub music: f32,
    playing: Option<&'static str>,
}

impl Default for Voices {
    fn default() -> Voices {
        Voices { sound: 1.0, music: 0.6, playing: None }
    }
}

/// Plays a sound once. Up to fourteen at a time; one more is left out.
pub fn play(sound: Sound) {
    play_with(sound, 1.0, 1.0)
}

/// The same, quieter or louder, and higher or lower: 2.0 is twice as high.
pub fn play_with(sound: Sound, volume: f32, pitch: f32) {
    let volume = (kit().voices.sound * volume * LOUD) as i32;
    #[cfg(not(target_os = "none"))]
    sys::note_sound(sound.name, volume);
    if volume <= 0 {
        return;
    }
    if let Some(voice) = { SOUNDS }.find(|&voice| !sys::busy(voice)) {
        sys::play(voice, sound.samples, (sound.rate as f32 * pitch) as i32, volume, false);
    }
}

/// Plays from the start again each time it ends. The same music goes on undisturbed.
pub fn music(sound: Sound) {
    let voices = &mut kit().voices;
    if voices.playing == Some(sound.name) {
        return;
    }
    voices.playing = Some(sound.name);
    sys::play(MUSIC, sound.samples, sound.rate as i32, (voices.music * LOUD) as i32, true);
}

pub fn stop_music() {
    kit().voices.playing = None;
    sys::silence(MUSIC);
}

/// How loud everything is from now on, 0 to 1.
pub fn sound_volume(volume: f32) {
    kit().voices.sound = volume;
}

pub fn music_volume(volume: f32) {
    kit().voices.music = volume;
    sys::volume(MUSIC, (volume * LOUD) as i32);
}

/// Everything falls silent, because the samples may be about to go away.
pub(crate) fn hush() {
    SOUNDS.for_each(sys::silence);
    stop_music();
}
