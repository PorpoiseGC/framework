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

Up to 59 sounds can play at the same time as the music. If you start more, [the quietest ones stop](#when-there-are-too-many-sounds).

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

**To play an intro only once,** set a loop point. A loop point is the position where each repeat starts. Set it in a sound editor that saves loops in WAV files, and Porpoise reads it from there. Without one, the music repeats from the beginning.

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

The engine stops when the scene closes, because its field is dropped then. If you open a pause menu on top, the engine goes on, unless you [pause the sounds](#pause-and-stop-sounds).

To change the pitch, the echo or the speakers of a sound that plays, call `change` with a [`Tone`](#set-how-a-sound-is-heard).

## Set how a sound is heard

A `Tone` holds the settings of a sound. Start with `Tone::new()`, chain the settings that you need, and give the result to `play_as`:

```rust
use porpoise::sound::{Tone, play_as};

play_as(COIN, Tone::new().volume(0.6).echo(0.5).low_pass(3000.0));
```

Reference: [`play_as`](api/sound.md#play_as), [`Tone::new`](api/sound.md#tonenew), [`Tone::volume`](api/sound.md#tonevolume), [`Tone::echo`](api/sound.md#toneecho), [`Tone::low_pass`](api/sound.md#tonelow_pass)

| Setting | What it does |
|---|---|
| `volume(0.5)` | Sets the volume of the sound and its echo, from 0 to 2. 1 is as loud as the file. |
| `stereo_volume(0.3, 0.8)` | Sets the left and the right speaker, each from 0 to 2. |
| `pitch(2.0)` | Plays the sound faster and higher. 2 is one octave higher. |
| `low_pass(3000.0)` | Makes the sound dull, as if it came from behind a wall. Everything above this frequency in Hz gets quieter. |
| `echo(0.5)` | Adds an echo with this volume, from 0 to 2. All sounds share one echo. |
| `wait(0.2)` | Starts the sound after this many seconds. |
| `important()` | Lets the sound [replace louder ones](#when-there-are-too-many-sounds). |
| `max_copies(8)` | Sets how many copies may play at the same time. |

**To use the same settings in several places,** keep them in a constant: `const FAR_AWAY: Tone = Tone::new().volume(0.3).low_pass(2000.0);`

**To make all sounds quiet or dull at once,** as in a pause or under water, call `all_sounds(0.5, 800.0)`. Music does not change.

## When there are too many sounds

The sound chip has time for 59 sounds without effects. A sound with a high pitch, a low-pass, an echo or two channels takes more time. With all of them, about 40 sounds fit. When you start a sound and the chip has no time for it:

- **The quietest sound stops,** and the new one plays. If the new sound is the quietest, it does not play.
- **Important sounds play first,** even when they are quiet. Mark speech and warnings with `Tone::new().important()`.
- **Looping sounds never stop for a new sound.** If looping sounds alone are too many, the quietest ones become silent. They continue when the chip has time again.

At most four copies of one sound play at the same time, so that twenty hits at once do not become noise. A fifth copy replaces the quietest one. To allow more or fewer copies, set `max_copies`:

```rust
use porpoise::sound::{Tone, play_as};

play_as(COIN, Tone::new().max_copies(8));
```

Reference: [`play_as`](api/sound.md#play_as), [`Tone::new`](api/sound.md#tonenew), [`Tone::max_copies`](api/sound.md#tonemax_copies)

## Pause and stop sounds

`pause_sounds` pauses all sounds that play. `resume_sounds` continues each one from the same position. Sounds that you start during the pause play normally, so a pause menu can have sounds:

```rust,scene
use porpoise::sound::{pause_sounds, resume_sounds};

#[derive(Default)]
struct Level;

impl Scene for Level {
    fn update(&mut self) {
        if just_pressed(START) {
            pause_sounds();
            open(Paused);
        }
    }

    fn resume(&mut self) {
        resume_sounds();
    }

    fn draw(&self) {}
}

#[derive(Default)]
struct Paused;

impl Scene for Paused {
    fn update(&mut self) {
        if just_pressed(START) {
            close();
        }
    }

    fn draw(&self) {
        center!(240, "Paused");
    }
}
```

Reference: [`just_pressed`](api/controllers.md#just_pressed), [`pause_sounds`](api/sound.md#pause_sounds), [`open`](api/scenes.md#open), [`resume_sounds`](api/sound.md#resume_sounds), [`close`](api/scenes.md#close), [`center!`](api/words.md#center)

The music does not pause.

To stop a sound before its end, call `stop_sound(SPEECH)`, for example when the player skips a line of speech. It stops every copy of that sound, but not a `LoopingSound`.

## Lower the music for speech

`lower_music(0.4)` lowers the music to 40% of its volume for one update. Call it in every update while a character speaks:

```rust
use porpoise::sound::{is_playing, lower_music};

if is_playing(SPEECH) {
    lower_music(0.4);
}
```

Reference: [`is_playing`](api/sound.md#is_playing), [`lower_music`](api/sound.md#lower_music)

The volume falls in about a quarter of a second. After your last call, it rises again in about a second.

`lower_music` also lowers every [`Track`](#long-music-from-a-file). If a track contains the speech, change it to a `Tone` with `important()`, and its volume stays the same.

## Place a sound in the world

`Tone::from_place` calculates the volumes for a sound at a position in the world, as your camera hears it. In this scene, a fire burns while the player turns the camera:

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

For a sound that plays once, use `play_as(COIN, Tone::from_place(&self.camera, position, 4))`. Its volumes do not change afterwards, even when the camera moves.

## Mono, stereo and surround

The player can choose the speakers. Porpoise starts with mono or stereo, as set in the console's own menu. Surround needs a receiver with Dolby Pro Logic II. The receiver plays [sounds behind the camera](#place-a-sound-in-the-world) from the speakers behind the player. The normal stereo cable is enough, and your game does not get slower.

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

Do not turn surround on by default. Without such a receiver, the player cannot tell where a sound from behind comes from. In Dolphin, choose Config > Audio > Dolby Pro Logic II Decoder to hear it on a computer with surround speakers.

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

Only one stream can be open. It plays in addition to all sounds.

## Sounds that you calculate once

`Samples` stores a sound that your code calculated. The samples are in [sound memory](glossary.md#sound-memory), which is separate from the memory of your game. `sound()` returns a `Sound` that you play like one from a file:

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

Keep the `Samples` in a field. When you drop it, its sounds stop.

## Long music from a file

A `Track` reads music from the [SD card](files-and-network.md) or the disc while it plays, so the music can be larger than the memory.

### Choose between an asset and a track

| | WAV file in `assets`, with `play_music` | `Track` |
|---|---|---|
| **Use it for** | sound effects and short tunes | long music and long speech |
| **Main memory** for a minute in stereo, at 32,000 samples a second | 2.2 MB | almost none |
| **Files to give to the player** | only the `.dol` file | the `.dol` file and each track |
| **Starts** | at once | after the first part is read |
| **Loop point** | from the WAV file | always repeats from the beginning |
| **In `porpoise dev`** | plays | silent, because there is no SD card |

Start with an asset. Change to a track when the music makes the [memory](rust.md#mind-the-memory) too small, or the `.dol` file too large.

### Make a track

You make tracks yourself. Porpoise does not make them from the folder `assets`, does not copy them to the SD card, and does not check their paths in your code.

1. Make a folder `music` beside `Cargo.toml`, and put `road.wav` in it. Do not put it in `assets`, or the whole song also goes into your game.
2. Pack the file in your [`build.rs`](making-assets.md). `true` repeats the track at its end:

   ```rust,ignore
   use porpoise_build::write_track;

   fn main() {
       porpoise_build::assets();
       println!("cargo::rerun-if-changed=music/road.wav"); // packs the file again when you change it
       std::fs::create_dir_all("card/music").expect("card/music can be made");
       write_track("music/road.wav", "card/music/road.track", true).expect("road.wav can be packed");
   }
   ```

3. Run `porpoise build`. The file `card/music/road.track` appears, about a quarter as large as the WAV file.
4. Start the track in your game with the path below `card`: `Track::start("music/road.track", 0.5)`. If you rename or move the file, change this path too.
5. For the console, copy everything in `card` [into the folder of your `.dol` file](files-and-network.md#where-to-put-the-files). With `moon-lander/moon-lander.dol`, the track is `moon-lander/music/road.track`.
6. To hear the track in Dolphin, [give a script an SD card](scripts.md#settings-for-a-script) with this `card.py`:

   ```python
   from pathlib import Path

   def files():
       music = Path(__file__).parent / 'card/music'
       return {'music': {track.name: track.read_bytes() for track in music.glob('*.track')}}
   ```

### Play a track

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

Four tracks can be open. To fade from one to another, change both volumes a little in every update. A track at volume 0 pauses. If Porpoise cannot read the file, `error()` returns the reason, and the game continues without this music.

## Hear in Dolphin what the console plays

`porpoise dev` and `porpoise play` start [Dolphin](glossary.md#dolphin) with a setting that runs the console's sound chip exactly. So you hear what the console plays.

With Dolphin's default setting, a game made with Porpoise is silent, and Dolphin shows a message. Tell players who use Dolphin to open Config > Audio and choose an LLE engine.

`chip_load()` returns how busy the sound chip is and how many sounds it mixes.

## Test a sound

In a [test](testing.md), `hear(COIN)` fails when the game did not play the sound. `times_heard(COIN)` counts it, and `hear_music(TUNE)` fails when this music is not playing.
