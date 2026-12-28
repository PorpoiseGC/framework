//! Letters, drawn once on the Mac. All sizes share a sheet, together with a white dot for rectangles, so words and boxes go out in one piece.
use crate::{
    out,
    pixels::{self, Picture},
};
use std::{fmt::Write, fs};

pub fn fonts(file: &str, sizes: &[(&str, f32)]) {
    println!("cargo::rerun-if-changed={file}");
    let font = fontdue::Font::from_bytes(fs::read(file).expect(file), fontdue::FontSettings::default()).unwrap();
    let mut glyphs = vec![Picture { width: 4, height: 4, rgba: vec![[255; 4]; 16] }];
    let mut about = Vec::new();
    for (name, size) in sizes {
        let lines = font.horizontal_line_metrics(*size).unwrap();
        let mut letters = Vec::new();
        for c in ' '..='~' {
            let (m, cover) = font.rasterize(c, *size);
            letters.push((
                m.width,
                m.height,
                m.xmin,
                lines.ascent.round() as i32 - m.ymin - m.height as i32,
                m.advance_width.round() as i32,
            ));
            glyphs.push(Picture {
                width: m.width.max(1),
                height: m.height.max(1),
                rgba: if cover.is_empty() { vec![[0; 4]] } else { cover.iter().map(|&a| [255, 255, 255, a]).collect() },
            });
        }
        about.push((name, lines.new_line_size.round() as u8, letters));
    }
    let boxes: Vec<_> = glyphs.iter().map(|g| (g.width, g.height)).collect();
    let ((w, h), places) = pixels::sheet(&boxes).expect("the letters do not fit on a sheet");
    let mut all = Picture::blank(w, h);
    for (g, at) in glyphs.iter().zip(&places) {
        all.clear_around(g, *at);
    }
    let mut code = String::new();
    pixels::texture(&mut code, "LETTERS", &all, pixels::I4, false, false);
    writeln!(
        code,
        "pub static WHITE_DOT: Image = Image {{ texture: &LETTERS_TEXTURE, size: (2, 2), part: {} }};",
        pixels::part((places[0].0 + 1, places[0].1 + 1), (2, 2), (w, h))
    )
    .unwrap();
    let mut next = 1;
    for (name, height, letters) in about {
        write!(code, "pub static {name}: Font = Font {{ texture: &LETTERS_TEXTURE, height: {height}, letters: &[")
            .unwrap();
        for (width, high, x, y, step) in letters {
            let at = places[next];
            next += 1;
            write!(
                code,
                "Letter {{ part: {}, size: ({width}, {high}), offset: ({x}, {y}), step: {step} }},",
                pixels::part(at, (width, high), (w, h))
            )
            .unwrap();
        }
        code.push_str("] };\n");
    }
    fs::write(out().join("fonts.rs"), code.replace("::kit::", "crate::")).unwrap();
}
impl Picture {
    /// Letters fade out at their edge, so nothing is repeated around them. Only the white dot fills its whole box.
    fn clear_around(&mut self, from: &Picture, at: (usize, usize)) {
        for y in 0..from.height {
            for x in 0..from.width {
                let i = (at.1 + y) * self.width + at.0 + x;
                self.rgba[i] = from.at(x, y);
            }
        }
    }
}
