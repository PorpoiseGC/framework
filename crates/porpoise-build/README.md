# porpoise-build

Turns the images, sounds, models and text files of a [Porpoise](https://crates.io/crates/porpoise) game into data that the GameCube reads directly. It runs on your computer while the game is built.

Call it in the `build.rs` of your game. `porpoise new` writes this file for you:

```rust,ignore
fn main() {
    porpoise_build::assets();
}
```

With `porpoise_build::assets_with`, your `build.rs` can also calculate models, textures, fonts and sounds. See [Make assets in build.rs](https://gamecube.guide/porpoise/docs/making-assets/).

MIT.
