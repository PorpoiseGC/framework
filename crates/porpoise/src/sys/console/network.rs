//! The network: `engine/net.c`.
use super::{CText, storage::Job};
use crate::sys::Network;
use alloc::string::{String, ToString};
use core::ffi::{CStr, c_char, c_void};

unsafe extern "C" {
    fn eng_fetch_start(address: *const c_char) -> *mut c_void;
    fn eng_server_open(port: i32);
    fn eng_server_close();
    fn eng_server_state() -> Network;
    fn eng_server_address() -> *const c_char;
    fn eng_server_request() -> *const c_char;
    fn eng_server_respond(data: *const u8, bytes: u32);
}

pub fn fetch_start(address: &str) -> Job {
    Job(unsafe { eng_fetch_start(CText::of(address).c()) })
}

pub fn server_open(port: u16) {
    unsafe { eng_server_open(port as i32) }
}

pub fn server_close() {
    unsafe { eng_server_close() }
}

pub fn server_state() -> Network {
    unsafe { eng_server_state() }
}

pub fn server_address() -> String {
    unsafe { CStr::from_ptr(eng_server_address()) }.to_str().unwrap_or("").to_string()
}

/// Returns the next request of a browser, or `None` if there is none.
pub fn server_request() -> Option<String> {
    let asked = unsafe { eng_server_request() };
    (!asked.is_null()).then(|| unsafe { CStr::from_ptr(asked) }.to_string_lossy().into_owned())
}
pub fn server_respond(data: &[u8]) {
    unsafe { eng_server_respond(data.as_ptr(), data.len() as u32) }
}
