//! Draws the characters of a font once, during the build. All sizes share a sheet with a white square for rectangles, so text and shapes go to the graphics chip in one batch.
use crate::{
    Result, out,
    picture::Picture,
    sheet::{Layout, part},
    texture::{self, Format, Options},
};
use std::{fmt::Write, fs};

const DOT: usize = 4; // pixels, the side of the white square. Only its middle is used, so nothing beside it shows

/// The last character of a font: the first 256 of Unicode are English and most languages of western Europe. A large font only has the English ones, because its characters take much space.
const LAST_LETTER: char = 'ÿ';
const LAST_LARGE_LETTER: char = '~';
const LARGE: f32 = 40.0;

/// A character, and its position on the line.
struct Letter {
    picture: Picture,
    size: (usize, usize),
    offset: (i32, i32),
    step: i32,
}

/// Writes a constant for each size of a font: `fonts("Roboto.ttf", &[("SMALL", 24.0)])`. Porpoise uses it for its own fonts.
///
/// # Panics
///
/// Panics if the file cannot be read or is not a font.
pub fn fonts(file: &str, sizes: &[(&str, f32)]) {
    println!("cargo::rerun-if-changed={file}");
    let bytes = fs::read(file).unwrap_or_else(|why| panic!("cannot read the font {file}: {why}"));
    let font = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default())
        .unwrap_or_else(|_| panic!("{file} is not a TTF or OTF font"));
    let code = write_fonts(&font, sizes).expect("cannot write the font");
    fs::write(out().join("fonts.rs"), code.replace("::porpoise::", "crate::")).expect("cannot write to OUT_DIR");
}

fn write_fonts(font: &fontdue::Font, sizes: &[(&str, f32)]) -> Result<String> {
    let dot = Picture { width: DOT, height: DOT, rgba: vec![[255; 4]; DOT * DOT] };
    let fonts: Vec<Vec<Letter>> = sizes.iter().map(|(_, size)| draw_letters(font, *size)).collect();
    let pictures: Vec<&Picture> = [&dot].into_iter().chain(fonts.iter().flatten().map(|l| &l.picture)).collect();
    let boxes: Vec<_> = pictures.iter().map(|picture| (picture.width, picture.height)).collect();
    let layout = Layout::of(&boxes).ok_or("the letters do not fit on a sheet")?;

    let mut sheet = Picture::blank(layout.size.0, layout.size.1);
    for (picture, spot) in pictures.iter().zip(&layout.spots) {
        sheet.place_bare(picture, spot.0, spot.1);
    }
    let mut code = String::new();
    texture::write(&mut code, "LETTERS", &sheet, Format::I4, Options::default())?;

    let mut spots = layout.spots.iter();
    let &(x, y) = spots.next().ok_or("there is no white dot")?;
    let middle = part((x + 1, y + 1), (DOT - 2, DOT - 2), layout.size);
    writeln!(
        code,
        "pub static WHITE_DOT: Image = Image {{ texture: &LETTERS_TEXTURE, size: (2, 2), part: {middle} }};"
    )?;
    for ((name, size), letters) in sizes.iter().zip(&fonts) {
        let lines = font.horizontal_line_metrics(*size).ok_or("this font has no lines")?;
        let height = lines.new_line_size.round();
        writeln!(code, "pub static {name}: Font = Font {{ texture: &LETTERS_TEXTURE, height: {height}, letters: &[")?;
        for (letter, spot) in letters.iter().zip(&mut spots) {
            let Letter { size, offset, step, .. } = letter;
            let part = part(*spot, *size, layout.size);
            writeln!(code, "Letter {{ part: {part}, size: {size:?}, offset: {offset:?}, step: {step} }},")?;
        }
        code.push_str("] };\n");
    }
    Ok(code)
}

fn draw_letters(font: &fontdue::Font, size: f32) -> Vec<Letter> {
    let ascent = font.horizontal_line_metrics(size).map_or(size, |lines| lines.ascent).round() as i32;
    let draw = |letter: char| {
        if letter.is_control() {
            return Letter { picture: Picture::blank(1, 1), size: (0, 0), offset: (0, 0), step: 0 };
        }
        let (about, cover) = font.rasterize(letter, size);
        let mut picture = Picture::blank(about.width.max(1), about.height.max(1));
        for (dot, solid) in picture.rgba.iter_mut().zip(cover) {
            *dot = [255, 255, 255, solid];
        }
        Letter {
            picture,
            size: (about.width, about.height),
            offset: (about.xmin, ascent - about.ymin - about.height as i32),
            step: about.advance_width.round() as i32 * 64,
        }
    };
    (' '..=if size < LARGE { LAST_LETTER } else { LAST_LARGE_LETTER }).map(draw).collect()
}
