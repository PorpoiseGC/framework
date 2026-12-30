# Assets

Everything in a game's `assets` folder has a name in the code. There is no list to keep and nothing to load.

```rust,ignore
assets!(); // once, at the top of lib.rs
```

| File | In the code | What it is |
|---|---|---|
| `ship.png` | `SHIP` | a [picture](pictures.md), see-through where the file is |
| `big-coin.wav` | `BIG_COIN` | a [sound](sound.md), with one or two channels |
| `rock.obj` | `ROCK` | a [model](worlds.md), with the colors and pictures of its `.mtl` file |
| `level.txt`, `names.csv`, `page.html` | `LEVEL`, `NAMES`, `PAGE` | text |
| anything else, such as `pong.ch8` | `PONG` | its bytes |
| `icon.png`, 32 by 32 | | the picture beside your save in the console's own menu |

The name is the file's name in capitals, and what is not a letter or digit becomes `_`. When you write `SHPI`, the build says so. A missing file can never surprise a player.

A game can also calculate shapes, sounds, letters and pictures while it is built: see [assets from your own code](making-assets.md).

## What happens to them

The build turns each file into what the chips read directly, so the console spends no time on it:

- Small pictures share a sheet, and are drawn together in one go.
- Sounds are packed to about a quarter of their size.
- Models are cut into pieces, so that what faces away can be left out, and joined into strips.

## When a file does not suit the console

The build tells you what is wrong and what to do:

```text
assets/1up.png cannot be a name in the game, because it starts with a digit. Rename the file
```

```text
assets/ship.png and assets/ship.wav would both be called SHIP. Rename one of them
```

## Change them while the game runs

Save a picture or a sound during `porpoise dev`, and the running game has it. See [changes while it runs](live.md).

## Shapes and pictures from your own code

`build.rs` runs on the Mac when the game is built. With `porpoise_build::assets_with` it can add shapes, textures, letters and sounds that it makes itself. [Cubeaway](samples.md#cubeaway) does this for formats that Porpoise does not know.

## Too large for the program

The console has 24 MB for everything. Long music and many levels can stay on the SD card: see [files](apps.md#files-on-an-sd-card).
