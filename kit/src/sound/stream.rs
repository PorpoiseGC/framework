//! Sound made while the game runs: music from a file, an emulator, an instrument.

use crate::sys;

/// Plays what is pushed into it, one after the other. Only one can be open.
pub struct Stream {
    rate: u32,
}

impl Stream {
    /// `rate` is how many samples a second has, such as 32000.
    pub fn open(rate: u32) -> Stream {
        sys::stream_open(rate);
        Stream { rate }
    }
    /// How many samples fit now. Push that many in each update, and it never runs dry.
    pub fn room(&self) -> usize {
        sys::stream_room()
    }
    /// Signed samples for one channel. Says how many it took.
    pub fn push(&mut self, samples: &[i16]) -> usize {
        sys::stream_push(samples)
    }
    pub fn rate(&self) -> u32 {
        self.rate
    }
    pub fn pause(&mut self, paused: bool) {
        sys::stream_pause(paused);
    }
    /// 0 to 1.
    pub fn volume(&mut self, volume: f32) {
        sys::stream_volume((volume.clamp(0.0, 1.0) * 255.0) as i32);
    }
    /// Drops what was not heard yet, for example after a jump.
    pub fn clear(&mut self) {
        sys::stream_open(self.rate);
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        sys::stream_close();
    }
}
