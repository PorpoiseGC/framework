//! Sounds that repeat, and that a game can change while they play.
use super::{Sound, Tone, begin, plain};
use crate::{state::state, sys};
use core::cell::Cell;

/// A sound that repeats until you drop it, and that you can change while it plays.
///
/// Keep it in a field of your scene. The sound stops when the scene closes. It counts as one of the 28 sounds that play at the same time, and no other sound takes its place. If there is no room when it starts, it is silent, and starts when you change it and there is room again.
///
/// # Examples
/// ```ignore
/// let engine = LoopingSound::start(ENGINE, 0.2);
/// engine.volume(0.8);
/// ```
#[derive(Debug)]
pub struct LoopingSound {
    sound: Sound,
    /// The voice of the mixer, or `None` if there was no room.
    voice: Cell<Option<i32>>,
    /// One of several that must stay in step, so it cannot start later.
    is_layer: bool,
}

impl LoopingSound {
    /// Starts a sound that repeats.
    ///
    /// `volume` goes from 0.0 (silent) to 1.0 (as loud as the file), and values outside are moved to the nearest end. If the WAV file has a loop point, each repeat starts there.
    pub fn start(sound: Sound, volume: f32) -> LoopingSound {
        let [looping] = LoopingSound::start_together([sound], volume);
        looping
    }

    /// Starts several sounds at the same moment and keeps them in step, for music in layers.
    ///
    /// `volume` is the volume of each sound, from 0.0 to 1.0. The files should have the same length. If there is no room for all of them, all stay silent.
    ///
    /// # Examples
    /// ```ignore
    /// let [calm, drums] = LoopingSound::start_together([TUNE, DRUMS], 1.0);
    /// drums.volume(0.0); // silent until the fight starts
    /// ```
    pub fn start_together<const N: usize>(sounds: [Sound; N], volume: f32) -> [LoopingSound; N] {
        #[cfg(watched)]
        sounds.iter().for_each(|sound| sys::note_sound(sound.name, volume));
        let voices = begin(sounds, plain(volume), true);
        let mut next = voices.into_iter().flatten();
        sounds.map(|sound| LoopingSound { sound, voice: Cell::new(next.next()), is_layer: N > 1 })
    }

    /// Sets the volume, from 0.0 (silent) to 1.0 (as loud as the file).
    ///
    /// Values outside are moved to the nearest end. The function `sound_volume` has no effect on a `LoopingSound`.
    pub fn volume(&self, volume: f32) {
        self.change(plain(volume));
    }

    /// Sets the volume of the left and the right speaker, each from 0.0 to 1.0.
    pub fn stereo_volume(&self, left: f32, right: f32) {
        self.change(Tone { left: left.clamp(0.0, 1.0), right: right.clamp(0.0, 1.0), ..Tone::default() });
    }

    /// Changes everything about how it is heard, such as its pitch. It gets there without a click.
    ///
    /// # Examples
    /// ```ignore
    /// use porpoise::sound::Tone;
    ///
    /// let engine = LoopingSound::start(ENGINE, 0.5);
    /// engine.change(Tone { pitch: 1.5, ..Tone::default() });
    /// ```
    pub fn change(&self, tone: Tone) {
        match self.voice.get() {
            Some(voice) => super::change(voice, self.sound, tone),
            None if self.is_layer => {}
            None => self.voice.set(begin([self.sound], tone, true).map(|[voice]| voice)),
        }
    }
}

impl Drop for LoopingSound {
    fn drop(&mut self) {
        if let Some(voice) = self.voice.get() {
            sys::silence(voice);
            state().voices.release(voice);
        }
    }
}
