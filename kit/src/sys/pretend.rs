//! A pretend console. Every test thread has its own, and it writes down what a player would see and hear.
use super::*;
use crate::{files::NoFile, save::{Card, Label}, draw::Image, math::{Place, Point}};
use std::{cell::{Cell, RefCell}, collections::BTreeMap, fmt::Arguments, string::String, vec::Vec};

#[derive(Default)]
pub struct Pretend { pub pads: [Pad; 4], pub words: Vec<String>, pub pictures: Vec<(usize, [u16; 4], Point)>, pub models: Vec<(usize, Place)>, pub sounds: Vec<(&'static str, i32)>, pub music: bool, pub motor: [bool; 4], pub card: Vec<u8>, pub card_says: Card, pub answer: Card, pub log: Vec<String>, pub files: Option<BTreeMap<String, Vec<u8>>> }
std::thread_local! { static CONSOLE: RefCell<Pretend> = RefCell::new(Pretend::default()); }
impl Pretend { pub fn new() -> Pretend { Pretend { card_says: Card::Fine, pads: [Pad { connected: 1, ..Pad::default() }, Pad::default(), Pad::default(), Pad::default()], ..Pretend::default() } } }
pub fn console<R>(with: impl FnOnce(&mut Pretend) -> R) -> R { CONSOLE.with(|c| with(&mut c.borrow_mut())) }

pub fn note_words(words: Arguments) { console(|c| c.words.push(words.to_string())); }
pub fn note_picture(image: &Image, at: Point) { console(|c| c.pictures.push((image.texture as *const Texture as usize, image.part, at))); }
pub fn note_model(shape: usize, at: Place) { console(|c| c.models.push((shape, at))); }
pub fn note_sound(name: &'static str, volume: i32) { console(|c| c.sounds.push((name, volume))); }

pub fn sin(x: f32) -> f32 { x.sin() }
pub fn atan2(y: f32, x: f32) -> f32 { y.atan2(x) }
pub fn cos(x: f32) -> f32 { x.cos() }
pub fn sqrt(x: f32) -> f32 { x.sqrt() }
pub fn frame_begin() {}
pub fn frame_end(_: crate::prelude::Colour) {}
pub fn tv() -> (i32, i32) { (60, 1) }
pub fn microseconds() -> u64 { 0 }
pub fn flat(_: *const Texture, _: &[Corner], _: i32) {}
pub fn space(_: &[[f32; 4]; 4], _: &Light) {}
pub fn fog(_: f32, _: f32, _: f32, _: f32, _: u32) {}
pub fn parts(_: &[[f32; 4]; 3], _: &[[f32; 4]; 3], _: &[Part], _: u32, _: i32) {}
pub fn pads() -> [Pad; 4] { console(|c| c.pads) }
pub fn motor(port: usize, on: bool) { console(|c| c.motor[port] = on); }
pub fn play(voice: i32, _: &'static [u8], _: i32, _: i32, _: bool) { if voice == 0 { console(|c| c.music = true); } }
pub fn volume(_: i32, _: i32) {}
pub fn silence(voice: i32) { if voice == 0 { console(|c| c.music = false); } }
pub fn busy(_: i32) -> bool { false }
pub fn card_read(_: &Label, into: &mut Vec<u8>) -> Card { console(|c| match c.card_says { Card::Fine if c.card.is_empty() => Card::NoSave, Card::Fine => { into.extend(&c.card); Card::Fine } other => other }) }
pub fn card_write(_: &Label, data: &[u8], anyway: bool) { console(|c| { c.answer = if c.card_says == Card::Damaged && anyway { Card::Fine } else { c.card_says }; if c.answer == Card::Fine { c.card_says = Card::Fine; c.card = data.to_vec(); } }) }
pub fn card_state() -> Card { console(|c| c.answer) }
/// The pretend card answers at the third question, so that a game has to wait for it.
pub struct Job { left: Cell<u8>, answer: Result<Vec<u8>, NoFile> }
pub fn file_start(kind: i32, path: &str, data: &[u8]) -> Job {
    let answer = console(|c| { let files = c.files.as_mut().ok_or(NoFile::NoCard)?; match kind {
        0 => files.get(path).cloned().ok_or(NoFile::Missing),
        1 => { let inside = if path.is_empty() { String::new() } else { format!("{}/", path.trim_end_matches('/')) }; let mut names: Vec<String> = files.keys().filter_map(|f| f.strip_prefix(&inside)).map(|f| f.split_inclusive('/').next().unwrap().to_string()).collect(); names.dedup(); if names.is_empty() { Err(NoFile::Missing) } else { Ok(names.join("\n").into_bytes()) } }
        _ => { files.insert(path.to_string(), data.to_vec()); Ok(Vec::new()) } } });
    Job { left: Cell::new(3), answer }
}
pub fn file_state(job: &Job) -> Option<Result<Vec<u8>, NoFile>> { job.left.set(job.left.get().saturating_sub(1)); (job.left.get() == 0).then(|| job.answer.clone()) }
pub fn flush_memory(_: *const u8, _: usize) {}
pub fn wait_graphics() {}
pub fn new_code() -> Option<(&'static crate::scene::Scenes, bool)> { None }
pub fn note() -> &'static str { "" }
pub fn say(line: &str) { console(|c| c.log.push(line.to_string())); }
pub fn count(_: &'static str, _: u32) {}
pub fn zone(_: &'static str, _: bool) {}
#[track_caller] pub fn stop(message: &str, file: &str, line: u32) -> ! { panic!("{message} ({file} line {line})") }
pub fn attempt(work: &mut dyn FnMut()) -> Result<(), String> { work(); Ok(()) }
pub fn asked() -> u32 { 0 }
pub fn argument(_: &str) -> String { String::new() }
