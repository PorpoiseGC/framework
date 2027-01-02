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
use core::cmp::Ordering;

const MUSIC: i32 = 0; // the voice for music
const OTHERS: core::ops::Range<i32> = 1..60; // the last 4 are for tracks
/// Decides which sound gives way: the first value is whether it is important, the second how loud it is.
type Rank = (bool, f32);
const TOP: Rank = (true, f32::INFINITY);
// The part of the remaining difference by which the volume of lowered music changes in each update.
const DOWN: f32 = 1.0 / 6.0;
const UP: f32 = 1.0 / 15.0;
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
    /// The address of [`Samples`] in sound memory, or 0 for a sound from `assets`.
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
    without_room: u32,
    started: u32,
    music_cost: u32,
    /// The share of its volume that the music has now, because of `lower_music`.
    lowered: f32,
    /// The lowest share that `lower_music` asked for since the last update.
    wished: f32,
}

/// The sound that a voice plays, or played last.
#[derive(Clone, Copy, Default)]
struct Voice {
    name: &'static str,
    place: u32,
    rank: Rank,
    /// The time that the sound chip needs for one block, in steps of its program. 0 for a silent sound.
    cost: u32,
    /// The number of this start. A newer sound has a higher number.
    started: u32,
    /// A `LoopingSound` owns this voice.
    is_held: bool,
    is_paused: bool,
    /// The voice is silent and keeps its position, because the chip has no time for it.
    is_resting: bool,
    /// A layer of music. It must keep the time of the other layers, so it never rests.
    is_layer: bool,
}

impl Voice {
    fn costs_now(&self) -> u32 {
        if self.is_paused || self.is_resting { 0 } else { self.cost }
    }
    fn is_copy_of(&self, sound: Sound) -> bool {
        (self.name, self.place) == (sound.name, sound.place)
    }
    /// Sorts voices by who gives way first: not important before important, then quiet before loud, then old before new.
    fn order(&self, other: &Voice) -> Ordering {
        let ((important, loud), (other_important, other_loud)) = (self.rank, other.rank);
        important.cmp(&other_important).then(loud.total_cmp(&other_loud)).then(self.started.cmp(&other.started))
    }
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
            without_room: 0,
            started: 0,
            music_cost: 0,
            lowered: 1.0,
            wished: 1.0,
        }
    }
}

