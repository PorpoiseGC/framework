//! Plays recordings and a track, one after the other. tool/check_console.py measures what comes out.
use porpoise::{
    prelude::*,
    sound::{HeldSound, Recording, Tone, Track, chip_load},
};

const RATE: u32 = 32_000;
const HALF_WAVE: usize = 40; // samples. The tone has 400 waves a second
const SHORT: Tone = Tone { left: 0.1, right: 0.1, pitch: 1.0, low_pass: 0.0, echo: 0.0 };
const LEFT: Tone = Tone { left: 0.5, right: 0.25, pitch: 1.0, low_pass: 0.0, echo: 0.0 };

pub struct Sounds {
    short: Recording,
    tone: Recording,
    ended: Option<HeldSound>,
    held: Option<HeldSound>,
    track: Track,
    updates: u32,
}

impl Sounds {
    pub fn new() -> Sounds {
        let wave: Vec<i16> = (0..HALF_WAVE * 2).map(|i| if i < HALF_WAVE { 8000 } else { -8000 }).collect();
        Sounds {
            short: Recording::new(&wave, RATE, false).expect("room for a short sound"),
            tone: Recording::new(&wave, RATE, true).expect("room for a tone"),
            ended: None,
            held: None,
            track: Track::open("tune.song", RATE),
            updates: 0,
        }
    }
    /// The short sound ends by itself, and the tone gets its voice. What happens to the handle of the short sound must not change the tone.
    pub fn update(&mut self) {
        self.updates += 1;
        self.track.update();
        match self.updates {
            60 => self.ended = Some(HeldSound::start(&self.short, SHORT)),
            90 => self.held = Some(HeldSound::start(&self.tone, LEFT)),
            100 => self.ended.iter_mut().for_each(|sound| sound.change(SHORT)),
            110 => self.ended = None,
            150 => self.held = None,
            180 => self.track.change(0.5, 0.0),
            540 => {
                let load = chip_load();
                log!(
                    "sound ends, chip {}, late {}, gaps {}, {:?}",
                    load.is_chip,
                    load.late,
                    self.track.gaps(),
                    self.track.error()
                );
            }
            _ => {}
        }
    }
}
