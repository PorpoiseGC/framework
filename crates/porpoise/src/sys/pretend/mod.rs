//! A pretend console. Every test thread has its own, and it writes down what a player would see and hear.

mod listening;
mod still;
mod storage;
mod voices;

pub use listening::*;
pub use still::*;
pub use storage::*;
pub use voices::*;

use super::{Pad, Pretend};
use std::{
    cell::RefCell,
    string::{String, ToString},
};

std::thread_local! { static CONSOLE: RefCell<Pretend> = RefCell::new(Pretend::new()); }

pub fn console<R>(with: impl FnOnce(&mut Pretend) -> R) -> R {
    CONSOLE.with(|c| with(&mut c.borrow_mut()))
}

pub fn sin(x: f32) -> f32 {
    x.sin()
}

pub fn cos(x: f32) -> f32 {
    x.cos()
}

pub fn atan2(y: f32, x: f32) -> f32 {
    y.atan2(x)
}

pub fn exp(x: f32) -> f32 {
    x.exp()
}

pub fn sqrt(x: f32) -> f32 {
    x.sqrt()
}

pub fn pads() -> [Pad; 4] {
    console(|c| c.pads)
}

pub fn motor(port: usize, on: bool) {
    console(|c| c.motor[port] = on);
}

pub fn server_request() -> Option<String> {
    console(|c| (!c.requests.is_empty()).then(|| c.requests.remove(0)))
}

pub fn server_respond(data: &[u8]) {
    let page = String::from_utf8_lossy(data).into_owned();
    console(|c| c.pages.push(page));
}

pub fn say(line: &str) {
    console(|c| c.log.push(line.to_string()));
}

#[track_caller]
pub fn stop(message: &str, file: &str, line: u32) -> ! {
    panic!("{message} ({file} line {line})")
}

pub fn attempt(work: &mut dyn FnMut()) -> Result<(), String> {
    work();
    Ok(())
}
