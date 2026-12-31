//! Sounds that repeat, and that a game can change while they play.
use super::{Sound, Tone, begin, plain};
use crate::{state::state, sys};
use core::cell::Cell;

/// A sound that repeats until you drop it, and that you can change while it plays.
///
/// Keep it in a field of your scene, and it stops when the scene closes. Sounds that play once never replace a looping sound. If the sound chip has no time for all looping sounds, the quietest ones are silent. They go on from the same position when there is time.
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
    /// A layer of music. It must keep the time of the other layers, so it cannot start later.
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
        self.change(Tone::new().stereo_volume(left.min(1.0), right.min(1.0)));
    }

    /// Changes the [`Tone`] of the sound, such as its pitch, without a click. The new tone replaces every setting of the old one.
    ///
    /// # Examples
    /// ```ignore
    /// use porpoise::sound::Tone;
    ///
    /// let engine = LoopingSound::start(ENGINE, 0.5);
    /// engine.change(Tone::new().volume(0.5).pitch(1.5));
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
