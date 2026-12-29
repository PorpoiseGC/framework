<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Sound

Sounds and music.

From [`crates/porpoise/src/sound/mod.rs`](../../crates/porpoise/src/sound/mod.rs), [`crates/porpoise/src/sound/looping_sound.rs`](../../crates/porpoise/src/sound/looping_sound.rs), [`crates/porpoise/src/sound/stream.rs`](../../crates/porpoise/src/sound/stream.rs).

## `Sound`

A sound from the `assets` folder.

## `play`

Plays a sound once. Up to fifteen at a time; one more is left out.

```rust,ignore
fn play(sound: Sound)
```

## `play_with`

The same, quieter or louder, and higher or lower: 2.0 is twice as high.

```rust,ignore
fn play_with(sound: Sound, volume: f32, pitch: f32)
```

## `play_music`

Plays again each time it ends. The same music goes on undisturbed.

```rust,ignore
fn play_music(sound: Sound)
```

## `stop_music`

Ends the music at once.

```rust,ignore
fn stop_music()
```

## `sound_volume`

How loud everything is from now on: 0 is silent, and 1 as loud as in the file.

```rust,ignore
fn sound_volume(volume: f32)
```

## `music_volume`

The same for the music.

```rust,ignore
fn music_volume(volume: f32)
```

## `LoopingSound`

Plays a sound over and over, for as long as you keep it.

```rust,ignore
let engine = LoopingSound::start(ENGINE, 0.2);
engine.volume(speed / FASTEST);
```

### `start`

`volume`: 0 is silent, and 1 as loud as in the file.

```rust,ignore
fn start(sound: Sound, volume: f32) -> LoopingSound
```

### `start_together`

They stay exactly in step, so layers of the same music can come and go.

```rust,ignore
fn start_together<const N: usize>(sounds: [Sound; N], volume: f32) -> [LoopingSound; N]
```

### `volume`

How loud it is from now on.

```rust,ignore
fn volume(&self, volume: f32)
```

### `stereo_volume`

How loud it is on the left and on the right.

```rust,ignore
fn stereo_volume(&self, left: f32, right: f32)
```

## `Stream`

Plays what is pushed into it, one after the other. Only one can be open.

### `open`

`rate` is how many samples a second has, such as 32000.

```rust,ignore
fn open(rate: u32) -> Stream
```

### `free_samples`

How many samples fit now. Push that many in each update, and it never runs dry.

```rust,ignore
fn free_samples(&self) -> usize
```

### `push`

Signed samples, the same for both sides. Says how many it took.

```rust,ignore
fn push(&mut self, samples: &[i16]) -> usize
```

### `push_stereo`

The same, with left and right in pairs.

```rust,ignore
fn push_stereo(&mut self, pairs: &[[i16; 2]]) -> usize
```

### `finish`

Nothing comes after this: plays what is left to its last sample.

```rust,ignore
fn finish(&mut self)
```

### `samples_played`

How many samples were heard since the start or since `clear`. Divided by `rate` that is the time in seconds.

```rust,ignore
fn samples_played(&self) -> u32
```

### `is_finished`

Whether all that was pushed has been heard.

```rust,ignore
fn is_finished(&self) -> bool
```

### `rate`

How many samples a second has.

```rust,ignore
fn rate(&self) -> u32
```

### `pause`

Holds the sound where it is, or goes on.

```rust,ignore
fn pause(&mut self, paused: bool)
```

### `volume`

0 to 1.

```rust,ignore
fn volume(&mut self, volume: f32)
```

### `clear`

Drops what was not heard yet, for example after a jump.

```rust,ignore
fn clear(&mut self)
```
