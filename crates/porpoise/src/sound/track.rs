//! Long sound that is read from a file while it plays: music, speech or background noise.
use super::Tone;
use crate::{
    files::{FileError, Pending, read_part},
    state::state,
    sys,
};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};

const NAME: u32 = 0x5452_4B31; // "TRK1", the first four bytes of a track
const HEAD_BYTES: u32 = 96;
const FRAME_BYTES: usize = 16; // 14 samples for each side, in 8 bytes each
const PART_BYTES: u32 = 32 * 1024;
const TOGETHER: usize = 4 * FRAME_BYTES; // a copy to sound memory has a multiple of 32 bytes for each side
const SPARE: usize = 44 * FRAME_BYTES; // for the end
const BEFORE_THE_FIRST: i32 = 59; // track 1 has the voice 60

/// A long sound that is read from the SD card or the disc while it plays.
///
/// Use a track for music, speech or background noise. Porpoise reads the file in the background, also while your game is paused. The samples wait in sound memory, so a track of any length takes almost no main memory. Four tracks can be open. A track stops when you drop it. Make the file with `porpoise_build::write_track`.
///
/// # Examples
/// ```ignore
/// use porpoise::sound::Track;
///
/// let road = Track::start("music/road.track", 0.5);
/// ```
#[derive(Debug)]
pub struct Track(u32);

/// Reads a track in the background, also while the scene that owns the `Track` does not update.
pub(super) struct Reader {
    id: u32,
    path: String,
    reading: Pending,
    head: Option<Head>,
    /// The number of the track in the engine, or 0 before it is open.
    number: Option<i32>,
    /// Bytes that were read, but are too few for one copy to sound memory.
    rest: Vec<u8>,
    /// The position in the file of the next byte to read, counted from the end of the head.
    from: u32,
    tone: Tone,
    /// The share of its volume that `lower_music` leaves.
    lowered: f32,
    cost: u32,
    error: Option<FileError>,
}

struct Head {
    bytes: u32,
    repeats: bool,
    rate: u32,
    guesses: [[i16; 16]; 2],
}

impl Track {
    /// Opens a track. It starts to play as soon as Porpoise has read enough of it.
    ///
    /// `path` is as in [`read_file`](crate::files::read_file). `volume` goes from 0.0 (silent) to 1.0 (as loud as the file). At 0.0 the track pauses.
    pub fn start(path: &str, volume: f32) -> Track {
        let voices = &mut state().voices;
        voices.next_track += 1;
        let id = voices.next_track;
        voices.tracks.push(Reader {
            id,
            path: path.to_string(),
            reading: read_part(path, 0, HEAD_BYTES),
            head: None,
            number: None,
            rest: Vec::new(),
            from: 0,
            tone: Tone::default(),
            lowered: voices.lowered,
            cost: 0,
            error: None,
        });
        let track = Track(id);
        track.volume(volume);
        track
    }
    /// Sets the volume, from 0.0 (silent) to 1.0 (as loud as the file), without a click. At 0.0 the track pauses.
    pub fn volume(&self, volume: f32) {
        self.change(super::plain(volume));
    }
    /// Changes the [`Tone`] of the track, such as its pitch or low-pass, without a click. `behind` has no effect, because a track always comes from the front. A track that is `important`, such as speech, is not lowered by [`lower_music`](super::lower_music).
    pub fn change(&self, tone: Tone) {
        self.with(|reader| {
            reader.tone = tone;
            reader.tell();
        });
    }
    /// Returns `true` when Porpoise has read enough to play without a gap.
    pub fn is_ready(&self) -> bool {
        self.with(|reader| reader.is_ready())
    }
    /// Returns `true` after the last sample of a track that does not repeat.
    pub fn is_finished(&self) -> bool {
        self.with(|reader| reader.has_read_all() && reader.number.is_some_and(sys::track_has_ended))
    }
    /// Returns why Porpoise cannot read the track, such as `NotFound`, or `None` if there is no error.
    ///
    /// `Failed` also means that the file is no track, or that four are open already.
    pub fn error(&self) -> Option<FileError> {
        self.with(|reader| reader.error)
    }
    /// Returns how many gaps of 5.3 ms the track had, because the card or the disc was too slow.
    pub fn gaps(&self) -> u32 {
        self.with(|reader| reader.number.map_or(0, sys::track_gaps))
    }

    fn with<R>(&self, what: impl FnOnce(&mut Reader) -> R) -> R {
        let reader = state().voices.tracks.iter_mut().find(|reader| reader.id == self.0);
        what(reader.expect("a track that is not dropped is in the list"))
    }
}

impl Drop for Track {
    fn drop(&mut self) {
        if let Some(number) = self.with(|reader| reader.number) {
            sys::silence(BEFORE_THE_FIRST + number);
            sys::track_close(number);
        }
        state().voices.tracks.retain(|reader| reader.id != self.0);
    }
}

