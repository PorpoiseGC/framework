/// A colour with how solid it is: red, green, blue and alpha, each 0 to 255.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colour(pub u32);

/// A solid colour from red, green and blue, each 0 to 255.
pub const fn rgb(red: u8, green: u8, blue: u8) -> Colour {
    Colour(u32::from_be_bytes([red, green, blue, 255]))
}

pub const WHITE: Colour = rgb(242, 244, 255);

/// White all over, a little brighter than `WHITE`: a picture or a texture in this colour stays as it is.
pub const PLAIN: Colour = Colour(!0);

pub const BLACK: Colour = rgb(0, 0, 0);

pub const GREY: Colour = rgb(140, 148, 170);

pub const NIGHT: Colour = rgb(10, 12, 24);

pub const RED: Colour = rgb(255, 92, 92);

pub const ORANGE: Colour = rgb(255, 154, 60);

pub const GOLD: Colour = rgb(255, 224, 102);

pub const GREEN: Colour = rgb(110, 220, 130);

pub const BLUE: Colour = rgb(96, 150, 255);

pub const SKY: Colour = rgb(127, 227, 255);

pub const PURPLE: Colour = rgb(180, 120, 255);

pub const PINK: Colour = rgb(255, 130, 190);

pub const BROWN: Colour = rgb(154, 106, 72);

/// The program's own colour, which `accent` chooses: titles and the chosen row of a menu have it. Works for everything flat, and with `fade`, but not in a mesh, a model or a `Picture`.
pub const ACCENT: Colour = Colour(0x0102_03FF);

impl Colour {
    /// What to draw: itself, unless it stands for the colour that `accent` chose.
    #[inline]
    pub(crate) fn or_accent(self, accent: Colour) -> Colour {
        if self.0 | 255 == ACCENT.0 { accent.fade((self.0 & 255) as f32 / 255.0) } else { self }
    }
    /// How solid it is, in parts of a hundred, for `bg-white/10`.
    pub const fn percent(self, solid: u32) -> Colour {
        Colour((self.0 & !255) | ((self.0 & 255) * solid / 100))
    }
    /// The same colour, more or less see-through: 0 is gone, 1 is unchanged.
    pub fn fade(self, amount: f32) -> Colour {
        let alpha = (self.0 & 255) as f32 * amount.clamp(0.0, 1.0);
        Colour(self.0 & !255 | alpha as u32)
    }
    /// Part of the way to another colour: 0 is this one, 1 is the other.
    pub fn mix(self, other: Colour, amount: f32) -> Colour {
        let (a, b, amount) = (self.0.to_be_bytes(), other.0.to_be_bytes(), amount.clamp(0.0, 1.0));
        Colour(u32::from_be_bytes(core::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * amount) as u8)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_accent_stands_for_another_colour_and_can_fade() {
        assert_eq!(ACCENT.or_accent(PINK), PINK);
        assert_eq!(ACCENT.fade(0.5).or_accent(PINK), PINK.fade(0.5));
        assert_eq!(GOLD.or_accent(PINK), GOLD);
    }
}
