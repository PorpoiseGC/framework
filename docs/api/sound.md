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
| [`sound_volume`](#sound_volume) | Sets the volume of all sounds that [`play`](#play) and [`play_with`](#play_with) start after this call. |
| [`music_volume`](#music_volume) | Sets the volume of the music, also of music that already plays. |
| [`Sound`](#sound-1) | A sound from the folder `assets`: `coin.wav` is `COIN`. |

| Keep a sound playing and change it |  |
| --- | --- |
| [`LoopingSound`](#loopingsound) | A sound that repeats until you drop it, and whose volume you can change. |
| [`LoopingSound::start`](#loopingsoundstart) | Starts a sound that repeats. |
| [`LoopingSound::start_together`](#loopingsoundstart_together) | Starts several sounds at the same moment and keeps them in step, for music in layers. |
| [`LoopingSound::volume`](#loopingsoundvolume) | Sets the volume, from 0.0 (silent) to 1.0 (as loud as the file). |
| [`LoopingSound::stereo_volume`](#loopingsoundstereo_volume) | Sets the volume of the left and the right speaker, each from 0.0 to 1.0. |

| Play long music from a file |  |
| --- | --- |
| [`Track`](#track) | Music that is read from the SD card or the disc while it plays. |
| [`Track::open`](#trackopen) | Opens a song file and starts to read it. |
| [`Track::update`](#trackupdate) | Reads on in the background. |
| [`Track::change`](#trackchange) | Sets the volume, and the low-pass in Hz or 0.0. |
| [`Track::is_ready`](#trackis_ready) | Returns `true` when enough is read to start without a gap. |
| [`Track::error`](#trackerror) | Returns why the music cannot be read, or `None` when all is well. |
| [`Track::gaps`](#trackgaps) | Returns how many blocks were silent, because the card or the disc was too slow. |
| [`Song`](#song) | Music that is read from the SD card or the disc while it plays, with its left and right side. |
| [`Song::open`](#songopen) | Opens a song and starts to read it. |
| [`Song::read`](#songread) | Fills `pairs` with the next samples, and reads on in the background. |
| [`Song::restart`](#songrestart) | Starts again from the beginning. |
| [`Song::is_ready`](#songis_ready) | Returns `true` when enough is read to start without a gap. |
| [`Song::is_finished`](#songis_finished) | Returns `true` after the last sample of a song that does not repeat. |
| [`Song::error`](#songerror) | Returns why the song cannot be read, such as `NotFound`, or `None` when all is well. |

| Play sounds that the game made |  |
| --- | --- |
| [`Recording`](#recording) | Samples that the game calculated. |
| [`Recording::new`](#recordingnew) | Copies samples into sound memory. |
| [`play_recording`](#play_recording) | Plays a recording after `wait` milliseconds. |
| [`Tone`](#tone) | How a recording sounds. |
| [`HeldSound`](#heldsound) | A recording that you can change while it plays, for example its pitch. |
| [`HeldSound::start`](#heldsoundstart) | Starts a recording. |
| [`HeldSound::change`](#heldsoundchange) | Changes how it sounds. |
| [`all_sounds`](#all_sounds) | Sets the volume of all sounds together, and their low-pass in Hz or 0.0. |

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

Up to 15 sounds play at the same time. If all 15 are in use, this does nothing. To change the volume or the pitch, use [`play_with`](#play_with).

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

The music goes on when the scene changes. Other music replaces it. If this music already plays, nothing happens, so you can call this in `enter` of every scene.

### `stop_music`

```rust,ignore
fn stop_music()
```

Stops the music at once.

### `sound_volume`

```rust,ignore
fn sound_volume(volume: f32)
```

Sets the volume of all sounds that [`play`](#play) and [`play_with`](#play_with) start after this call.

`volume` goes from 0.0 (silent) to 1.0 (as loud as the file). At the start it is 0.8. Music, a [`LoopingSound`](#loopingsound) and sounds that already play do not change.

### `music_volume`

```rust,ignore
fn music_volume(volume: f32)
```

Sets the volume of the music, also of music that already plays.

`volume` goes from 0.0 (silent) to 1.0 (as loud as the file), and values outside are moved to the nearest end. At the start it is 0.5.

### `Sound`

```rust,ignore
struct Sound
```

A sound from the folder `assets`: `coin.wav` is `COIN`.

Use it with [`play`](#play), [`play_music`](#play_music) or [`LoopingSound`](#loopingsound).

| Field | Type | Meaning |
| --- | --- | --- |
| `channels` | `&'static [Channel]` | The packed data: one channel, or two for left and right. |
| `length` | `u32` | The length in samples of one channel. |
| `rate` | `u32` | The number of samples per second. |
| `loop_start` | `Option<u32>` | The sample where each repeat starts, or `None` for the beginning. It comes from the loop point of the WAV file. |
| `name` | `&'static str` | The name of the file in lower case, without its ending. |

## Keep a sound playing and change it

### `LoopingSound`

```rust,ignore
struct LoopingSound
```

A sound that repeats until you drop it, and whose volume you can change.

Keep it in a field of your scene. The sound stops when the scene closes. It uses one of the 15 sounds that can play at the same time. If none is free when it starts, it stays silent.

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

`volume` is the volume of each sound, from 0.0 to 1.0. The files should have the same length. If there are not enough free sounds for all of them, all stay silent.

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

## Play long music from a file

### `Track`

```rust,ignore
use porpoise::sound::Track;

struct Track
```

Music that is read from the SD card or the disc while it plays. Unlike a [`Song`](#song), it goes to the speakers by itself: the sound chip unpacks it, and what is read ahead is in sound memory.

Four tracks can be open. At volume 0.0 a track waits where it is. Make the file with `porpoise_build::write_song`.

#### `Track::open`

```rust,ignore
fn open(path: &str, rate: u32) -> Track
```

Opens a song file and starts to read it. `rate` is its number of samples per second. It is silent until [`Track::change`](#trackchange).

#### `Track::update`

```rust,ignore
fn update(&mut self)
```

Reads on in the background. Call it in every update.

#### `Track::change`

```rust,ignore
fn change(&mut self, volume: f32, low_pass: f32)
```

Sets the volume, and the low-pass in Hz or 0.0. It gets there without a click.

#### `Track::is_ready`

```rust,ignore
fn is_ready(&self) -> bool
```

Returns `true` when enough is read to start without a gap.

#### `Track::error`

```rust,ignore
fn error(&self) -> Option<FileError>
```

Returns why the music cannot be read, or `None` when all is well.

#### `Track::gaps`

```rust,ignore
fn gaps(&self) -> u32
```

Returns how many blocks were silent, because the card or the disc was too slow.

### `Song`

```rust,ignore
use porpoise::sound::Song;

struct Song
```

Music that is read from the SD card or the disc while it plays, with its left and right side. Many songs can be open, so a game can cross from one to another. Each needs 130 KB.

A song gives samples, and you decide what happens to them. Push them into a [`Stream`](#stream), alone or added to those of other songs. Make the file with `porpoise_build::write_song`.

**Example**

```rust
use porpoise::{sound::Song, stream::Stream};

let mut stream = Stream::open(32_000); // in enter
let mut song = Song::open("music/road.song");
let mut pairs = vec![[0; 2]; stream.free_samples()]; // in every update
let count = song.read(&mut pairs);
stream.push_stereo(&pairs[..count]);
```

#### `Song::open`

```rust,ignore
fn open(path: &str) -> Song
```

Opens a song and starts to read it. `path` is as in [`read_file`](files.md#read_file).

#### `Song::read`

```rust,ignore
fn read(&mut self, pairs: &mut [[i16; 2]]) -> usize
```

Fills `pairs` with the next samples, and reads on in the background. Returns how many there were: fewer than asked when the song ends, or when the card is slower than the music.

Call it in every update, also with an empty list, so that the song reads ahead.

#### `Song::restart`

```rust,ignore
fn restart(&mut self)
```

Starts again from the beginning.

#### `Song::is_ready`

```rust,ignore
fn is_ready(&self) -> bool
```

Returns `true` when enough is read to start without a gap.

#### `Song::is_finished`

```rust,ignore
fn is_finished(&self) -> bool
```

Returns `true` after the last sample of a song that does not repeat.

#### `Song::error`

```rust,ignore
fn error(&self) -> Option<FileError>
```

Returns why the song cannot be read, such as `NotFound`, or `None` when all is well.

After an error the song gives no more samples.

## Play sounds that the game made

### `Recording`

```rust,ignore
use porpoise::sound::Recording;

struct Recording
```

Samples that the game calculated. They are in sound memory, which has 16 MB of its own, so they take nothing from main memory.

Dropping it stops every sound that plays it.

**Example**

```rust
use porpoise::sound::{Recording, Tone, play_recording};

let samples: Vec<i16> = (0..3200).map(|i| (sin(i as f32 * 0.1) * 8000.0) as i16).collect();
let beep = Recording::new(&samples, 32_000, false).expect("there is room");
play_recording(&beep, Tone::default(), 0);
```

#### `Recording::new`

```rust,ignore
fn new(samples: &[i16], rate: u32, repeats: bool) -> Option<Recording>
```

Copies samples into sound memory. Returns `None` when there is no room.

`rate` is the number of samples per second. With `repeats`, the sound starts again at its end.

### `play_recording`

```rust,ignore
use porpoise::sound::play_recording;

fn play_recording(recording: &Recording, tone: Tone, wait: u32)
```

Plays a recording after `wait` milliseconds. If 28 recordings play already, it does nothing.

A recording that repeats goes on until it is dropped. To change it while it plays, use [`HeldSound`](#heldsound).

### `Tone`

```rust,ignore
use porpoise::sound::Tone;

struct Tone
```

How a recording sounds.

| Field | Type | Meaning |
| --- | --- | --- |
| `left` | `f32` | The volume of the left speaker, from 0.0 to 2.0. |
| `right` | `f32` | The volume of the right speaker, from 0.0 to 2.0. |
| `pitch` | `f32` | A factor above 0: 2.0 is one octave higher. |
| `low_pass` | `f32` | The frequency in Hz above which the sound gets quieter, or 0.0 to leave it as it is. |
| `echo` | `f32` | How loud it goes into the echo, from 0.0 to 2.0. |

### `HeldSound`

```rust,ignore
use porpoise::sound::HeldSound;

struct HeldSound
```

A recording that you can change while it plays, for example its pitch. It stops when you drop this.

**Example**

```rust
use porpoise::sound::{HeldSound, Recording, Tone};

let hum = Recording::new(&vec![4000; 100], 32_000, true).expect("there is room");
let mut engine = HeldSound::start(&hum, Tone::default());
engine.change(Tone { pitch: 1.5, ..Tone::default() });
```

#### `HeldSound::start`

```rust,ignore
fn start(recording: &Recording, tone: Tone) -> HeldSound
```

Starts a recording. If no voice is free, it stays silent.

#### `HeldSound::change`

```rust,ignore
fn change(&mut self, tone: Tone)
```

Changes how it sounds. It gets there without a click.

### `all_sounds`

```rust,ignore
use porpoise::sound::all_sounds;

fn all_sounds(volume: f32, low_pass: f32)
```

Sets the volume of all sounds together, and their low-pass in Hz or 0.0. Music, a [`Track`](#track) and a [`Stream`](#stream) do not change.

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
| `late` | `u32` | Blocks that came too late since the start. |
| `voices` | `u32` | Recordings that play. |
| `memory_left` | `u32` | Bytes of sound memory that are free. |

Made from [`crates/porpoise/src/sound/mod.rs`](../../crates/porpoise/src/sound/mod.rs), [`crates/porpoise/src/sound/looping_sound.rs`](../../crates/porpoise/src/sound/looping_sound.rs), [`crates/porpoise/src/sound/song.rs`](../../crates/porpoise/src/sound/song.rs), [`crates/porpoise/src/sound/track.rs`](../../crates/porpoise/src/sound/track.rs), [`crates/porpoise/src/sound/recording.rs`](../../crates/porpoise/src/sound/recording.rs), [`crates/porpoise/src/sound/stream.rs`](../../crates/porpoise/src/sound/stream.rs).
