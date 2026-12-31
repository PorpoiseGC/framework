//! Read long music from a file while it plays.
use crate::files::{FileError, Pending, read_part};
use alloc::{
    collections::VecDeque,
    string::{String, ToString},
};

pub(super) const HEAD_BYTES: u32 = 96;
const NAME: u32 = 0x4D55_5331; // "MUS1", the first four bytes of a song
const FRAME: usize = 14; // pairs of samples that are packed together
pub(super) const FRAME_BYTES: usize = 16; // 8 for each side
const PART_BYTES: u32 = 32 * 1024; // 0.9 seconds
const AHEAD_BYTES: usize = 128 * 1024; // 3.6 seconds at 32,000 samples a second, for a card that takes long to answer
const ONE: u32 = 11; // the predictors are whole numbers, and 1 << 11 is 1.0

/// Music that is read from the SD card or the disc while it plays, with its left and right side. Many songs can be open, so a game can cross from one to another. Each needs 130 KB.
///
/// A song gives samples, and you decide what happens to them. Push them into a [`Stream`](super::stream::Stream), alone or added to those of other songs. Make the file with `porpoise_build::write_song`.
///
/// # Examples
/// ```ignore
/// use porpoise::{sound::Song, stream::Stream};
///
/// let mut stream = Stream::open(32_000); // in enter
/// let mut song = Song::open("music/road.song");
/// let mut pairs = vec![[0; 2]; stream.free_samples()]; // in every update
/// let count = song.read(&mut pairs);
/// stream.push_stereo(&pairs[..count]);
/// ```
pub struct Song {
    path: String,
    reading: Pending,
    head: Option<Head>,
    /// What is read and not unpacked yet.
    waiting: VecDeque<u8>,
    /// The next byte to read, after the head.
    from: u32,
    sides: [Side; 2],
    pairs: [[i16; 2]; FRAME],
    /// The next pair to give.
    at: usize,
    error: Option<FileError>,
}

pub(super) struct Head {
    pub bytes: u32,
    pub repeats: bool,
    pub guesses: [[i16; 16]; 2],
}

#[derive(Clone, Copy, Default)]
struct Side {
    before: [i32; 2], // the newest first
}

impl Song {
    /// Opens a song and starts to read it. `path` is as in [`read_file`](crate::files::read_file).
    pub fn open(path: &str) -> Song {
        Song {
            path: path.to_string(),
            reading: read_part(path, 0, HEAD_BYTES),
            head: None,
            waiting: VecDeque::new(),
            from: 0,
            sides: Default::default(),
            pairs: [[0; 2]; FRAME],
            at: FRAME,
            error: None,
        }
    }
    /// Fills `pairs` with the next samples, and reads on in the background. Returns how many there were: fewer than asked when the song ends, or when the card is slower than the music.
    ///
    /// Call it in every update, also with an empty list, so that the song reads ahead.
    pub fn read(&mut self, pairs: &mut [[i16; 2]]) -> usize {
        self.read_ahead();
        for (count, pair) in pairs.iter_mut().enumerate() {
            if self.at == FRAME && !self.unpack() {
                return count;
            }
            *pair = self.pairs[self.at];
            self.at += 1;
        }
        pairs.len()
    }
    /// Starts again from the beginning.
    pub fn restart(&mut self) {
        let (is_new, path) = (self.from == 0 && !self.reading.is_busy(), core::mem::take(&mut self.path));
        let (head, error) = (self.head.take(), self.error);
        *self = if head.is_some() || is_new {
            Song {
                path,
                head,
                error,
                reading: Pending::default(),
                waiting: VecDeque::new(),
                from: 0,
                sides: Default::default(),
                pairs: self.pairs,
                at: FRAME,
            }
        } else {
            Song::open(&path)
        };
    }
    /// Returns `true` when enough is read to start without a gap.
    pub fn is_ready(&self) -> bool {
        self.waiting.len() >= PART_BYTES as usize || self.has_read_all()
    }
    /// Returns `true` after the last sample of a song that does not repeat.
    pub fn is_finished(&self) -> bool {
        self.has_read_all() && self.waiting.len() < FRAME_BYTES && self.at == FRAME
    }
    /// Returns why the song cannot be read, such as `NotFound`, or `None` when all is well.
    ///
    /// After an error the song gives no more samples.
    pub fn error(&self) -> Option<FileError> {
        self.error
    }

