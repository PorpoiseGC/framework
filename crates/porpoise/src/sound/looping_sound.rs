//! Sounds that repeat, and that a game can change while they play.
use super::{Sound, Start, both};
use crate::{state::state, sys};

/// A sound that repeats until you drop it, and whose volume you can change.
///
/// Keep it in a field of your scene. The sound stops when the scene closes. It uses one of the 15 sounds that can play at the same time. If none is free when it starts, it stays silent.
///
/// # Examples
/// ```ignore
/// let engine = LoopingSound::start(ENGINE, 0.2);
/// engine.volume(0.8);
/// ```
pub struct LoopingSound {
    /// The voice of the mixer, or `None` if all were in use.
    number: Option<i32>,
}

impl LoopingSound {
    /// Starts a sound that repeats.
    ///
    /// `volume` goes from 0.0 (silent) to 1.0 (as loud as the file), and values outside are moved to the nearest end. If the WAV file has a loop point, each repeat starts there.
    pub fn start(sound: Sound, volume: f32) -> LoopingSound {
        let [voice] = LoopingSound::start_together([sound], volume);
        voice
    }

    /// Starts several sounds at the same moment and keeps them in step, for music in layers.
    ///
    /// `volume` is the volume of each sound, from 0.0 to 1.0. The files should have the same length. If there are not enough free sounds for all of them, all stay silent.
    ///
    /// # Examples
    /// ```ignore
    /// let [calm, drums] = LoopingSound::start_together([TUNE, DRUMS], 1.0);
    /// drums.volume(0.0); // silent until the fight starts
    /// ```
    pub fn start_together<const N: usize>(sounds: [Sound; N], volume: f32) -> [LoopingSound; N] {
        #[cfg(watched)]
        sounds.iter().for_each(|sound| sys::note_sound(sound.name, volume));
        let voices = sounds.map(|_| LoopingSound::take());
        // With too few voices, all stay silent: music without some of its layers would sound wrong.
        if voices.iter().all(|voice| voice.number.is_some()) {
            let start = |i: usize| Start::new(voices[i].number.unwrap_or(0), sounds[i], volume).repeats();
            sys::play(core::array::from_fn::<_, N, _>(start));
        }
        voices
    }

    fn take() -> LoopingSound {
        let voices = &mut state().voices;
        let number = voices.free();
        voices.held |= number.map_or(0, |number| 1 << number);
        LoopingSound { number }
    }

    /// Sets the volume, from 0.0 (silent) to 1.0 (as loud as the file).
    ///
    /// Values outside are moved to the nearest end. The function `sound_volume` has no effect on a `LoopingSound`.
    pub fn volume(&self, volume: f32) {
        self.stereo_volume(volume, volume);
    }

    /// Sets the volume of the left and the right speaker, each from 0.0 to 1.0.
    pub fn stereo_volume(&self, left: f32, right: f32) {
        if let Some(number) = self.number {
            sys::volume(number, (both(left).0, both(right).1));
        }
    }
}

impl Drop for LoopingSound {
    fn drop(&mut self) {
        if let Some(number) = self.number {
            sys::silence(number);
            state().voices.held &= !(1 << number);
        }
    }
}
