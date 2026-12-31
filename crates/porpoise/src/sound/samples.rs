//! Sounds that the game calculates once and keeps in sound memory.
use super::Sound;
use crate::sys;
use alloc::boxed::Box;

const AT_ONCE: usize = 1024; // samples in one copy

/// The samples of a sound that your code calculated.
///
/// [`Samples::sound`] returns a [`Sound`] that you play like one from `assets`.
///
/// The samples are in sound memory, 16 MB that are separate from main memory. Keep the `Samples` in a field. When you drop it, every sound that uses the samples stops.
///
/// # Examples
/// ```ignore
/// use porpoise::sound::Samples;
///
/// let wave: Vec<i16> = (0..4800).map(|i| (sin(i as f32 * 0.1) * 8000.0) as i16).collect();
/// let beep = Samples::new(&wave, 48_000).expect("sound memory has room");
/// play(beep.sound());
/// ```
#[derive(Debug)]
pub struct Samples(Sound);

impl Samples {
    /// Copies samples into sound memory. Returns `None` when there is no room.
    ///
    /// A sample goes from -32768 to 32767. `rate` is the number of samples per second.
    pub fn new(samples: &[i16], rate: u32) -> Option<Samples> {
        let place = sys::sound_memory_take(core::mem::size_of_val(samples))?;
        let mut piece = Box::new(sys::Aligned([0; AT_ONCE]));
        for (i, some) in samples.chunks(AT_ONCE).enumerate() {
            piece.0[..some.len()].copy_from_slice(some);
            piece.0[some.len()..].fill(0);
            let bytes = core::mem::size_of_val(some).next_multiple_of(32);
            sys::sound_memory_write(place + (i * AT_ONCE * 2) as u32, &piece, bytes);
        }
        Some(Samples(Sound { channels: &[], length: samples.len() as u32, rate, loop_start: None, name: "", place }))
    }
    /// Returns the sound, for `play`, `play_as` or a `LoopingSound`.
    pub fn sound(&self) -> Sound {
        self.0
    }
}

impl Drop for Samples {
    fn drop(&mut self) {
        sys::sound_memory_give(self.0.place);
    }
}
