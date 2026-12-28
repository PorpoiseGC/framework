#![allow(improper_ctypes)] // the engine only passes the list of scenes on
use super::*;
use crate::{
    files::NoFile,
    save::{Card, Label},
    scene::Scenes,
};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use core::{
    alloc::{GlobalAlloc, Layout},
    ffi::{CStr, c_char, c_void},
    fmt::Write,
};

unsafe extern "C" {
    fn eng_frame_begin();
    fn eng_frame_end(background: u32);
    fn eng_tv(shown: *mut i32) -> i32;
    fn eng_microseconds() -> u64;
    fn eng_flat(texture: *const Texture, corners: *const Corner, count: i32, blend: i32);
    fn eng_space(projection: *const [[f32; 4]; 4], light: *const Light);
    fn eng_fog(start: f32, end: f32, near: f32, far: f32, colour: u32);
    fn eng_parts(
        place: *const [[f32; 4]; 3], normals: *const [[f32; 4]; 3], parts: *const Part, count: i32, tint: u32,
        blend: i32,
    );
    fn eng_pads(pads: *mut Pad);
    fn eng_motor(port: i32, on: i32);
    fn eng_play(voice: i32, samples: *const u8, bytes: u32, rate: i32, left: i32, right: i32, forever: i32);
    fn eng_voice_volume(voice: i32, left: i32, right: i32);
    fn eng_voice_stop(voice: i32);
    fn eng_voice_busy(voice: i32) -> i32;
    fn eng_card_read(file: *const c_char, out: *mut *mut u8, bytes: *mut u32) -> i32;
    fn eng_card_write(
        file: *const c_char, title: *const c_char, icon: *const u8, data: *const u8, bytes: u32, anyway: i32,
    );
    fn eng_card_state() -> i32;
    fn eng_file_start(kind: i32, path: *const c_char, data: *const u8, bytes: u32) -> *mut c_void;
    fn eng_card_start(kind: i32, what: *const c_char) -> *mut c_void;
    fn eng_fetch_start(address: *const c_char) -> *mut c_void;
    fn eng_file_state(job: *mut c_void, data: *mut *const u8, bytes: *mut u32) -> i32;
    fn eng_file_end(job: *mut c_void);
    fn eng_flush(memory: *const u8, bytes: u32);
    fn eng_wait_graphics();
    fn eng_stream_open(rate: i32);
    fn eng_stream_close();
    fn eng_stream_room() -> i32;
    fn eng_stream_push(samples: *const i16, count: i32);
    fn eng_stream_pause(paused: i32);
    fn eng_stream_volume(volume: i32);
    fn eng_site_open(port: i32);
    fn eng_site_close();
    fn eng_site_state() -> i32;
    fn eng_site_address() -> *const c_char;
    fn eng_site_visit() -> *const c_char;
    fn eng_site_answer(data: *const u8, bytes: u32);
    fn eng_board(corners: *const [[f32; 3]; 4], part: *const [u16; 4], texture: *const Texture, tint: u32, blend: i32);
    fn eng_stop(message: *const c_char, file: *const c_char, line: i32) -> !;
    fn eng_try(work: extern "C" fn(*mut c_void), with: *mut c_void, problem: *mut c_char, size: i32) -> i32;
    fn eng_say(line: *const c_char);
    fn eng_new_code(fresh: *mut i32) -> *const Scenes;
    fn eng_note() -> *const c_char;
    fn eng_argument(key: *const c_char, out: *mut c_char, size: i32) -> i32;
    fn eng_count(name: *const c_char, value: i32);
    fn eng_zone(name: *const c_char, begin: i32);
    fn eng_memory(bytes: u32, align: u32) -> *mut u8;
    fn eng_free(memory: *mut u8);
    fn sinf(x: f32) -> f32;
    fn atan2f(y: f32, x: f32) -> f32;
    fn cosf(x: f32) -> f32;
    fn sqrtf(x: f32) -> f32;
}