impl Voices {
    fn plays(&self) -> impl Iterator<Item = (i32, Voice)> + '_ {
        OTHERS.map(|number| (number, self.others[number as usize])).filter(|(number, _)| sys::busy(*number))
    }
    /// Stops the weakest sounds until `cost` steps of the chip and `voices` voices are free.
    ///
    /// Only sounds below `rank` stop. If a new sound would still not fit, nothing stops, and the result is `false`. With `voices` 0, no new sound starts, and looping sounds may rest too.
    fn make_room(&mut self, cost: u32, voices: usize, rank: Rank) -> bool {
        let mut over = (self.used() + cost).saturating_sub(sys::chip_room());
        let mut missing = voices.saturating_sub(OTHERS.filter(|number| self.is_free(*number)).count());
        if over == 0 && missing == 0 {
            return true;
        }
        let mut weaker: Vec<_> = self.plays().filter(|(_, voice)| !voice.is_held && voice.rank < rank).collect();
        let is_enough =
            weaker.len() >= missing && weaker.iter().map(|(_, voice)| voice.costs_now()).sum::<u32>() >= over;
        if voices > 0 && !is_enough {
            return false;
        }
        weaker.sort_by(|(_, a), (_, b)| a.order(b));
        for (number, voice) in weaker {
            if missing > 0 || over > 0 && voice.costs_now() > 0 {
                sys::silence(number);
                over = over.saturating_sub(voice.costs_now());
                missing = missing.saturating_sub(1);
            }
        }
        if voices == 0 {
            self.rest(over, TOP);
        }
        true
    }
    /// Returns the steps that the chip needs for everything that plays.
    fn used(&self) -> u32 {
        let of_tracks: u32 = self.tracks.iter().map(track::Reader::cost).sum();
        self.music_cost + of_tracks + self.plays().map(|(_, voice)| voice.costs_now()).sum::<u32>()
    }
    /// Makes looping sounds below `rank` silent, the weakest first, until `over` steps are free.
    fn rest(&mut self, mut over: u32, rank: Rank) {
        while over > 0 {
            let loops = self.plays().filter(|(_, voice)| voice.is_held && !voice.is_layer && voice.costs_now() > 0);
            let Some((number, voice)) = loops.min_by(|(_, a), (_, b)| a.order(b)) else { return };
            if voice.rank >= rank {
                return;
            }
            over = over.saturating_sub(voice.costs_now());
            self.others[number as usize].is_resting = true;
            sys::voice_pause(number, true);
        }
    }
    /// Continues the strongest resting sound if the chip has time for it.
    ///
    /// To replace a sound that plays, the resting one must be 25% louder. Without this margin, two equal sounds would alternate.
    fn wake(&mut self) {
        let Some((number, voice)) =
            self.plays().filter(|(_, voice)| voice.is_resting).max_by(|(_, a), (_, b)| a.order(b))
        else {
            return;
        };
        let room = sys::chip_room() / 20 * 19;
        let over = (self.used() + voice.cost).saturating_sub(room);
        if over > 0 {
            return self.rest(over, (voice.rank.0, voice.rank.1 * 0.8));
        }
        self.others[number as usize].is_resting = false;
        sys::voice_pause(number, voice.is_paused);
    }
    /// Stops the weakest copy of `sound` if `most` copies play. Returns `false` if every copy is above `rank`, so that the new one must not start.
    fn replace_copy(&mut self, sound: Sound, most: u32, rank: Rank) -> bool {
        let copies = || self.plays().filter(|(_, voice)| voice.is_copy_of(sound) && !voice.is_held && !voice.is_paused);
        if copies().count() < most as usize {
            return true;
        }
        let Some((number, weakest)) = copies().min_by(|(_, a), (_, b)| a.order(b)) else { return false };
        if weakest.rank > rank {
            return false;
        }
        sys::silence(number);
        true
    }
    fn is_free(&self, number: i32) -> bool {
        !self.others[number as usize].is_held && !sys::busy(number)
    }
    fn take(&mut self, voice: Voice) -> Option<i32> {
        let number = OTHERS.into_iter().find(|number| self.is_free(*number))?;
        self.others[number as usize] = voice;
        Some(number)
    }
    fn release(&mut self, number: i32) {
        self.others[number as usize].is_held = false;
    }
}

/// Starts these sounds at the same moment. Returns their voices, or `None` if there is no room for all of them. With `repeats`, the caller must release the voices.
fn begin<const N: usize>(sounds: [Sound; N], tone: Tone, repeats: bool) -> Option<[i32; N]> {
    let voices = &mut state().voices;
    let mixes = sounds.map(|sound| mix(sound, tone));
    // Layers of music are only right together, so they replace any sound that plays once.
    let rank = if N > 1 { TOP } else { rank(tone) };
    let is_wanted = repeats || voices.replace_copy(sounds[0], tone.max_copies, rank);
    if !is_wanted || !voices.make_room(mixes.iter().map(|mix| mix.cost).sum(), N, rank) {
        return None;
    }
    voices.started += 1;
    let started = voices.started;
    let numbers = core::array::from_fn(|i| {
        let (name, place, cost) = (sounds[i].name, sounds[i].place, mixes[i].cost);
        voices.take(Voice { name, place, rank, cost, started, is_held: true, is_layer: N > 1, ..Voice::default() })
    });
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
        mix: mixes[i],
        wait: (tone.wait.max(0.0) * 1000.0) as u32,
        repeats,
    }));
    Some(numbers)
}

