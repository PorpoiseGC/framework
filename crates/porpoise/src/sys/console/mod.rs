//! The real console. All unsafe calls into the engine are in this folder.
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
use core::{
    ffi::{c_char, c_void},
    fmt::Write,
};

unsafe extern "C" {
    fn eng_microseconds() -> u64;
    fn eng_pads(pads: *mut Pad);
    fn eng_motor(port: i32, on: i32);
    fn eng_quit();
    fn eng_reset_was_pressed() -> i32;
    fn eng_free(memory: *mut u8);
    fn eng_background(work: extern "C" fn(*mut c_void), with: *mut c_void) -> bool;
    fn atan2f(y: f32, x: f32) -> f32;
    fn expf(x: f32) -> f32;
    fn powf(base: f32, x: f32) -> f32;
}

pub fn atan2(y: f32, x: f32) -> f32 {
    unsafe { atan2f(y, x) }
}

pub fn quit() {
    unsafe { eng_quit() }
}

/// Returns `true` once after the player pressed Reset, or held START and Z in a program whose launcher asked for that. Call it in each frame: two seconds after a press without a call, the engine ends the program.
pub fn reset_was_pressed() -> bool {
    unsafe { eng_reset_was_pressed() != 0 }
}

pub fn exp(x: f32) -> f32 {
    unsafe { expf(x) }
}

pub fn pow(base: f32, x: f32) -> f32 {
    unsafe { powf(base, x) }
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

/// Runs `work` in a thread that gets the processor while the game waits for the TV. Gives it back if there is no memory for a thread.
pub fn background(work: super::Work) -> Result<(), super::Work> {
    use alloc::boxed::Box;
    extern "C" fn run(with: *mut c_void) {
        let work = unsafe { Box::from_raw(with as *mut super::Work) };
        work()
    }
    let with = Box::into_raw(Box::new(work));
    if unsafe { eng_background(run, with as *mut c_void) } {
        return Ok(());
    }
    Err(*unsafe { Box::from_raw(with) })
}

/// A text for C on the stack, with a 0 at its end. A text longer than 255 bytes is cut.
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

/// The input and the output of the current test. Only one thread runs game code, and nothing keeps a reference between calls.
#[cfg(watched)]
pub fn console<R>(with: impl FnOnce(&mut Pretend) -> R) -> R {
    static mut CONSOLE: Option<Pretend> = None;
    with(unsafe { &mut *(&raw mut CONSOLE) }.get_or_insert_with(Pretend::new))
}

/// The start of the Rust code. `engine/video.c` calls it.
#[unsafe(no_mangle)]
extern "C" fn porpoise_main(scenes: &'static Scenes) -> ! {
    #[cfg(watched)]
    crate::testing::run_all(scenes);
    #[cfg(not(watched))]
    crate::scene::run(scenes)
}
