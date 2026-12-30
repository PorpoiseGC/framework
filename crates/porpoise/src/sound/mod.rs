//! Sounds and music.
mod looping_sound;
pub mod stream;

pub use looping_sound::LoopingSound;

use crate::{state::state, sys};

const MUSIC: i32 = 0; // the voice of the mixer that plays it
const OTHERS: core::ops::Range<i32> = 1..16;
const FULL: f32 = 32768.0; // the mixer's number for as loud as in the file
const PLAIN_PITCH: f32 = 65536.0; // and for `MIXER_RATE` samples a second
const MIXER_RATE: f32 = 48000.0;

/// A sound from the `assets` folder.
#[derive(Clone, Copy, Debug)]
pub struct Sound {
    /// One, or two for left and right.
    pub channels: &'static [Channel],
    /// How many samples, and how many of them are played in a second.
    pub length: u32,
    pub rate: u32,
    /// Where it goes on after its end, when it repeats. Otherwise from the start.
    pub loop_start: Option<u32>,
    pub name: &'static str,
}

/// One channel, packed to about a quarter of its size: 14 samples in 8 bytes.
#[derive(Debug)]
pub struct Channel {
    pub packed: &'static [u8],
    /// Eight pairs of factors, with which a sample is guessed from the two before it.
    pub guesses: [i16; 16],
    /// Those two at `loop_start`.
    pub before: [i16; 2],
}

/// What the mixer has to know to begin.
pub struct Start {
    pub voice: i32,
    pub sound: Sound,
    pub volume: (i32, i32),
    pub pitch: u32,
    pub repeats: bool,
}

impl Start {
    fn new(voice: i32, sound: Sound, volume: f32) -> Start {
        let pitch = (sound.rate as f32 * PLAIN_PITCH / MIXER_RATE) as u32;
        Start { voice, sound, volume: both(volume), pitch, repeats: false }
    }
    fn pitch(mut self, pitch: f32) -> Start {
        self.pitch = (self.pitch as f32 * pitch) as u32;
        self
    }
    fn repeats(mut self) -> Start {
        self.repeats = true;
        self
    }
}

fn both(volume: f32) -> (i32, i32) {
    let volume = (volume.clamp(0.0, 1.0) * FULL) as i32;
    (volume, volume)
}

pub struct Voices {
    pub sound: f32,
    pub music: f32,
    pub(crate) playing: Option<&'static str>,
    /// A bit for each voice that a `LoopingSound` holds.
    held: u32,
    late: u32,
}

impl Default for Voices {
    fn default() -> Voices {
        // Not at full strength, so that many sounds together are not cut off.
        Voices { sound: 0.8, music: 0.5, playing: None, held: 0, late: 0 }
    }
}

impl Voices {
    fn free(&self) -> Option<i32> {
        OTHERS.into_iter().find(|voice| self.held >> voice & 1 == 0 && !sys::busy(*voice))
    }
}

/// Plays a sound once. Up to fifteen at a time; one more is left out.
pub fn play(sound: Sound) {
    play_with(sound, 1.0, 1.0)
}

/// The same, quieter or louder, and higher or lower: 2.0 is twice as high.
pub fn play_with(sound: Sound, volume: f32, pitch: f32) {
    let volume = state().voices.sound * volume;
    #[cfg(watched)]
    sys::note_sound(sound.name, volume);
    if volume <= 0.0 {
        return;
    }
    if let Some(voice) = state().voices.free() {
        sys::play([Start::new(voice, sound, volume).pitch(pitch)]);
    }
}

/// Plays again each time it ends. The same music goes on undisturbed.
pub fn play_music(sound: Sound) {
    let voices = &mut state().voices;
    if voices.playing == Some(sound.name) {
        return;
    }
    voices.playing = Some(sound.name);
    sys::play([Start::new(MUSIC, sound, voices.music).repeats()]);
}

/// Ends the music at once.
pub fn stop_music() {
    state().voices.playing = None;
    sys::silence(MUSIC);
}

/// How loud everything is from now on: 0 is silent, and 1 as loud as in the file.
pub fn sound_volume(volume: f32) {
    state().voices.sound = volume;
}

/// The same for the music.
pub fn music_volume(volume: f32) {
    state().voices.music = volume;
    sys::volume(MUSIC, both(volume));
}

/// How often the mixer came too late since the last time.
pub(crate) fn newly_late() -> u32 {
    let (late, before) = (sys::sound_late(), &mut state().voices.late);
    late - core::mem::replace(before, late)
}

