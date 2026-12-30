//! Adds what a `build.rs` calculates: models, textures, fonts, sounds, and formats that Porpoise does not know.
use crate::{
    Sound, data,
    model::{self, Geometry},
    pad,
};
use std::fmt::Write;

type Result<T> = crate::Result<T>;

/// Adds assets that your `build.rs` calculates. You get it from [`assets_with`](crate::assets_with).
pub struct Assets {
    pub(crate) code: String,
}

/// A texture whose pixels are already in the order in which the graphics chip reads them.
pub struct Texture {
    /// The width in pixels.
    pub width: usize,
    /// The height in pixels.
    pub height: usize,
    /// How a pixel is stored.
    pub format: Format,
    /// The full image, and then its smaller copies, each half as large as the one before.
    pub pixels: Vec<u8>,
    /// How many sizes are in `pixels`. The default is 1.
    pub mip_levels: usize,
    /// Repeats the texture outside 0 to 1. Both sides must be powers of two, such as 64. The default is `false`.
    pub repeat: bool,
    /// How much later the smaller copies are used, in tenths of a level. The default is 0.
    pub lod_bias: i8,
    /// How sharp surfaces are that you see from the side, from 0 to 2. Higher values take more time. The default is 0.
    pub anisotropy: u8,
    /// Uses the nearest of the smaller copies, and does not blend two. The default is `false`.
    pub nearest_mipmap: bool,
}

impl Texture {
    /// Returns a texture with one size, which does not repeat. Set the other fields after it.
    pub fn new(width: usize, height: usize, format: Format, pixels: Vec<u8>) -> Texture {
        Texture {
            width,
            height,
            format,
            pixels,
            mip_levels: 1,
            repeat: false,
            lod_bias: 0,
            anisotropy: 0,
            nearest_mipmap: false,
        }
    }
}

/// How a pixel is stored. The numbers are those of the graphics chip.
#[derive(Clone, Copy)]
pub enum Format {
    /// 4 bits of opacity without a color, in tiles of 8 by 8 pixels. The left pixel is in the upper half of a byte.
    I4 = 0,
    /// 8 bits of opacity without a color, in tiles 8 pixels wide and 4 high.
    I8 = 1,
    /// 16 bits of color, always opaque, in tiles of 4 by 4 pixels.
    Rgb565 = 4,
}

/// A character on a texture, for [`Assets::font`].
pub struct Letter {
    /// The left and the top on the texture, in pixels.
    pub at: (usize, usize),
    /// The width and the height, in pixels.
    pub size: (usize, usize),
    /// The distance from the left and the top of the line, in pixels.
    pub offset: (i32, i32),
    /// The distance to the next character, in pixels.
    pub step: f32,
}

impl Assets {
    /// Adds a model, such as `HILLS`.
    pub fn model(&mut self, name: &str, shape: Geometry) -> Result<()> {
        model::write(&mut self.code, name, &[(shape, None)])
    }

    /// Adds a model in several poses, which need the same triangles in the same order. Your game makes a `Morph` from it.
    pub fn poses(&mut self, name: &str, poses: &[Geometry]) -> Result<()> {
        model::write_poses(&mut self.code, name, poses)
    }

    /// Adds a second set of colors for a model, in the same order: `HILLS.colors(WINTER)`.
    pub fn colors(&mut self, name: &str, colors: &[[u8; 4]]) -> Result<()> {
        let mut bytes = colors.as_flattened().to_vec();
        pad(&mut bytes);
        data(&mut self.code, &format!("{name}_BYTES"), &bytes)?;
        writeln!(
            self.code,
            "pub static {name}: ::porpoise::model::Colors = ::porpoise::model::Colors(&{name}_BYTES.0);"
        )?;
        Ok(())
    }

    /// Adds a texture, for images and fonts.
    pub fn texture(&mut self, name: &str, texture: Texture) -> Result<()> {
        let mut pixels = texture.pixels;
        pad(&mut pixels);
        data(&mut self.code, &format!("{name}_PIXELS"), &pixels)?;
        let Texture { width, height, format, mip_levels, repeat, lod_bias, anisotropy, nearest_mipmap, .. } = texture;
        writeln!(
            self.code,
            "pub static {name}: ::porpoise::sys::Texture = ::porpoise::sys::Texture {{ pixels: {name}_PIXELS.0.as_ptr(), width: \
             {width}, height: {height}, format: {}, mip_levels: {mip_levels}, repeat: {}, lod_bias: {lod_bias}, anisotropy: \
             {anisotropy}, nearest_mipmap: {}, ..::porpoise::sys::Texture::PLAIN }};",
            format as u8, repeat as u8, nearest_mipmap as u8
        )?;
        Ok(())
    }

    /// Adds an image that is a part of a texture. `sheet` is the width and height of the texture, and `part` the left, top, width and height of the image on it.
    pub fn image(&mut self, name: &str, texture: &str, sheet: (usize, usize), part: [usize; 4]) -> Result<()> {
        let [left, top, width, height] = part;
        let part = in_texture(sheet, (left, top), (width, height));
        writeln!(
            self.code,
            "pub static {name}: ::porpoise::image::Image = ::porpoise::image::Image {{ texture: &{texture}, size: ({width}, \
             {height}), part: {part} }};"
        )?;
        Ok(())
    }

    /// Adds a font. `texture` has the characters and `sheet` is its width and height. `height` is the height of a line in pixels. `letters` are in the order of Unicode, from the space to at least `~`.
    pub fn font(
        &mut self, name: &str, texture: &str, sheet: (usize, usize), height: usize, letters: &[Letter],
    ) -> Result<()> {
        let mut lines = String::new();
        for Letter { at, size, offset, step } in letters {
            let part = in_texture(sheet, *at, *size);
            let step = (step * 64.0).round() as u16;
            writeln!(
                lines,
                "::porpoise::text::Letter {{ part: {part}, size: {size:?}, offset: {offset:?}, step: {step} }},"
            )?;
        }
        writeln!(
            self.code,
            "pub static {name}: ::porpoise::text::Font = ::porpoise::text::Font {{ texture: &{texture}, height: {height}, \
             letters: &[{lines}] }};"
        )?;
        Ok(())
    }

    /// Adds a sound, such as `BEEP`.
    pub fn sound(&mut self, name: &str, sound: Sound) -> Result<()> {
        crate::audio::write(&mut self.code, name, &sound)
    }

    /// Adds any Rust code, such as a constant with a table.
    pub fn code(&mut self, code: &str) {
        self.code.push_str(code);
    }
}

/// Returns the left, top, right and bottom of a part of a texture. 32768 is the full width or height.
fn in_texture(sheet: (usize, usize), at: (usize, usize), size: (usize, usize)) -> String {
    let across = |v: usize| (v * 32768 / sheet.0) as u16;
    let down = |v: usize| (v * 32768 / sheet.1) as u16;
    format!("[{}, {}, {}, {}]", across(at.0), down(at.1), across(at.0 + size.0), down(at.1 + size.1))
}
