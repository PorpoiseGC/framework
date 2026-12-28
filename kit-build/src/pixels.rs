//! Pictures: read from PNG, packed together, and written the way the graphics chip wants them, in small tiles.
use crate::{Result, data};
use std::{fmt::Write, fs::File, io::BufReader, path::Path};

#[derive(Clone)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<[u8; 4]>,
}
impl Picture {
    pub fn blank(width: usize, height: usize) -> Picture {
        Picture { width, height, rgba: vec![[0; 4]; width * height] }
    }
    pub fn at(&self, x: usize, y: usize) -> [u8; 4] {
        self.rgba[y.min(self.height - 1) * self.width + x.min(self.width - 1)]
    }
    /// Copies a picture in, and repeats its edge once, so smoothing never shows a neighbour.
    pub fn place(&mut self, from: &Picture, left: usize, top: usize) {
        for y in 0..from.height + 2 {
            for x in 0..from.width + 2 {
                if left + x == 0 || top + y == 0 {
                    continue;
                }
                let (to_x, to_y) = (left + x - 1, top + y - 1);
                if to_x < self.width && to_y < self.height {
                    self.rgba[to_y * self.width + to_x] = from.at(x.saturating_sub(1), y.saturating_sub(1));
                }
            }
        }
    }
    pub fn half(&self) -> Picture {
        let mut small = Picture::blank((self.width / 2).max(1), (self.height / 2).max(1));
        for y in 0..small.height {
            for x in 0..small.width {
                let four = [
                    self.at(2 * x, 2 * y),
                    self.at(2 * x + 1, 2 * y),
                    self.at(2 * x, 2 * y + 1),
                    self.at(2 * x + 1, 2 * y + 1),
                ];
                small.rgba[y * small.width + x] =
                    std::array::from_fn(|c| (four.iter().map(|p| p[c] as u32).sum::<u32>() / 4) as u8);
            }
        }
        small
    }
}

pub fn read(file: &Path) -> Result<Picture> {
    let wrong = |e: String| format!("{}: {e}", file.display());
    let mut decoder = png::Decoder::new(BufReader::new(File::open(file).map_err(|e| wrong(e.to_string()))?));
    decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().map_err(|e| wrong(e.to_string()))?;
    let mut bytes = vec![0; reader.output_buffer_size().ok_or_else(|| wrong("too large".into()))?];
    let info = reader.next_frame(&mut bytes).map_err(|e| wrong(e.to_string()))?;
    let rgba = match info.color_type.samples() {
        4 => bytes[..info.buffer_size()].chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect(),
        2 => bytes[..info.buffer_size()].chunks_exact(2).map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        n => return Err(wrong(format!("{n} values for each dot are not supported"))),
    };
    let picture = Picture { width: info.width as usize, height: info.height as usize, rgba };
    if picture.width > 1024 || picture.height > 1024 {
        return Err(wrong(format!(
            "is {}×{}. The graphics chip takes at most 1024×1024",
            picture.width, picture.height
        )));
    }
    Ok(picture)
}

pub const I4: u8 = 0;
pub const RGB565: u8 = 4;
pub const RGB5A3: u8 = 5;

fn tiles(p: &Picture, wide: usize, high: usize, mut each: impl FnMut([u8; 4])) {
    for top in (0..p.height).step_by(high) {
        for left in (0..p.width).step_by(wide) {
            for y in top..top + high {
                for x in left..left + wide {
                    each(p.at(x, y));
                }
            }
        }
    }
}
pub fn encode(p: &Picture, format: u8) -> Vec<u8> {
    let mut out = Vec::new();
    match format {
        I4 => {
            let mut half = None;
            tiles(p, 8, 8, |c| {
                let v = ((c[3] as u32 * 15 + 127) / 255) as u8;
                half = match half {
                    None => Some(v),
                    Some(first) => {
                        out.push(first << 4 | v);
                        None
                    }
                }
            });
        }
        RGB565 => tiles(p, 4, 4, |c| {
            out.extend(((c[0] as u16 >> 3) << 11 | (c[1] as u16 >> 2) << 5 | c[2] as u16 >> 3).to_be_bytes())
        }),
        _ => tiles(p, 4, 4, |c| {
            let v = if c[3] >= 0xE0 {
                0x8000 | (c[0] as u16 >> 3) << 10 | (c[1] as u16 >> 3) << 5 | c[2] as u16 >> 3
            } else {
                (c[3] as u16 >> 5) << 12 | (c[0] as u16 >> 4) << 8 | (c[1] as u16 >> 4) << 4 | c[2] as u16 >> 4
            };
            out.extend(v.to_be_bytes());
        }),
    }
    while out.len() % 32 != 0 {
        out.push(0);
    }
    out
}
pub fn best(p: &Picture) -> u8 {
    if p.rgba.iter().all(|c| c[3] == 255) { RGB565 } else { RGB5A3 }
}

