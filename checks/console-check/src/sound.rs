//! Plays one sound after the other. tool/check_console.py measures what comes out.
use porpoise::{
    prelude::*,
    sound::{
        Samples, Speakers, Tone, Track, chip_load, is_playing, pause_sounds, play_as, resume_sounds, set_speakers,
        stop_sound,
    },
};

const RATE: u32 = 32_000;
const HALF_WAVE: usize = 40; // samples. The tone has 400 waves a second
const LEFT: Tone = Tone::new().stereo_volume(0.5, 0.25);
const AT_ONCE: usize = 59; // one for each voice, and more than the chip has time for

unsafe extern "C" {
    fn AUDIO_StopDMA();
    fn DSP_Halt();
    fn DSP_ReadMailFrom() -> u32;
    fn DSP_RegisterCallback(callback: Option<extern "C" fn()>) -> Option<extern "C" fn()>;
    fn gettime() -> u64;
    fn LWP_GetSelf() -> u32;
    fn LWP_SetThreadPriority(thread: u32, priority: u32);
}

// Leave one message unread and restore the usual handler for the next interrupt.
extern "C" fn miss_one_reply() {
    unsafe { DSP_RegisterCallback(None) };
}

// Leave the chip waiting for an answer with both mailboxes empty.
extern "C" fn take_reply() {
    unsafe {
        DSP_ReadMailFrom();
        DSP_RegisterCallback(None);
    }
}

const TENTH: u64 = 4_050_000; // a tenth of a second

/// Keeps the mixer's thread from running for longer than the finished blocks last. The sound must fade out, and must not click.
fn be_too_late() {
    unsafe { LWP_SetThreadPriority(LWP_GetSelf(), 120) };
    let start = unsafe { gettime() };
    while unsafe { gettime() } < start + TENTH {}
    unsafe { LWP_SetThreadPriority(LWP_GetSelf(), 64) };
}

pub struct Sounds {
    tone: Samples,
    long: Samples,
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
            long: Samples::new(&wave.repeat(400), RATE).expect("room for a second"),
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
    pub fn one_shot(&mut self) {
        // A 4,500-sample sound ends partway through the last block at this pitch.
        static DATA: porpoise::sys::Aligned<[u8; 2592]> = porpoise::sys::Aligned([10; 2592]);
        static CHANNELS: [porpoise::sound::Channel; 1] =
            [porpoise::sound::Channel { packed: &DATA.0, guesses: [0; 16], before: [0; 2] }];
        let clip = porpoise::sound::Sound {
            channels: &CHANNELS,
            length: 4500,
            rate: 16000,
            loop_start: None,
            name: "short",
            place: 0,
        };
        self.updates += 1;
        match self.updates {
            30 => play_as(clip, LEFT.pitch(0.923)),
            75 => log!("one shot finished {}", !is_playing(clip)),
            90 => self.hold(LEFT),
            120 => self.held = None,
            150 => log!("next voice finished"),
            _ => {}
        }
    }
    pub fn mailbox(&mut self) {
        self.updates += 1;
        match self.updates {
            30 => unsafe { DSP_Halt() },
            100 => self.hold(LEFT),
            130 => self.held = None,
            160 => log!("after halt"),
            _ => {}
        }
    }
    pub fn music(&mut self) {
        self.updates += 1;
        match self.updates {
            30 => self.track.volume(0.5),
            300 => log!("after music gaps {}", self.track.gaps()),
            _ => {}
        }
    }
    pub fn stall(&mut self) {
        self.updates += 1;
        match self.updates {
            30 | 150 | 270 => self.hold(LEFT),
            60 | 180 | 300 => self.held = None,
            90 | 210 => unsafe {
                DSP_RegisterCallback(Some(take_reply));
            },
            330 => {
                log!("mixer reloads {:?}", porpoise::sys::mixer_reloads());
                log!("after two stalls {:?}", porpoise::sound::recoveries());
            }
            _ => {}
        }
    }
    pub fn recovery(&mut self) {
        self.updates += 1;
        match self.updates {
            30 | 150 | 270 => self.hold(LEFT),
            60 | 180 | 300 => self.held = None,
            90 => unsafe { AUDIO_StopDMA() },
            210 => {
                unsafe { DSP_RegisterCallback(Some(miss_one_reply)) };
            }
            330 => log!("finished three tones {:?}", porpoise::sound::recoveries()),
            _ => {}
        }
    }
    pub fn update(&mut self) {
        self.updates += 1;
        match self.updates {
            60 => play_as(self.tone.sound(), Tone::new().volume(0.2)),
            90 => self.hold(LEFT),
            150 => self.held = None,
            180 => self.track.volume(0.5),
            540 => {
                set_speakers(Speakers::Surround);
                let behind = Tone::from_direction(vec3(-9.397, 0, -3.42), 10); // at the speaker behind on the left
                self.hold(behind.low_pass(0.0));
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
                self.many = (0..AT_ONCE).map(|_| LoopingSound::start(sound, 0.001)).collect();
                let busy = Tone::new().volume(0.001).pitch(2.0).low_pass(5000.0).echo(1.0);
                self.many.iter().for_each(|one| one.change(busy));
            }
            670 => _ = chip_load(), // starts a new measurement, while all sounds play
            690 => {
                let (load, gaps, error) = (chip_load(), self.track.gaps(), self.track.error());
                log!("sound ends, late {}, gaps {gaps}, {error:?}", load.late);
                log!("busiest {:.2} with {} sounds", load.most, load.voices);
                self.many.clear();
            }
            // Ten sounds at full volume need the limiter.
            1020 => {
                let sound = self.tone.sound();
                self.many = (0..10).map(|_| LoopingSound::start(sound, 1.0)).collect();
            }
            1050 => self.many.clear(),
            1080 => self.hold(LEFT.low_pass(200.0)),
            1110 => self.held = None,
            1140 => play_as(self.tone.sound(), LEFT.echo(1.0)),
            1500 => log!("the echo is over"),
            // A sound of 1 second pauses after 0.5 seconds, for 0.5 seconds.
            1530 => play_as(self.long.sound(), LEFT),
            1560 => pause_sounds(),
            1590 => resume_sounds(),
            // The same sound stops after 0.5 seconds.
            1650 => play_as(self.long.sound(), LEFT),
            1680 => {
                stop_sound(self.long.sound());
                log!("plays after the stop: {}", is_playing(self.long.sound()));
            }
            1710 => self.hold(LEFT),
            1725 => be_too_late(),
            1770 => {
                self.held = None;
                log!("late on purpose {}", chip_load().late > 0);
            }
            _ => {}
        }
    }
}
