//! Plays sounds that used to click, to be cut off or to stay silent. tool/check_console.py measures what comes out.
use crate::*;
use core::f32::consts::TAU;
use porpoise::sound::{Samples, Tone, all_sounds, is_playing};

const RATE: u32 = 32_000;
const WAVE: usize = 160; // samples. The tones have 200 waves a second
const EVERY: usize = 6; // updates between two of the short sounds
const FIRST: usize = 300; // the update with the first of them

include!(concat!(env!("OUT_DIR"), "/many.rs"));

pub struct Edges {
    soft: Samples,
    hard: Samples,
    held: Vec<LoopingSound>,
    updates: usize,
    silent: usize,
}

impl Edges {
    pub fn new() -> Edges {
        let soft: Vec<i16> = (0..WAVE).map(|i| (8000.0 * sin(i as f32 / WAVE as f32 * TAU)) as i16).collect();
        let hard: Vec<i16> = (0..WAVE).map(|i| if i < WAVE / 2 { 8000 } else { -8000 }).collect();
        sound_volume(1.0);
        Edges {
            soft: Samples::new(&soft, RATE).expect("room for a tone"),
            hard: Samples::new(&hard, RATE).expect("room for a tone"),
            held: Vec::new(),
            updates: 0,
            silent: 0,
        }
    }

    pub fn update(&mut self) {
        self.updates += 1;
        match self.updates {
            // A low-pass starts and ends twice while a tone plays: first for all sounds, then for the tone.
            30 => self.held.push(LoopingSound::start(self.soft.sound(), 1.0)),
            60 | 120 => all_sounds(1.0, 500.0),
            90 | 150 => all_sounds(1.0, 0.0),
            180 => self.held[0].change(Tone::new().low_pass(500.0)),
            210 => self.held.clear(),
            // Eight sounds at full volume start together.
            240 => self.held = (0..8).map(|_| LoopingSound::start(self.hard.sound(), 1.0)).collect(),
            270 => self.held.clear(),
            _ => {}
        }
        // More different sounds than Porpoise keeps copies of, one after the other, and then the first one again.
        let Some(since) = self.updates.checked_sub(FIRST) else { return };
        let number = since / EVERY;
        if number > MANY.len() {
            if since == (MANY.len() + 1) * EVERY {
                log!("edges end, {} of {} sounds were silent", self.silent, MANY.len() + 1);
            }
            return;
        }
        let sound = MANY[number % MANY.len()];
        match since % EVERY {
            0 => play(sound),
            1 => self.silent += !is_playing(sound) as usize,
            _ => {}
        }
    }
}
