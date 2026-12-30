//! Writes images in the order in which the graphics chip reads them, in small tiles.
use crate::{Result, data, pad, picture::Picture};
use std::fmt::Write;

/// How a pixel is stored. The numbers are the chip's own.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// 4 bits of opacity, without a color.
    I4 = 0,
    /// 16 bits of color, always opaque.
    Rgb565 = 4,
    /// 16 bits: 5 for each color if the pixel is opaque, or else 4 for each and 3 for the opacity.
    Rgb5a3 = 5,
}

impl Format {
    /// Returns the format that keeps the most of these images.
    pub fn best<'a>(pictures: impl IntoIterator<Item = &'a Picture>) -> Format {
        let solid = pictures.into_iter().all(|picture| picture.rgba.iter().all(|dot| dot[3] == 255));
        if solid { Format::Rgb565 } else { Format::Rgb5a3 }
    }
}

/// Whether a texture repeats, and whether it has smaller copies for the distance.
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
            let solid = a >= 0xE0; // the 3 bits of opacity would be full anyway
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

/// Goes through an image tile by tile, and through each tile row by row.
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

#[cfg(test)]
#[allow(clippy::unusual_byte_groupings)] // the groups are the color channels, as the chip reads them
mod tests {
    use super::*;

    /// Returns the first pixel of an image that has only this color, as the chip reads it.
    fn dot(rgba: [u8; 4], format: Format) -> u16 {
        let bytes = encode(&Picture { width: 1, height: 1, rgba: vec![rgba] }, format);
        assert_eq!(bytes.len(), 32, "one tile");
        assert!(bytes.chunks(2).all(|two| two == &bytes[..2]), "the edge is repeated in the rest of the tile");
        u16::from_be_bytes([bytes[0], bytes[1]])
    }

    #[test]
    fn puts_each_color_in_its_bits() {
        assert_eq!(dot([255, 0, 0, 255], Format::Rgb565), 0b11111_000000_00000);
        assert_eq!(dot([0, 255, 0, 255], Format::Rgb565), 0b00000_111111_00000);
        assert_eq!(dot([0, 0, 255, 255], Format::Rgb565), 0b00000_000000_11111);
        assert_eq!(dot([255, 0, 0, 255], Format::Rgb5a3), 0b1_11111_00000_00000);
        assert_eq!(dot([0, 255, 0, 255], Format::Rgb5a3), 0b1_00000_11111_00000);
        assert_eq!(dot([0, 0, 255, 255], Format::Rgb5a3), 0b1_00000_00000_11111);
    }

    #[test]
    fn keeps_how_solid_a_dot_is() {
        assert_eq!(dot([255, 0, 0, 0], Format::Rgb5a3), 0b0_000_1111_0000_0000);
        assert_eq!(dot([0, 255, 0, 128], Format::Rgb5a3), 0b0_100_0000_1111_0000);
        assert_eq!(dot([0, 0, 255, 0xDF], Format::Rgb5a3), 0b0_110_0000_0000_1111);
        assert_eq!(dot([0, 0, 255, 0xE0], Format::Rgb5a3), 0b1_00000_00000_11111);
        assert_eq!(dot([1, 2, 3, 255], Format::I4), 0xFFFF);
        assert_eq!(dot([1, 2, 3, 128], Format::I4), 0x8888);
        assert_eq!(dot([255, 255, 255, 0], Format::I4), 0);
    }

    #[test]
    fn goes_through_a_picture_in_tiles() {
        let rgba = (0..64).map(|i| [0, 0, i * 4, 255]).collect();
        let bytes = encode(&Picture { width: 16, height: 4, rgba }, Format::Rgb565);
        let blues: Vec<u8> = bytes.chunks(2).map(|two| two[1] & 31).collect();
        let right = |x: u8, y: u8| ((y * 16 + x) * 4) >> 3;
        assert_eq!(
            blues[..8],
            [right(0, 0), right(1, 0), right(2, 0), right(3, 0), right(0, 1), right(1, 1), right(2, 1), right(3, 1)]
        );
        assert_eq!(blues[16], right(4, 0), "the second tile begins right of the first");
    }

    #[test]
    fn takes_a_format_with_transparency_only_when_a_picture_needs_it() {
        let picture = |a: u8| Picture { width: 1, height: 1, rgba: vec![[9, 9, 9, a]] };
        assert!(Format::best(&[picture(255), picture(255)]) == Format::Rgb565);
        assert!(Format::best(&[picture(255), picture(254)]) == Format::Rgb5a3);
    }
}
