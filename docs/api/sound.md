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
| [`sound_volume`](#sound_volume) | Sets the volume of all sounds that [`play`](#play), [`play_with`](#play_with) and [`play_as`](#play_as) start after this call. |
| [`music_volume`](#music_volume) | Sets the volume of the music, also of music that already plays. |
| [`Sound`](#sound-1) | A sound from the folder `assets`, where `coin.wav` is `COIN`, or from [`Samples`](#samples) that your code calculated. |

| Keep a sound playing and change it |  |
| --- | --- |
| [`LoopingSound`](#loopingsound) | A sound that repeats until you drop it, and that you can change while it plays. |
| [`LoopingSound::start`](#loopingsoundstart) | Starts a sound that repeats. |
| [`LoopingSound::start_together`](#loopingsoundstart_together) | Starts several sounds at the same moment and keeps them in step, for music in layers. |
| [`LoopingSound::volume`](#loopingsoundvolume) | Sets the volume, from 0.0 (silent) to 1.0 (as loud as the file). |
| [`LoopingSound::stereo_volume`](#loopingsoundstereo_volume) | Sets the volume of the left and the right speaker, each from 0.0 to 1.0. |
| [`LoopingSound::change`](#loopingsoundchange) | Changes everything about how it is heard, such as its pitch. |

| Set how a sound is heard, and from where |  |
| --- | --- |
| [`Tone`](#tone) | How a sound is heard. |
| [`Tone::from_place`](#tonefrom_place) | Returns how the camera hears a sound at a place in the world. |
| [`Tone::from_direction`](#tonefrom_direction) | Returns how a sound at a place is heard, as seen by the player. |
| [`play_as`](#play_as) | Plays a sound once, with everything that a [`Tone`](#tone) sets. |
| [`all_sounds`](#all_sounds) | Sets the volume and the low-pass of all sounds together, as in a pause or under water. |

| Choose the speakers |  |
| --- | --- |
| [`Speakers`](#speakers) | The speakers that the player has. |
| [`speakers`](#speakers-1) | Returns the speakers for which Porpoise mixes. |
| [`set_speakers`](#set_speakers) | Sets the speakers that the player has. |

| Play long music from a file |  |
| --- | --- |
| [`Track`](#track) | A long sound that is read from the SD card or the disc while it plays. |
| [`Track::start`](#trackstart) | Starts to read a track. |
| [`Track::volume`](#trackvolume) | Sets the volume, from 0.0 to 1.0. |
| [`Track::change`](#trackchange) | Changes everything about how it is heard, such as its pitch or its low-pass. |
| [`Track::is_ready`](#trackis_ready) | Returns `true` when enough is read to play without a gap. |
| [`Track::is_finished`](#trackis_finished) | Returns `true` after the last sample of a track that does not repeat. |
| [`Track::error`](#trackerror) | Returns why the track cannot be read, such as `NotFound`, or `None` when all is well. |
| [`Track::gaps`](#trackgaps) | Returns how many blocks were silent, because the card or the disc was too slow. |

| Play sounds that the game made |  |
| --- | --- |
| [`Samples`](#samples) | The samples of a sound that your code calculated. [`Samples::sound`](#samplessound) returns the sound, to play as one from `assets`. |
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

| See how the mixing goes |  |
| --- | --- |
| [`chip_load`](#chip_load) | Returns how the mixing goes. |
| [`ChipLoad`](#chipload) | How the mixing goes. |

## Play sounds and music

### `play`

```rust,ignore
fn play(sound: Sound)
```

Plays a sound once.

Up to 28 sounds play at the same time, and a sound with two channels counts as two. If there are more, the loudest are heard: a new sound takes the place of the quietest one, or is left out if it is the quietest itself. To change the volume or the pitch, use [`play_with`](#play_with).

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
| `place` | `u32` | Where [`Samples`](#samples) are in sound memory, or 0 for a sound from `assets`. |

## Keep a sound playing and change it

### `LoopingSound`

```rust,ignore
struct LoopingSound
```

A sound that repeats until you drop it, and that you can change while it plays.

Keep it in a field of your scene. The sound stops when the scene closes. It counts as one of the 28 sounds that play at the same time, and no other sound takes its place. If there is no room when it starts, it is silent, and starts when you change it and there is room again.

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

Changes everything about how it is heard, such as its pitch. It gets there without a click.

**Example**

```rust
use porpoise::sound::Tone;

let engine = LoopingSound::start(ENGINE, 0.5);
engine.change(Tone { pitch: 1.5, ..Tone::default() });
```

## Set how a sound is heard, and from where

### `Tone`

```rust,ignore
use porpoise::sound::Tone;

struct Tone
```

How a sound is heard. Start from the default, or from a place in the world with [`Tone::from_place`](#tonefrom_place).

| Field | Type | Meaning |
| --- | --- | --- |
| `left` | `f32` | The volume of the left speaker, from 0.0 to 2.0. |
| `right` | `f32` | The volume of the right speaker, from 0.0 to 2.0. |
| `behind` | `f32` | How far behind the player it is, from 0.0 (between the speakers in front) to 1.0 (right behind). Only `Speakers::Surround` plays it from there. A sound with two channels always comes from the front. |
| `pitch` | `f32` | A factor above 0: 2.0 is one octave higher. |
| `low_pass` | `f32` | The frequency in Hz above which the sound gets quieter, or 0.0 to leave it as it is. |
| `echo` | `f32` | How loud it goes into the echo, from 0.0 to 2.0. |
| `wait` | `f32` | The seconds until it starts. A sound that already plays ignores it. |

**Example**

```rust
use porpoise::sound::{Tone, play_as};

play_as(COIN, Tone { left: 0.3, right: 0.8, echo: 0.4, ..Tone::default() });
```

#### `Tone::from_place`

```rust,ignore
fn from_place(camera: &Camera, place: Vec3, near: impl Number) -> Tone
```

Returns how the camera hears a sound at a place in the world.

The sound is quieter with distance, louder on its side, and duller far away and behind you. `near` is the distance at which it has half its volume. At 14 times that distance it is silent.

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

Returns how a sound at a place is heard, as seen by the player.

In `there`, `x` goes to the right, `y` up and `z` ahead. Use it when your game does not draw with a [`Camera`](camera.md#camera-1). The rest is as in [`Tone::from_place`](#tonefrom_place).

### `play_as`

```rust,ignore
use porpoise::sound::play_as;

fn play_as(sound: Sound, tone: Tone)
```

Plays a sound once, with everything that a [`Tone`](#tone) sets.

That is the volume of each speaker, a place in the world, the pitch, a low-pass, an echo and a wait. The volumes are multiplied by the volume from [`sound_volume`](#sound_volume).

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

Sets the volume and the low-pass of all sounds together, as in a pause or under water.

The low-pass is in Hz, and 0.0 leaves the sounds as they are. Music, a [`Track`](#track) and a [`Stream`](#stream) do not change.

## Choose the speakers

### `Speakers`

```rust,ignore
use porpoise::sound::Speakers;

enum Speakers
```

The speakers that the player has.

| Value | Meaning |
| --- | --- |
| `Mono` | One speaker, or a player who hears with one ear. Both sides play the same. |
| `Stereo` | Two speakers or headphones. |
| `Surround` | A receiver with Dolby Pro Logic II and speakers behind the player. Without such a receiver, sounds from behind seem to have no clear place. |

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

Sets the speakers that the player has. Sounds that already play move to their new place when you change them.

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

It can be music, speech or the noise of a place. Porpoise reads it in the background, also during a pause. What is read ahead is in sound memory, so a track of any length takes almost nothing from main memory. Four tracks can be open. Dropping it stops the sound. Make the file with `porpoise_build::write_track`.

**Example**

```rust
use porpoise::sound::Track;

let road = Track::start("music/road.track", 0.5);
```

#### `Track::start`

```rust,ignore
fn start(path: &str, volume: f32) -> Track
```

Starts to read a track. It plays as soon as enough is read.

`path` is as in [`read_file`](files.md#read_file). `volume` goes from 0.0 (silent) to 1.0 (as loud as the file). At 0.0 the track waits where it is.

#### `Track::volume`

```rust,ignore
fn volume(&self, volume: f32)
```

Sets the volume, from 0.0 to 1.0. It gets there without a click. At 0.0 the track waits where it is.

#### `Track::change`

```rust,ignore
fn change(&self, tone: Tone)
```

Changes everything about how it is heard, such as its pitch or its low-pass. A track always comes from the front.

#### `Track::is_ready`

```rust,ignore
fn is_ready(&self) -> bool
```

Returns `true` when enough is read to play without a gap.

#### `Track::is_finished`

```rust,ignore
fn is_finished(&self) -> bool
```

Returns `true` after the last sample of a track that does not repeat.

#### `Track::error`

```rust,ignore
fn error(&self) -> Option<FileError>
```

Returns why the track cannot be read, such as `NotFound`, or `None` when all is well.

`Failed` also means that the file is no track, or that four are open already.

#### `Track::gaps`

```rust,ignore
fn gaps(&self) -> u32
```

Returns how many blocks were silent, because the card or the disc was too slow.

## Play sounds that the game made

### `Samples`

```rust,ignore
use porpoise::sound::Samples;

struct Samples(Sound)
```

The samples of a sound that your code calculated. [`Samples::sound`](#samplessound) returns the sound, to play as one from `assets`.

They are in sound memory, which has 16 MB of its own, so they take nothing from main memory. Keep them in a field: dropping them stops every sound that plays them.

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

## See how the mixing goes

### `chip_load`

```rust,ignore
use porpoise::sound::chip_load;

fn chip_load() -> ChipLoad
```

Returns how the mixing goes.

### `ChipLoad`

```rust,ignore
use porpoise::sound::ChipLoad;

struct ChipLoad
```

How the mixing goes.

| Field | Type | Meaning |
| --- | --- | --- |
| `is_chip` | `bool` | Whether the sound chip mixes. In Dolphin's fast sound mode the processor does. |
| `most` | `f32` | The longest time for a block since the last call, where 1.0 is all the time there is. |
| `late` | `u32` | Blocks that came too late since the start. They were silent. |
| `voices` | `u32` | Sounds that play, without the music and the tracks. |
| `memory_left` | `u32` | Bytes of sound memory that are free. |

Made from [`crates/porpoise/src/sound/mod.rs`](../../crates/porpoise/src/sound/mod.rs), [`crates/porpoise/src/sound/looping_sound.rs`](../../crates/porpoise/src/sound/looping_sound.rs), [`crates/porpoise/src/sound/tone.rs`](../../crates/porpoise/src/sound/tone.rs), [`crates/porpoise/src/sound/track.rs`](../../crates/porpoise/src/sound/track.rs), [`crates/porpoise/src/sound/samples.rs`](../../crates/porpoise/src/sound/samples.rs), [`crates/porpoise/src/sound/stream.rs`](../../crates/porpoise/src/sound/stream.rs).
