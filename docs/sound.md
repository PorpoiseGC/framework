# Sound

Put `coin.wav` in the `assets` folder, and `COIN` is there to play. The build packs it to about a quarter of its size.

```rust
play(COIN);
play_with(COIN, 0.8, 1.5); // how loud, and how high
```

Fifteen sounds can play at a time. One more is left out, so a busy moment never cuts off what already plays.

## Music

```rust
play_music(TUNE); // goes round until stop_music()
music_volume(0.5);
sound_volume(1.0); // everything else
stop_music();
```

`play_music(TUNE)` may be called again and again. The same tune goes on undisturbed, so each scene can simply say which music it has.

## A sound that you keep

An engine, the wind, a siren. It repeats for as long as you keep it, and you can change it meanwhile. When the scene ends, it ends too.

```rust,scene
struct Race {
    engine: LoopingSound,
    speed: f32,
}

impl Scene for Race {
    fn update(&mut self) {
        self.speed = self.speed.move_towards(if held(A) { 1 } else { 0 }, 0.01);
        self.engine.volume(0.2 + self.speed * 0.6);
        self.engine.stereo_volume(1.0, 0.4); // left and right
    }

    fn draw(&self) {}
}

fn race() -> Race {
    Race { engine: LoopingSound::start(TUNE, 0.2), speed: 0.0 }
}
```

## Music in layers

These start at the same sample and stay in step. Let the drums come in when it gets dangerous:

```rust
let [calm, drums] = LoopingSound::start_together([TUNE, COIN], 1.0);
drums.volume(0.0); // silent, but keeps its place
drums.volume(1.0); // now
```

## Sound that you make

A decoder, an emulator or an instrument pushes samples into a stream.

```rust
let mut stream = porpoise::stream::Stream::open(32_000); // samples in a second
let samples = [0i16; 512];
if stream.free_samples() >= samples.len() {
    stream.push(&samples); // or push_stereo, with left and right in pairs
}
let seconds = stream.samples_played() / stream.rate();
```

Fill the room in each update, and it never runs dry. `pause`, `volume` and `clear` do what they say. `finish` plays what is left to its last sample, and then `is_finished` is true.

## In a test

`hear(COIN)` fails when the sound was not played. `times_heard(COIN)` counts, and `hear_music(TUNE)` looks at the music.

Look it up: [Sound](api/sound.md).
