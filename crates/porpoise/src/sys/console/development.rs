//! For development: the log, settings from the Mac, numbers for the profiler, live changes, and going on after a crash.
#![allow(improper_ctypes)] // the engine only passes the pointer to `Scenes` on
use super::CText;
use crate::scene::Scenes;
use alloc::string::{String, ToString};
use core::ffi::{CStr, c_char, c_void};

unsafe extern "C" {
    fn eng_stop(message: *const c_char, file: *const c_char, line: i32) -> !;
    fn eng_try(work: extern "C" fn(*mut c_void), with: *mut c_void, problem: *mut c_char, size: i32) -> i32;
    #[cfg(watched)]
    fn eng_still_alive();
    fn eng_say(line: *const c_char);
    fn eng_new_code(fresh: *mut i32) -> *const Scenes;
    fn eng_note() -> *const c_char;
    fn eng_argument(key: *const c_char, out: *mut c_char, size: i32) -> i32;
    fn eng_mark(name: *const c_char);
    fn eng_count(name: *const c_char, value: i32);
    fn eng_zone(name: *const c_char, begin: i32);
    #[cfg(debug_assertions)]
    fn eng_gpu_pass(name: *const c_char);
}

pub fn say(line: &str) {
    unsafe { eng_say(CText::of(line).c()) }
}

/// Notes text that is drawn, for scripts that wait for it.
#[cfg(not(watched))]
pub fn note_words(words: core::fmt::Arguments) {
    crate::scene::note_words(words);
}

/// Returns a setting that a script on the Mac passed, at most 63 characters. Empty if there is none.
pub fn argument(key: &str) -> String {
    let mut out = [0 as c_char; 64];
    unsafe {
        eng_argument(CText::of(key).c(), out.as_mut_ptr(), 64);
        CStr::from_ptr(out.as_ptr())
    }
    .to_str()
    .unwrap_or("")
    .to_string()
}

pub fn new_code() -> Option<(&'static Scenes, bool)> {
    let mut fresh = 0;
    let new = unsafe { eng_new_code(&mut fresh).as_ref() };
    new.map(|new| (new, fresh != 0))
}

pub fn note() -> &'static str {
    unsafe { CStr::from_ptr(eng_note()) }.to_str().unwrap_or("")
}

/// Marks a moment that a script on the Mac can wait for.
pub fn mark(name: &'static CStr) {
    unsafe { eng_mark(name.as_ptr()) }
}

/// Reports a number to the profiler. Call it once for each frame.
pub fn count(name: &'static CStr, value: u32) {
    unsafe { eng_count(name.as_ptr(), value as i32) }
}

pub fn zone(name: &'static CStr, begin: bool) {
    unsafe { eng_zone(name.as_ptr(), begin as i32) }
}

/// Runs the game's code. In a debug build, a crash in it returns an error with the message.
pub fn attempt(work: &mut dyn FnMut()) -> Result<(), String> {
    extern "C" fn call(with: *mut c_void) {
        unsafe { (*(with as *mut &mut dyn FnMut()))() }
    }
    let mut problem = [0 as c_char; 200];
    let mut work = work;
    if unsafe { eng_try(call, &mut work as *mut &mut dyn FnMut() as *mut c_void, problem.as_mut_ptr(), 200) } != 0 {
        return Ok(());
    }
    Err(unsafe { CStr::from_ptr(problem.as_ptr()) }
        .to_str()
        .unwrap_or("The game crashed, and its message cannot be shown")
        .to_string())
}

/// Tells gcdev that the program is not stuck. A test stays in the game's code for longer than one frame.
#[cfg(watched)]
pub fn still_alive() {
    unsafe { eng_still_alive() }
}

pub fn stop(message: &str, file: &str, line: u32) -> ! {
    unsafe { eng_stop(CText::of(message).c(), CText::of(file).c(), line as i32) }
}

/// A zone of the game, for the profile. At its end, what it drew gets the same name.
#[cfg(debug_assertions)]
pub fn game_zone(name: &str, begin: bool) {
    let name = CText::of(name);
    unsafe {
        eng_zone(name.c(), begin as i32);
        if !begin {
            eng_gpu_pass(name.c());
        }
    }
}
#[cfg(not(debug_assertions))]
pub fn game_zone(_: &str, _: bool) {}
