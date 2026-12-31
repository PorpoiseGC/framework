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

Up to 28 sounds play at the same time, and the music in addition. A sound with two channels counts as two. If all are in use, a new sound replaces the quietest one that `play` started. When every other sound is louder than the new one, the new one is left out.

**To make sound effects less tiring,** record two or three takes of a step or a hit, and play a random one:

```rust
play_with([STEP_1, STEP_2, STEP_3][random(0, 2)], 1.0, random(0.95, 1.05));
```

Reference: [`random`](api/numbers.md#random)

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

The game starts with these values. `play_with` multiplies its own volume by the one for sounds. `music_volume` also changes the music that plays. `sound_volume` changes only the sounds that start afterwards.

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

`change` sets everything else about it, with a [`Tone`](#set-how-a-sound-is-heard). A `LoopingSound` counts as one of the 28 sounds, and no other sound replaces it. If none is free, it stays silent until one is.

## Set how a sound is heard

`play_as` plays a sound with a `Tone`. It sets each speaker, the pitch, how clear the sound is, and its echo:

```rust
use porpoise::sound::{Tone, play_as};

let far = Tone { left: 0.3, right: 0.6, echo: 0.5, low_pass: 3000.0, ..Tone::default() };
play_as(COIN, far);
```

Reference: [`play_as`](api/sound.md#play_as)

- **Volume:** `left` and `right` set each speaker.
- **Echo:** `echo` is how loud the sound goes into the echo. All sounds share one echo.
- **Low-pass:** `low_pass` makes a sound dull, as from behind a wall. It is the frequency in Hz above which the sound gets quieter, and 0 leaves the sound as it is.
- **Wait:** `wait` delays the sound, in seconds.

**To make all sounds quiet or dull at once,** as in a pause or under water, call `all_sounds(0.5, 800.0)`. Music does not change.

## Place a sound in the world

`Tone::from_place` works out how your camera hears a sound at a place. In this scene, a fire burns while the camera turns:

```rust,scene
use porpoise::sound::Tone;

const FIREPLACE: Vec3 = Vec3 { x: 3.0, y: 0.0, z: 0.0 };

struct Camp {
    camera: Camera,
    fire: LoopingSound,
}

impl Default for Camp {
    fn default() -> Self {
        Camp { camera: Camera::new(vec3(0, 2, 6), vec3(0, 2, 0)), fire: LoopingSound::start(ENGINE, 0.0) }
    }
}

impl Scene for Camp {
    fn update(&mut self) {
        self.camera.at.x += stick().x; // look around
        self.fire.change(Tone::from_place(&self.camera, FIREPLACE, 4));
    }
}
```

Reference: [`Camera::new`](api/camera.md#cameranew), [`vec3`](api/numbers.md#vec3), [`LoopingSound::start`](api/sound.md#loopingsoundstart), [`stick`](api/controllers.md#stick), [`LoopingSound::change`](api/sound.md#loopingsoundchange), [`Tone::from_place`](api/sound.md#tonefrom_place)

The last number is the distance at which the sound has half its volume. Farther away it gets quieter and duller, and at 14 times that distance it is silent. A sound behind the camera is duller than one in front.

For a sound that plays once, use `play_as(COIN, Tone::from_place(&self.camera, place, 4))`. It keeps the place where it started.

## Mono, stereo and surround

The player can choose the speakers. Porpoise starts with mono or stereo, as set in the console's own menu. Surround is for a receiver with Dolby Pro Logic II, which plays [placed sounds](#place-a-sound-in-the-world) from the speakers behind the player. It works through the normal stereo cable, and takes no time from your game.

Add a row to the [menu](menus.md) with the options:

```rust,scene
use porpoise::sound::{Speakers, set_speakers, speakers};

#[derive(Default)]
struct SoundOptions;

impl Scene for SoundOptions {
    fn menu(&mut self, menu: &mut Menu) {
        let mut chosen = speakers() as usize;
        if menu.select("Speakers", &mut chosen, &Speakers::NAMES) {
            set_speakers(chosen.into());
        }
    }
}
```

Reference: [`speakers`](api/sound.md#speakers-1), [`Menu::select`](api/menus.md#menuselect), [`set_speakers`](api/sound.md#set_speakers)

To keep the choice, save its number, and call `set_speakers` with it when the game starts.

Offer surround only as a choice. Without such a receiver, sounds from behind are hard to place. In Dolphin, choose Config > Audio > Dolby Pro Logic II Decoder to hear it on a computer with surround speakers.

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

Only one stream can be open. It does not count as one of the 28 sounds.

## Sounds that you calculate once

`Samples` keeps a sound that your code calculated. It is in sound memory (ARAM), 16 MB beside main memory, so it takes nothing from the memory of your game. `sound()` gives you a `Sound` that you play like one from a file:

```rust,scene
use porpoise::sound::Samples;

struct Cave {
    drip: Samples,
}

impl Default for Cave {
    fn default() -> Self {
        let samples: Vec<i16> = (0..3200)
            .map(|i| ((i as f32 * 9.9).sin_degrees() * (3200 - i) as f32 * 4.0) as i16)
            .collect();
        Cave { drip: Samples::new(&samples, 32_000).expect("sound memory has room") }
    }
}

impl Scene for Cave {
    fn update(&mut self) {
        if just_pressed(A) {
            play(self.drip.sound());
        }
    }
}
```

Reference: [`FloatExt::sin_degrees`](api/numbers.md#floatextsin_degrees), [`Samples::new`](api/sound.md#samplesnew), [`just_pressed`](api/controllers.md#just_pressed), [`play`](api/sound.md#play), [`Samples::sound`](api/sound.md#samplessound)

The sounds stop when you drop the `Samples`, so keep it in a field.

## Long music from a file

A `Track` is read from an [SD card](files-and-network.md) or the disc while it plays, so it can be longer than the memory. Pack a WAV file with stereo sound into a track in your [`build.rs`](making-assets.md), or in a small program on your computer:

```rust,ignore
porpoise_build::write_track("music/road.wav", "card/music/road.track", true)?; // true: starts again at the end
```

Start the track, and keep it in a field. It stops when you drop it:

```rust,scene
use porpoise::sound::Track;

struct Drive {
    road: Track,
}

impl Default for Drive {
    fn default() -> Self {
        Drive { road: Track::start("music/road.track", 0.5) }
    }
}

impl Scene for Drive {
    fn update(&mut self) {
        self.road.volume(if held(A) { 0.5 } else { 0.2 });
    }
}
```

Reference: [`Track::start`](api/sound.md#trackstart), [`Track::volume`](api/sound.md#trackvolume), [`held`](api/controllers.md#held)

Four tracks can be open. To fade from one to another, change both volumes a little in every update. A track at volume 0 waits where it is. If the file is missing, `error()` says why, and the game goes on without music.

## Hear in Dolphin what the console plays

Porpoise mixes on the console's sound chip, so the processor is free for your game. `porpoise dev` and `porpoise play` start Dolphin with an exact copy of that chip, so you hear what the console plays.

Dolphin's normal sound mode cannot run Porpoise's program for the chip. Porpoise notices it, and the processor mixes instead. The game sounds the same, but each [frame](glossary.md#frame) takes longer. That happens with `--fast`, and when a player opens your game in Dolphin. To hear the chip there, open Config > Audio and choose an LLE engine.

`chip_load()` says which of the two mixes, and how busy the chip is.

## Test a sound

In a [test](testing.md), `hear(COIN)` fails when the game did not play the sound. `times_heard(COIN)` counts it, and `hear_music(TUNE)` fails when this music is not playing.
