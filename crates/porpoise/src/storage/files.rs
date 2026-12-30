//! Files on an SD card. Reading goes on beside the game: ask for a file, and look for the answer in later updates.
use crate::sys::{self, FileWork};
use crate::{
    color::rgb,
    shapes::{page_width, rectangle},
};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};

/// Why there is no file, or why it could not be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileError {
    NoCard,
    NotFound,
    Failed,
    /// Nothing more fits on the card.
    StorageFull,
    /// Only for copies between memory cards.
    AlreadyExists,
}

impl FileError {
    /// A sentence for the player. Write your own where you can say more.
    pub fn message(self) -> &'static str {
        match self {
            FileError::NoCard => "There is no card",
            FileError::NotFound => "It is not there",
            FileError::Failed => "The card does not answer as it should",
            FileError::StorageFull => "The card is full",
            FileError::AlreadyExists => "It is there already",
        }
    }
}

impl core::fmt::Display for FileError {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.write_str(self.message())
    }
}

/// An answer on its way: bytes for a file, names for a folder. Dropping it is fine at any time.
pub struct Pending<T = Vec<u8>> {
    job: Option<sys::Job>,
    understand: fn(Vec<u8>) -> T,
}

/// Starts reading: `self.level = read_file("levels/one.txt");`
pub fn read_file(path: &str) -> Pending {
    Pending::new(sys::file_start(FileWork::Read, path, &[]), |bytes| bytes)
}
/// Starts reading only a part of a file, for one that is too large for memory.
pub fn read_part(path: &str, from: u32, bytes: u32) -> Pending {
    let range = [from.to_ne_bytes(), bytes.to_ne_bytes()];
    Pending::new(sys::file_start(FileWork::ReadPart, path, range.as_flattened()), |bytes| bytes)
}
/// Starts reading the names in a folder. Folders end in `/`.
pub fn read_folder(path: &str) -> Pending<Vec<String>> {
    Pending::new(sys::file_start(FileWork::List, path, &[]), |bytes| lines(&bytes))
}
/// Starts writing. The old file stays whole until the new one is.
pub fn write_file(path: &str, data: &[u8]) -> Pending<()> {
    Pending::new(sys::file_start(FileWork::Write, path, data), |_| ())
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

impl<T> Pending<T> {
    pub(crate) fn new(job: sys::Job, understand: fn(Vec<u8>) -> T) -> Pending<T> {
        Pending { job: Some(job), understand }
    }
    /// The answer, once: `None` while it is still busy, and after it was taken.
    pub fn take(&mut self) -> Option<Result<T, FileError>> {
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
impl<T> Default for Pending<T> {
    fn default() -> Pending<T> {
        Pending { job: None, understand: |_| unreachable!("nothing was asked") }
    }
}

pub(crate) fn lines(bytes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(bytes).lines().map(|line| line.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn part(from: u32, bytes: u32) -> Vec<u8> {
        let mut reading = read_part("song.raw", from, bytes);
        loop {
            if let Some(answer) = reading.take() {
                return answer.expect("the file is there");
            }
        }
    }

    it!("reads a part from the middle of a file, and what is left at its end", {
        with_file("song.raw", b"0123456789");
        expect(part(3, 4)).to_be(b"3456".to_vec());
        expect(part(8, 4)).to_be(b"89".to_vec());
        expect(part(20, 4)).to_be(Vec::new());
    });
}
