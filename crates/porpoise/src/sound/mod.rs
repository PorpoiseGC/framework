//! Play sounds and music.
mod looping_sound;
mod samples;
pub mod stream;
mod tone;
mod track;

pub use looping_sound::LoopingSound;
pub use samples::Samples;
pub use tone::{Speakers, Tone};
pub use track::Track;

use crate::{state::state, sys};
use alloc::vec::Vec;

const MUSIC: i32 = 0; // the voice of the mixer for music
const OTHERS: core::ops::Range<i32> = 1..44; // the last 4 are for tracks
/// The sides of sounds that the sound chip has time for, beside the music and four tracks. A sound with two channels has two.
const MOST_SIDES: usize = 28;
const FULL: f32 = 32768.0; // the mixer's number for volume 1.0
const PLAIN_PITCH: f32 = 65536.0; // the mixer's number for a sound with `MIXER_RATE`
const MIXER_RATE: f32 = 48000.0; // samples per second

/// A sound from the folder `assets`, where `coin.wav` is `COIN`, or from [`Samples`] that your code calculated.
///
/// Use it with [`play`], [`play_music`] or [`LoopingSound`].
#[derive(Clone, Copy, Debug)]
pub struct Sound {
    /// The packed data: one channel, or two for left and right.
    pub channels: &'static [Channel],
    /// The length in samples of one channel.
    pub length: u32,
    /// The number of samples per second.
    pub rate: u32,
    /// The sample where each repeat starts, or `None` for the beginning. It comes from the loop point of the WAV file.
    pub loop_start: Option<u32>,
    /// The name of the file in lower case, without its ending.
    pub name: &'static str,
    /// Where [`Samples`] are in sound memory, or 0 for a sound from `assets`.
    pub place: u32,
}

/// One channel as ADPCM: 14 samples in 8 bytes, about a quarter of the original size.
#[derive(Debug)]
pub struct Channel {
    pub packed: &'static [u8],
    /// Eight pairs of ADPCM coefficients. They predict a sample from the two before it.
    pub guesses: [i16; 16],
    /// The two samples before `loop_start`.
    pub before: [i16; 2],
}

impl Sound {
    fn sides(&self) -> usize {
        self.channels.len().max(1)
    }
}

pub struct Voices {
    pub sound: f32,
    pub music: f32,
    pub(crate) playing: Option<Sound>,
    speakers: Option<Speakers>,
    others: [Voice; OTHERS.end as usize],
    tracks: Vec<track::Reader>,
    next_track: u32,
    late: u32,
}

/// The sound that a voice plays, or played last.
#[derive(Clone, Copy, Default)]
struct Voice {
    loud: f32,
    sides: usize,
    /// A `LoopingSound` has it.
    is_held: bool,
}

impl Default for Voices {
    fn default() -> Voices {
        // Below 1.0, so that many sounds together do not clip.
        Voices {
            sound: 0.8,
            music: 0.5,
            playing: None,
            speakers: None,
            others: [Voice::default(); OTHERS.end as usize],
            tracks: Vec::new(),
            next_track: 0,
            late: 0,
        }
    }
}

impl Voices {
    fn plays(&self) -> impl Iterator<Item = (i32, Voice)> + '_ {
        OTHERS.map(|number| (number, self.others[number as usize])).filter(|(number, _)| sys::busy(*number))
    }
    /// Finds room for a sound this loud, and stops the quietest sounds that are quieter if there is none. Returns `false`, and stops nothing, when that is not enough.
    fn make_room(&mut self, sides: usize, loud: f32) -> bool {
        // A looping sound that is silent now costs the chip nothing.
        let used: usize = self.plays().filter(|(_, voice)| voice.loud > 0.0).map(|(_, voice)| voice.sides).sum();
        let mut missing = (used + sides).saturating_sub(MOST_SIDES);
        let mut quieter: Vec<_> = self.plays().filter(|(_, voice)| !voice.is_held && voice.loud < loud).collect();
        if missing > quieter.iter().map(|(_, voice)| voice.sides).sum() {
            return false;
        }
        quieter.sort_by(|(_, a), (_, b)| a.loud.total_cmp(&b.loud));
        for (number, voice) in quieter {
            if missing == 0 {
                break;
            }
            sys::silence(number);
            missing = missing.saturating_sub(voice.sides);
        }
        true
    }
    fn take(&mut self, voice: Voice) -> Option<i32> {
        let number = OTHERS.into_iter().find(|number| !self.others[*number as usize].is_held && !sys::busy(*number))?;
        self.others[number as usize] = voice;
        Some(number)
    }
    fn release(&mut self, number: i32) {
        self.others[number as usize].is_held = false;
    }
}