    fn has_read_all(&self) -> bool {
        self.head.as_ref().is_some_and(|head| self.from >= head.bytes)
    }
    fn read_ahead(&mut self) {
        match self.reading.take() {
            Some(Ok(bytes)) if self.head.is_none() => match Head::from(&bytes) {
                Some(head) => self.head = Some(head),
                None => self.error = Some(FileError::Failed),
            },
            Some(Ok(bytes)) if bytes.is_empty() => self.error = Some(FileError::Failed), // the file is shorter than its head says
            Some(Ok(bytes)) => {
                self.from += bytes.len() as u32;
                self.waiting.extend(bytes);
                if let Some(head) = &self.head
                    && head.repeats
                    && self.from >= head.bytes
                {
                    self.from = 0;
                }
            }
            Some(Err(error)) => self.error = Some(error),
            None => {}
        }
        let Some(head) = &self.head else { return };
        let is_full = self.waiting.len() + PART_BYTES as usize > AHEAD_BYTES;
        if self.error.is_some() || self.reading.is_busy() || is_full || self.from >= head.bytes {
            return;
        }
        let bytes = PART_BYTES.min(head.bytes - self.from);
        self.reading = read_part(&self.path, HEAD_BYTES + self.from, bytes);
    }
    /// Unpacks the next 14 pairs. Returns `false` if they are not there.
    fn unpack(&mut self) -> bool {
        let (Some(head), true) = (&self.head, self.waiting.len() >= FRAME_BYTES) else { return false };
        for side in 0..2 {
            let mut bytes = [0; FRAME_BYTES / 2];
            bytes.iter_mut().for_each(|byte| *byte = self.waiting.pop_front().unwrap_or_default());
            let samples = self.sides[side].unpack(bytes, &head.guesses[side]);
            self.pairs.iter_mut().zip(samples).for_each(|(pair, sample)| pair[side] = sample);
        }
        self.at = 0;
        true
    }
}

impl Head {
    pub fn from(bytes: &[u8]) -> Option<Head> {
        let number = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
        let half = |at: usize| Some(i16::from_be_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
        if number(0)? != NAME {
            return None;
        }
        let mut guesses = [[0; 16]; 2];
        for (i, guess) in guesses.as_flattened_mut().iter_mut().enumerate() {
            *guess = half(16 + i * 2)?;
        }
        Some(Head { bytes: number(4)?, repeats: number(8)? != 0, guesses })
    }
}

impl Side {
    fn unpack(&mut self, bytes: [u8; FRAME_BYTES / 2], guesses: &[i16; 16]) -> [i16; FRAME] {
        let way = (bytes[0] >> 4 & 7) as usize * 2;
        let (first, second, size) = (guesses[way] as i32, guesses[way + 1] as i32, (bytes[0] & 15) as u32 + ONE);
        let [mut one, mut two] = self.before;
        let mut samples = [0; FRAME];
        for (i, sample) in samples.iter_mut().enumerate() {
            let byte = bytes[1 + i / 2];
            let wrong = (if i % 2 == 0 { byte as i8 } else { (byte << 4) as i8 }) as i32 >> 4;
            let next = (first * one + second * two + (wrong << size) + (1 << (ONE - 1))) >> ONE;
            (two, one) = (one, next.clamp(-32768, 32767));
            *sample = one as i16;
        }
        self.before = [one, two];
        samples
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use std::{vec, vec::Vec};

    /// A song with this many frames. Every sample of frame `n` is `n` on the left and `-n` on the right.
    fn song(frames: usize, repeats: bool) -> Vec<u8> {
        let mut file = Vec::new();
        for number in [NAME, (frames * FRAME_BYTES) as u32, repeats as u32, (frames * FRAME) as u32] {
            file.extend(number.to_be_bytes());
        }
        // The first predictor repeats the sample before it.
        for _ in 0..2 {
            file.extend(2048i16.to_be_bytes());
            file.extend([0; 30]);
        }
        file.extend([0; 16]);
        for frame in 0..frames {
            let step = (frame > 0) as u8;
            file.extend([0, step << 4, 0, 0, 0, 0, 0, 0]);
            file.extend([0, (step * 15) << 4, 0, 0, 0, 0, 0, 0]);
        }
        file
    }
    fn hear(song: &mut Song, count: usize) -> Vec<[i16; 2]> {
        let mut pairs = vec![[0; 2]; count];
        let mut have = 0;
        for _ in 0..100 {
            have += song.read(&mut pairs[have..]);
        }
        pairs.truncate(have);
        pairs
    }

    it!("plays both sides of a song to its end", {
        with_file("a.song", &song(5000, false));
        let mut a = Song::open("a.song");
        let pairs = hear(&mut a, 80_000);
        expect(pairs.len()).to_be(70_000);
        expect((pairs[0], pairs[14], pairs[69_999])).to_be(([0, 0], [1, -1], [4999, -4999]));
        expect(a.is_finished()).to_be(true);
        a.restart();
        expect(hear(&mut a, 15)[14]).to_be([1, -1]);
    });
    it!("goes round without a gap", {
        with_file("a.song", &song(3, true));
        let mut a = Song::open("a.song");
        expect(hear(&mut a, 14 * 7).len()).to_be(98);
        expect(a.is_finished()).to_be(false);
    });
    it!("says why there is no music", {
        let mut a = Song::open("missing.song");
        expect(hear(&mut a, 10).len()).to_be(0);
        expect(a.error().is_some()).to_be(true);
    });
}