impl Reader {
    /// Reads the next part of the file.
    pub fn update(&mut self) {
        match self.reading.take() {
            Some(Ok(bytes)) if self.head.is_none() => self.begin(&bytes),
            Some(Ok(bytes)) if bytes.is_empty() => self.error = Some(FileError::Failed), // the file is shorter than its head says
            Some(Ok(bytes)) => self.push(bytes),
            Some(Err(error)) => self.error = Some(error),
            None => {}
        }
        let (Some(head), Some(number)) = (&self.head, self.number) else { return };
        let has_room = sys::track_free_packs(number) * FRAME_BYTES >= PART_BYTES as usize + self.rest.len() + SPARE;
        if self.error.is_some() || self.reading.is_busy() || !has_room || self.from >= head.bytes {
            return;
        }
        self.reading = read_part(&self.path, HEAD_BYTES + self.from, PART_BYTES.min(head.bytes - self.from));
    }
    fn has_read_all(&self) -> bool {
        self.head.as_ref().is_some_and(|head| self.from >= head.bytes)
    }
    fn is_ready(&self) -> bool {
        self.number.is_some_and(|number| sys::track_waiting(number) * FRAME_BYTES >= PART_BYTES as usize - TOGETHER)
            || self.has_read_all()
    }
    /// The time that the sound chip needs for one block, in steps of its program.
    pub fn cost(&self) -> u32 {
        self.cost
    }
    pub fn lower(&mut self, share: f32) {
        if self.lowered != share {
            self.lowered = share;
            self.tell();
        }
    }
    fn tell(&mut self) {
        if let (Some(number), Some(head)) = (self.number, &self.head) {
            let share = if self.tone.important { 1.0 } else { self.lowered };
            let tone = Tone { echo: self.tone.echo * share, ..self.tone };
            let mix = super::mix_of(tone, (tone.left * share, tone.right * share), head.rate, 2);
            self.cost = mix.cost;
            sys::voice_change(BEFORE_THE_FIRST + number, mix);
        }
    }
    fn begin(&mut self, bytes: &[u8]) {
        let head = Head::from(bytes);
        self.number = head.as_ref().and_then(|head| sys::track_open(&head.guesses, head.rate));
        self.head = head;
        if self.number.is_none() {
            self.error = Some(FileError::Failed);
        }
        self.tell();
    }
    fn push(&mut self, bytes: Vec<u8>) {
        let (Some(head), Some(number)) = (&self.head, self.number) else { return };
        self.from += bytes.len() as u32;
        let is_end = self.from >= head.bytes;
        let mut all = core::mem::take(&mut self.rest);
        all.extend(bytes);
        if is_end && !head.repeats {
            all.resize(all.len().next_multiple_of(TOGETHER), 0); // silence
        }
        self.rest = all.split_off(all.len() / TOGETHER * TOGETHER);
        sys::track_push(number, &all);
        if is_end && head.repeats {
            self.from = 0;
        } else if is_end {
            sys::track_finish(number);
        }
    }
}

impl Head {
    /// Reads the head as `porpoise_build::write_track` writes it. The numbers have their high byte first.
    fn from(bytes: &[u8]) -> Option<Head> {
        if bytes.len() < HEAD_BYTES as usize {
            return None;
        }
        let number = |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        let guess = |side: usize, i: usize| {
            let at = 16 + side * 32 + i * 2;
            i16::from_be_bytes([bytes[at], bytes[at + 1]])
        };
        let head = Head {
            bytes: number(4),
            repeats: number(8) != 0,
            rate: number(12),
            guesses: [0, 1].map(|side| core::array::from_fn(|i| guess(side, i))),
        };
        (number(0) == NAME && head.bytes > 0 && head.rate > 0).then_some(head)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sys::console, testing::*};

    /// A track with this many frames. The first byte of each says which it is.
    fn file(frames: usize, repeats: bool) -> Vec<u8> {
        let mut file = Vec::new();
        for number in [NAME, (frames * FRAME_BYTES) as u32, repeats as u32, 32_000] {
            file.extend(number.to_be_bytes());
        }
        file.resize(HEAD_BYTES as usize, 0);
        (0..frames).for_each(|frame| file.extend([frame as u8; FRAME_BYTES]));
        file
    }
    fn pushed() -> Vec<u8> {
        console(|c| c.tracks[0].as_ref().unwrap().pushed.iter().copied().step_by(FRAME_BYTES).collect())
    }

    it!("reads a track to its end while the scene does nothing", {
        const FRAMES: usize = 10_001; // more than fits at once
        with_file("a.track", &file(FRAMES, false));
        start(Quiet);
        let track = Track::start("a.track", 0.5);
        wait(20);
        expect((track.is_ready(), track.is_finished(), track.error())).to_be((true, false, None));
        wait(280);
        expect(track.is_finished()).to_be(true);
        let pushed = pushed();
        expect(pushed.len()).to_be(FRAMES.next_multiple_of(4));
        expect(pushed[..FRAMES].iter().enumerate().all(|(i, byte)| *byte == i as u8)).to_be(true);
    });
    it!("repeats without a gap, even when the last copy is not full", {
        with_file("a.track", &file(101, true));
        start(Quiet);
        let _track = Track::start("a.track", 0.5);
        wait(100);
        let pushed = pushed();
        expect(pushed.len() > 300).to_be(true);
        expect(pushed.iter().enumerate().all(|(i, byte)| *byte == (i % 101) as u8)).to_be(true);
    });
    it!("opens four tracks at most, and reuses one that was dropped", {
        with_file("a.track", &file(100, true));
        start(Quiet);
        let tracks: Vec<Track> = (0..5).map(|_| Track::start("a.track", 1.0)).collect();
        wait(5);
        let errors: Vec<_> = tracks.iter().map(Track::error).collect();
        expect(errors).to_be(std::vec![None, None, None, None, Some(FileError::Failed)]);
        drop(tracks);
        let again = Track::start("a.track", 1.0);
        wait(5);
        expect(again.error()).to_be(None);
    });
    it!("returns why a track cannot play", {
        with_file("b.track", b"no track");
        start(Quiet);
        let (missing, wrong) = (Track::start("a.track", 1.0), Track::start("b.track", 1.0));
        wait(5);
        expect((missing.error(), wrong.error())).to_be((Some(FileError::NotFound), Some(FileError::Failed)));
    });

    struct Quiet;
    impl crate::scene::Scene for Quiet {
        fn draw(&self) {}
    }
}