fn change(number: i32, sound: Sound, tone: Tone) {
    let (voices, mix) = (&mut state().voices, mix(sound, tone));
    let voice = &mut voices.others[number as usize];
    let is_more = mix.cost > voice.cost;
    (voice.rank, voice.cost) = (rank(tone), mix.cost);
    if is_more {
        voices.make_room(0, 0, TOP);
    }
    sys::voice_change(number, mix);
}

fn rank(tone: Tone) -> Rank {
    let tone = tone.at(1.0);
    (tone.is_important, tone.left.max(tone.right).max(tone.echo))
}

fn mix(sound: Sound, tone: Tone) -> sys::Mix {
    let tone = tone.at(1.0);
    mix_of(tone, tone::sides(tone, speakers(), sound.sides() > 1), sound.rate, sound.sides())
}

fn mix_of(tone: Tone, (left, right): (f32, f32), rate: u32, sides: usize) -> sys::Mix {
    let whole = |volume: f32| (volume.clamp(-2.0, 2.0) * FULL) as i32;
    let (volume, echo) = ((whole(left), whole(right)), whole(tone.echo));
    let speed = rate as f32 * tone.pitch / MIXER_RATE;
    let filters = tone.low_pass > 0.0;
    let cost = cost(sides, speed, filters, [volume.0, volume.1, echo].map(|volume| volume != 0));
    sys::Mix { volume, echo, pitch: (speed * PLAIN_PITCH) as u32, low_pass: tone.low_pass as i32, cost }
}

/// The steps of the sound chip for one block of a sound, counted in `engine/chip/mixer.dsp.s`. `speed` is how many samples it reads for each one that it plays.
fn cost(sides: usize, speed: f32, filters: bool, [left, right, echo]: [bool; 3]) -> u32 {
    const BLOCK: u32 = 256;
    const VOICE: u32 = 400;
    if !(left || right || echo) {
        return 0;
    }
    let sums = if sides == 1 { left as u32 + right as u32 + echo as u32 } else { 1 + echo as u32 };
    sides as u32 * (VOICE + BLOCK * (13 + filters as u32 * 5 + sums * 3) + (BLOCK as f32 * 2.0 * speed) as u32)
}

fn plain(volume: f32) -> Tone {
    Tone::new().volume(volume.min(1.0))
}

/// Plays a sound once.
///
/// Up to 59 sounds can play at the same time, or fewer with a high pitch, a low-pass or an echo. If you start more, the quietest sound stops. If the new sound is the quietest, it does not play.
///
/// At most four copies of the same sound play at once. A fifth copy replaces the quietest one. To allow more copies, or to mark a sound as important, use [`play_as`].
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
    once(sound, plain(state().voices.sound * volume).pitch(pitch).at(1.0));
}

/// Plays a sound once, with everything that a [`Tone`] sets.
///
/// The volumes are multiplied by the volume from [`sound_volume`].
///
/// # Examples
/// ```ignore
/// use porpoise::sound::{Tone, play_as};
///
/// let camera = Camera::new(vec3(0, 2, 6), vec3(0, 2, 0));
/// play_as(COIN, Tone::from_place(&camera, vec3(3, 0, 0), 10));
/// ```
pub fn play_as(sound: Sound, tone: Tone) {
    once(sound, tone.at(state().voices.sound));
}

fn once(sound: Sound, tone: Tone) {
    let loud = tone.left.max(tone.right);
    #[cfg(watched)]
    sys::note_sound(sound.name, loud);
    if loud > 0.0 || tone.echo > 0.0 {
        begin([sound], tone, false);
    }
}

/// Stops every copy of a sound that [`play`], [`play_with`] or [`play_as`] started, for example speech that the player skips.
///
/// It fades out without a click. A [`LoopingSound`] stops when you drop it.
pub fn stop_sound(sound: Sound) {
    let copies = state().voices.plays().filter(|(_, voice)| voice.is_copy_of(sound) && !voice.is_held);
    copies.for_each(|(number, _)| sys::silence(number));
}