pub fn sin(x: f32) -> f32 {
    unsafe { sinf(x) }
}
pub fn atan2(y: f32, x: f32) -> f32 {
    unsafe { atan2f(y, x) }
}
pub fn cos(x: f32) -> f32 {
    unsafe { cosf(x) }
}
pub fn sqrt(x: f32) -> f32 {
    unsafe { sqrtf(x) }
}
pub fn frame_begin() {
    unsafe { eng_frame_begin() }
}
pub fn frame_end(background: crate::prelude::Colour) {
    unsafe { eng_frame_end(background.0) }
}
pub fn tv() -> (i32, i32) {
    let mut shown = 0;
    let hz = unsafe { eng_tv(&mut shown) };
    (hz, shown)
}
pub fn microseconds() -> u64 {
    unsafe { eng_microseconds() }
}
pub fn flat(texture: *const Texture, corners: &[Corner], blend: i32) {
    unsafe { eng_flat(texture, corners.as_ptr(), corners.len() as i32, blend) }
}
pub fn space(projection: &[[f32; 4]; 4], light: &Light) {
    unsafe { eng_space(projection, light) }
}
pub fn fog(start: f32, end: f32, near: f32, far: f32, colour: u32) {
    unsafe { eng_fog(start, end, near, far, colour) }
}
pub fn parts(place: &[[f32; 4]; 3], normals: &[[f32; 4]; 3], parts: &[Part], tint: u32, blend: i32) {
    unsafe { eng_parts(place, normals, parts.as_ptr(), parts.len() as i32, tint, blend) }
}
pub fn pads() -> [Pad; 4] {
    let mut pads = [Pad::default(); 4];
    unsafe { eng_pads(pads.as_mut_ptr()) }
    pads
}
pub fn motor(port: usize, on: bool) {
    unsafe { eng_motor(port as i32, on as i32) }
}
pub fn play(voice: i32, samples: &'static [u8], rate: i32, volume: i32, forever: bool) {
    unsafe { eng_play(voice, samples.as_ptr(), samples.len() as u32, rate, volume, volume, forever as i32) }
}
pub fn volume(voice: i32, volume: i32) {
    unsafe { eng_voice_volume(voice, volume, volume) }
}
pub fn silence(voice: i32) {
    unsafe { eng_voice_stop(voice) }
}
pub fn busy(voice: i32) -> bool {
    unsafe { eng_voice_busy(voice) != 0 }
}
fn card_says(answer: i32) -> Card {
    [Card::Fine, Card::NoSave, Card::Missing, Card::Full, Card::Damaged, Card::NotACard, Card::Failed, Card::Busy]
        [(answer & 7) as usize]
}
pub fn card_read(label: &Label, into: &mut Vec<u8>) -> Card {
    let (mut data, mut bytes) = (core::ptr::null_mut(), 0);
    let answer = unsafe { eng_card_read(Line::of(label.file).c(), &mut data, &mut bytes) };
    if !data.is_null() {
        unsafe {
            into.extend_from_slice(core::slice::from_raw_parts(data, bytes as usize));
            eng_free(data);
        }
    }
    card_says(answer)
}
pub fn card_write(label: &Label, data: &[u8], anyway: bool) {
    unsafe {
        eng_card_write(
            Line::of(label.file).c(),
            Line::of(label.title).c(),
            label.icon.map_or(core::ptr::null(), |i| i.as_ptr()),
            data.as_ptr(),
            data.len() as u32,
            anyway as i32,
        )
    }
}
pub fn card_state() -> Card {
    card_says(unsafe { eng_card_state() })
}
pub struct Job(*mut c_void);
impl Drop for Job {
    fn drop(&mut self) {
        unsafe { eng_file_end(self.0) }
    }
}
pub fn card_start(kind: i32, what: &str) -> Job {
    Job(unsafe { eng_card_start(kind, Line::of(what).c()) })
}
pub fn fetch_start(address: &str) -> Job {
    Job(unsafe { eng_fetch_start(Line::of(address).c()) })
}
pub fn file_start(kind: i32, path: &str, data: &[u8]) -> Job {
    Job(unsafe { eng_file_start(kind, Line::of(path).c(), data.as_ptr(), data.len() as u32) })
}
pub fn file_state(job: &Job) -> Option<Result<Vec<u8>, NoFile>> {
    let (mut data, mut bytes) = (core::ptr::null(), 0);
    match unsafe { eng_file_state(job.0, &mut data, &mut bytes) } {
        0 => Some(Ok(if data.is_null() {
            Vec::new()
        } else {
            unsafe { core::slice::from_raw_parts(data, bytes as usize) }.to_vec()
        })),
        1 => Some(Err(NoFile::NoCard)),
        2 => Some(Err(NoFile::Missing)),
        3 => Some(Err(NoFile::Failed)),
        _ => None,
    }
}
pub fn flush_memory(at: *const u8, bytes: usize) {
    unsafe { eng_flush(at, bytes as u32) }
}
pub fn wait_graphics() {
    unsafe { eng_wait_graphics() }
}
pub fn stream_open(rate: u32) {
    unsafe { eng_stream_open(rate as i32) }
}
pub fn stream_close() {
    unsafe { eng_stream_close() }
}
pub fn stream_room() -> usize {
    unsafe { eng_stream_room() as usize }
}
pub fn stream_push(samples: &[i16]) -> usize {
    let n = samples.len().min(stream_room());
    unsafe { eng_stream_push(samples.as_ptr(), n as i32) }
    n
}
pub fn stream_pause(paused: bool) {
    unsafe { eng_stream_pause(paused as i32) }
}
pub fn stream_volume(volume: i32) {
    unsafe { eng_stream_volume(volume) }
}
pub fn site_open(port: u16) {
    unsafe { eng_site_open(port as i32) }
}
pub fn site_close() {
    unsafe { eng_site_close() }
}
pub fn site_state() -> i32 {
    unsafe { eng_site_state() }
}
pub fn site_address() -> String {
    unsafe { CStr::from_ptr(eng_site_address()) }.to_str().unwrap_or("").to_string()
}
pub fn site_visit() -> Option<(i32, String)> {
    let asked = unsafe { eng_site_visit() };
    (!asked.is_null()).then(|| (0, String::from_utf8_lossy(unsafe { CStr::from_ptr(asked) }.to_bytes()).into_owned()))
}
pub fn site_answer(_: i32, data: &[u8]) {
    unsafe { eng_site_answer(data.as_ptr(), data.len() as u32) }
}
pub fn board(corners: &[[f32; 3]; 4], part: &[u16; 4], texture: *const Texture, tint: u32, blend: i32) {
    unsafe { eng_board(corners, part, texture, tint, blend) }
}
pub fn new_code() -> Option<(&'static Scenes, bool)> {
    let mut fresh = 0;
    let new = unsafe { eng_new_code(&mut fresh).as_ref() };
    new.map(|new| (new, fresh != 0))
}
pub fn note() -> &'static str {
    unsafe { CStr::from_ptr(eng_note()) }.to_str().unwrap_or("")
}

