# porpoise-build

A part of [Porpoise](https://crates.io/crates/porpoise), which makes GameCube games in Rust. It runs on your computer while a game is built, and turns the pictures, sounds, models and text in the folder `assets` into data that the console reads directly.

A game's `build.rs` is this:

```rust,ignore
fn main() {
    porpoise_build::assets();
}
```

`porpoise new` writes it for you. With `porpoise_build::assets_with` a game can add shapes, textures, letters and sounds that it makes itself: [Assets](https://gamecube.guide/porpoise/docs/assets/) tells more.

MIT.
