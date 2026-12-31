//! The voices of the simulated console. Each plays for as long as on a real one, so all of them can be in use.
use super::console;
use crate::sound::Start;

const RATE: f32 = 48000.0 / 65536.0 / 60.0; // samples in an update, for each step of the pitch

/// The sound that a voice plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    pub name: &'static str,
    pub volume: (i32, i32),
    pub pitch: u32,
    pub repeats: bool,
    samples_left: f32,
}

#[derive(Default)]
pub struct Voices(pub [Option<Voice>; 16]);

impl Voices {
    /// Plays all voices for one update.
    pub fn go_on(&mut self) {
        for place in &mut self.0 {
            *place = place.and_then(|voice| {
                let samples_left = voice.samples_left - voice.pitch as f32 * RATE;
                (voice.repeats || samples_left > 0.0).then_some(Voice { samples_left, ..voice })
            });
        }
    }
}

pub fn play<const N: usize>(starts: [Start; N]) {
    for Start { voice, sound, volume, pitch, repeats } in starts {
        let new = Voice { name: sound.name, volume, pitch, repeats, samples_left: sound.length as f32 };
        console(|c| c.voices.0[voice as usize] = Some(new));
    }
}

pub fn volume(voice: i32, volume: (i32, i32)) {
    console(|c| {
        if let Some(voice) = &mut c.voices.0[voice as usize] {
            voice.volume = volume;
        }
    });
}

pub fn silence(voice: i32) {
    console(|c| c.voices.0.get_mut(voice as usize).map(|voice| *voice = None));
}

pub fn busy(voice: i32) -> bool {
    console(|c| c.voices.0.get(voice as usize).is_some_and(Option::is_some))
}
