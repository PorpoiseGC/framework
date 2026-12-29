//! The real machine. Every unsafe call into the engine is in this folder.
mod development;
mod graphics;
mod memory;
mod network;
mod sound;
mod storage;

pub use development::*;
pub use graphics::*;
pub use memory::{asked, memory_left, try_memory};
pub use network::*;
pub use sound::*;
pub use storage::*;

use super::Pad;
#[cfg(watched)]
use super::Pretend;
use crate::scene::Scenes;
use core::{ffi::c_char, fmt::Write};

unsafe extern "C" {
    fn eng_microseconds() -> u64;
    fn eng_pads(pads: *mut Pad);
    fn eng_motor(port: i32, on: i32);
    fn eng_quit();
    fn eng_wants_to_leave() -> i32;
    fn eng_free(memory: *mut u8);
    fn sinf(x: f32) -> f32;
    fn atan2f(y: f32, x: f32) -> f32;
    fn cosf(x: f32) -> f32;
    fn sqrtf(x: f32) -> f32;
    fn expf(x: f32) -> f32;
}

pub fn sin(x: f32) -> f32 {
    unsafe { sinf(x) }
}

pub fn cos(x: f32) -> f32 {
    unsafe { cosf(x) }
}

pub fn atan2(y: f32, x: f32) -> f32 {
    unsafe { atan2f(y, x) }
}

pub fn quit() {
    unsafe { eng_quit() }
}

/// Somebody pressed Reset, or holds START and Z to go back to the launcher.
pub fn wants_to_leave() -> bool {
    unsafe { eng_wants_to_leave() != 0 }
}

pub fn exp(x: f32) -> f32 {
    unsafe { expf(x) }
}

pub fn sqrt(x: f32) -> f32 {
    unsafe { sqrtf(x) }
}

pub fn microseconds() -> u64 {
    unsafe { eng_microseconds() }
}

pub fn pads() -> [Pad; 4] {
    let mut pads = [Pad::default(); 4];
    unsafe { eng_pads(pads.as_mut_ptr()) }
    pads
}

pub fn motor(port: usize, on: bool) {
    #[cfg(watched)]
    console(|c| c.motor[port] = on);
    unsafe { eng_motor(port as i32, on as i32) }
}

/// Words with an end that C understands, on the stack. Longer ones are cut.
struct CText {
    bytes: [u8; CText::MOST + 1],
    used: usize,
}
impl CText {
    const MOST: usize = 255;

    fn new() -> CText {
        CText { bytes: [0; CText::MOST + 1], used: 0 }
    }
    fn of(words: &str) -> CText {
        let mut text = CText::new();
        let _ = text.write_str(words);
        text
    }
    fn c(&self) -> *const c_char {
        self.bytes.as_ptr() as *const c_char
    }
}
impl Write for CText {
    fn write_str(&mut self, words: &str) -> core::fmt::Result {
        let fits = words.len().min(CText::MOST - self.used);
        self.bytes[self.used..self.used + fits].copy_from_slice(&words.as_bytes()[..fits]);
        self.used += fits;
        Ok(())
    }
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    #[cfg(watched)]
    console(|c| c.trouble = alloc::format!("{}", info.message()));
    let mut words = CText::new();
    let _ = write!(words, "{}", info.message());
    let words = core::str::from_utf8(&words.bytes[..words.used]).unwrap_or("The program stopped");
    match info.location() {
        Some(at) => stop(words, at.file(), at.line()),
        None => stop(words, "?", 0),
    }
}

/// What the test that runs now does and sees. Only one thread runs game code, and nothing holds on to this between calls.
#[cfg(watched)]
pub fn console<R>(with: impl FnOnce(&mut Pretend) -> R) -> R {
    static mut CONSOLE: Option<Pretend> = None;
    with(unsafe { &mut *(&raw mut CONSOLE) }.get_or_insert_with(Pretend::new))
}

/// Where `engine/video.c` hands over.
#[unsafe(no_mangle)]
extern "C" fn porpoise_main(scenes: &'static Scenes) -> ! {
    #[cfg(watched)]
    crate::testing::run_all(scenes);
    #[cfg(not(watched))]
    crate::scene::run(scenes)
}