/// Everything falls silent, because the samples may be about to go away.
pub(crate) fn hush() {
    OTHERS.for_each(sys::silence);
    stop_music();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        scene::Scene,
        sys::{Voice, console},
        testing::*,
    };

    /// A quarter of a second.
    const fn beep(name: &'static str) -> Sound {
        Sound { channels: &[], length: 6000, rate: 24000, loop_start: None, name }
    }
    const SHOT: Sound = beep("SHOT");
    const ENGINE: Sound = beep("ENGINE");
    const WIND: Sound = beep("WIND");
    const TUNE: Sound = beep("TUNE");
    const OTHER_TUNE: Sound = beep("OTHER_TUNE");

    const NONE: Vec<&str> = Vec::new();

    struct Quiet;
    impl Scene for Quiet {
        fn draw(&self) {}
    }

    fn voices() -> [Option<Voice>; 16] {
        console(|c| c.voices.0)
    }
    fn playing() -> Vec<&'static str> {
        voices().iter().flatten().map(|voice| voice.name).collect()
    }
    fn voice(sound: Sound) -> Voice {
        *voices().iter().flatten().find(|voice| voice.name == sound.name).expect("this sound plays")
    }

    it!("plays a sound once, as loud and as high as the game wants", {
        start(Quiet);
        play_with(SHOT, 0.5, 2.0);
        let voice = voice(SHOT);
        expect((voice.volume, voice.pitch, voice.repeats)).to_be(((13107, 13107), 65536, false));
        wait(7); // twice as high is twice as short
        expect(playing()).to_be(vec!["SHOT"]);
        wait(1);
        expect(playing()).to_be(NONE);
    });

    it!("plays fifteen sounds at a time, and leaves out one more", {
        start(Quiet);
        play_music(TUNE);
        (0..16).for_each(|_| play(SHOT));
        expect(playing().len()).to_be(16);
        expect(voices()[0].unwrap().name).to_be("TUNE");
    });

    it!("keeps a looping sound until it is dropped, though many others come and go", {
        start(Quiet);
        let engine = LoopingSound::start(ENGINE, 0.25);
        for _ in 0..40 {
            play(SHOT);
            wait(1);
        }
        expect((voice(ENGINE).repeats, voice(ENGINE).volume)).to_be((true, (8192, 8192)));
        engine.stereo_volume(1.0, 0.5);
        expect(voice(ENGINE).volume).to_be((32768, 16384));
        engine.volume(7.0);
        expect(voice(ENGINE).volume).to_be((32768, 32768));
        drop(engine);
        wait(20);
        expect(playing()).to_be(NONE);
        (0..15).for_each(|_| play(SHOT));
        expect(playing().len()).to_be(15); // its voice is free again
    });

    it!("starts all layers of a tune, or none when there are too few voices", {
        start(Quiet);
        let layers = LoopingSound::start_together([ENGINE, WIND], 1.0);
        expect(playing()).to_be(vec!["ENGINE", "WIND"]);
        drop(layers);
        (0..14).for_each(|_| play(SHOT));
        let layers = LoopingSound::start_together([ENGINE, WIND], 1.0);
        expect(playing()).to_be(vec!["SHOT"; 14]);
        layers[0].volume(0.5); // and nothing happens
        drop(layers);
        play(WIND);
        expect(playing().len()).to_be(15);
    });

    it!("repeats music, and does not begin the same music again", {
        start(Quiet);
        play_music(TUNE);
        let first = voice(TUNE);
        expect((first.repeats, first.volume)).to_be((true, (16384, 16384)));
        wait(5);
        let later = voice(TUNE);
        play_music(TUNE);
        expect(voice(TUNE)).to_be(later);
        play_music(OTHER_TUNE);
        expect(playing()).to_be(vec!["OTHER_TUNE"]);
        stop_music();
        expect(playing()).to_be(NONE);
        play_music(OTHER_TUNE);
        hear_music(OTHER_TUNE);
        expect(playing()).to_be(vec!["OTHER_TUNE"]);
    });

    it!("obeys the volume that the player chose", {
        start(Quiet);
        play_music(TUNE);
        music_volume(0.25);
        expect(voice(TUNE).volume).to_be((8192, 8192));
        play_music(OTHER_TUNE);
        expect(voice(OTHER_TUNE).volume).to_be((8192, 8192));
        sound_volume(0.5);
        play_with(SHOT, 0.5, 1.0);
        expect(voice(SHOT).volume).to_be((8192, 8192));
        sound_volume(0.0);
        play(WIND);
        expect(playing()).to_be(vec!["OTHER_TUNE", "SHOT"]);
    });
}