/// Starts these sounds at the same moment. Returns their voices, or `None` without room for all of them. With `repeats`, the caller must release the voices.
fn begin<const N: usize>(sounds: [Sound; N], tone: Tone, repeats: bool) -> Option<[i32; N]> {
    let voices = &mut state().voices;
    let loud = tone.left.max(tone.right).max(tone.echo);
    let sides = if loud > 0.0 { sounds.iter().map(Sound::sides).sum() } else { 0 };
    // Music without some of its layers would sound wrong, so layers come before all that does not repeat.
    if !voices.make_room(sides, if N > 1 { f32::INFINITY } else { loud }) {
        return None;
    }
    let numbers = sounds.map(|sound| voices.take(Voice { loud, sides: sound.sides(), is_held: true }));
    let is_enough = numbers.iter().all(Option::is_some);
    if !repeats || !is_enough {
        numbers.into_iter().flatten().for_each(|number| voices.release(number));
    }
    if !is_enough {
        return None;
    }
    let numbers = numbers.map(Option::unwrap_or_default);
    sys::play::<N>(core::array::from_fn(|i| sys::Start {
        voice: numbers[i],
        sound: sounds[i],
        mix: mix(sounds[i], tone),
        wait: (tone.wait.max(0.0) * 1000.0) as u32,
        repeats,
    }));
    Some(numbers)
}

fn change(number: i32, sound: Sound, tone: Tone) {
    let (voices, loud) = (&mut state().voices, tone.left.max(tone.right).max(tone.echo));
    if loud > 0.0 && voices.others[number as usize].loud <= 0.0 {
        voices.make_room(sound.sides(), f32::INFINITY); // it was silent and did not count
    }
    voices.others[number as usize].loud = loud;
    sys::voice_change(number, mix(sound, tone));
}

fn mix(sound: Sound, tone: Tone) -> sys::Mix {
    mix_of(tone, tone::sides(tone, speakers(), sound.sides() > 1), sound.rate)
}

fn mix_of(tone: Tone, (left, right): (f32, f32), rate: u32) -> sys::Mix {
    let whole = |volume: f32| (volume.clamp(-2.0, 2.0) * FULL) as i32;
    sys::Mix {
        volume: (whole(left), whole(right)),
        echo: whole(tone.echo),
        pitch: (rate as f32 * tone.pitch * PLAIN_PITCH / MIXER_RATE) as u32,
        low_pass: tone.low_pass as i32,
    }
}

fn plain(volume: f32) -> Tone {
    let volume = volume.clamp(0.0, 1.0);
    Tone { left: volume, right: volume, ..Tone::default() }
}

/// Plays a sound once.
///
/// Up to 28 sounds play at the same time, and a sound with two channels counts as two. If there are more, the loudest are heard: a new sound takes the place of the quietest one, or is left out if it is the quietest itself. To change the volume or the pitch, use [`play_with`].
pub fn play(sound: Sound) {
    play_with(sound, 1.0, 1.0)
}

/// Plays a sound once, with a volume and a pitch.
///
/// `volume` goes from 0.0 (silent) to 1.0 (as loud as the file). It is multiplied by the volume from [`sound_volume`], and the result is at most 1.0. `pitch` is a factor above 0: 2.0 is one octave higher and takes half the time, and 0.5 is one octave lower.
///
/// # Examples
/// ```ignore
/// play_with(COIN, 0.8, random(0.9, 1.1)); // a little different each time
/// ```
pub fn play_with(sound: Sound, volume: f32, pitch: f32) {
    once(sound, Tone { pitch, ..plain(state().voices.sound * volume) });
}

/// Plays a sound once, with everything that a [`Tone`] sets.
///
/// That is the volume of each speaker, a place in the world, the pitch, a low-pass, an echo and a wait. The volumes are multiplied by the volume from [`sound_volume`].
///
/// # Examples
/// ```ignore
/// use porpoise::sound::{Tone, play_as};
///
/// let camera = Camera::new(vec3(0, 2, 6), vec3(0, 2, 0));
/// play_as(COIN, Tone::from_place(&camera, vec3(3, 0, 0), 10));
/// ```
pub fn play_as(sound: Sound, tone: Tone) {
    let volume = state().voices.sound;
    once(sound, Tone { left: tone.left * volume, right: tone.right * volume, echo: tone.echo * volume, ..tone });
}

