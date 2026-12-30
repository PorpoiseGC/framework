/// A color with how solid it is: red, green, blue and alpha, each 0 to 255.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u32);

/// A solid color from red, green and blue, each 0 to 255.
pub const fn rgb(red: u8, green: u8, blue: u8) -> Color {
    Color(u32::from_be_bytes([red, green, blue, 255]))
}

pub const OFF_WHITE: Color = rgb(242, 244, 255);

/// White all over, a little brighter than `OFF_WHITE`: a picture or a texture in this color stays as it is.
pub const WHITE: Color = Color(!0);

pub const BLACK: Color = rgb(0, 0, 0);

pub const GRAY: Color = rgb(140, 148, 170);

pub const NIGHT: Color = rgb(10, 12, 24);

pub const RED: Color = rgb(255, 92, 92);

pub const ORANGE: Color = rgb(255, 154, 60);

pub const GOLD: Color = rgb(255, 224, 102);

pub const GREEN: Color = rgb(110, 220, 130);

pub const BLUE: Color = rgb(96, 150, 255);

pub const SKY: Color = rgb(127, 227, 255);

pub const PURPLE: Color = rgb(180, 120, 255);

pub const PINK: Color = rgb(255, 130, 190);

pub const BROWN: Color = rgb(154, 106, 72);

/// The program's own color, which `accent` chooses: titles and the chosen row of a menu have it. Works for everything flat, and with `fade`, but not in a mesh, a model or a `Canvas`.
pub const ACCENT: Color = Color(0x0102_03FF);

impl Color {
    /// What to draw: itself, unless it stands for the color that `accent` chose.
    #[inline]
    pub(crate) fn or_accent(self, accent: Color) -> Color {
        if self.0 | 255 == ACCENT.0 { accent.fade((self.0 & 255) as f32 / 255.0) } else { self }
    }
    /// How solid it is, in parts of a hundred, for `bg-white/10`.
    pub const fn percent(self, solid: u32) -> Color {
        Color((self.0 & !255) | ((self.0 & 255) * solid / 100))
    }
    /// The same color, more or less see-through: 0 is gone, 1 is unchanged.
    pub fn fade(self, amount: f32) -> Color {
        let alpha = (self.0 & 255) as f32 * amount.clamp(0.0, 1.0);
        Color(self.0 & !255 | alpha as u32)
    }
    /// Part of the way to another color: 0 is this one, 1 is the other.
    pub fn mix(self, other: Color, amount: f32) -> Color {
        let (a, b, amount) = (self.0.to_be_bytes(), other.0.to_be_bytes(), amount.clamp(0.0, 1.0));
        Color(u32::from_be_bytes(core::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * amount) as u8)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    it!("stands for the color that the game chose, also when it fades", {
        expect(ACCENT.or_accent(PINK)).to_be(PINK);
        expect(ACCENT.fade(0.5).or_accent(PINK)).to_be(PINK.fade(0.5));
        expect(GOLD.or_accent(PINK)).to_be(GOLD);
    });
    it!("fades only how solid a color is", {
        expect(Color(0x1122_33C8).fade(0.5)).to_be(Color(0x1122_3364));
        expect(Color(0x1122_33C8).fade(7.0)).to_be(Color(0x1122_33C8));
        expect(Color(0x1122_33C8).fade(-1.0)).to_be(Color(0x1122_3300));
        expect(Color(0x1122_33C8).percent(25)).to_be(Color(0x1122_3332));
    });
    it!("mixes each part of two colors", {
        let (one, other) = (Color(0x0064_C8FF), Color(0x6464_00FF));
        expect(one.mix(other, 0.25)).to_be(Color(0x1964_96FF));
        expect((one.mix(other, 0.0), one.mix(other, 1.0))).to_be((one, other));
    });
}
