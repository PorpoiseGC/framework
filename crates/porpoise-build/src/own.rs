//! What a game makes itself in its `build.rs`: shapes, textures and fonts from formats that Porpoise does not know.
use crate::{
    Sound, data,
    model::{self, Geometry},
    pad,
};
use std::fmt::Write;

type Result<T> = crate::Result<T>;

/// Where a game's own `build.rs` puts what it makes.
pub struct Assets {
    pub(crate) code: String,
}

/// A texture that is already in the order in which the chip reads it.
pub struct Texture {
    pub width: usize,
    pub height: usize,
    pub format: Format,
    /// The picture, and then its smaller copies, each half as large as the one before.
    pub pixels: Vec<u8>,
    pub mip_levels: usize,
    pub repeat: bool,
    /// Tenths of a level: how much later the smaller copies are used.
    pub lod_bias: i8,
    /// 0 to 2: how much work goes into surfaces that are seen from the side.
    pub anisotropy: u8,
    /// Takes the nearest smaller copy, and mixes no two.
    pub nearest_mipmap: bool,
}

impl Texture {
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

/// How the chip reads a dot. The numbers are its own.
#[derive(Clone, Copy)]
pub enum Format {
    /// 4 bits that only say how solid the dot is, in tiles of 8 by 8.
    I4 = 0,
    /// The same with 8 bits, in tiles of 8 by 4.
    I8 = 1,
    /// 16 bits of color, in tiles of 4 by 4.
    Rgb565 = 4,
}

/// A letter on a texture.
pub struct Letter {
    pub at: (usize, usize),
    pub size: (usize, usize),
    /// From the top left of the line to the top left of the letter.
    pub offset: (i32, i32),
    /// To the next letter, in pixels.
    pub step: f32,
}

impl Assets {
    /// A model with this name, such as `HILLS`.
    pub fn model(&mut self, name: &str, shape: Geometry) -> Result<()> {
        model::write(&mut self.code, name, &[(shape, None)])
    }

    /// A shape that bends: poses with the same triangles in the same order. The game makes a `Morph` from it.
    pub fn poses(&mut self, name: &str, poses: &[Geometry]) -> Result<()> {
        model::write_poses(&mut self.code, name, poses)
    }

    /// Colors to give to a model instead of its own: `CASE.colors(BLACK_CASE)`.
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

    /// A picture that is a part of a texture: its left, top, width and height. `sheet` is the size of the texture.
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

    /// Letters in the order of Unicode, starting with the space.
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

    pub fn sound(&mut self, name: &str, sound: Sound) -> Result<()> {
        crate::audio::write(&mut self.code, name, &sound)
    }

    /// Anything else, as Rust code.
    pub fn code(&mut self, code: &str) {
        self.code.push_str(code);
    }
}

/// Where a part lies in a texture, for the console: the whole width is 32768.
fn in_texture(sheet: (usize, usize), at: (usize, usize), size: (usize, usize)) -> String {
    let across = |v: usize| (v * 32768 / sheet.0) as u16;
    let down = |v: usize| (v * 32768 / sheet.1) as u16;
    format!("[{}, {}, {}, {}]", across(at.0), down(at.1), across(at.0 + size.0), down(at.1 + size.1))
}