fn once(sound: Sound, tone: Tone) {
    let loud = tone.left.max(tone.right);
    #[cfg(watched)]
    sys::note_sound(sound.name, loud);
    if loud > 0.0 || tone.echo > 0.0 {
        begin([sound], tone, false);
    }
}

/// Plays music, and repeats it until [`stop_music`].
///
/// The music goes on when the scene changes. Other music replaces it. If this music already plays, nothing happens, so you can call this in `enter` of every scene. For music that is too long for the memory, use a [`Track`].
pub fn play_music(sound: Sound) {
    let voices = &mut state().voices;
    if voices.playing.is_some_and(|playing| (playing.name, playing.place) == (sound.name, sound.place)) {
        return;
    }
    voices.playing = Some(sound);
    let mix = mix(sound, plain(voices.music));
    sys::play([sys::Start { voice: MUSIC, sound, mix, wait: 0, repeats: true }]);
}

/// Stops the music at once.
pub fn stop_music() {
    state().voices.playing = None;
    sys::silence(MUSIC);
}

/// Sets the volume of all sounds that [`play`], [`play_with`] and [`play_as`] start after this call.
///
/// `volume` goes from 0.0 (silent) to 1.0 (as loud as the file). At the start it is 0.8. Music, a [`LoopingSound`] and sounds that already play do not change.
pub fn sound_volume(volume: f32) {
    state().voices.sound = volume;
}

/// Sets the volume of the music, also of music that already plays.
///
/// `volume` goes from 0.0 (silent) to 1.0 (as loud as the file), and values outside are moved to the nearest end. At the start it is 0.5. A [`Track`] has a volume of its own.
pub fn music_volume(volume: f32) {
    let voices = &mut state().voices;
    voices.music = volume;
    if let Some(sound) = voices.playing {
        sys::voice_change(MUSIC, mix(sound, plain(volume)));
    }
}

/// Sets the volume and the low-pass of all sounds together, as in a pause or under water.
///
/// The low-pass is in Hz, and 0.0 leaves the sounds as they are. Music, a [`Track`] and a [`Stream`](stream::Stream) do not change.
pub fn all_sounds(volume: f32, low_pass: f32) {
    sys::all_sounds((volume.clamp(0.0, 1.0) * FULL) as i32, low_pass as i32);
}

/// Returns the speakers for which Porpoise mixes. At the start this is `Mono` or `Stereo`, as the player chose in the settings of the console.
pub fn speakers() -> Speakers {
    *state().voices.speakers.get_or_insert_with(|| if sys::is_mono() { Speakers::Mono } else { Speakers::Stereo })
}

/// Sets the speakers that the player has. Sounds that already play move to their new place when you change them.
///
/// # Examples
/// ```ignore
/// use porpoise::sound::{Speakers, set_speakers};
///
/// set_speakers(Speakers::Surround);
/// ```
pub fn set_speakers(speakers: Speakers) {
    state().voices.speakers = Some(speakers);
    sys::set_mono(speakers == Speakers::Mono);
}

/// How the mixing goes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChipLoad {
    /// Whether the sound chip mixes. In Dolphin's fast sound mode the processor does.
    pub is_chip: bool,
    /// The longest time for a block since the last call, where 1.0 is all the time there is.
    pub most: f32,
    /// Blocks that came too late since the start. They were silent.
    pub late: u32,
    /// Sounds that play, without the music and the tracks.
    pub voices: u32,
    /// Bytes of sound memory that are free.
    pub memory_left: u32,
}

/// Returns how the mixing goes.
pub fn chip_load() -> ChipLoad {
    let (is_chip, most) = sys::chip_load();
    let voices = state().voices.plays().count() as u32;
    ChipLoad { is_chip, most, late: sys::sound_late(), voices, memory_left: sys::sound_memory_left() }
}

/// Reads on in every track.
pub(crate) fn update() {
    state().voices.tracks.iter_mut().for_each(track::Reader::update);
}

/// Returns how many blocks the mixer delivered too late since the last call.
pub(crate) fn newly_late() -> u32 {
    let (late, before) = (sys::sound_late(), &mut state().voices.late);
    late - core::mem::replace(before, late)
}

