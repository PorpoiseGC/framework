//! Memory cards and SD cards: `engine/save.c`, `engine/cards.c` and `engine/files.c`.
use super::{CText, eng_free};
use crate::{
    files::FileError,
    save::{CardStatus, Label},
    sys::{CardWork, Disc, FileWork},
};
use alloc::{string::String, vec::Vec};
use core::{
    ffi::{CStr, c_char, c_void},
    ptr::{null, null_mut},
};

unsafe extern "C" {
    fn eng_card_read(file: *const c_char, out: *mut *mut u8, bytes: *mut u32) -> i32;
    fn eng_card_write(
        file: *const c_char, title: *const c_char, icon: *const u8, data: *const u8, bytes: u32, anyway: i32,
    );
    fn eng_card_state() -> i32;
    fn eng_card_finish();
    fn eng_card_reject();
    fn eng_disc_trouble() -> Disc;
    fn eng_name_game(name: *const c_char);
    fn eng_file_start(work: FileWork, path: *const c_char, data: *const u8, bytes: u32) -> *mut c_void;
    fn eng_card_start(work: CardWork, what: *const c_char) -> *mut c_void;
    fn eng_busy_jobs() -> i32;
    fn eng_file_state(job: *mut c_void, data: *mut *const u8, bytes: *mut u32) -> i32;
    fn eng_file_end(job: *mut c_void);
    fn eng_start_program(path: *const c_char, back_buttons: i32) -> i32;
    fn eng_last_program() -> *const c_char;
}

pub fn start_program(path: &str, back_buttons: bool) {
    unsafe {
        eng_start_program(CText::of(path).c(), back_buttons as i32);
    }
}

pub fn last_program() -> String {
    unsafe { CStr::from_ptr(eng_last_program()) }.to_string_lossy().into_owned()
}

pub fn card_read(label: &Label, into: &mut Vec<u8>) -> CardStatus {
    let (mut data, mut bytes) = (null_mut(), 0);
    let answer = unsafe { eng_card_read(CText::of(label.file).c(), &mut data, &mut bytes) };
    if !data.is_null() {
        unsafe {
            into.extend_from_slice(core::slice::from_raw_parts(data, bytes as usize));
            eng_free(data);
        }
    }
    card_says(answer)
}

pub fn card_write(label: &Label, data: &[u8], anyway: bool) {
    #[cfg(watched)]
    if super::console(|c| {
        c.has_saved = true;
        c.card_is_pretended
    }) {
        return;
    }
    let anyway = anyway || cfg!(watched); // the card can have a save from another test
    unsafe {
        eng_card_write(
            CText::of(label.file).c(),
            CText::of(label.title).c(),
            label.icon.map_or(null(), |icon| icon.as_ptr()),
            data.as_ptr(),
            data.len() as u32,
            anyway as i32,
        )
    }
}

pub fn card_state() -> CardStatus {
    #[cfg(watched)]
    if super::console(|c| c.card_is_pretended) {
        return super::console(|c| c.card_state);
    }
    card_says(unsafe { eng_card_state() })
}

/// Tells the engine that Porpoise cannot read the save that `card_read` returned last.
pub fn card_reject() {
    unsafe { eng_card_reject() }
}

/// Waits until the save is written.
pub fn card_finish() {
    unsafe { eng_card_finish() }
}

pub fn disc_trouble() -> Disc {
    unsafe { eng_disc_trouble() }
}

/// Translates the answers of `engine/save.c`.
fn card_says(answer: i32) -> CardStatus {
    match answer {
        0 => CardStatus::Ready,
        1 => CardStatus::NoSave,
        2 => CardStatus::Missing,
        3 => CardStatus::Full,
        4 => CardStatus::Damaged,
        5 => CardStatus::WrongDevice,
        7 => CardStatus::Busy,
        8 => CardStatus::Unread,
        _ => CardStatus::Failed,
    }
}

/// A job in the background. You can drop it while it is still busy.
pub struct Job(pub(super) *mut c_void);

impl Drop for Job {
    fn drop(&mut self) {
        unsafe { eng_file_end(self.0) }
    }
}

pub fn card_start(work: CardWork, what: &str) -> Job {
    Job(unsafe { eng_card_start(work, CText::of(what).c()) })
}
/// Names the game's own folder on the SD card.
pub fn name_game(name: &str) {
    unsafe { eng_name_game(CText::of(name).c()) }
}
pub fn file_start(work: FileWork, path: &str, data: &[u8]) -> Job {
    Job(unsafe { eng_file_start(work, CText::of(path).c(), data.as_ptr(), data.len() as u32) })
}
/// Whether a job for a card or the network is running.
pub fn work_beside_the_game() -> bool {
    unsafe { eng_busy_jobs() > 0 }
}
/// Returns the result of a job, or `None` while it is busy.
pub fn file_state(job: &Job) -> Option<Result<Vec<u8>, FileError>> {
    let (mut data, mut bytes) = (null(), 0);
    match unsafe { eng_file_state(job.0, &mut data, &mut bytes) } {
        0 if data.is_null() => Some(Ok(Vec::new())),
        0 => Some(Ok(unsafe { core::slice::from_raw_parts(data, bytes as usize) }.to_vec())),
        1 => Some(Err(FileError::NoCard)),
        2 => Some(Err(FileError::NotFound)),
        3 => Some(Err(FileError::Failed)),
        4 => Some(Err(FileError::StorageFull)),
        5 => Some(Err(FileError::AlreadyExists)),
        6 => Some(Err(FileError::NoNetwork)),
        _ => None,
    }
}