/// Returns `true` while a sound plays, waits to start or is paused.
///
/// For music from [`play_music`], the result is always `false`.
///
/// # Examples
/// ```ignore
/// use porpoise::sound::{is_playing, lower_music};
///
/// if is_playing(SPEECH) {
///     lower_music(0.4);
/// }
/// ```
pub fn is_playing(sound: Sound) -> bool {
    state().voices.plays().any(|(_, voice)| voice.is_copy_of(sound))
}

/// Pauses every sound that plays, and every [`LoopingSound`]. [`resume_sounds`] continues them from the same position.
///
/// Sounds that you start during the pause play normally, so a pause menu can have sounds. Music, a [`Track`] and a [`Stream`](stream::Stream) do not pause. If [`go`](crate::scene::go) closes the scene, its paused sounds stop.
///
/// # Examples
/// ```ignore
/// use porpoise::sound::{pause_sounds, resume_sounds};
///
/// if just_pressed(START) {
///     pause_sounds();
/// }
/// if just_pressed(B) {
///     resume_sounds();
/// }
/// ```
pub fn pause_sounds() {
    set_paused(true);
}

/// Continues all sounds that [`pause_sounds`] paused.
pub fn resume_sounds() {
    set_paused(false);
    state().voices.make_room(0, 0, TOP);
}

fn set_paused(is_paused: bool) {
    let voices = &mut state().voices;
    for number in OTHERS.filter(|number| sys::busy(*number)) {
        let voice = &mut voices.others[number as usize];
        voice.is_paused = is_paused;
        sys::voice_pause(number, is_paused || voice.is_resting);
    }
}

/// Stops paused sounds, because the scene that could resume them is closed.
pub(crate) fn drop_paused() {
    let left = state().voices.plays().filter(|(_, voice)| voice.is_paused && !voice.is_held);
    left.for_each(|(number, _)| sys::silence(number));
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
    let mix = mix(sound, plain(voices.music * voices.lowered));
    voices.music_cost = mix.cost;
    sys::play([sys::Start { voice: MUSIC, sound, mix, wait: 0, repeats: true }]);
}

/// Stops the music at once.
pub fn stop_music() {
    state().voices.playing = None;
    state().voices.music_cost = 0;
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
    state().voices.music = volume.clamp(0.0, 1.0);
    tell_music();
}

fn tell_music() {
    let voices = &mut state().voices;
    if let Some(sound) = voices.playing {
        let mix = mix(sound, plain(voices.music * voices.lowered));
        voices.music_cost = mix.cost;
        sys::voice_change(MUSIC, mix);
    }
}

/// Lowers the music for this update, so that speech or a warning is easy to hear.
///
/// `share` is the part of its volume that the music keeps, from 0.0 (silent) to 1.0 (no change). Call this function in every update while the music should be low. The volume falls in about a quarter of a second, and rises in about a second after the last call. If several calls in one update differ, the lowest `share` counts.
///
/// A [`Track`] is lowered too, unless its [`Tone`] is [`important`](Tone::important).
///
/// # Examples
/// ```ignore
/// use porpoise::sound::{is_playing, lower_music};
///
/// if is_playing(SPEECH) {
///     lower_music(0.4);
/// }
/// ```
pub fn lower_music(share: f32) {
    let voices = &mut state().voices;
    voices.wished = voices.wished.min(share.clamp(0.0, 1.0));
}

/// Sets the volume and the low-pass of all sounds together, for example under water.
///
/// `volume` goes from 0.0 (silent) to 1.0 (no change). `low_pass` is the frequency in Hz above which sounds get quieter, and 0.0 turns the filter off. Music, a [`Track`] and a [`Stream`](stream::Stream) do not change.
pub fn all_sounds(volume: f32, low_pass: f32) {
    sys::all_sounds((volume.clamp(0.0, 1.0) * FULL) as i32, low_pass as i32);
}

/// Returns the speakers for which Porpoise mixes. At the start this is `Mono` or `Stereo`, as the player chose in the settings of the console.
pub fn speakers() -> Speakers {
    *state().voices.speakers.get_or_insert_with(|| if sys::is_mono() { Speakers::Mono } else { Speakers::Stereo })
}

