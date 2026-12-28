//! Sounds that go on until you stop them, and change meanwhile: an engine, the wind, music in layers.
use super::{Sound, Start, both};
use crate::{state::kit, sys};

/// Plays a sound over and over, for as long as you keep it.
///
/// ```ignore
/// let engine = Voice::start(ENGINE, 0.2);
/// engine.volume(speed / FASTEST);
/// ```
pub struct Voice {
    /// `None` when all voices were taken. It is silent then.
    number: Option<i32>,
}

impl Voice {
    /// `volume`: 0 is silent, and 1 as loud as in the file.
    pub fn start(sound: Sound, volume: f32) -> Voice {
        let [voice] = Voice::start_together([sound], volume);
        voice
    }

    /// They stay exactly in step, so layers of the same music can come and go.
    pub fn start_together<const N: usize>(sounds: [Sound; N], volume: f32) -> [Voice; N] {
        #[cfg(not(target_os = "none"))]
        sounds.iter().for_each(|sound| sys::note_sound(sound.name, volume));
        let voices = sounds.map(|_| Voice::take());
        // With too few voices all of them stay silent: half of the layers would sound wrong.
        if voices.iter().all(|voice| voice.number.is_some()) {
            let start = |i: usize| Start::new(voices[i].number.unwrap_or(0), sounds[i], volume).repeats();
            sys::play(core::array::from_fn::<_, N, _>(start));
        }
        voices
    }

    fn take() -> Voice {
        let voices = &mut kit().voices;
        let number = voices.free();
        voices.held |= number.map_or(0, |number| 1 << number);
        Voice { number }
    }

    /// How loud it is from now on.
    pub fn volume(&self, volume: f32) {
        self.sides(volume, volume);
    }

    /// How loud it is on the left and on the right.
    pub fn sides(&self, left: f32, right: f32) {
        if let Some(number) = self.number {
            sys::volume(number, (both(left).0, both(right).1));
        }
    }
}

impl Drop for Voice {
    fn drop(&mut self) {
        if let Some(number) = self.number {
            sys::silence(number);
            kit().voices.held &= !(1 << number);
        }
    }
}