/// Stops every sound, because new code can replace the memory with the samples.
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

    /// A sound of a quarter of a second.
    const fn beep(name: &'static str) -> Sound {
        Sound { channels: &[], length: 6000, rate: 24000, loop_start: None, name, place: 0 }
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

    fn voices() -> [Option<Voice>; 44] {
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
        wait(7); // at double pitch, a sound lasts half as long
        expect(playing()).to_be(vec!["SHOT"]);
        wait(1);
        expect(playing()).to_be(NONE);
    });

    it!("plays as many sounds as the chip has time for, and leaves out one more", {
        start(Quiet);
        play_music(TUNE);
        (0..29).for_each(|_| play(SHOT));
        expect(playing().len()).to_be(29);
        expect(voices()[0].unwrap().name).to_be("TUNE");
    });

    it!("gives a loud sound the place of the quietest", {
        start(Quiet);
        (0..27).for_each(|_| play(SHOT));
        play_with(WIND, 0.2, 1.0);
        play_with(ENGINE, 0.1, 1.0); // quieter than all, so it is left out
        expect(playing().contains(&"ENGINE")).to_be(false);
        play_with(ENGINE, 0.5, 1.0);
        expect((playing().contains(&"ENGINE"), playing().contains(&"WIND"))).to_be((true, false));
        expect(playing().len()).to_be(28);
        play(WIND); // now all the others are as loud or louder, but the engine
        expect((playing().contains(&"ENGINE"), playing().contains(&"WIND"))).to_be((false, true));
    });

    it!("counts a sound with two channels as two, and stops nothing in vain", {
        const SIDE: Channel = Channel { packed: &[], guesses: [0; 16], before: [0; 2] };
        const WIDE: Sound = Sound { channels: &[SIDE, SIDE], ..beep("WIDE") };
        start(Quiet);
        (0..15).for_each(|_| play(WIDE));
        expect(playing().len()).to_be(14);
        let held: Vec<_> = (0..13).map(|_| WIDE).map(|sound| LoopingSound::start(sound, 1.0)).collect();
        play_with(SHOT, 0.5, 1.0);
        let before = playing();
        play_with(WIDE, 0.6, 1.0); // only one side is quieter
        expect(playing()).to_be(before);
        drop(held);
    });

    it!("makes room when a silent looping sound gets loud", {
        start(Quiet);
        let wind = LoopingSound::start(WIND, 0.0);
        (0..28).for_each(|_| play(SHOT));
        expect(playing().len()).to_be(29);
        wind.volume(0.1);
        expect((playing().len(), voice(WIND).volume)).to_be((28, (3276, 3276)));
    });

    it!("starts a looping sound later when there was no room", {
        start(Quiet);
        (0..28).for_each(|_| play(SHOT));
        let wind = LoopingSound::start(WIND, 0.1);
        wind.volume(0.2);
        expect(playing().contains(&"WIND")).to_be(false);
        wait(20);
        wind.volume(0.3);
        expect(voice(WIND).volume).to_be((9830, 9830));
    });

    it!("plays samples from the game", {
        start(Quiet);
        let samples = Samples::new(&[1; 6000], 24_000).unwrap();
        play_as(samples.sound(), Tone { left: 0.5, right: 1.0, pitch: 2.0, ..Tone::default() });
        let voice = voice(samples.sound());
        expect((voice.volume, voice.pitch, voice.repeats)).to_be(((13107, 26214), 65536, false));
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
        (0..28).for_each(|_| play(SHOT));
        expect(playing().len()).to_be(28); // the voice is free again
    });

    it!("starts all layers of a tune, or none when there are too few voices", {
        start(Quiet);
        let layers = LoopingSound::start_together([ENGINE, WIND], 1.0);
        expect(playing()).to_be(vec!["ENGINE", "WIND"]);
        let held: Vec<_> = (0..25).map(|_| LoopingSound::start(SHOT, 1.0)).collect();
        let none = LoopingSound::start_together([ENGINE, WIND], 1.0);
        expect(playing().len()).to_be(27);
        none[0].volume(0.5); // does nothing, because one layer alone would sound wrong
        expect(playing().len()).to_be(27);
        drop((layers, none, held));
        play(WIND);
        expect(playing()).to_be(vec!["WIND"]);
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
