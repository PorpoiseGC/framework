//! Sound made while the game runs: music from a file, an emulator, an instrument.
use crate::sys;

const AT_ONCE: usize = 256;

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
    pub fn free_samples(&self) -> usize {
        sys::stream_free_samples()
    }
    /// Signed samples, the same for both sides. Says how many it took.
    pub fn push(&mut self, samples: &[i16]) -> usize {
        let samples = &samples[..samples.len().min(self.free_samples())];
        for some in samples.chunks(AT_ONCE) {
            let mut pairs = [[0; 2]; AT_ONCE];
            pairs.iter_mut().zip(some).for_each(|(pair, sample)| *pair = [*sample; 2]);
            sys::stream_push(&pairs[..some.len()]);
        }
        samples.len()
    }
    /// The same, with left and right in pairs.
    pub fn push_stereo(&mut self, pairs: &[[i16; 2]]) -> usize {
        let pairs = &pairs[..pairs.len().min(self.free_samples())];
        sys::stream_push(pairs);
        pairs.len()
    }
    /// Nothing comes after this: plays what is left to its last sample.
    pub fn finish(&mut self) {
        sys::stream_finish();
    }
    /// How many samples were heard since the start or since `clear`. Divided by `rate` that is the time in seconds.
    pub fn samples_played(&self) -> u32 {
        sys::stream_samples_played()
    }
    /// Whether all that was pushed has been heard.
    pub fn is_finished(&self) -> bool {
        sys::stream_waiting() <= 1
    }
    /// How many samples a second has.
    pub fn rate(&self) -> u32 {
        self.rate
    }
    /// Holds the sound where it is, or goes on.
    pub fn pause(&mut self, paused: bool) {
        sys::stream_pause(paused);
    }
    /// 0 to 1.
    pub fn volume(&mut self, volume: f32) {
        sys::stream_volume((volume.clamp(0.0, 1.0) * super::FULL) as i32);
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
