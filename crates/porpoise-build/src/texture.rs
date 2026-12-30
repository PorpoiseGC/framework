//! Textures: pictures in the order in which the graphics chip reads them, in small tiles.
use crate::{Result, data, pad, picture::Picture};
use std::fmt::Write;

/// How a dot is stored. The numbers are the chip's own.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// 4 bits that only say how solid the dot is.
    I4 = 0,
    /// 16 bits of color, always solid.
    Rgb565 = 4,
    /// 16 bits: 5 for each color when solid, or 4 for each and 3 for how solid.
    Rgb5a3 = 5,
}

impl Format {
    /// The one that keeps the most of a picture.
    pub fn best<'a>(pictures: impl IntoIterator<Item = &'a Picture>) -> Format {
        let solid = pictures.into_iter().all(|picture| picture.rgba.iter().all(|dot| dot[3] == 255));
        if solid { Format::Rgb565 } else { Format::Rgb5a3 }
    }
}

/// What goes with a texture: whether it repeats, and whether smaller copies are made for when it is far away.
#[derive(Clone, Copy, Default)]
pub struct Options {
    pub repeat: bool,
    pub smaller_copies: bool,
}

/// Writes `NAME_TEXTURE`.
pub fn write(code: &mut String, name: &str, picture: &Picture, format: Format, options: Options) -> Result<()> {
    let mut bytes = encode(picture, format);
    let mut mip_levels = 1;
    if options.smaller_copies {
        let mut small = picture.half();
        while small.width >= 8 && small.height >= 8 {
            bytes.extend(encode(&small, format));
            mip_levels += 1;
            small = small.half();
        }
    }
    data(code, &format!("{name}_PIXELS"), &bytes)?;
    let (width, height, format, repeat) = (picture.width, picture.height, format as u8, options.repeat as u8);
    writeln!(
        code,
        "pub static {name}_TEXTURE: ::porpoise::sys::Texture = ::porpoise::sys::Texture {{ pixels: {name}_PIXELS.0.as_ptr(), \
         width: {width}, height: {height}, format: {format}, repeat: {repeat}, mip_levels: {mip_levels}, \
         ..::porpoise::sys::Texture::PLAIN }};"
    )?;
    Ok(())
}

pub fn encode(picture: &Picture, format: Format) -> Vec<u8> {
    let mut out = Vec::new();
    match format {
        Format::I4 => {
            let mut dots = Vec::new();
            tiles(picture, 8, 8, |[_, _, _, a]| dots.push(((a as u32 * 15 + 127) / 255) as u8));
            out.extend(dots.chunks_exact(2).map(|two| two[0] << 4 | two[1]));
        }
        Format::Rgb565 => tiles(picture, 4, 4, |dot| {
            let [r, g, b, _] = dot.map(u16::from);
            out.extend(((r >> 3) << 11 | (g >> 2) << 5 | b >> 3).to_be_bytes());
        }),
        Format::Rgb5a3 => tiles(picture, 4, 4, |dot| {
            let [r, g, b, a] = dot.map(u16::from);
            let solid = a >= 0xE0; // the 3 bits for how solid would be full anyway
            let value = if solid {
                0x8000 | (r >> 3) << 10 | (g >> 3) << 5 | b >> 3
            } else {
                (a >> 5) << 12 | (r >> 4) << 8 | (g >> 4) << 4 | b >> 4
            };
            out.extend(value.to_be_bytes());
        }),
    }
    pad(&mut out);
    out
}

/// Goes through a picture tile by tile, and through each tile row by row.
fn tiles(picture: &Picture, wide: usize, high: usize, mut each: impl FnMut([u8; 4])) {
    for top in (0..picture.height).step_by(high) {
        for left in (0..picture.width).step_by(wide) {
            for y in top..top + high {
                for x in left..left + wide {
                    each(picture.at(x, y));
                }
            }
        }
    }
}
