//! The network: `engine/net.c`.
use super::{CText, storage::Job};
use crate::sys::Network;
use alloc::string::{String, ToString};
use core::ffi::{CStr, c_char, c_void};

unsafe extern "C" {
    fn eng_fetch_start(address: *const c_char) -> *mut c_void;
    fn eng_site_open(port: i32);
    fn eng_site_close();
    fn eng_site_state() -> Network;
    fn eng_site_address() -> *const c_char;
    fn eng_site_visit() -> *const c_char;
    fn eng_site_answer(data: *const u8, bytes: u32);
}

pub fn fetch_start(address: &str) -> Job {
    Job(unsafe { eng_fetch_start(CText::of(address).c()) })
}

pub fn site_open(port: u16) {
    unsafe { eng_site_open(port as i32) }
}

pub fn site_close() {
    unsafe { eng_site_close() }
}

pub fn site_state() -> Network {
    unsafe { eng_site_state() }
}

pub fn site_address() -> String {
    unsafe { CStr::from_ptr(eng_site_address()) }.to_str().unwrap_or("").to_string()
}

/// What a browser asked, once.
pub fn site_visit() -> Option<String> {
    let asked = unsafe { eng_site_visit() };
    (!asked.is_null()).then(|| unsafe { CStr::from_ptr(asked) }.to_string_lossy().into_owned())
}
pub fn site_answer(data: &[u8]) {
    unsafe { eng_site_answer(data.as_ptr(), data.len() as u32) }
}
