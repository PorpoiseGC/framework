//! Long music that the sound chip unpacks and plays.
use super::song::{FRAME_BYTES, HEAD_BYTES, Head};
use crate::{
    files::{FileError, Pending, read_part},
    sys,
};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};

const PART_BYTES: u32 = 32 * 1024;
const TOGETHER: usize = 4; // frames. A copy to sound memory has a multiple of 32 bytes for each side
const VOICES: core::ops::Range<i32> = 44..48;

/// Music that is read from the SD card or the disc while it plays. Unlike a [`Song`](super::Song), it goes to the speakers by itself: the sound chip unpacks it, and what is read ahead is in sound memory.
///
/// Four tracks can be open. At volume 0.0 a track waits where it is. Make the file with `porpoise_build::write_song`.
pub struct Track {
    path: String,
    rate: u32,
    reading: Pending,
    head: Option<Head>,
    /// The number that the engine gave it.
    number: Option<i32>,
    voice: i32,
    /// What is read and does not fill 32 bytes yet.
    rest: Vec<u8>,
    /// The next byte to read, after the head.
    from: u32,
    volume: f32,
    low_pass: f32,
    error: Option<FileError>,
}

impl Track {
    /// Opens a song file and starts to read it. `rate` is its number of samples per second. It is silent until [`Track::change`].
    pub fn open(path: &str, rate: u32) -> Track {
        Track {
            path: path.to_string(),
            rate,
            reading: read_part(path, 0, HEAD_BYTES),
            head: None,
            number: None,
            voice: 0,
            rest: Vec::new(),
            from: 0,
            volume: 0.0,
            low_pass: 0.0,
            error: None,
        }
    }
    /// Reads on in the background. Call it in every update.
    pub fn update(&mut self) {
        match self.reading.take() {
            Some(Ok(bytes)) if self.head.is_none() => self.start(&bytes),
            Some(Ok(bytes)) if bytes.is_empty() => self.error = Some(FileError::Failed),
            Some(Ok(bytes)) => self.push(bytes),
            Some(Err(error)) => self.error = Some(error),
            None => {}
        }
        let (Some(head), Some(number)) = (&self.head, self.number) else { return };
        let has_room = sys::track_free_packs(number) * FRAME_BYTES >= PART_BYTES as usize + self.rest.len();
        if self.error.is_some() || self.reading.is_busy() || !has_room || self.from >= head.bytes {
            return;
        }
        self.reading = read_part(&self.path, HEAD_BYTES + self.from, PART_BYTES.min(head.bytes - self.from));
    }
    /// Sets the volume, and the low-pass in Hz or 0.0. It gets there without a click.
    pub fn change(&mut self, volume: f32, low_pass: f32) {
        (self.volume, self.low_pass) = (volume, low_pass);
        if self.number.is_some() {
            let tone = super::Tone { left: volume, right: volume, low_pass, ..Default::default() };
            sys::voice_change(self.voice, tone, self.rate);
        }
    }
    /// Returns `true` when enough is read to start without a gap.
    pub fn is_ready(&self) -> bool {
        self.number.is_some_and(|number| {
            sys::track_waiting(number) * FRAME_BYTES >= PART_BYTES as usize - TOGETHER * FRAME_BYTES
        }) || self.head.as_ref().is_some_and(|head| self.from >= head.bytes)
    }
    /// Returns why the music cannot be read, or `None` when all is well.
    pub fn error(&self) -> Option<FileError> {
        self.error
    }
    /// Returns how many blocks were silent, because the card or the disc was too slow.
    pub fn gaps(&self) -> u32 {
        self.number.map_or(0, sys::track_gaps)
    }

    fn start(&mut self, bytes: &[u8]) {
        let Some(head) = Head::from(bytes) else {
            self.error = Some(FileError::Failed);
            return;
        };
        self.voice = VOICES.into_iter().find(|voice| !sys::busy(*voice)).unwrap_or(VOICES.start);
        self.number = sys::track_open(self.voice, &head.guesses, self.rate);
        self.head = Some(head);
        if self.number.is_none() {
            self.error = Some(FileError::Failed);
        }
        self.change(self.volume, self.low_pass);
    }
    fn push(&mut self, bytes: Vec<u8>) {
        let (Some(head), Some(number)) = (&self.head, self.number) else { return };
        self.from += bytes.len() as u32;
        let is_end = self.from >= head.bytes;
        let bytes = if self.rest.is_empty() {
            bytes
        } else {
            let mut all = core::mem::take(&mut self.rest);
            all.extend(bytes);
            all
        };
        let whole = if is_end && !head.repeats { FRAME_BYTES } else { TOGETHER * FRAME_BYTES };
        let (now, rest) = bytes.split_at(bytes.len() / whole * whole);
        sys::track_push(number, now);
        self.rest = rest.to_vec();
        if is_end && head.repeats {
            self.from = 0;
        } else if is_end {
            sys::track_finish(number);
        }
    }
}

impl Drop for Track {
    fn drop(&mut self) {
        if let Some(number) = self.number {
            sys::silence(self.voice);
            sys::track_close(number);
        }
    }
}
