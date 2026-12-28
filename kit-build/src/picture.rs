//! Pictures as the Mac has them: read from PNG, copied and made smaller.
use crate::Result;
use std::{fs::File, io::BufReader, path::Path};

const LARGEST: usize = 1024; // the graphics chip takes no more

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
    /// Copies a picture in as it is. Letters fade out by themselves, so their edge is not repeated.
    pub fn place_bare(&mut self, from: &Picture, left: usize, top: usize) {
        for y in 0..from.height {
            let start = (top + y) * self.width + left;
            self.rgba[start..start + from.width].copy_from_slice(&from.rgba[y * from.width..][..from.width]);
        }
    }

    /// Half as wide and half as high: each dot is the middle of four.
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
        n => return Err(wrong(format!("{n} values for each dot are not supported")).into()),
    };
    let picture = Picture { width: info.width as usize, height: info.height as usize, rgba };
    if picture.width > LARGEST || picture.height > LARGEST {
        let Picture { width, height, .. } = picture;
        return Err(wrong(format!("is {width}×{height}. The graphics chip takes at most {LARGEST}×{LARGEST}")).into());
    }
    Ok(picture)
}
