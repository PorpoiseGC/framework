# Sound and music

Play sounds and music, keep an engine running, and make sound in code. The [sound reference](api/sound.md) lists every function.

Put a WAV file in the folder `assets`. `coin.wav` becomes `COIN` in your code. The file can have one or two channels, with 8, 16 or 24 bits. The build packs it to about a quarter of its size.

## Play a sound

`play` plays a sound once. `play_with` also takes a volume and a pitch:

```rust
play(COIN);
play_with(COIN, 0.8, 1.5);
```

Reference: [`play`](api/sound.md#play), [`play_with`](api/sound.md#play_with)

- **Volume:** 0 is silent, and 1 is the full volume of sounds, which [starts at 0.8](#set-the-volume).
- **Pitch:** 2 is one octave higher and takes half the time. 0.5 is one octave lower.

Up to 15 sounds play at the same time, and the music in addition. If all 15 are in use, `play` does nothing, so no sound is cut off.

## Play music

`play_music` repeats a sound until you stop it:

```rust
play_music(TUNE);
```

Reference: [`play_music`](api/sound.md#play_music)

The music goes on when the scene changes. `stop_music()` ends it, and `play_music` with other music replaces it. If `TUNE` already plays, `play_music(TUNE)` does nothing, so you can call it in `enter` of every scene.

**To get a first tune,** make one in a music program and export it as WAV, or convert a file. `-ar 32000` stores fewer samples a second than most music files have, so the tune takes less memory:

```bash
ffmpeg -i song.mp3 -ar 32000 assets/tune.wav
```

Use only music that you may share, so none from another game or a streaming service. Read the license of free music too. Many licenses ask you to name the author.

**To play an intro only once,** set a loop point. A loop point is the place where each repeat starts. Set it in a sound editor that saves loops in WAV files, and Porpoise reads it from there. Without one, the music repeats from the beginning.

## Set the volume

Music and sounds each have a volume from 0 to 1:

```rust
music_volume(0.5);
sound_volume(0.8);
```

Reference: [`music_volume`](api/sound.md#music_volume), [`sound_volume`](api/sound.md#sound_volume)

The game starts with these values. `play_with` multiplies its own volume by the one for sounds. `music_volume` also changes the music that plays. `sound_volume` changes only the sounds that `play` and `play_with` start afterwards, and no `LoopingSound`.

Porpoise does not save these volumes. The game below has an options screen with a slider. The slider changes `VOLUME`, a [`Saved`](saving.md) value from 0 to 10 on the memory card, and `apply_volume` makes the music follow it:

```rust,scene
const VOLUME: Saved<i32> = Saved::new("volume", 5);

fn apply_volume() {
    music_volume(VOLUME.load() as f32 / 10.0);
}

#[derive(Default)]
struct Title;

impl Scene for Title {
    fn enter(&mut self) {
        apply_volume(); // the volume from the last time
        play_music(TUNE);
    }

    fn update(&mut self) {
        if just_pressed(A) {
            open(Options);
        }
    }

    fn draw(&self) {
        center!(240, "Press A for the options");
    }
}

#[derive(Default)]
struct Options;

impl Scene for Options {
    fn view(&mut self, ui: &mut Ui) {
        view!(ui, <column class="justify-center px-40">
            <slider value={VOLUME} min="0" max="10" @change={apply_volume()}>"Music"</slider>
            <button @press={close()}>"Back"</button>
        </column>);
    }
}
```

Reference: [`Saved::new`](api/saving.md#savednew), [`Saved::load`](api/saving.md#savedload), [`play_music`](api/sound.md#play_music), [`just_pressed`](api/controllers.md#just_pressed), [`open`](api/scenes.md#open), [`center!`](api/words.md#center), [`view!`](api/views.md#view), [`close`](api/scenes.md#close)

The tags are those of a [view](views.md). A [menu](menus.md) has a slider too.

## A sound that you keep

A `LoopingSound` repeats until you drop it. Use it for an engine, wind or a siren. In this scene, the engine gets louder while the player holds A:

```rust,scene
struct Race {
    engine: LoopingSound,
    speed: f32,
}

impl Default for Race {
    fn default() -> Self {
        Race { engine: LoopingSound::start(ENGINE, 0.2), speed: 0.0 }
    }
}

impl Scene for Race {
    fn update(&mut self) {
        let goal = if held(A) { 1.0 } else { 0.0 };
        self.speed = self.speed.move_towards(goal, 0.01);
        self.engine.volume(0.2 + self.speed * 0.6);
    }
}
```

Reference: [`LoopingSound::start`](api/sound.md#loopingsoundstart), [`held`](api/controllers.md#held), [`FloatExt::move_towards`](api/numbers.md#floatextmove_towards), [`LoopingSound::volume`](api/sound.md#loopingsoundvolume)

The engine stops when the scene closes, because its field is dropped then. If you open a pause menu on top, the engine goes on. Call `volume(0.0)` before you open the menu, and set the volume again in `resume`.

`stereo_volume(1.0, 0.4)` sets the left and the right speaker. A `LoopingSound` uses one of the 15 sounds, and music does not. If none is free, it stays silent.

## Music in layers

`start_together` starts several sounds at the same moment and keeps them in step. The files should have the same length. Set a layer to 0, and bring it in later:

```rust
let [calm, drums] = LoopingSound::start_together([TUNE, DRUMS], 1.0);
drums.volume(0.0);
```

Reference: [`LoopingSound::start_together`](api/sound.md#loopingsoundstart_together), [`LoopingSound::volume`](api/sound.md#loopingsoundvolume)

Keep both in fields of the scene. When the fight starts, call `drums.volume(1.0)`.

## Sound that you make

A `Stream` plays samples that your code calculates or reads from a file. This scene plays a tone:

```rust,scene
use porpoise::stream::Stream;

struct Tone {
    stream: Stream,
    angle: f32,
}

impl Default for Tone {
    fn default() -> Self {
        Tone { stream: Stream::open(32_000), angle: 0.0 }
    }
}

impl Scene for Tone {
    fn update(&mut self) {
        let mut samples = vec![0; self.stream.free_samples()];
        for sample in &mut samples {
            *sample = (self.angle.sin_degrees() * 8000.0) as i16;
            self.angle = (self.angle + 4.95) % 360.0; // 440 times a second
        }
        self.stream.push(&samples);
    }
}
```

Reference: [`Stream::open`](api/sound.md#streamopen), [`Stream::free_samples`](api/sound.md#streamfree_samples), [`FloatExt::sin_degrees`](api/numbers.md#floatextsin_degrees), [`Stream::push`](api/sound.md#streampush)

- **Fill the stream in every update.** It holds 8192 samples, about a quarter of a second at this rate. If it runs empty, the sound pauses until 1024 samples wait.
- **For stereo,** use `push_stereo` with pairs of left and right.
- **For the time in seconds,** divide `samples_played()` by `rate()`.
- **At the end of a song,** call `finish()`. The stream plays what is left, and then `is_finished()` returns true.
- **After a jump,** `clear()` drops what the player has not heard yet.

Only one stream can be open. It does not use one of the 15 sounds.

## Long music from a file

A `Song` is read from an [SD card](files-and-network.md) or the disc while it plays, so it can be longer than the memory. It needs 130 KB, for a song of any length. Pack a WAV file with stereo sound into a song in your [`build.rs`](making-assets.md), or in a small program on your computer:

```rust,ignore
porpoise_build::write_song("music/road.wav", "card/music/road.song", true)?; // true: starts again at the end
```

A song gives you samples, and you push them into a [`Stream`](#sound-that-you-make):

```rust,scene
use porpoise::{sound::Song, stream::Stream};

struct Drive {
    stream: Stream,
    road: Song,
}

impl Default for Drive {
    fn default() -> Self {
        Drive { stream: Stream::open(32_000), road: Song::open("music/road.song") }
    }
}

impl Scene for Drive {
    fn update(&mut self) {
        let mut pairs = vec![[0; 2]; self.stream.free_samples()];
        let count = self.road.read(&mut pairs);
        self.stream.push_stereo(&pairs[..count]);
    }
}
```

Reference: [`Song::open`](api/sound.md#songopen), [`Stream::open`](api/sound.md#streamopen), [`Song::read`](api/sound.md#songread), [`Stream::push_stereo`](api/sound.md#streampush_stereo)

Open the stream with the rate of the WAV file. To fade from one song to another, read both and add their samples. If the file is missing, `error()` says why, and the game goes on without music.

## Test a sound

In a [test](testing.md), `hear(COIN)` fails when the game did not play the sound. `times_heard(COIN)` counts it, and `hear_music(TUNE)` fails when this music is not playing.
