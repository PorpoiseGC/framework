//! Read and write files on an SD card.
//!
//! The work happens in the background. Each function returns a [`Pending`] at once, and you take the result from it in a later update.
use crate::sys::{self, FileWork};
use crate::{
    color::rgb,
    shapes::{page_width, rectangle},
};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};

/// The reason why work with a file, a memory card or the network failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileError {
    /// There is no card.
    NoCard,
    /// There is no network. Only [`fetch`](crate::net::fetch) returns it.
    NoNetwork,
    /// The file, the folder or the page does not exist. For `fetch`: also if the other computer does not answer.
    NotFound,
    /// The card cannot be read or written, or the other computer sent an error.
    Failed,
    /// The card has no room for the file.
    StorageFull,
    /// The other memory card already has a file with this name.
    AlreadyExists,
}

impl FileError {
    /// Returns a sentence for the player, such as "The card is full".
    ///
    /// `NotFound` and `Failed` do not say whether a card or the network was the reason. For more detail, write your own sentences.
    pub fn message(self) -> &'static str {
        match self {
            FileError::NoCard => "There is no card",
            FileError::NoNetwork => "There is no network",
            FileError::NotFound => "It was not found",
            FileError::Failed => "It cannot be read or written",
            FileError::StorageFull => "The card is full",
            FileError::AlreadyExists => "The other card already has this file",
        }
    }
}

impl core::fmt::Display for FileError {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.write_str(self.message())
    }
}

/// The result of work in the background, such as the bytes of a file that is still loading.
///
/// Keep it in a field of your scene, and call [`take`](Pending::take) in every update. `Pending::default()` waits for nothing, so the scene can use `#[derive(Default)]`. If you drop it, the work goes on and its result is lost.
///
/// # Examples
/// ```ignore
/// let mut file = read_file("levels/one.txt");
/// match file.take() {
///     Some(Ok(bytes)) => log!("{} bytes", bytes.len()),
///     Some(Err(error)) => log!("{error}"),
///     None => {} // not ready yet
/// }
/// ```
pub struct Pending<T = Vec<u8>> {
    job: Option<sys::Job>,
    understand: fn(Vec<u8>) -> T,
}

/// Starts to read a whole file from the SD card.
///
/// `path` starts at the game's own folder. It has the name of the game from `Cargo.toml`, and is next to the `.dol` or `.iso` file. For `games/moon-lander.dol`, `"levels/one.txt"` is `games/moon-lander/levels/one.txt`.
///
/// If that file does not exist, Porpoise tries the same path in other places: first in the disc image that the game was started from, then next to the `.dol` or `.iso` file. The root of the SD card comes after these. If the game was started from a disc in the drive, that disc is last.
///
/// For a file that is too large for the memory, use `porpoise::files::read_part`.
///
/// # Errors
/// The result is `NoCard`, `NotFound`, or `Failed` if the card cannot be read or the memory is full.
pub fn read_file(path: &str) -> Pending {
    Pending::new(sys::file_start(FileWork::Read, path, &[]), |bytes| bytes)
}
/// Starts to read a part of a file, for a file that is too large for the memory.
///
/// `from` is the first byte, counted from 0. `bytes` is how many to read. The result is shorter where the file ends, and empty after its end.
///
/// # Errors
/// The errors are those of [`read_file`].
pub fn read_part(path: &str, from: u32, bytes: u32) -> Pending {
    let range = [from.to_ne_bytes(), bytes.to_ne_bytes()];
    Pending::new(sys::file_start(FileWork::ReadPart, path, range.as_flattened()), |bytes| bytes)
}
/// Starts to read the names in a folder of the SD card, or of the disc.
///
/// Porpoise looks in the same places as [`read_file`], and lists only the first folder that it finds. `""` is the game's own folder.
///
/// The name of a folder inside ends with `/`. Names that start with a dot are left out on the SD card.
///
/// # Errors
/// The result is `NoCard`, or `NotFound` if there is no such folder.
pub fn read_folder(path: &str) -> Pending<Vec<String>> {
    Pending::new(sys::file_start(FileWork::List, path, &[]), |bytes| lines(&bytes))
}
/// Starts to write a file on the SD card, and replaces a file with the same name.
///
/// `path` starts at the game's own folder, as in [`read_file`]. Porpoise creates the folders that are missing. It cannot write to a disc.
///
/// The old file stays until the new one is complete.
///
/// # Errors
/// The result is `NoCard`, `StorageFull`, or `Failed` if the card cannot be written.
pub fn write_file(path: &str, data: &[u8]) -> Pending<()> {
    Pending::new(sys::file_start(FileWork::Write, path, data), |_| ())
}

/// Draws what the player must do so that the disc can be read. The read waits until then, and continues by itself.
pub(crate) fn tell() {
    let help = match sys::disc_trouble() {
        sys::Disc::Fine => return,
        sys::Disc::LidOpen => "Close the lid of the disc drive",
        sys::Disc::Missing => "Put the game disc in, and close the lid",
        sys::Disc::Wrong => "This is another disc. Put the game disc in",
        sys::Disc::Unreadable => "The disc cannot be read. Is it clean?",
    };
    let below_the_controller_message = 40;
    rectangle(0, below_the_controller_message, page_width(), 40, rgb(150, 90, 20));
    crate::center!(below_the_controller_message + 7, "{help}");
}

impl<T> Pending<T> {
    pub(crate) fn new(job: sys::Job, understand: fn(Vec<u8>) -> T) -> Pending<T> {
        Pending { job: Some(job), understand }
    }
    /// Returns the result once: `None` while the work goes on, and again after you took the result.
    ///
    /// # Errors
    /// Returns the [`FileError`] with the reason if the work failed.
    pub fn take(&mut self) -> Option<Result<T, FileError>> {
        let answer = sys::file_state(self.job.as_ref()?)?;
        self.job = None;
        Some(answer.map(self.understand))
    }
    /// Returns `true` until you take the result, also when the result is ready.
    pub fn is_busy(&self) -> bool {
        self.job.is_some()
    }
}

/// Waits for nothing, so that a scene that reads files can use `#[derive(Default)]`.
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