/// A line on the stack with an end that C understands. Longer ones are cut.
struct Line {
    bytes: [u8; 200],
    used: usize,
}
impl Line {
    fn new() -> Line {
        Line { bytes: [0; 200], used: 0 }
    }
    fn of(words: &str) -> Line {
        let mut line = Line::new();
        let _ = line.write_str(words);
        line
    }
    fn c(&self) -> *const c_char {
        self.bytes.as_ptr() as *const c_char
    }
}
impl Write for Line {
    fn write_str(&mut self, words: &str) -> core::fmt::Result {
        for b in words.bytes() {
            if self.used < 199 {
                self.bytes[self.used] = b;
                self.used += 1;
            }
        }
        Ok(())
    }
}

/// A setting from the Mac, for scripted runs: `./kit flow` can pass some.
pub fn argument(key: &str) -> String {
    let mut out = [0 as c_char; 64];
    unsafe {
        eng_argument(Line::of(key).c(), out.as_mut_ptr(), 64);
        CStr::from_ptr(out.as_ptr())
    }
    .to_str()
    .unwrap_or("")
    .to_string()
}
pub fn say(line: &str) {
    unsafe { eng_say(Line::of(line).c()) }
}
pub fn count(name: &'static str, value: u32) {
    unsafe { eng_count(name_of(name), value as i32) }
}
pub fn zone(name: &'static str, begin: bool) {
    unsafe { eng_zone(name_of(name), begin as i32) }
}
/// The profiler keeps the pointer, so the name has to stay where it is.
fn name_of(name: &'static str) -> *const c_char {
    match name {
        "update" => c"update",
        "draw" => c"draw",
        "batches" => c"batches",
        "corners" => c"corners",
        "models" => c"models",
        "hidden" => c"hidden",
        _ => c"memory",
    }
    .as_ptr()
}
pub fn stop(message: &str, file: &str, line: u32) -> ! {
    unsafe { eng_stop(Line::of(message).c(), Line::of(file).c(), line as i32) }
}

/// Runs the game's code. In a development build, a mistake in it comes back here as words.
pub fn attempt(work: &mut dyn FnMut()) -> Result<(), String> {
    extern "C" fn call(with: *mut c_void) {
        unsafe { (*(with as *mut &mut dyn FnMut()))() }
    }
    let mut problem = [0 as c_char; 200];
    let mut work = work;
    if unsafe { eng_try(call, &mut work as *mut &mut dyn FnMut() as *mut c_void, problem.as_mut_ptr(), 200) } != 0 {
        return Ok(());
    }
    Err(unsafe { CStr::from_ptr(problem.as_ptr()) }.to_str().unwrap_or("Something broke").to_string())
}

/// How often memory was asked for. In the middle of a game this should stay at nothing.
static mut ASKED: u32 = 0;
pub fn asked() -> u32 {
    unsafe { core::mem::take(&mut *(&raw mut ASKED)) }
}

struct Memory;
unsafe impl GlobalAlloc for Memory {
    unsafe fn alloc(&self, want: Layout) -> *mut u8 {
        unsafe {
            ASKED += 1;
            eng_memory(want.size() as u32, want.align() as u32)
        }
    }
    unsafe fn dealloc(&self, old: *mut u8, _: Layout) {
        unsafe { eng_free(old) }
    }
}
#[global_allocator]
static MEMORY: Memory = Memory;

#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    let mut words = Line::new();
    let _ = write!(words, "{}", info.message());
    let words = core::str::from_utf8(&words.bytes[..words.used]).unwrap_or("The program stopped");
    match info.location() {
        Some(at) => stop(words, at.file(), at.line()),
        None => stop(words, "?", 0),
    }
}
#[unsafe(no_mangle)]
extern "C" fn kit_main(scenes: &'static Scenes) -> ! {
    crate::scene::run(scenes)
}
