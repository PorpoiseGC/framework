//! The tracks of the simulated console. They play at the speed of real ones.
use super::console;
use std::vec::Vec;

const PACKS: usize = 8192; // as in engine/engine.h
const PACK_BYTES: usize = 16;
const PACKS_PER_UPDATE: f32 = 1.0 / 14.0 / 60.0; // for each sample a second

#[derive(Default)]
pub struct Track {
    rate: u32,
    pub pushed: Vec<u8>,
    heard: f32, // packs
    is_ending: bool,
}

impl Track {
    /// Plays the track for one update.
    pub fn go_on(&mut self) {
        self.heard = (self.heard + self.rate as f32 * PACKS_PER_UPDATE).min(self.packs() as f32);
    }
    fn packs(&self) -> usize {
        self.pushed.len() / PACK_BYTES
    }
    fn waiting(&self) -> usize {
        self.packs() - self.heard as usize
    }
}

fn with<R>(number: i32, what: impl FnOnce(&mut Track) -> R) -> R {
    console(|c| what(c.tracks[number as usize - 1].as_mut().expect("this track is open")))
}

pub fn track_open(_: &[[i16; 16]; 2], rate: u32) -> Option<i32> {
    console(|c| {
        let free = c.tracks.iter().position(Option::is_none)?;
        c.tracks[free] = Some(Track { rate, ..Track::default() });
        Some(free as i32 + 1)
    })
}
pub fn track_close(number: i32) {
    console(|c| c.tracks[number as usize - 1] = None);
}
pub fn track_free_packs(number: i32) -> usize {
    PACKS - 1 - track_waiting(number)
}
pub fn track_push(number: i32, packs: &[u8]) {
    assert!(packs.len() / PACK_BYTES <= track_free_packs(number), "the track has no room for this");
    with(number, |track| track.pushed.extend(packs));
}
pub fn track_finish(number: i32) {
    with(number, |track| track.is_ending = true);
}
pub fn track_waiting(number: i32) -> usize {
    with(number, |track| track.waiting())
}
pub fn track_has_ended(number: i32) -> bool {
    with(number, |track| track.is_ending && track.waiting() == 0)
}
pub fn track_gaps(_: i32) -> u32 {
    0
}
