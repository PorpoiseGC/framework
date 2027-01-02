<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Sound

Play sounds and music.

Included in `porpoise::prelude`, except for the entries that show a `use` line. New to this? Read [Sound and music](../sound.md) first.

| Play sounds and music |  |
| --- | --- |
| [`play`](#play) | Plays a sound once. |
| [`play_with`](#play_with) | Plays a sound once, with a volume and a pitch. |
| [`play_music`](#play_music) | Plays music, and repeats it until [`stop_music`](#stop_music). |
| [`stop_music`](#stop_music) | Stops the music at once. |
| [`stop_sound`](#stop_sound) | Stops every copy of a sound that [`play`](#play), [`play_with`](#play_with) or [`play_as`](#play_as) started, for example speech that the player skips. |
| [`is_playing`](#is_playing) | Returns `true` while a sound plays, waits to start or is paused. |
| [`sound_volume`](#sound_volume) | Sets the volume of all sounds that [`play`](#play), [`play_with`](#play_with) and [`play_as`](#play_as) start after this call. |
| [`music_volume`](#music_volume) | Sets the volume of the music, also of music that already plays. |
| [`lower_music`](#lower_music) | Lowers the music for this update, so that speech or a warning is easy to hear. |
| [`Sound`](#sound-1) | A sound from the folder `assets`, where `coin.wav` is `COIN`, or from [`Samples`](#samples) that your code calculated. |

| Pause sounds |  |
| --- | --- |
| [`pause_sounds`](#pause_sounds) | Pauses every sound that plays, and every [`LoopingSound`](#loopingsound). [`resume_sounds`](#resume_sounds) continues them from the same position. |
| [`resume_sounds`](#resume_sounds) | Continues all sounds that [`pause_sounds`](#pause_sounds) paused. |

| Keep a sound playing and change it |  |
| --- | --- |
| [`LoopingSound`](#loopingsound) | A sound that repeats until you drop it, and that you can change while it plays. |
| [`LoopingSound::start`](#loopingsoundstart) | Starts a sound that repeats. |
| [`LoopingSound::start_together`](#loopingsoundstart_together) | Starts several sounds at the same moment and keeps them in step, for music in layers. |
| [`LoopingSound::volume`](#loopingsoundvolume) | Sets the volume, from 0.0 (silent) to 1.0 (as loud as the file). |
| [`LoopingSound::stereo_volume`](#loopingsoundstereo_volume) | Sets the volume of the left and the right speaker, each from 0.0 to 1.0. |
| [`LoopingSound::change`](#loopingsoundchange) | Changes the [`Tone`](#tone) of the sound, such as its pitch, without a click. |

| Set how a sound is heard, and from where |  |
| --- | --- |
| [`Tone`](#tone) | The settings of a sound: its volumes, its pitch and its effects. |
| [`Tone::new`](#tonenew) | Returns a tone that plays the sound as it is in the file. |
| [`Tone::volume`](#tonevolume) | Sets the volume of the whole sound and its echo, from 0.0 (silent) to 2.0. |
| [`Tone::stereo_volume`](#tonestereo_volume) | Sets the volume of the left and the right speaker, each from 0.0 to 2.0. |
| [`Tone::behind`](#tonebehind) | Sets how far behind the player the sound is, from 0.0 (in front, the default) to 1.0 (directly behind). |
| [`Tone::pitch`](#tonepitch) | Sets the factor for the playback speed, above 0.0. 2.0 is one octave higher, and takes half the time. |
| [`Tone::low_pass`](#tonelow_pass) | Makes the sound dull: everything above this frequency in Hz gets quieter. |
| [`Tone::echo`](#toneecho) | Sets the volume of the echo, from 0.0 (none, the default) to 2.0. |
| [`Tone::wait`](#tonewait) | Delays the start of the sound by this many seconds. |
| [`Tone::important`](#toneimportant) | Lets the sound replace louder ones that are not important. |
| [`Tone::max_copies`](#tonemax_copies) | Sets how many copies of the sound may play at the same time. |
| [`Tone::from_place`](#tonefrom_place) | Returns the tone of a sound at a position in the world, as the camera hears it. |
| [`Tone::from_direction`](#tonefrom_direction) | Returns the tone of a sound at a position relative to the player. |
| [`play_as`](#play_as) | Plays a sound once, with everything that a [`Tone`](#tone) sets. |
| [`all_sounds`](#all_sounds) | Sets the volume and the low-pass of all sounds together, for example under water. |

| Choose the speakers |  |
| --- | --- |
| [`Speakers`](#speakers) | The speakers that the player has. |
| [`speakers`](#speakers-1) | Returns the speakers for which Porpoise mixes. |
| [`set_speakers`](#set_speakers) | Sets the speakers that the player has. |

| Play long music from a file |  |
| --- | --- |
| [`Track`](#track) | A long sound that is read from the SD card or the disc while it plays. |
| [`Track::start`](#trackstart) | Opens a track. |
| [`Track::volume`](#trackvolume) | Sets the volume, from 0.0 (silent) to 1.0 (as loud as the file), without a click. |
| [`Track::change`](#trackchange) | Changes the [`Tone`](#tone) of the track, such as its pitch or low-pass, without a click. |
| [`Track::is_ready`](#trackis_ready) | Returns `true` when Porpoise has read enough to play without a gap. |
| [`Track::is_finished`](#trackis_finished) | Returns `true` after the last sample of a track that does not repeat. |
| [`Track::error`](#trackerror) | Returns why Porpoise cannot read the track, such as `NotFound`, or `None` if there is no error. |
| [`Track::gaps`](#trackgaps) | Returns how many gaps of 5.3 ms the track had, because the card or the disc was too slow. |

| Play sounds that the game made |  |
| --- | --- |
| [`Samples`](#samples) | The samples of a sound that your code calculated. |
| [`Samples::new`](#samplesnew) | Copies samples into sound memory. |
| [`Samples::sound`](#samplessound) | Returns the sound, for `play`, `play_as` or a `LoopingSound`. |

| Make sound while the game runs |  |
| --- | --- |
| [`Stream`](#stream) | Plays the samples that you push into it, one after the other. |
| [`Stream::open`](#streamopen) | Opens a stream with the volume 1.0. |
| [`Stream::free_samples`](#streamfree_samples) | Returns how many samples fit into the stream now, counted for one speaker. |
| [`Stream::push`](#streampush) | Adds samples that both speakers play. |
| [`Stream::push_stereo`](#streampush_stereo) | Adds pairs of a left and a right sample. |
| [`Stream::finish`](#streamfinish) | Plays the samples that are left, to the last one. |
| [`Stream::samples_played`](#streamsamples_played) | Returns how many samples were played since the start or since [`Stream::clear`](#streamclear). |
| [`Stream::is_finished`](#streamis_finished) | Returns `true` when every sample was played. |
| [`Stream::rate`](#streamrate) | Returns the number of samples per second, as given to [`Stream::open`](#streamopen). |
| [`Stream::pause`](#streampause) | Pauses the sound with `true`, and continues it with `false`. |
| [`Stream::volume`](#streamvolume) | Sets the volume, from 0.0 (silent) to 1.0. |
| [`Stream::clear`](#streamclear) | Drops the samples that were not played yet, for example after a jump in a song. |

| See how busy the sound chip is |  |
| --- | --- |
| [`chip_load`](#chip_load) | Returns how busy the sound chip is, and what it mixes. |
| [`ChipLoad`](#chipload) | How busy the sound chip is, and what it mixes. |
| [`recoveries`](#recoveries) | Returns two counts since the game started. |

## Play sounds and music

### `play`

```rust,ignore
fn play(sound: Sound)
```

Plays a sound once.

Up to 59 sounds can play at the same time, or fewer with a high pitch, a low-pass or an echo. If you start more, the quietest sound stops. If the new sound is the quietest, it does not play.

At most four copies of the same sound play at once. A fifth copy replaces the quietest one. To allow more copies, or to mark a sound as important, use [`play_as`](#play_as).

### `play_with`

```rust,ignore
fn play_with(sound: Sound, volume: f32, pitch: f32)
```

Plays a sound once, with a volume and a pitch.

`volume` goes from 0.0 (silent) to 1.0 (as loud as the file). It is multiplied by the volume from [`sound_volume`](#sound_volume), and the result is at most 1.0. `pitch` is a factor above 0: 2.0 is one octave higher and takes half the time, and 0.5 is one octave lower.

**Example**

```rust
play_with(COIN, 0.8, random(0.9, 1.1)); // a little different each time
```

### `play_music`

```rust,ignore
fn play_music(sound: Sound)
```

Plays music, and repeats it until [`stop_music`](#stop_music).

The music goes on when the scene changes. Other music replaces it. If this music already plays, nothing happens, so you can call this in `enter` of every scene. For music that is too long for the memory, use a [`Track`](#track).

### `stop_music`

```rust,ignore
fn stop_music()
```

Stops the music at once.

### `stop_sound`

```rust,ignore
use porpoise::sound::stop_sound;

fn stop_sound(sound: Sound)
```

Stops every copy of a sound that [`play`](#play), [`play_with`](#play_with) or [`play_as`](#play_as) started, for example speech that the player skips.

It fades out without a click. A [`LoopingSound`](#loopingsound) stops when you drop it.

### `is_playing`

```rust,ignore
use porpoise::sound::is_playing;

fn is_playing(sound: Sound) -> bool
```

Returns `true` while a sound plays, waits to start or is paused.

For music from [`play_music`](#play_music), the result is always `false`.

**Example**

```rust
use porpoise::sound::{is_playing, lower_music};

if is_playing(SPEECH) {
    lower_music(0.4);
}
```

### `sound_volume`

```rust,ignore
fn sound_volume(volume: f32)
```

Sets the volume of all sounds that [`play`](#play), [`play_with`](#play_with) and [`play_as`](#play_as) start after this call.

`volume` goes from 0.0 (silent) to 1.0 (as loud as the file). At the start it is 0.8. Music, a [`LoopingSound`](#loopingsound) and sounds that already play do not change.

### `music_volume`

```rust,ignore
fn music_volume(volume: f32)
```

Sets the volume of the music, also of music that already plays.

`volume` goes from 0.0 (silent) to 1.0 (as loud as the file), and values outside are moved to the nearest end. At the start it is 0.5. A [`Track`](#track) has a volume of its own.

### `lower_music`

```rust,ignore
use porpoise::sound::lower_music;

fn lower_music(share: f32)
```

Lowers the music for this update, so that speech or a warning is easy to hear.

`share` is the part of its volume that the music keeps, from 0.0 (silent) to 1.0 (no change). Call this function in every update while the music should be low. The volume falls in about a quarter of a second, and rises in about a second after the last call. If several calls in one update differ, the lowest `share` counts.

A [`Track`](#track) is lowered too, unless its [`Tone`](#tone) is [`important`](#toneimportant).

**Example**

```rust
use porpoise::sound::{is_playing, lower_music};

if is_playing(SPEECH) {
    lower_music(0.4);
}
```

### `Sound`

```rust,ignore
struct Sound
```

A sound from the folder `assets`, where `coin.wav` is `COIN`, or from [`Samples`](#samples) that your code calculated.

Use it with [`play`](#play), [`play_music`](#play_music) or [`LoopingSound`](#loopingsound).

| Field | Type | Meaning |
| --- | --- | --- |
| `channels` | `&'static [Channel]` | The packed data: one channel, or two for left and right. |
| `length` | `u32` | The length in samples of one channel. |
| `rate` | `u32` | The number of samples per second. |
| `loop_start` | `Option<u32>` | The sample where each repeat starts, or `None` for the beginning. It comes from the loop point of the WAV file. |
| `name` | `&'static str` | The name of the file in lower case, without its ending. |
| `place` | `u32` | The address of [`Samples`](#samples) in sound memory, or 0 for a sound from `assets`. |

## Pause sounds

### `pause_sounds`

```rust,ignore
use porpoise::sound::pause_sounds;

fn pause_sounds()
```

Pauses every sound that plays, and every [`LoopingSound`](#loopingsound). [`resume_sounds`](#resume_sounds) continues them from the same position.

Sounds that you start during the pause play normally, so a pause menu can have sounds. Music, a [`Track`](#track) and a [`Stream`](#stream) do not pause. If [`go`](scenes.md#go) closes the scene, its paused sounds stop.

**Example**

```rust
use porpoise::sound::{pause_sounds, resume_sounds};

if just_pressed(START) {
    pause_sounds();
}
if just_pressed(B) {
    resume_sounds();
}
```

### `resume_sounds`

```rust,ignore
use porpoise::sound::resume_sounds;

fn resume_sounds()
```

Continues all sounds that [`pause_sounds`](#pause_sounds) paused.

## Keep a sound playing and change it

### `LoopingSound`

```rust,ignore
struct LoopingSound
```

A sound that repeats until you drop it, and that you can change while it plays.

Keep it in a field of your scene, and it stops when the scene closes. Sounds that play once never replace a looping sound. If the sound chip has no time for all looping sounds, the quietest ones are silent. They go on from the same position when there is time.

**Example**

```rust
let engine = LoopingSound::start(ENGINE, 0.2);
engine.volume(0.8);
```

#### `LoopingSound::start`

```rust,ignore
fn start(sound: Sound, volume: f32) -> LoopingSound
```

Starts a sound that repeats.

`volume` goes from 0.0 (silent) to 1.0 (as loud as the file), and values outside are moved to the nearest end. If the WAV file has a loop point, each repeat starts there.

#### `LoopingSound::start_together`

```rust,ignore
fn start_together<const N: usize>(sounds: [Sound; N], volume: f32) -> [LoopingSound; N]
```

Starts several sounds at the same moment and keeps them in step, for music in layers.

`volume` is the volume of each sound, from 0.0 to 1.0. The files should have the same length. If there is no room for all of them, all stay silent.

**Example**

```rust
let [calm, drums] = LoopingSound::start_together([TUNE, DRUMS], 1.0);
drums.volume(0.0); // silent until the fight starts
```

#### `LoopingSound::volume`

```rust,ignore
fn volume(&self, volume: f32)
```

Sets the volume, from 0.0 (silent) to 1.0 (as loud as the file).

Values outside are moved to the nearest end. The function `sound_volume` has no effect on a `LoopingSound`.

#### `LoopingSound::stereo_volume`

```rust,ignore
fn stereo_volume(&self, left: f32, right: f32)
```

Sets the volume of the left and the right speaker, each from 0.0 to 1.0.

#### `LoopingSound::change`

```rust,ignore
fn change(&self, tone: Tone)
```

Changes the [`Tone`](#tone) of the sound, such as its pitch, without a click. The new tone replaces every setting of the old one.

**Example**

```rust
use porpoise::sound::Tone;

let engine = LoopingSound::start(ENGINE, 0.5);
engine.change(Tone::new().volume(0.5).pitch(1.5));
```

## Set how a sound is heard, and from where

### `Tone`

```rust,ignore
use porpoise::sound::Tone;

struct Tone
```

The settings of a sound: its volumes, its pitch and its effects.

Start from [`Tone::new`](#tonenew), or from a position in the world with [`Tone::from_place`](#tonefrom_place). Then chain the settings that you need, in any order.

| Field | Type | Meaning |
| --- | --- | --- |
| `left` | `f32` | The volume of the left speaker, before `volume` multiplies it. |
| `right` | `f32` | The volume of the right speaker, before `volume` multiplies it. |
| `volume` | `f32` | The volume of the whole sound and its echo. |
| `behind` | `f32` | How far behind the player the sound is, from 0.0 to 1.0. |
| `pitch` | `f32` | The factor for the playback speed. |
| `low_pass` | `f32` | The frequency in Hz above which the sound gets quieter, or 0.0 for no filter. |
| `echo` | `f32` | The volume of the echo, before `volume` multiplies it. |
| `wait` | `f32` | The delay in seconds before the sound starts. |
| `is_important` | `bool` | Whether the sound may replace louder ones that are not important. |
| `max_copies` | `u32` | How many copies of the sound may play at the same time. |

**Example**

```rust
use porpoise::sound::{Tone, play_as};

play_as(COIN, Tone::new().volume(0.5).pitch(1.2).echo(0.4));
```

#### `Tone::new`

```rust,ignore
const fn new() -> Tone
```

Returns a tone that plays the sound as it is in the file.

The function is `const`, and so are the settings. So a tone can be a constant of your game.

**Example**

```rust
use porpoise::sound::Tone;

const FAR_AWAY: Tone = Tone::new().volume(0.3).low_pass(2000.0);
```

#### `Tone::volume`

```rust,ignore
const fn volume(mut self, volume: f32) -> Tone
```

Sets the volume of the whole sound and its echo, from 0.0 (silent) to 2.0. The default is 1.0, as loud as the file.

The volumes from [`stereo_volume`](#tonestereo_volume), [`echo`](#toneecho) and [`from_place`](#tonefrom_place) are multiplied by this one.

#### `Tone::stereo_volume`

```rust,ignore
const fn stereo_volume(mut self, left: f32, right: f32) -> Tone
```

Sets the volume of the left and the right speaker, each from 0.0 to 2.0. The default is 1.0.

#### `Tone::behind`

```rust,ignore
const fn behind(mut self, behind: f32) -> Tone
```

Sets how far behind the player the sound is, from 0.0 (in front, the default) to 1.0 (directly behind).

The setting has an effect only with `Speakers::Surround`, and only for a sound with one channel. [`from_place`](#tonefrom_place) sets it for you.

#### `Tone::pitch`

```rust,ignore
const fn pitch(mut self, pitch: f32) -> Tone
```

Sets the factor for the playback speed, above 0.0. 2.0 is one octave higher, and takes half the time. The default is 1.0.

#### `Tone::low_pass`

```rust,ignore
const fn low_pass(mut self, hertz: f32) -> Tone
```

Makes the sound dull: everything above this frequency in Hz gets quieter. The default is 0.0, which turns the filter off.

#### `Tone::echo`

```rust,ignore
const fn echo(mut self, volume: f32) -> Tone
```

Sets the volume of the echo, from 0.0 (none, the default) to 2.0. All sounds share one echo.

#### `Tone::wait`

```rust,ignore
const fn wait(mut self, seconds: f32) -> Tone
```

Delays the start of the sound by this many seconds. The setting has no effect on a sound that already plays.

#### `Tone::important`

```rust,ignore
const fn important(mut self) -> Tone
```

Lets the sound replace louder ones that are not important. Use it for speech, or for a warning that the player must hear.

#### `Tone::max_copies`

```rust,ignore
const fn max_copies(mut self, count: u32) -> Tone
```

Sets how many copies of the sound may play at the same time. The default is 4.

One more replaces the quietest copy. If several copies are the quietest, it replaces the oldest of them. A [`LoopingSound`](#loopingsound) does not count.

#### `Tone::from_place`

```rust,ignore
fn from_place(camera: &Camera, place: Vec3, near: impl Number) -> Tone
```

Returns the tone of a sound at a position in the world, as the camera hears it.

The farther away the sound is, the quieter and duller it gets. It is louder in the speaker on its side, and duller behind the camera. `near` is the distance at which the sound has half its volume. From 14 times that distance, it is silent.

**Example**

```rust
use porpoise::sound::{Tone, play_as};

let camera = Camera::new(vec3(0, 2, 6), vec3(0, 2, 0));
play_as(COIN, Tone::from_place(&camera, vec3(3, 0, 0), 10));
```

#### `Tone::from_direction`

```rust,ignore
fn from_direction(there: Vec3, near: impl Number) -> Tone
```

Returns the tone of a sound at a position relative to the player.

Use this function when your game does not draw with a [`Camera`](camera.md#camera-1). In `there`, `x` is the distance to the right, `y` up and `z` ahead. `near` is the distance at which the sound has half its volume. From 14 times that distance, it is silent.

### `play_as`

```rust,ignore
use porpoise::sound::play_as;

fn play_as(sound: Sound, tone: Tone)
```

Plays a sound once, with everything that a [`Tone`](#tone) sets.

The volumes are multiplied by the volume from [`sound_volume`](#sound_volume).

**Example**

```rust
use porpoise::sound::{Tone, play_as};

let camera = Camera::new(vec3(0, 2, 6), vec3(0, 2, 0));
play_as(COIN, Tone::from_place(&camera, vec3(3, 0, 0), 10));
```

### `all_sounds`

```rust,ignore
use porpoise::sound::all_sounds;

fn all_sounds(volume: f32, low_pass: f32)
```

Sets the volume and the low-pass of all sounds together, for example under water.

`volume` goes from 0.0 (silent) to 1.0 (no change). `low_pass` is the frequency in Hz above which sounds get quieter, and 0.0 turns the filter off. Music, a [`Track`](#track) and a [`Stream`](#stream) do not change.

## Choose the speakers

### `Speakers`

```rust,ignore
use porpoise::sound::Speakers;

enum Speakers
```

The speakers that the player has.

| Value | Meaning |
| --- | --- |
| `Mono` | Both speakers play the same. For a TV with one speaker, or a player who hears with one ear. |
| `Stereo` | Two speakers or headphones. |
| `Surround` | A receiver with Dolby Pro Logic II and speakers behind the player. Without such a receiver, the player cannot tell where a sound from behind comes from. |

### `speakers`

```rust,ignore
use porpoise::sound::speakers;

fn speakers() -> Speakers
```

Returns the speakers for which Porpoise mixes. At the start this is `Mono` or `Stereo`, as the player chose in the settings of the console.

### `set_speakers`

```rust,ignore
use porpoise::sound::set_speakers;

fn set_speakers(speakers: Speakers)
```

Sets the speakers that the player has.

A sound that already plays uses them after its next [`LoopingSound::change`](#loopingsoundchange).

**Example**

```rust
use porpoise::sound::{Speakers, set_speakers};

set_speakers(Speakers::Surround);
```

## Play long music from a file

### `Track`

```rust,ignore
use porpoise::sound::Track;

struct Track(u32)
```

A long sound that is read from the SD card or the disc while it plays.

Use a track for music, speech or background noise. Porpoise reads the file in the background, also while your game is paused. The samples wait in sound memory, so a track of any length takes almost no main memory. Four tracks can be open. A track stops when you drop it. Make the file with `porpoise_build::write_track`.

**Example**

```rust
use porpoise::sound::Track;

let road = Track::start("music/road.track", 0.5);
```

#### `Track::start`

```rust,ignore
fn start(path: &str, volume: f32) -> Track
```

Opens a track. It starts to play as soon as Porpoise has read enough of it.

`path` is as in [`read_file`](files.md#read_file). `volume` goes from 0.0 (silent) to 1.0 (as loud as the file). At 0.0 the track pauses.

#### `Track::volume`

```rust,ignore
fn volume(&self, volume: f32)
```

Sets the volume, from 0.0 (silent) to 1.0 (as loud as the file), without a click. At 0.0 the track pauses.

#### `Track::change`

```rust,ignore
fn change(&self, tone: Tone)
```

Changes the [`Tone`](#tone) of the track, such as its pitch or low-pass, without a click. The new tone replaces every setting of the old one. `behind` has no effect, because a track always comes from the front. A track that is [`important`](#toneimportant), such as speech, is not lowered by [`lower_music`](#lower_music).

#### `Track::is_ready`

```rust,ignore
fn is_ready(&self) -> bool
```

Returns `true` when Porpoise has read enough to play without a gap.

#### `Track::is_finished`

```rust,ignore
fn is_finished(&self) -> bool
```

Returns `true` after the last sample of a track that does not repeat.

#### `Track::error`

```rust,ignore
fn error(&self) -> Option<FileError>
```

Returns why Porpoise cannot read the track, such as `NotFound`, or `None` if there is no error.

`Failed` also means that the file is no track, or that four are open already.

#### `Track::gaps`

```rust,ignore
fn gaps(&self) -> u32
```

Returns how many gaps of 5.3 ms the track had, because the card or the disc was too slow.

## Play sounds that the game made

### `Samples`

```rust,ignore
use porpoise::sound::Samples;

struct Samples(Sound)
```

The samples of a sound that your code calculated.

[`Samples::sound`](#samplessound) returns a [`Sound`](#sound-1) that you play like one from `assets`.

The samples are in sound memory, 16 MB that are separate from main memory. Keep the `Samples` in a field. When you drop it, every sound that uses the samples stops.

**Example**

```rust
use porpoise::sound::Samples;

let wave: Vec<i16> = (0..4800).map(|i| (sin(i as f32 * 0.1) * 8000.0) as i16).collect();
let beep = Samples::new(&wave, 48_000).expect("sound memory has room");
play(beep.sound());
```

#### `Samples::new`

```rust,ignore
fn new(samples: &[i16], rate: u32) -> Option<Samples>
```

Copies samples into sound memory. Returns `None` when there is no room.

A sample goes from -32768 to 32767. `rate` is the number of samples per second.

#### `Samples::sound`

```rust,ignore
fn sound(&self) -> Sound
```

Returns the sound, for `play`, `play_as` or a `LoopingSound`.

## Make sound while the game runs

### `Stream`

```rust,ignore
use porpoise::stream::Stream;

struct Stream
```

Plays the samples that you push into it, one after the other.

It holds 8192 samples for each speaker. The sound starts when 1024 samples wait. If the stream runs empty, the sound pauses until 1024 samples wait again. Only one stream can be open. Dropping it stops the sound.

**Example**

```rust
use porpoise::stream::Stream;

let mut stream = Stream::open(32_000);
let samples = vec![0; stream.free_samples()];
stream.push(&samples);
```

#### `Stream::open`

```rust,ignore
fn open(rate: u32) -> Stream
```

Opens a stream with the volume 1.0. `rate` is the number of samples per second, such as 32000.

#### `Stream::free_samples`

```rust,ignore
fn free_samples(&self) -> usize
```

Returns how many samples fit into the stream now, counted for one speaker.

Push that many in each update, so that the stream does not run empty.

#### `Stream::push`

```rust,ignore
fn push(&mut self, samples: &[i16]) -> usize
```

Adds samples that both speakers play. Returns how many of them fit.

A sample goes from -32768 to 32767, and 0 is silence. Samples that do not fit are left out.

#### `Stream::push_stereo`

```rust,ignore
fn push_stereo(&mut self, pairs: &[[i16; 2]]) -> usize
```

Adds pairs of a left and a right sample. Returns how many pairs fit.

A sample goes from -32768 to 32767. Pairs that do not fit are left out.

#### `Stream::finish`

```rust,ignore
fn finish(&mut self)
```

Plays the samples that are left, to the last one. Call it when no more samples come.

Without this call, a rest of fewer than 1024 samples may not be played.

#### `Stream::samples_played`

```rust,ignore
fn samples_played(&self) -> u32
```

Returns how many samples were played since the start or since [`Stream::clear`](#streamclear).

Divide it by [`Stream::rate`](#streamrate) for the time in seconds.

#### `Stream::is_finished`

```rust,ignore
fn is_finished(&self) -> bool
```

Returns `true` when every sample was played. Also `true` when nothing was pushed yet.

#### `Stream::rate`

```rust,ignore
fn rate(&self) -> u32
```

Returns the number of samples per second, as given to [`Stream::open`](#streamopen).

#### `Stream::pause`

```rust,ignore
fn pause(&mut self, paused: bool)
```

Pauses the sound with `true`, and continues it with `false`.

#### `Stream::volume`

```rust,ignore
fn volume(&mut self, volume: f32)
```

Sets the volume, from 0.0 (silent) to 1.0. Values outside are moved to the nearest end.

#### `Stream::clear`

```rust,ignore
fn clear(&mut self)
```

Drops the samples that were not played yet, for example after a jump in a song.

The stream then runs, also if it was paused or finished, and [`Stream::samples_played`](#streamsamples_played) starts at 0. The volume stays.

## See how busy the sound chip is

### `chip_load`

```rust,ignore
use porpoise::sound::chip_load;

fn chip_load() -> ChipLoad
```

Returns how busy the sound chip is, and what it mixes.

### `ChipLoad`

```rust,ignore
use porpoise::sound::ChipLoad;

struct ChipLoad
```

How busy the sound chip is, and what it mixes.

| Field | Type | Meaning |
| --- | --- | --- |
| `most` | `f32` | The longest time for a block since the last call, where 1.0 is all the time there is. |
| `late` | `u32` | How many blocks of sound were not ready in time since the game started. The player hears a short gap for each. |
| `voices` | `u32` | The number of sounds that the chip mixes, without music and tracks. |
| `memory_left` | `u32` | Bytes of sound memory that are free. |

### `recoveries`

```rust,ignore
use porpoise::sound::recoveries;

fn recoveries() -> (u32, u32)
```

Returns two counts since the game started. The first counts restarts of the sound output. The second counts times the mixer recovered by taking an unread reply or reloading its program on the sound chip.

Made from [`crates/porpoise/src/sound/mod.rs`](../../crates/porpoise/src/sound/mod.rs), [`crates/porpoise/src/sound/looping_sound.rs`](../../crates/porpoise/src/sound/looping_sound.rs), [`crates/porpoise/src/sound/tone.rs`](../../crates/porpoise/src/sound/tone.rs), [`crates/porpoise/src/sound/track.rs`](../../crates/porpoise/src/sound/track.rs), [`crates/porpoise/src/sound/samples.rs`](../../crates/porpoise/src/sound/samples.rs), [`crates/porpoise/src/sound/stream.rs`](../../crates/porpoise/src/sound/stream.rs).
