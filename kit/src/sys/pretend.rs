//! A pretend console. Every test thread has its own, and it writes down what a player would see and hear.
use super::*;
use crate::{
    draw::Image,
    files::NoFile,
    math::{Place, Point},
    save::{Card, Label},
};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    fmt::Arguments,
    string::String,
    vec::Vec,
};

#[derive(Default)]
pub struct Pretend {
    pub pads: [Pad; 4],
    pub words: Vec<String>,
    pub pictures: Vec<(usize, [u16; 4], Point)>,
    pub models: Vec<(usize, Place)>,
    pub sounds: Vec<(&'static str, i32)>,
    pub music: bool,
    pub motor: [bool; 4],
    pub card: Vec<u8>,
    pub card_says: Card,
    pub answer: Card,
    pub stream: Vec<i16>,
    pub cards: [Option<Vec<u8>>; 2],
    pub visits: Vec<String>,
    pub pages: Vec<String>,
    pub web: BTreeMap<String, Vec<u8>>,
    pub asked: Vec<(i32, String)>,
    pub log: Vec<String>,
    pub files: Option<BTreeMap<String, Vec<u8>>>,
}
std::thread_local! { static CONSOLE: RefCell<Pretend> = RefCell::new(Pretend::default()); }
impl Pretend {
    pub fn new() -> Pretend {
        Pretend {
            card_says: Card::Fine,
            pads: [Pad { connected: 1, ..Pad::default() }, Pad::default(), Pad::default(), Pad::default()],
            ..Pretend::default()
        }
    }
}
pub fn console<R>(with: impl FnOnce(&mut Pretend) -> R) -> R {
    CONSOLE.with(|c| with(&mut c.borrow_mut()))
}

pub fn note_words(words: Arguments) {
    console(|c| c.words.push(words.to_string()));
}
pub fn note_picture(image: &Image, at: Point) {
    console(|c| c.pictures.push((image.texture as *const Texture as usize, image.part, at)));
}
pub fn note_model(shape: usize, at: Place) {
    console(|c| c.models.push((shape, at)));
}
pub fn note_sound(name: &'static str, volume: i32) {
    console(|c| c.sounds.push((name, volume)));
}

pub fn sin(x: f32) -> f32 {
    x.sin()
}
pub fn atan2(y: f32, x: f32) -> f32 {
    y.atan2(x)
}
pub fn cos(x: f32) -> f32 {
    x.cos()
}
pub fn sqrt(x: f32) -> f32 {
    x.sqrt()
}
pub fn frame_begin() {}
pub fn frame_end(_: crate::prelude::Colour) {}
pub fn tv() -> (i32, i32) {
    (60, 1)
}
pub fn microseconds() -> u64 {
    0
}
pub fn flat(_: *const Texture, _: &[Corner], _: i32) {}
pub fn space(_: &[[f32; 4]; 4], _: &Light) {}
pub fn fog(_: f32, _: f32, _: f32, _: f32, _: u32) {}
pub fn parts(_: &[[f32; 4]; 3], _: &[[f32; 4]; 3], _: &[Part], _: u32, _: i32) {}
pub fn pads() -> [Pad; 4] {
    console(|c| c.pads)
}
pub fn motor(port: usize, on: bool) {
    console(|c| c.motor[port] = on);
}
pub fn play(voice: i32, _: &'static [u8], _: i32, _: i32, _: bool) {
    if voice == 0 {
        console(|c| c.music = true);
    }
}
pub fn volume(_: i32, _: i32) {}
pub fn silence(voice: i32) {
    if voice == 0 {
        console(|c| c.music = false);
    }
}
pub fn busy(_: i32) -> bool {
    false
}
pub fn card_read(_: &Label, into: &mut Vec<u8>) -> Card {
    console(|c| match c.card_says {
        Card::Fine if c.card.is_empty() => Card::NoSave,
        Card::Fine => {
            into.extend(&c.card);
            Card::Fine
        }
        other => other,
    })
}
pub fn card_write(_: &Label, data: &[u8], anyway: bool) {
    console(|c| {
        c.answer = if c.card_says == Card::Damaged && anyway { Card::Fine } else { c.card_says };
        if c.answer == Card::Fine {
            c.card_says = Card::Fine;
            c.card = data.to_vec();
        }
    })
}
pub fn card_state() -> Card {
    console(|c| c.answer)
}
/// The pretend card answers at the third question, so that a game has to wait for it.
pub struct Job {
    left: Cell<u8>,
    answer: Result<Vec<u8>, NoFile>,
}
pub fn card_start(kind: i32, what: &str) -> Job {
    file_start(kind, what, &[])
}
pub fn fetch_start(address: &str) -> Job {
    file_start(20, address, &[])
}
pub fn file_start(kind: i32, path: &str, data: &[u8]) -> Job {
    if kind >= 10 {
        let answer = console(|c| {
            c.asked.push((kind, path.to_string()));
            match kind {
                20 => c.web.get(path).cloned().ok_or(NoFile::Missing),
                10 => c.cards[path.starts_with('B') as usize].clone().ok_or(NoFile::NoCard),
                _ => Ok(Vec::new()),
            }
        });
        return Job { left: Cell::new(3), answer };
    }
    let answer = console(|c| {
        let files = c.files.as_mut().ok_or(NoFile::NoCard)?;
        match kind {
            0 => files.get(path).cloned().ok_or(NoFile::Missing),
            3 => {
                let all = files.get(path).ok_or(NoFile::Missing)?;
                let two = |i: usize| u32::from_ne_bytes(data[i..i + 4].try_into().unwrap()) as usize;
                let from = two(0).min(all.len());
                Ok(all[from..(from + two(4)).min(all.len())].to_vec())
            }
            1 => {
                let inside = if path.is_empty() { String::new() } else { format!("{}/", path.trim_end_matches('/')) };
                let mut names: Vec<String> = files
                    .keys()
                    .filter_map(|f| f.strip_prefix(&inside))
                    .map(|f| f.split_inclusive('/').next().unwrap().to_string())
                    .collect();
                names.dedup();
                if names.is_empty() { Err(NoFile::Missing) } else { Ok(names.join("\n").into_bytes()) }
            }
            _ => {
                files.insert(path.to_string(), data.to_vec());
                Ok(Vec::new())
            }
        }
    });
    Job { left: Cell::new(3), answer }
}
pub fn file_state(job: &Job) -> Option<Result<Vec<u8>, NoFile>> {
    job.left.set(job.left.get().saturating_sub(1));
    (job.left.get() == 0).then(|| job.answer.clone())
}
pub fn flush_memory(_: *const u8, _: usize) {}
pub fn wait_graphics() {}
pub fn stream_open(_: u32) {
    console(|c| c.stream.clear());
}
pub fn stream_close() {}
pub fn stream_room() -> usize {
    1024
}
pub fn stream_push(samples: &[i16]) -> usize {
    let n = samples.len().min(1024);
    console(|c| c.stream.extend(&samples[..n]));
    n
}
pub fn stream_pause(_: bool) {}
pub fn stream_volume(_: i32) {}
pub fn site_open(_: u16) {}
pub fn site_close() {}
pub fn site_state() -> i32 {
    1
}
pub fn site_address() -> String {
    "192.168.1.20".into()
}
pub fn site_visit() -> Option<(i32, String)> {
    console(|c| if c.visits.is_empty() { None } else { Some((0, c.visits.remove(0))) })
}
pub fn site_answer(_: i32, data: &[u8]) {
    let page = String::from_utf8_lossy(data).into_owned();
    console(|c| c.pages.push(page));
}
pub fn board(_: &[[f32; 3]; 4], _: &[u16; 4], _: *const Texture, _: u32, _: i32) {}
pub fn new_code() -> Option<(&'static crate::scene::Scenes, bool)> {
    None
}
pub fn note() -> &'static str {
    ""
}
pub fn say(line: &str) {
    console(|c| c.log.push(line.to_string()));
}
pub fn count(_: &'static str, _: u32) {}
pub fn zone(_: &'static str, _: bool) {}
#[track_caller]
pub fn stop(message: &str, file: &str, line: u32) -> ! {
    panic!("{message} ({file} line {line})")
}
pub fn attempt(work: &mut dyn FnMut()) -> Result<(), String> {
    work();
    Ok(())
}
pub fn asked() -> u32 {
    0
}
pub fn argument(_: &str) -> String {
    String::new()
}
