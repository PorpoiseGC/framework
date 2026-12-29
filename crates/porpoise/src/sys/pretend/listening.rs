//! The stream of a pretend console. It is heard as fast as on a real one, so it can be full and it can run dry.
use super::console;

const ROOM: usize = 8192; // the same as in engine/stream.c
const UPDATES: f32 = 60.0; // each second

#[derive(Default)]
pub struct Listening {
    rate: f32,
    pushed: usize,
    heard: f32,
    paused: bool,
}

impl Listening {
    /// One update long.
    pub fn go_on(&mut self) {
        if !self.paused {
            self.heard = (self.heard + self.rate / UPDATES).min(self.pushed as f32);
        }
    }
    fn waiting(&self) -> usize {
        self.pushed - self.heard as usize
    }
}

pub fn stream_open(rate: u32) {
    console(|c| c.listening = Listening { rate: rate as f32, ..Listening::default() });
}

pub fn stream_close() {
    stream_open(0);
}

pub fn stream_push(pairs: &[[i16; 2]]) {
    console(|c| {
        c.stream.extend(pairs.iter().map(|[left, _]| left));
        c.listening.pushed += pairs.len();
    });
}

pub fn stream_pause(paused: bool) {
    console(|c| c.listening.paused = paused);
}

pub fn stream_finish() {}

pub fn stream_free_samples() -> usize {
    console(|c| ROOM - c.listening.waiting())
}

pub fn stream_samples_played() -> u32 {
    console(|c| c.listening.heard as u32)
}

pub fn stream_waiting() -> usize {
    console(|c| c.listening.waiting())
}
