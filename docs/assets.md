# Assets

Add images, sounds, models and text to your game. Save a file in the folder `assets`, and your code can use it by name:

```rust
draw(SHIP, vec2(320, 240)); // assets/ship.png
play(COIN); // assets/coin.wav
```

Reference: [`draw`](api/pictures.md#draw), [`vec2`](api/numbers.md#vec2), [`play`](api/sound.md#play)

The line `assets!();` at the top of `src/lib.rs` makes the names. `porpoise new` writes it for you.

While `porpoise dev` runs, save a file in `assets` again, and the game uses the new one.

## File types

| File | In your code | What you can do with it |
|---|---|---|
| `ship.png` | `SHIP` | [draw it](drawing.md), at most 1024 by 1024 pixels. Transparent pixels stay transparent |
| `big-coin.wav` | `BIG_COIN` | [play it](sound.md), mono or stereo, with 8, 16 or 24 bits |
| `rock.obj` | `ROCK` | [draw it in 3D](3d.md), with the colors and textures of its `.mtl` file |
| `level.txt`, `names.csv`, `page.html` | `LEVEL`, `NAMES`, `PAGE` | read it as text, a `&str` |
| any other file, such as `pong.ch8` | `PONG` | read its bytes, a `&[u8]` |
| `icon.png` | no name | the icon of your save in the console's memory card menu. It must be 32 by 32 pixels |

MP3, OGG and JPG files count as "any other file". Convert them to WAV and PNG first.

## Names

The name is the file name in capitals. Every character that is not an English letter or a digit becomes `_`. A wrong name, such as `SHPI`, is an error when you build, so a player never meets a missing file.

These names stop the build:

- **A name that starts with a digit,** such as `1up.png`.
- **Two files with one name,** such as `ship.png` and `ship.wav`.
- **A name that Porpoise uses,** such as `gold.png` for the color `GOLD`. The compiler says "`GOLD` is ambiguous" where you use it.

Rename the file in each case.

Porpoise gives no names to files in subfolders. Put the textures of your models there, for example in `assets/textures`, and name them in the `.mtl` file as `textures/ground.png`.

## How the build stores your files

Your program and everything in `assets` share the [memory of the console](rust.md#mind-the-memory):

| Asset | Memory |
|---|---|
| an image | 2 bytes for each pixel. 640 by 480 pixels are 600 KB |
| a sound | about a quarter of a 16-bit WAV. A minute of stereo at 32,000 Hz is 2.2 MB |

Images up to 256 by 256 pixels share a [sprite sheet](glossary.md#sprite-sheet), so the console can draw many of them at once.

If your music or levels do not fit, read them from an [SD card](files-and-network.md#files-on-an-sd-card) while the game runs.

## Make assets with code

Your game's `build.rs` can calculate models, textures, fonts and sounds, or read a file format that Porpoise does not know. See [Make assets in build.rs](making-assets.md).
