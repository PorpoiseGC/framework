//! Sounds that the game makes while it runs. Their samples are in sound memory.
use crate::sys;
use alloc::boxed::Box;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

const AT_ONCE: usize = 1024; // samples in one copy
/// How often each of these voices was started. A voice is used again when its sound has ended, and must then not listen to the sound before.
static STARTS: [AtomicU32; 28] = [const { AtomicU32::new(0) }; 28];
const VOICES: core::ops::Range<i32> = 16..44; // the first 16 are for `play` and music, the last 4 for tracks

/// Samples that the game calculated. They are in sound memory, which has 16 MB of its own, so they take nothing from main memory.
///
/// Dropping it stops every sound that plays it.
///
/// # Examples
/// ```ignore
/// use porpoise::sound::{Recording, Tone, play_recording};
///
/// let samples: Vec<i16> = (0..3200).map(|i| (sin(i as f32 * 0.1) * 8000.0) as i16).collect();
/// let beep = Recording::new(&samples, 32_000, false).expect("there is room");
/// play_recording(&beep, Tone::default(), 0);
/// ```
#[derive(Debug)]
pub struct Recording {
    place: u32,
    length: u32,
    rate: u32,
    repeats: bool,
}

impl Recording {
    /// Copies samples into sound memory. Returns `None` when there is no room.
    ///
    /// `rate` is the number of samples per second. With `repeats`, the sound starts again at its end.
    pub fn new(samples: &[i16], rate: u32, repeats: bool) -> Option<Recording> {
        let place = sys::sound_memory_take(core::mem::size_of_val(samples))?;
        let recording = Recording { place, length: samples.len() as u32, rate, repeats };
        let mut piece = Box::new(sys::Aligned([0; AT_ONCE]));
        for (i, some) in samples.chunks(AT_ONCE).enumerate() {
            piece.0[..some.len()].copy_from_slice(some);
            piece.0[some.len()..].fill(0);
            let bytes = core::mem::size_of_val(some).next_multiple_of(32);
            sys::sound_memory_write(place + (i * AT_ONCE * 2) as u32, &piece, bytes);
        }
        Some(recording)
    }
}

impl Drop for Recording {
    fn drop(&mut self) {
        sys::sound_memory_give(self.place);
    }
}

/// How a recording sounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    /// The volume of the left speaker, from 0.0 to 2.0.
    pub left: f32,
    /// The volume of the right speaker, from 0.0 to 2.0.
    pub right: f32,
    /// A factor above 0: 2.0 is one octave higher.
    pub pitch: f32,
    /// The frequency in Hz above which the sound gets quieter, or 0.0 to leave it as it is.
    pub low_pass: f32,
    /// How loud it goes into the echo, from 0.0 to 2.0.
    pub echo: f32,
}

impl Default for Tone {
    fn default() -> Tone {
        Tone { left: 1.0, right: 1.0, pitch: 1.0, low_pass: 0.0, echo: 0.0 }
    }
}

fn free_voice() -> Option<i32> {
    VOICES.into_iter().find(|voice| !sys::busy(*voice))
}

fn starts(voice: i32) -> &'static AtomicU32 {
    &STARTS[(voice - VOICES.start) as usize]
}

fn start(recording: &Recording, tone: Tone, wait: u32) -> Option<i32> {
    let voice = free_voice()?;
    let Recording { place, length, rate, repeats } = *recording;
    sys::play_from_memory(sys::MemorySound { voice, place, length, repeats, wait }, tone, rate);
    starts(voice).store(starts(voice).load(Relaxed).wrapping_add(1), Relaxed);
    Some(voice)
}

/// Plays a recording after `wait` milliseconds. If 28 recordings play already, it does nothing.
///
/// A recording that repeats goes on until it is dropped. To change it while it plays, use [`HeldSound`].
pub fn play_recording(recording: &Recording, tone: Tone, wait: u32) {
    start(recording, tone, wait);
}

/// A recording that you can change while it plays, for example its pitch. It stops when you drop this.
///
/// # Examples
/// ```ignore
/// use porpoise::sound::{HeldSound, Recording, Tone};
///
/// let hum = Recording::new(&vec![4000; 100], 32_000, true).expect("there is room");
/// let mut engine = HeldSound::start(&hum, Tone::default());
/// engine.change(Tone { pitch: 1.5, ..Tone::default() });
/// ```
#[derive(Debug)]
pub struct HeldSound {
    voice: Option<i32>,
    /// The number of this start.
    start: u32,
    rate: u32,
}

impl HeldSound {
    /// Starts a recording. If no voice is free, it stays silent.
    pub fn start(recording: &Recording, tone: Tone) -> HeldSound {
        let voice = start(recording, tone, 0);
        HeldSound { voice, start: voice.map_or(0, |voice| starts(voice).load(Relaxed)), rate: recording.rate }
    }
    fn voice(&self) -> Option<i32> {
        self.voice.filter(|voice| starts(*voice).load(Relaxed) == self.start)
    }
    /// Changes how it sounds. It gets there without a click.
    pub fn change(&mut self, tone: Tone) {
        if let Some(voice) = self.voice() {
            sys::voice_change(voice, tone, self.rate);
        }
    }
}

impl Drop for HeldSound {
    fn drop(&mut self) {
        if let Some(voice) = self.voice() {
            sys::silence(voice);
        }
    }
}

/// Sets the volume of all sounds together, and their low-pass in Hz or 0.0. Music, a [`Track`](super::Track) and a [`Stream`](super::stream::Stream) do not change.
pub fn all_sounds(volume: f32, low_pass: f32) {
    sys::all_sounds((volume.clamp(0.0, 1.0) * super::FULL) as i32, low_pass as i32);
}

/// How the mixing goes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChipLoad {
    /// Whether the sound chip mixes. In Dolphin's fast sound mode the processor does.
    pub is_chip: bool,
    /// The longest time for a block since the last call, where 1.0 is all the time there is.
    pub most: f32,
    /// Blocks that came too late since the start.
    pub late: u32,
    /// Recordings that play.
    pub voices: u32,
    /// Bytes of sound memory that are free.
    pub memory_left: u32,
}

/// Returns how the mixing goes.
pub fn chip_load() -> ChipLoad {
    let (is_chip, most) = sys::chip_load();
    let voices = VOICES.into_iter().filter(|voice| sys::busy(*voice)).count() as u32;
    ChipLoad { is_chip, most, late: sys::sound_late(), voices, memory_left: sys::sound_memory_left() }
}
