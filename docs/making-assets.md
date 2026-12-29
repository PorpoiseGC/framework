# Assets from your own code

Files in `assets` are enough for most games. When you would rather calculate something, or have files in a format of your own, let the build make it. Hills from a formula, a flag that waves, letters from your own sheet, a sound from a few lines of code: each gets a name, and the game uses it like any other.

This happens in the game's `build.rs`, which runs on the Mac while the game is built. So it costs the console nothing, and it may use every package and as much memory as it likes.

![Green hills, the same hills small and white, a red flag that waves, a picture of squares, and words in letters from a sheet](pictures/meadow.png)

## The whole thing

This `build.rs` makes everything in the picture. `assets_with` first takes the folder `assets` as always, and then what you add.

```rust,build
use porpoise_build::{Assets, Format, Geometry, Letter, Sound, Texture, Triangle, assets_with, pack_samples};
use std::{error::Error, fs};

fn main() {
    println!("cargo::rerun-if-changed=letters.gray"); // build again when this file changes
    assets_with(|assets| {
        assets.model("HILLS", surface(12, [60, 150, 70, 255], |x, z| [x * 10.0 - 5.0, (x * 9.0).sin() * (z * 7.0).cos(), z * 10.0 - 5.0]))?;
        assets.colors("WINTER", &[[230, 240, 255, 255]])?;
        assets.poses("FLAG", &[flag(-0.3), flag(0.3)])?;
        assets.texture("SQUARES_SHEET", squares())?;
        assets.image("SQUARES", "SQUARES_SHEET", (32, 32), [0, 0, 32, 32])?;
        assets.sound("BEEP", beep())?;
        letters(assets)
    });
}

/// A surface of small squares. `at` says where each corner is, for x and z from 0 to 1.
fn surface(many: usize, color: [u8; 4], at: impl Fn(f32, f32) -> [f32; 3]) -> Geometry {
    let mut shape = Geometry { colors: vec![color], ..Geometry::default() };
    let corner = |x: usize, z: usize| at(x as f32 / many as f32, z as f32 / many as f32);
    for (x, z) in (0..many * many).map(|n| (n % many, n / many)) {
        let [a, b, c, d] = [corner(x, z), corner(x, z + 1), corner(x + 1, z + 1), corner(x + 1, z)];
        for places in [[a, b, c], [a, c, d]] {
            shape.triangles.push(Triangle { places, normals: [facing(places); 3], uvs: [[0.0; 2]; 3], color: 0 });
        }
    }
    shape
}

/// Which way a triangle faces, one long. The light needs it.
fn facing([a, b, c]: [[f32; 3]; 3]) -> [f32; 3] {
    let [u, v] = [b, c].map(|to| [to[0] - a[0], to[1] - a[1], to[2] - a[2]]);
    let way = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let long = way.iter().map(|n| n * n).sum::<f32>().sqrt().max(0.001);
    way.map(|n| n / long)
}

fn flag(wind: f32) -> Geometry {
    surface(8, [220, 50, 60, 255], |x, z| [x * 2.0, 1.2 - z * 1.2, (x * 6.0).sin() * wind * x])
}

/// The chip reads a picture in small tiles, each whole before the next. This goes through the dots in that order.
fn in_tiles<T>(size: (usize, usize), tile: (usize, usize), dot: impl Fn(usize, usize) -> T) -> Vec<T> {
    let mut dots = Vec::new();
    for top in (0..size.1).step_by(tile.1) {
        for left in (0..size.0).step_by(tile.0) {
            for y in top..top + tile.1 {
                dots.extend((left..left + tile.0).map(|x| dot(x, y)));
            }
        }
    }
    dots
}

/// 5 bits of red, 6 of green and 5 of blue for each dot, in tiles of 4 by 4.
fn squares() -> Texture {
    let dots = in_tiles((32, 32), (4, 4), |x, y| if (x / 8 + y / 8) % 2 == 0 { 0xfe60u16 } else { 0x2a6b });
    Texture::new(32, 32, Format::Rgb565, dots.into_iter().flat_map(u16::to_be_bytes).collect())
}

/// 95 letters from the space to `~`, 16 in a row, each 8 by 8 dots. The file has one byte for each dot.
fn letters(assets: &mut Assets) -> Result<(), Box<dyn Error>> {
    let sheet = (128, 48);
    let file = fs::read("letters.gray")?;
    let dots = in_tiles(sheet, (8, 4), |x, y| file[y * sheet.0 + x]);
    assets.texture("CHUNKY_SHEET", Texture::new(sheet.0, sheet.1, Format::I8, dots))?;
    let letters: Vec<Letter> = (0..95)
        .map(|n| Letter { at: (n % 16 * 8, n / 16 * 8), size: (8, 8), offset: (0, 0), step: 8.0 })
        .collect();
    assets.font("CHUNKY", "CHUNKY_SHEET", sheet, 10, &letters)?;
    Ok(())
}

/// A fifth of a second that becomes quieter.
fn beep() -> Sound {
    let (rate, length) = (32_000, 6_400);
    let wave = |n: usize| ((n as f32 * 880.0 * std::f32::consts::TAU / rate as f32).sin() * (length - n) as f32 * 3.0) as i16;
    let samples: Vec<i16> = (0..length).map(wave).collect();
    Sound { length, rate, loop_start: None, channels: vec![pack_samples(&samples, 0)] }
}
```

