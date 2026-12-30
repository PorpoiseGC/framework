//! Make colors, change their opacity and mix them.
/// A color with an opacity: red, green, blue and alpha, one byte each.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Color(pub u32);

/// Returns an opaque color from red, green and blue, each from 0 to 255.
pub const fn rgb(red: u8, green: u8, blue: u8) -> Color {
    Color(u32::from_be_bytes([red, green, blue, 255]))
}

/// The white of text, a little darker than [`WHITE`].
pub const OFF_WHITE: Color = rgb(242, 244, 255);

/// Full white. An image or a texture that you tint with it keeps its colors.
pub const WHITE: Color = Color(!0);

/// Black.
pub const BLACK: Color = rgb(0, 0, 0);

/// A bluish gray.
pub const GRAY: Color = rgb(140, 148, 170);

/// A very dark blue, the default background.
pub const NIGHT: Color = rgb(10, 12, 24);

/// A light red.
pub const RED: Color = rgb(255, 92, 92);

/// Orange.
pub const ORANGE: Color = rgb(255, 154, 60);

/// A light gold, the default accent color.
pub const GOLD: Color = rgb(255, 224, 102);

/// Green.
pub const GREEN: Color = rgb(110, 220, 130);

/// Blue.
pub const BLUE: Color = rgb(96, 150, 255);

/// A light blue.
pub const SKY: Color = rgb(127, 227, 255);

/// Purple.
pub const PURPLE: Color = rgb(180, 120, 255);

/// Pink.
pub const PINK: Color = rgb(255, 130, 190);

/// Brown.
pub const BROWN: Color = rgb(154, 106, 72);

/// Stands for the color that `accent` chose. Use it for images, shapes and text, also with `fade`. It does not work in a mesh, a model or a `Canvas`.
pub const ACCENT: Color = Color(0x0102_03FF);

impl Color {
    /// Returns the color to draw: this one, or the accent color if this is `ACCENT`.
    #[inline]
    pub(crate) fn or_accent(self, accent: Color) -> Color {
        if self.0 | 255 == ACCENT.0 { accent.fade((self.0 & 255) as f32 / 255.0) } else { self }
    }
    /// Multiplies the opacity by a percentage, from 0 to 100. The class `bg-white/10` uses it.
    pub const fn percent(self, solid: u32) -> Color {
        Color((self.0 & !255) | ((self.0 & 255) * solid / 100))
    }
    /// Multiplies the opacity: 0 is invisible, and 1 changes nothing. Other values are limited to this range.
    pub fn fade(self, amount: f32) -> Color {
        let alpha = (self.0 & 255) as f32 * amount.clamp(0.0, 1.0);
        Color(self.0 & !255 | alpha as u32)
    }
    /// Blends this color with another one: 0 returns this color, and 1 the other. Other values are limited to this range.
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