pub fn texture(code: &mut String, name: &str, p: &Picture, format: u8, repeat: bool, levels: bool) {
    let mut bytes = encode(p, format);
    let mut count = 1;
    if levels {
        let mut small = p.clone();
        while small.width > 8 && small.height > 8 {
            small = small.half();
            bytes.extend(encode(&small, format));
            count += 1;
        }
    }
    data(code, &format!("{name}_PIXELS"), &bytes);
    writeln!(code, "pub static {name}_TEXTURE: ::kit::sys::Texture = ::kit::sys::Texture {{ pixels: {name}_PIXELS.0.as_ptr(), width: {}, height: {}, format: {format}, repeat: {}, smooth: 1, levels: {count} }};", p.width, p.height, repeat as u8).unwrap();
}

/// Finds a place for each size on a sheet, in rows. `None` if they do not fit.
pub fn shelves(sizes: &[(usize, usize)], width: usize, height: usize) -> Option<Vec<(usize, usize)>> {
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(sizes[i].1));
    let mut places = vec![(0, 0); sizes.len()];
    let (mut x, mut y, mut row) = (1, 1, 0);
    for i in order {
        let (w, h) = sizes[i];
        if x + w + 1 > width {
            x = 1;
            y += row + 2;
            row = 0;
        }
        if x + w + 1 > width || y + h + 1 > height {
            return None;
        }
        places[i] = (x, y);
        x += w + 2;
        row = row.max(h);
    }
    Some(places)
}
const SHEETS: [(usize, usize); 9] =
    [(64, 64), (128, 64), (128, 128), (256, 128), (256, 256), (512, 256), (512, 512), (1024, 512), (1024, 1024)];
pub fn sheet(sizes: &[(usize, usize)]) -> Option<((usize, usize), Vec<(usize, usize)>)> {
    SHEETS.iter().find_map(|&(w, h)| Some(((w, h), shelves(sizes, w, h)?)))
}
pub fn part(at: (usize, usize), size: (usize, usize), sheet: (usize, usize)) -> String {
    let u = |v: usize, all: usize| (v * 32768 + all / 2) / all;
    format!(
        "[{}, {}, {}, {}]",
        u(at.0, sheet.0),
        u(at.1, sheet.1),
        u(at.0 + size.0, sheet.0),
        u(at.1 + size.1, sheet.1)
    )
}

/// Small pictures share one sheet, so they can be drawn together. Large ones get their own.
pub fn pack(code: &mut String, pictures: Vec<(String, Picture)>) -> Result<()> {
    let (small, large): (Vec<_>, Vec<_>) = pictures.into_iter().partition(|(_, p)| p.width.max(p.height) <= 256);
    let mut left = small;
    let mut number = 1;
    while !left.is_empty() {
        let mut take = left.len();
        let ((w, h), places) = loop {
            let sizes: Vec<_> = left[..take].iter().map(|(_, p)| (p.width, p.height)).collect();
            if let Some(found) = sheet(&sizes) {
                break found;
            }
            take -= 1;
        };
        let rest = left.split_off(take);
        let mut all = Picture::blank(w, h);
        for ((_, p), at) in left.iter().zip(&places) {
            all.place(p, at.0, at.1);
        }
        let name = format!("SHEET_{number}");
        texture(code, &name, &all, best_of(&left), false, false);
        for ((n, p), at) in left.iter().zip(&places) {
            image(code, n, &name, p, part(*at, (p.width, p.height), (w, h)));
        }
        left = rest;
        number += 1;
    }
    for (name, p) in large {
        let side = |n: usize| n.div_ceil(4) * 4;
        let mut whole = Picture::blank(side(p.width), side(p.height));
        whole.place(&p, 0, 0);
        texture(code, &name, &whole, best(&p), false, false);
        image(code, &name, &name, &p, part((0, 0), (p.width, p.height), (whole.width, whole.height)));
    }
    Ok(())
}
fn best_of(pictures: &[(String, Picture)]) -> u8 {
    if pictures.iter().all(|(_, p)| best(p) == RGB565) { RGB565 } else { RGB5A3 }
}
fn image(code: &mut String, name: &str, texture: &str, p: &Picture, part: String) {
    writeln!(code, "pub static {name}: ::kit::draw::Image = ::kit::draw::Image {{ texture: &{texture}_TEXTURE, size: ({}, {}), part: {part} }};", p.width, p.height).unwrap();
}
