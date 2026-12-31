//! Plays one sound after the other. tool/check_console.py measures what comes out.
use porpoise::{
    prelude::*,
    sound::{Samples, Speakers, Tone, Track, chip_load, play_as, set_speakers},
};

const RATE: u32 = 32_000;
const HALF_WAVE: usize = 40; // samples. The tone has 400 waves a second
const LEFT: Tone = Tone { left: 0.5, right: 0.25, behind: 0.0, pitch: 1.0, low_pass: 0.0, echo: 0.0, wait: 0.0 };
const AT_ONCE: usize = 28;

pub struct Sounds {
    tone: Samples,
    held: Option<LoopingSound>,
    many: Vec<LoopingSound>,
    track: Track,
    updates: u32,
}

impl Sounds {
    pub fn new() -> Sounds {
        let wave: Vec<i16> = (0..HALF_WAVE * 2).map(|i| if i < HALF_WAVE { 8000 } else { -8000 }).collect();
        sound_volume(1.0);
        Sounds {
            tone: Samples::new(&wave, RATE).expect("room for a tone"),
            held: None,
            many: Vec::new(),
            track: Track::start("tune.track", 0.0),
            updates: 0,
        }
    }
    fn hold(&mut self, tone: Tone) {
        let held = LoopingSound::start(self.tone.sound(), 0.0);
        held.change(tone);
        self.held = Some(held);
    }
    pub fn update(&mut self) {
        self.updates += 1;
        match self.updates {
            60 => play_as(self.tone.sound(), Tone { left: 0.1, right: 0.1, ..LEFT }),
            90 => self.hold(LEFT),
            150 => self.held = None,
            180 => self.track.volume(0.5),
            540 => {
                set_speakers(Speakers::Surround);
                let behind = Tone::from_direction(vec3(-9.397, 0, -3.42), 10); // at the speaker behind on the left
                self.hold(Tone { low_pass: 0.0, ..behind });
            }
            570 => self.held = None,
            600 => {
                set_speakers(Speakers::Mono);
                self.hold(LEFT);
            }
            630 => self.held = None,
            660 => {
                set_speakers(Speakers::Stereo);
                let sound = self.tone.sound();
                self.many = (0..AT_ONCE).map(|_| LoopingSound::start(sound, 0.002)).collect();
                let busy = Tone { left: 0.002, right: 0.002, pitch: 2.0, low_pass: 5000.0, echo: 0.002, ..LEFT };
                self.many.iter().for_each(|one| one.change(busy));
                chip_load();
            }
            690 => {
                let (load, gaps, error) = (chip_load(), self.track.gaps(), self.track.error());
                log!("sound ends, late {}, gaps {gaps}, {error:?}", load.late);
                log!("busiest {:.2} with {} sounds", load.most, load.voices);
                self.many.clear();
            }
            // Together they are far too loud.
            1020 => {
                let sound = self.tone.sound();
                self.many = (0..10).map(|_| LoopingSound::start(sound, 1.0)).collect();
            }
            1050 => self.many.clear(),
            1080 => self.hold(Tone { low_pass: 200.0, ..LEFT }),
            1110 => self.held = None,
            1140 => play_as(self.tone.sound(), Tone { echo: 1.0, ..LEFT }),
            1500 => log!("the echo is over"),
            _ => {}
        }
    }
}
