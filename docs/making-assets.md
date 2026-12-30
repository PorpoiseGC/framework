# Make assets in build.rs

Calculate models, textures, fonts and sounds while your game is built, or read a file format that Porpoise does not know. For PNG, WAV and OBJ files you do not need this page: put them in [`assets`](assets.md).

`build.rs` is a Rust program beside your `Cargo.toml`. It runs on your computer before each build, so it can use any Rust package and costs the console no time. The one below calculates a table of 360 numbers:

```rust,ignore
use porpoise_build::assets_with;

fn main() {
    assets_with(|assets| {
        let heights: Vec<i32> = (0..360).map(|degrees| ((degrees as f32).to_radians().sin() * 100.0) as i32).collect();
        assets.code(&format!("pub const HEIGHTS: [i32; 360] = {heights:?};"));
        Ok(())
    });
}
```

Your game can use `HEIGHTS`, and also everything in the folder `assets`.

The sections below explain each kind of asset. The [complete example](#a-complete-example) at the end has a model, poses, a texture and a font:

![Green hills, the same hills small and white, a waving red flag, a square with a pattern, and a line of text in a small pixel font](pictures/meadow.png)

## Models

`assets.model(name, geometry)` makes a model from a list of triangles. For each `Triangle` you give:

| Field | What it is |
|---|---|
| `places` | the positions of the three corners, counter-clockwise as seen from the front |
| `normals` | for each corner, the direction that it faces, with a length of 1. The light depends on it |
| `uvs` | the position of each corner on a texture. `assets.model` uses no texture, so leave them 0 |
| `color` | the number of a color in `colors` of the `Geometry`, from 0 |

A color is red, green, blue and alpha, from 0 to 255. `assets.colors` makes a second set of colors for the same model, in the same order. `HILLS.colors(WINTER)` then draws it with those.

With `HILLS.reflection_from_alpha()`, the alpha of each color sets how much it reflects: about 40 for plastic and 215 for metal.

<a id="shapes-that-bend"></a>

## Models that change shape

`assets.poses(name, poses)` takes the same model in two or more poses, for a flag or a walking person. Each pose needs the same triangles in the same order.

In your game, make a `Morph` from the poses and call `pose` in `update`, as the scene at the end does. `pose(0.0)` is the first pose, `pose(1.0)` the second, and `pose(0.5)` is halfway between them.

## Textures

`assets.texture(name, texture)` takes pixels in the order in which the graphics chip reads them. The chip reads an image in small tiles, from left to right and from top to bottom, and each tile row by row. The function `in_tiles` in the complete example puts pixels in that order.

| Format | Memory for a pixel | Tile, in pixels | Use it for |
|---|---|---|---|
| `Rgb565` | 2 bytes: 5 bits red, 6 green, 5 blue | 4 by 4 | opaque images |
| `I8` | 1 byte of opacity | 8 wide, 4 high | fonts and shapes in one color, which your game chooses with a tint |
| `I4` | half a byte of opacity, the left pixel in the upper half | 8 by 8 | the same with 16 steps |

`assets.image(name, texture, size, part)` makes an image that you can `draw`. `part` is its left, top, width and height on the texture, so one texture can hold many images.

`Texture::new` is enough for 2D. For a surface in a 3D world, set two more fields. `repeat` repeats the texture, if its sides are 8, 16, 32, 64 pixels and so on. `mip_levels` says how many sizes of the image are in `pixels`: the full one, then each half as large as the one before. The smaller ones stop flicker in the distance.

<a id="letters"></a>

## Fonts

`assets.font(name, texture, size, height, letters)` makes a font from a texture with characters on it. `height` is the height of a line in pixels. List the characters in the order of Unicode, from the space to at least `~`. For each `Letter` you give:

| Field | What it is |
|---|---|
| `at`, `size` | where it is on the texture, and how large |
| `offset` | how far it is from the left and the top of the line |
| `step` | how far it is to the next character, in pixels |

Use the font with `font(&CHUNKY)`, or with the class `font-(CHUNKY)` in a [view](views.md#classes).

The complete example reads `letters.gray`, which has one byte for each pixel. To make one, draw the characters white on black, 16 in a row and each 8 by 8 pixels. Then convert the image with [ImageMagick](https://imagemagick.org):

```bash
magick letters.png -colorspace gray -depth 8 gray:letters.gray
```

Porpoise cannot read a TTF file for your game.

## Sounds

`pack_samples` compresses one channel of 16-bit samples, numbers from -32768 to 32767. This function makes a beep of 0.2 seconds that gets quieter:

```rust,ignore
fn beep() -> Sound {
    let (rate, length) = (32_000, 6_400); // samples in a second, and in the sound
    let wave = |n: usize| ((n as f32 * 880.0 * std::f32::consts::TAU / rate as f32).sin() * (length - n) as f32 * 3.0) as i16;
    let samples: Vec<i16> = (0..length).map(wave).collect();
    Sound { length, rate, loop_start: None, channels: vec![pack_samples(&samples, 0)] }
}
```

Add it with `assets.sound("BEEP", beep())?`. For stereo, give two `channels`: left and right. To repeat a sound, set `loop_start` to the sample where each repeat starts, and give `pack_samples` the same number.

## Stop the build when something is wrong

Return an error from `assets_with`, and the build stops and shows it. The `?` after `fs::read("letters.gray")` in the complete example does that.

If your `build.rs` reads a file outside `assets`, print `cargo::rerun-if-changed=` with its name. Cargo then builds again when the file changes.

## A complete example

This `build.rs` makes everything in the screenshot. It needs the file `letters.gray` from [Fonts](#fonts) beside it:

```rust,build
use porpoise_build::{Assets, Format, Geometry, Letter, Texture, Triangle, assets_with};
use std::{error::Error, fs};

fn main() {
    println!("cargo::rerun-if-changed=letters.gray");
    assets_with(|assets| {
        assets.model("HILLS", surface(12, [60, 150, 70, 255], |x, z| [x * 10.0 - 5.0, (x * 9.0).sin() * (z * 7.0).cos(), z * 10.0 - 5.0]))?;
        assets.colors("WINTER", &[[230, 240, 255, 255]])?;
        assets.poses("FLAG", &[flag(-0.3), flag(0.3)])?;
        assets.texture("SQUARES_SHEET", squares())?;
        assets.image("SQUARES", "SQUARES_SHEET", (32, 32), [0, 0, 32, 32])?;
        letters(assets)
    });
}

/// Makes a surface of `count` by `count` squares. `position` returns a corner for x and z from 0 to 1.
fn surface(count: usize, color: [u8; 4], position: impl Fn(f32, f32) -> [f32; 3]) -> Geometry {
    let mut geometry = Geometry { colors: vec![color], ..Geometry::default() };
    let corner = |x: usize, z: usize| position(x as f32 / count as f32, z as f32 / count as f32);
    for (x, z) in (0..count * count).map(|n| (n % count, n / count)) {
        let [a, b, c, d] = [corner(x, z), corner(x, z + 1), corner(x + 1, z + 1), corner(x + 1, z)];
        for places in [[a, b, c], [a, c, d]] {
            geometry.triangles.push(Triangle { places, normals: [normal(places); 3], uvs: [[0.0; 2]; 3], color: 0 });
        }
    }
    geometry
}

/// Returns the direction that a triangle faces, with a length of 1.
fn normal([a, b, c]: [[f32; 3]; 3]) -> [f32; 3] {
    let [u, v] = [b, c].map(|to| [to[0] - a[0], to[1] - a[1], to[2] - a[2]]);
    let cross = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let length = cross.iter().map(|n| n * n).sum::<f32>().sqrt().max(0.001);
    cross.map(|n| n / length)
}

fn flag(wind: f32) -> Geometry {
    surface(8, [220, 50, 60, 255], |x, z| [x * 2.0, 1.2 - z * 1.2, (x * 6.0).sin() * wind * x])
}

/// Returns the pixels of an image in the order of the graphics chip: tile by tile.
fn in_tiles<T>(size: (usize, usize), tile: (usize, usize), pixel: impl Fn(usize, usize) -> T) -> Vec<T> {
    let mut pixels = Vec::new();
    for top in (0..size.1).step_by(tile.1) {
        for left in (0..size.0).step_by(tile.0) {
            for y in top..top + tile.1 {
                pixels.extend((left..left + tile.0).map(|x| pixel(x, y)));
            }
        }
    }
    pixels
}

fn squares() -> Texture {
    let pixels = in_tiles((32, 32), (4, 4), |x, y| if (x / 8 + y / 8) % 2 == 0 { 0xfe60u16 } else { 0x2a6b });
    Texture::new(32, 32, Format::Rgb565, pixels.into_iter().flat_map(u16::to_be_bytes).collect())
}

/// Adds a font of 95 characters, from the space to `~`.
fn letters(assets: &mut Assets) -> Result<(), Box<dyn Error>> {
    let sheet = (128, 48);
    let file = fs::read("letters.gray")?;
    let pixels = in_tiles(sheet, (8, 4), |x, y| file[y * sheet.0 + x]);
    assets.texture("CHUNKY_SHEET", Texture::new(sheet.0, sheet.1, Format::I8, pixels))?;
    let letters: Vec<Letter> = (0..95)
        .map(|n| Letter { at: (n % 16 * 8, n / 16 * 8), size: (8, 8), offset: (0, 0), step: 8.0 })
        .collect();
    assets.font("CHUNKY", "CHUNKY_SHEET", sheet, 10, &letters)?;
    Ok(())
}
```

This scene shows what the build made. `Morph` needs a `use` line of its own:

```rust,scene,show=meadow
use porpoise::morph::Morph;

struct Meadow {
    flag: Morph,
}

impl Default for Meadow {
    fn default() -> Self {
        Meadow { flag: Morph::new(&FLAG) }
    }
}

impl Scene for Meadow {
    fn update(&mut self) {
        self.flag.pose((update_count() as f32 * 6.0).sin_degrees() * 0.5 + 0.5);
    }

    fn draw(&self) {
        camera(Camera::new(vec3(0, 4, 9), vec3(0, 1, 0)));
        draw(HILLS, vec3(0, 0, 0));
        draw(HILLS.scale(0.2).colors(WINTER), vec3(-3, 2, 0));
        draw(self.flag.model(), vec3(0, 1.5, 1));
        draw(SQUARES.scale(2.0), vec2(560, 80));
        font(&CHUNKY);
        text!(40, 40, "MY OWN LETTERS");
    }
}
```

Reference: [`Camera::new`](api/camera.md#cameranew), [`Morph::new`](api/models.md#morphnew), [`Morph::pose`](api/models.md#morphpose), [`update_count`](api/scenes.md#update_count), [`FloatExt::sin_degrees`](api/numbers.md#floatextsin_degrees), [`draw`](api/pictures.md#draw), [`camera`](api/camera.md#camera), [`vec3`](api/numbers.md#vec3), [`Image::scale`](api/pictures.md#imagescale), [`Model::scale`](api/models.md#modelscale), [`Model::colors`](api/models.md#modelcolors), [`Morph::model`](api/models.md#morphmodel), [`vec2`](api/numbers.md#vec2), [`font`](api/words.md#font), [`text!`](api/words.md#text-1)