/// Sets the speakers that the player has.
///
/// A sound that already plays uses them after its next [`LoopingSound::change`].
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

/// How busy the sound chip is, and what it mixes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChipLoad {
    /// The longest time for a block since the last call, where 1.0 is all the time there is.
    pub most: f32,
    /// How many blocks of sound were not ready in time since the game started. The player hears a short gap for each.
    pub late: u32,
    /// The number of sounds that the chip mixes, without music and tracks.
    pub voices: u32,
    /// Bytes of sound memory that are free.
    pub memory_left: u32,
}

/// Returns two counts since the game started. The first counts restarts of the sound output. The second counts times the mixer recovered by taking an unread reply or reloading its program on the sound chip.
pub fn recoveries() -> (u32, u32) {
    sys::sound_recoveries()
}

/// Returns how busy the sound chip is, and what it mixes.
pub fn chip_load() -> ChipLoad {
    let voices = state().voices.plays().filter(|(_, voice)| voice.costs_now() > 0).count() as u32;
    ChipLoad { most: sys::chip_load(), late: sys::sound_late(), voices, memory_left: sys::sound_memory_left() }
}

/// Runs once in each update: reads more of each track, moves the volume of lowered music, and stops sounds if the chip has too little time.
pub(crate) fn update() {
    let voices = &mut state().voices;
    let (goal, before) = (core::mem::replace(&mut voices.wished, 1.0), voices.lowered);
    let next = before + (goal - before) * if goal < before { DOWN } else { UP };
    voices.lowered = if (goal - next).abs() < 0.005 { goal } else { next };
    let lowered = voices.lowered;
    for reader in &mut voices.tracks {
        reader.lower(lowered);
        reader.update();
    }
    voices.make_room(0, 0, TOP);
    voices.wake();
    let without_room = sys::sounds_without_room();
    if core::mem::replace(&mut voices.without_room, without_room) != without_room {
        crate::log!(
            "A sound did not play, because sound memory is full. Drop `Samples` and tracks that you do not need."
        );
    }
    if lowered != before {
        tell_music();
    }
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

    fn voices() -> [Option<Voice>; 60] {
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

    /// Starts sounds with every effect. Each needs 8336 steps of the chip, so 41 fit.
    fn crowd(count: u32) {
        let busy = Tone::new().pitch(4.0).low_pass(5000.0).echo(0.1).max_copies(99);
        (0..count).for_each(|_| play_as(SHOT, busy));
    }
    fn plays(sound: Sound) -> bool {
        playing().contains(&sound.name)
    }

    it!("plays as many sounds as the chip has time for, and leaves out one more", {
        start(Quiet);
        crowd(50);
        expect(playing().len()).to_be(41);
        let room = sys::chip_room();
        expect((41 * 8336 <= room, 42 * 8336 <= room)).to_be((true, false));
    });

    it!("plays more sounds when each needs less time, up to the number of voices", {
        start(Quiet);
        play_music(TUNE);
        (0..70).for_each(|_| play_as(SHOT, Tone::new().max_copies(99)));
        expect(playing().len()).to_be(60);
        expect(voices()[0].unwrap().name).to_be("TUNE");
        play_as(WIND, Tone::new().stereo_volume(2.0, 1.0)); // louder than the others, so it replaces one
        expect((playing().len(), plays(WIND))).to_be((60, true));
    });

    it!("stops sounds that play once when looping sounds need more time", {
        start(Quiet);
        let held: Vec<_> = (0..10).map(|_| LoopingSound::start(WIND, 1.0)).collect();
        crowd(34);
        let before = playing().len();
        held.iter().for_each(|one| one.change(Tone::new().pitch(8.0)));
        expect((playing().len() < before, playing().iter().filter(|name| **name == "WIND").count())).to_be((true, 10));
    });

    it!("silences the quietest looping sounds when there are too many, and continues them when there is time", {
        start(Quiet);
        let busy = |volume: f32| Tone::new().volume(volume).pitch(4.0).low_pass(5000.0).echo(0.01);
        let mut held: Vec<_> = (0..50).map(|_| LoopingSound::start(WIND, 0.0)).collect();
        held.iter().enumerate().for_each(|(i, one)| one.change(busy(0.1 + i as f32 * 0.01)));
        let rests =
            || voices().iter().flatten().filter(|voice| voice.paused).map(|voice| voice.volume.0).collect::<Vec<_>>();
        expect(chip_load().voices).to_be(41);
        expect((rests().len(), rests().iter().all(|volume| *volume < 6300))).to_be((9, true));
        wait(60);
        expect(rests().len()).to_be(9); // sounds of similar volume do not alternate
        held[0].change(busy(1.0)); // the quietest sound becomes the loudest
        wait(10);
        // To continue it, Porpoise keeps 5% of the chip's time free, so 39 play. The other 11 have the volumes 0.11 to 0.21.
        expect((rests().len(), rests().into_iter().max())).to_be((11, Some(6881)));
        held.truncate(20);
        wait(30);
        expect((rests().len(), playing().len())).to_be((0, 20));
    });

    it!("replaces the quietest sound with a louder one", {
        start(Quiet);
        crowd(40);
        play_with(WIND, 0.2, 4.0);
        play_as(ENGINE, Tone::new().volume(0.1).pitch(8.0)); // the quietest, so it does not play
        expect((plays(ENGINE), plays(WIND))).to_be((false, true));
        play_with(ENGINE, 0.5, 4.0);
        expect((plays(ENGINE), plays(WIND))).to_be((true, false));
    });

    it!("plays an important sound before all others, however quiet it is", {
        start(Quiet);
        crowd(41);
        play_as(WIND, Tone::new().volume(0.1).important());
        expect((plays(WIND), playing().len())).to_be((true, 41));
        crowd(41);
        play_as(ENGINE, Tone::new().volume(2.0));
        expect((plays(WIND), plays(ENGINE))).to_be((true, true));
    });

    it!("plays the same sound four times at once, and replaces the quietest copy", {
        start(Quiet);
        (0..9).for_each(|i| play_with(SHOT, 0.5 + i as f32 * 0.05, 1.0));
        let mut loud: Vec<i32> = voices().iter().flatten().map(|voice| voice.volume.0).collect();
        loud.sort_unstable();
        expect(loud)
            .to_be([0.75, 0.8, 0.85, 0.9].iter().map(|volume| (volume * 0.8 * FULL) as i32).collect::<Vec<_>>());
        play_with(SHOT, 0.1, 1.0); // quieter than the four copies, so it does not play
        expect((playing().len(), voices().iter().flatten().any(|voice| voice.volume.0 < 4000))).to_be((4, false));
        play(WIND);
        expect(playing().len()).to_be(5);
        play_as(WIND, Tone::new().max_copies(1));
        expect(playing().len()).to_be(5);
    });

    it!("counts both channels of a stereo sound, and stops nothing when the new sound cannot fit", {
        const SIDE: Channel = Channel { packed: &[], guesses: [0; 16], before: [0; 2] };
        const WIDE: Sound = Sound { channels: &[SIDE, SIDE], ..beep("WIDE") };
        start(Quiet);
        let wide = Tone::new().pitch(4.0).low_pass(5000.0).echo(0.1).max_copies(99); // 15136 steps, so 22 fit
        (0..30).for_each(|_| play_as(WIDE, wide));
        expect(playing().len()).to_be(22);
        stop_sound(WIDE);
        let held: Vec<_> = (0..20).map(|_| LoopingSound::start(WIDE, 0.0)).collect();
        held.iter().for_each(|one| one.change(wide));
        crowd(5);
        let before = playing();
        play_as(WIDE, wide.stereo_volume(2.0, 1.0).pitch(80.0)); // needs more time than all sounds that may stop
        expect(playing()).to_be(before);
    });

    it!("makes room when a silent looping sound gets loud", {
        start(Quiet);
        let wind = LoopingSound::start(WIND, 0.0);
        crowd(41);
        expect(playing().len()).to_be(42);
        wind.volume(0.1);
        expect((playing().len(), voice(WIND).volume)).to_be((41, (3276, 3276)));
    });

    it!("starts a looping sound that had no room as soon as it is changed and there is room", {
        start(Quiet);
        crowd(41);
        let wind = LoopingSound::start(WIND, 0.05);
        wind.volume(0.05);
        expect(plays(WIND)).to_be(false);
        wait(20);
        wind.volume(0.3);
        expect(voice(WIND).volume).to_be((9830, 9830));
    });

    it!("stops every copy of a sound, but no looping sound", {
        start(Quiet);
        let wind = LoopingSound::start(WIND, 1.0);
        play(WIND);
        play(SHOT);
        play(SHOT);
        expect((is_playing(SHOT), is_playing(ENGINE))).to_be((true, false));
        stop_sound(SHOT);
        stop_sound(WIND);
        expect((is_playing(SHOT), playing())).to_be((false, vec!["WIND"]));
        drop(wind);
        expect(is_playing(WIND)).to_be(false);
    });

    it!("pauses sounds and continues them from the same position", {
        start(Quiet);
        let wind = LoopingSound::start(WIND, 1.0);
        play(SHOT);
        wait(5);
        pause_sounds();
        play(ENGINE); // starts during the pause, so it plays
        wait(20);
        expect(voice(SHOT).paused).to_be(true);
        expect((voice(WIND).paused, plays(ENGINE), is_playing(SHOT))).to_be((true, false, true));
        resume_sounds();
        wait(5);
        expect((voice(WIND).paused, plays(SHOT))).to_be((false, true));
        wait(20);
        expect(playing()).to_be(vec!["WIND"]);
        drop(wind);
    });

    it!("stops paused sounds when their scene closes", {
        start(Quiet);
        play(SHOT);
        pause_sounds();
        play(ENGINE);
        crate::scene::go(Quiet);
        wait(1);
        expect(playing()).to_be(vec!["ENGINE"]);
    });

    it!("lowers the music while the game asks for it, and then raises it slowly", {
        start(Quiet);
        play_music(TUNE);
        let volume = || voice(TUNE).volume.0;
        for _ in 0..40 {
            lower_music(0.9);
            lower_music(0.4); // the lowest share counts
            lower_music(0.7);
            wait(1);
        }
        expect(volume()).to_be(6553);
        music_volume(1.0);
        expect(volume()).to_be(13107);
        wait(5);
        expect((volume() > 13107, volume() < 26000)).to_be((true, true));
        wait(90);
        expect(volume()).to_be(32768);
    });

    it!("plays samples that the game calculated", {
        start(Quiet);
        let samples = Samples::new(&[1; 6000], 24_000).unwrap();
        play_as(samples.sound(), Tone::new().stereo_volume(0.5, 1.0).pitch(2.0));
        let voice = voice(samples.sound());
        expect((voice.volume, voice.pitch, voice.repeats)).to_be(((13107, 26214), 65536, false));
    });

    it!("keeps a looping sound until it is dropped, though many others come and go", {
        start(Quiet);
        let engine = LoopingSound::start(ENGINE, 0.25);
        for _ in 0..40 {
            crowd(5);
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
        (0..70).for_each(|_| play_as(SHOT, Tone::new().max_copies(99)));
        expect(playing().len()).to_be(59); // all voices are free, also the one of the engine
    });

    it!("starts all layers of a tune, or none when there are too few voices", {
        start(Quiet);
        let layers = LoopingSound::start_together([ENGINE, WIND], 1.0);
        expect(playing()).to_be(vec!["ENGINE", "WIND"]);
        let held: Vec<_> = (0..56).map(|_| LoopingSound::start(SHOT, 1.0)).collect();
        let none = LoopingSound::start_together([ENGINE, WIND], 1.0);
        expect(playing().len()).to_be(58);
        none[0].volume(0.5); // does nothing, because the other layer could not start
        expect(playing().len()).to_be(58);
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
