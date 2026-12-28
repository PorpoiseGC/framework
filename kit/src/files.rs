//! Files on an SD card. Reading goes on beside the game: ask for a file, and look for the answer in later updates.
use crate::sys;
use alloc::{
    string::{String, ToString},
    vec::Vec,
};

/// Why there is no file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoFile {
    NoCard,
    Missing,
    Failed,
}

/// A file on its way. Dropping it is fine at any time.
pub struct Reading {
    job: Option<sys::Job>,
}
/// Starts reading: `self.level = read_file("levels/one.txt");`
pub fn read_file(path: &str) -> Reading {
    Reading { job: Some(sys::file_start(0, path, &[])) }
}
/// Starts reading the names in a folder. Folders end in `/`.
pub fn read_folder(path: &str) -> Reading {
    Reading { job: Some(sys::file_start(1, path, &[])) }
}
/// Starts writing. The old file stays whole until the new one is.
pub fn write_file(path: &str, data: &[u8]) -> Reading {
    Reading { job: Some(sys::file_start(2, path, data)) }
}

/// Starts reading only a part of a file, for one that is too large for memory.
pub fn read_part(path: &str, from: u32, bytes: u32) -> Reading {
    let mut two = Vec::from(from.to_ne_bytes());
    two.extend(bytes.to_ne_bytes());
    Reading { job: Some(sys::file_start(3, path, &two)) }
}

impl Reading {
    pub(crate) fn of(job: sys::Job) -> Reading {
        Reading { job: Some(job) }
    }
    /// The answer, once: `None` while it is still busy, and after it was taken.
    pub fn take(&mut self) -> Option<Result<Vec<u8>, NoFile>> {
        let answer = sys::file_state(self.job.as_ref()?)?;
        self.job = None;
        Some(answer)
    }
    pub fn is_busy(&self) -> bool {
        self.job.is_some()
    }
}
/// The lines of a file or a folder.
pub fn lines(bytes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(bytes).lines().map(|l| l.to_string()).collect()
}
