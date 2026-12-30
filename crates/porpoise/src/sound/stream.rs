//! Play samples that the game calculates or reads from a file.
use crate::sys;

const AT_ONCE: usize = 256; // samples

/// Plays the samples that you push into it, one after the other.
///
/// It holds 8192 samples for each speaker. The sound starts when 1024 samples wait. If the stream runs empty, the sound pauses until 1024 samples wait again. Only one stream can be open. Dropping it stops the sound.
///
/// # Examples
/// ```ignore
/// use porpoise::stream::Stream;
///
/// let mut stream = Stream::open(32_000);
/// let samples = vec![0; stream.free_samples()];
/// stream.push(&samples);
/// ```
pub struct Stream {
    rate: u32,
    volume: f32,
}

impl Stream {
    /// Opens a stream with the volume 1.0. `rate` is the number of samples per second, such as 32000.
    pub fn open(rate: u32) -> Stream {
        let mut stream = Stream { rate, volume: 1.0 };
        stream.clear();
        stream
    }
    /// Returns how many samples fit into the stream now, counted for one speaker.
    ///
    /// Push that many in each update, so that the stream does not run empty.
    pub fn free_samples(&self) -> usize {
        sys::stream_free_samples()
    }
    /// Adds samples that both speakers play. Returns how many of them fit.
    ///
    /// A sample goes from -32768 to 32767, and 0 is silence. Samples that do not fit are left out.
    pub fn push(&mut self, samples: &[i16]) -> usize {
        let samples = &samples[..samples.len().min(self.free_samples())];
        for some in samples.chunks(AT_ONCE) {
            let mut pairs = [[0; 2]; AT_ONCE];
            pairs.iter_mut().zip(some).for_each(|(pair, sample)| *pair = [*sample; 2]);
            sys::stream_push(&pairs[..some.len()]);
        }
        samples.len()
    }
    /// Adds pairs of a left and a right sample. Returns how many pairs fit.
    ///
    /// A sample goes from -32768 to 32767. Pairs that do not fit are left out.
    pub fn push_stereo(&mut self, pairs: &[[i16; 2]]) -> usize {
        let pairs = &pairs[..pairs.len().min(self.free_samples())];
        sys::stream_push(pairs);
        pairs.len()
    }
    /// Plays the samples that are left, to the last one. Call it when no more samples come.
    ///
    /// Without this call, a rest of fewer than 1024 samples may not be played.
    pub fn finish(&mut self) {
        sys::stream_finish();
    }
    /// Returns how many samples were played since the start or since [`Stream::clear`].
    ///
    /// Divide it by [`Stream::rate`] for the time in seconds.
    pub fn samples_played(&self) -> u32 {
        sys::stream_samples_played()
    }
    /// Returns `true` when every sample was played. Also `true` when nothing was pushed yet.
    pub fn is_finished(&self) -> bool {
        sys::stream_waiting() <= 1
    }
    /// Returns the number of samples per second, as given to [`Stream::open`].
    pub fn rate(&self) -> u32 {
        self.rate
    }
    /// Pauses the sound with `true`, and continues it with `false`.
    pub fn pause(&mut self, paused: bool) {
        sys::stream_pause(paused);
    }
    /// Sets the volume, from 0.0 (silent) to 1.0. Values outside are moved to the nearest end.
    pub fn volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        sys::stream_volume((self.volume * super::FULL) as i32);
    }
    /// Drops the samples that were not played yet, for example after a jump in a song.
    ///
    /// The stream then runs, also if it was paused or finished, and [`Stream::samples_played`] starts at 0. The volume stays.
    pub fn clear(&mut self) {
        sys::stream_open(self.rate);
        self.volume(self.volume);
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        sys::stream_close();
    }
}