And this is the scene:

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
        if just_pressed(A) {
            play(BEEP);
        }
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

## Shapes

`assets.model(name, geometry)` takes triangles. Their corners go counter-clockwise when you look at the front, as in most 3D programs. A normal says which way a corner faces, and is one long. `color` is the number of a color in `colors`.

`assets.colors` makes another set for the same shape, in the same order: `HILLS.colors(WINTER)`. With `.reflection_from_alpha()` behind it, the fourth number of each color says how much it shines, and no longer how solid it is.

## Shapes that bend

A flag, a cable, somebody who walks. `assets.poses` takes the same shape in several poses, with the same triangles in the same order. In the game a `Morph` mixes the two nearest: `pose(0.0)` is the first, `pose(1.0)` the second, and `pose(0.5)` halfway between them. Call it in `update`. Two flags that wave differently are two `Morph`s.

## Pictures

A PNG in `assets` is easier, and Porpoise then also finds the best format. Make a texture yourself for a format that the build does not know, or to say how the chip should read it.

| Format | For each dot | Tiles | |
|---|---|---|---|
| `Rgb565` | 2 bytes | 4 by 4 | colors, and nothing see-through |
| `I8` | 1 byte | 8 by 4 | only how solid it is, so the game gives it its color |
| `I4` | half a byte, the left dot first | 8 by 8 | the same with 16 steps |

`assets.image` names a part of a texture, by its left, top, width and height, so many pictures can share one.

`Texture::new` is enough for most. For a surface in the world set `repeat`, and give it smaller copies: put them behind the picture in `pixels`, each half as large as the one before, and their number with the picture itself in `mip_levels`. `lod_bias` uses them later, in tenths of a level. `anisotropy`, from 0 to 2, takes more care of surfaces that are seen from the side. `nearest_mipmap` mixes no two copies.

## Letters

`assets.font` needs the letters in the order of Unicode, from the space to at least `~`. `offset` is where a letter begins on its line, and `step` is how far it is to the next. The number before the letters is the height of a line. Then `font(&CHUNKY)` writes with it, and so does `font-(CHUNKY)` in a [view](views.md#classes).

`letters.gray` comes from a white-on-black picture, with ImageMagick:

```bash
magick letters.png -colorspace gray -depth 8 gray:letters.gray
```

There is no short way yet to turn a font file, such as a TTF, into letters.

## Sounds

`pack_samples` packs one channel as the sound chip wants it. Two channels are two `channels`, left and right. With `loop_start: Some(sample)` the sound goes back there at its end, and `pack_samples` gets the same number.

## Anything else

`assets.code("pub const TILES: [u8; 3] = [1, 2, 3];")` adds Rust code, for a table that the build calculates.

When something goes wrong, end with an error, as `fs::read("letters.gray")?` does. The build stops and shows it.
