//! The voices of the simulated console. Each plays for as long as on a real one, so all of them can be in use.
use super::console;
use crate::sys::{Mix, Start};

const RATE: f32 = 48000.0 / 65536.0 / 60.0; // samples in an update, for each step of the pitch
const VOICES: usize = 60;

/// The sound that a voice plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    pub name: &'static str,
    pub volume: (i32, i32),
    pub pitch: u32,
    pub repeats: bool,
    pub paused: bool,
    samples_left: f32,
}

pub struct Voices(pub [Option<Voice>; VOICES]);

impl Default for Voices {
    fn default() -> Voices {
        Voices([None; VOICES])
    }
}

impl Voices {
    /// Plays all voices for one update.
    pub fn go_on(&mut self) {
        for place in &mut self.0 {
            *place = place.and_then(|voice| {
                if voice.paused {
                    return Some(voice);
                }
                let samples_left = voice.samples_left - voice.pitch as f32 * RATE;
                (voice.repeats || samples_left > 0.0).then_some(Voice { samples_left, ..voice })
            });
        }
    }
}

pub fn play<const N: usize>(starts: [Start; N]) {
    for Start { voice, sound, mix: Mix { volume, pitch, .. }, repeats, .. } in starts {
        let new = Voice { name: sound.name, volume, pitch, repeats, paused: false, samples_left: sound.length as f32 };
        console(|c| c.voices.0[voice as usize] = Some(new));
    }
}

pub fn voice_change(voice: i32, Mix { volume, pitch, .. }: Mix) {
    console(|c| {
        if let Some(Some(voice)) = c.voices.0.get_mut(voice as usize) {
            (voice.volume, voice.pitch) = (volume, pitch);
        }
    });
}

pub fn voice_pause(voice: i32, paused: bool) {
    console(|c| c.voices.0[voice as usize].as_mut().map(|voice| voice.paused = paused));
}

pub fn silence(voice: i32) {
    console(|c| c.voices.0.get_mut(voice as usize).map(|voice| *voice = None));
}

pub fn busy(voice: i32) -> bool {
    console(|c| c.voices.0.get(voice as usize).is_some_and(Option::is_some))
}
