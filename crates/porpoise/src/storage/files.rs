//! Files on an SD card. Reading goes on beside the game: ask for a file, and look for the answer in later updates.
use crate::sys::{self, FileWork};
use crate::{
    colour::rgb,
    shapes::{page_width, rectangle},
};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};

/// Why there is no file, or why it could not be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoFile {
    NoCard,
    Missing,
    Failed,
    /// Nothing more fits on the card.
    Full,
    /// Only for copies between memory cards.
    ThereAlready,
}

impl NoFile {
    /// A sentence for the player. Write your own where you can say more.
    pub fn words(self) -> &'static str {
        match self {
            NoFile::NoCard => "There is no card",
            NoFile::Missing => "It is not there",
            NoFile::Failed => "The card does not answer as it should",
            NoFile::Full => "The card is full",
            NoFile::ThereAlready => "It is there already",
        }
    }
}

/// An answer on its way: bytes for a file, names for a folder. Dropping it is fine at any time.
pub struct Reading<T = Vec<u8>> {
    job: Option<sys::Job>,
    understand: fn(Vec<u8>) -> T,
}

/// Starts reading: `self.level = read_file("levels/one.txt");`
pub fn read_file(path: &str) -> Reading {
    Reading::new(sys::file_start(FileWork::Read, path, &[]), |bytes| bytes)
}
/// Starts reading only a part of a file, for one that is too large for memory.
pub fn read_part(path: &str, from: u32, bytes: u32) -> Reading {
    let range = [from.to_ne_bytes(), bytes.to_ne_bytes()];
    Reading::new(sys::file_start(FileWork::ReadPart, path, range.as_flattened()), |bytes| bytes)
}
/// Starts reading the names in a folder. Folders end in `/`.
pub fn read_folder(path: &str) -> Reading<Vec<String>> {
    Reading::new(sys::file_start(FileWork::List, path, &[]), |bytes| lines(&bytes))
}
/// Starts writing. The old file stays whole until the new one is.
pub fn write_file(path: &str, data: &[u8]) -> Reading<()> {
    Reading::new(sys::file_start(FileWork::Write, path, data), |_| ())
}

/// A read from the disc waits as long as nobody helps it, so Porpoise says how. It goes on by itself after that.
pub(crate) fn tell() {
    let help = match sys::disc_trouble() {
        sys::Disc::Fine => return,
        sys::Disc::LidOpen => "Close the lid of the disc drive",
        sys::Disc::Missing => "Put the game disc in, and close the lid",
        sys::Disc::Wrong => "This is another disc. Put the game disc in",
        sys::Disc::Unreadable => "The disc cannot be read. Is it clean?",
    };
    let below_the_word_about_controllers = 40;
    rectangle(0, below_the_word_about_controllers, page_width(), 40, rgb(150, 90, 20));
    crate::center!(below_the_word_about_controllers + 7, "{help}");
}

impl<T> Reading<T> {
    pub(crate) fn new(job: sys::Job, understand: fn(Vec<u8>) -> T) -> Reading<T> {
        Reading { job: Some(job), understand }
    }
    /// The answer, once: `None` while it is still busy, and after it was taken.
    pub fn take(&mut self) -> Option<Result<T, NoFile>> {
        let answer = sys::file_state(self.job.as_ref()?)?;
        self.job = None;
        Some(answer.map(self.understand))
    }
    /// Whether the answer is still on its way.
    pub fn is_busy(&self) -> bool {
        self.job.is_some()
    }
}

/// Nothing was asked yet. With this, a scene that reads files can still use `#[derive(Default)]`.
impl<T> Default for Reading<T> {
    fn default() -> Reading<T> {
        Reading { job: None, understand: |_| unreachable!("nothing was asked") }
    }
}

pub(crate) fn lines(bytes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(bytes).lines().map(|line| line.to_string()).collect()
}
