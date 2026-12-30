//! Puts small images on one texture, so that they can be drawn together.
use crate::{
    Result,
    picture::Picture,
    texture::{self, Format, Options},
};
use std::fmt::Write;

const SMALL: usize = 256; // pixels. A larger image gets a texture of its own

type Size = (usize, usize);
type Spot = (usize, usize);

/// The size of a sheet, and a position for each image on it.
pub struct Layout {
    pub size: Size,
    pub spots: Vec<Spot>,
}

/// Writes a constant for each image.
pub fn write_pictures(code: &mut String, pictures: Vec<(String, Picture)>) -> Result<()> {
    let is_small = |(_, picture): &(String, Picture)| picture.width.max(picture.height) <= SMALL;
    let (small, large): (Vec<_>, Vec<_>) = pictures.into_iter().partition(is_small);

    let mut left = &small[..];
    for number in 1.. {
        if left.is_empty() {
            break;
        }
        let (layout, many) = fill_sheet(left);
        let (now, rest) = left.split_at(many);
        write_sheet(code, &format!("SHEET_{number}"), now, &layout)?;
        left = rest;
    }
    for (name, picture) in &large {
        write_alone(code, name, picture)?;
    }
    Ok(())
}

/// Puts as many of the images on one sheet as fit, and returns how many.
fn fill_sheet(pictures: &[(String, Picture)]) -> (Layout, usize) {
    let sizes: Vec<Size> = pictures.iter().map(|(_, picture)| (picture.width, picture.height)).collect();
    (1..=sizes.len())
        .rev()
        .find_map(|many| Some((Layout::of(&sizes[..many])?, many)))
        .expect("one small picture always fits")
}

fn write_sheet(code: &mut String, sheet: &str, pictures: &[(String, Picture)], layout: &Layout) -> Result<()> {
    let mut all = Picture::blank(layout.size.0, layout.size.1);
    for ((_, picture), spot) in pictures.iter().zip(&layout.spots) {
        all.place(picture, spot.0, spot.1);
    }
    let format = Format::best(pictures.iter().map(|(_, picture)| picture));
    texture::write(code, sheet, &all, format, Options::default())?;
    for ((name, picture), spot) in pictures.iter().zip(&layout.spots) {
        write_image(code, name, sheet, picture, &part(*spot, (picture.width, picture.height), layout.size))?;
    }
    Ok(())
}

/// Writes an image that has a texture of its own. The graphics chip needs sides that are a multiple of 4, so the texture can be a little larger than the image.
fn write_alone(code: &mut String, name: &str, picture: &Picture) -> Result<()> {
    let size = (picture.width.next_multiple_of(4), picture.height.next_multiple_of(4));
    let mut whole = Picture::blank(size.0, size.1);
    whole.place(picture, 0, 0);
    texture::write(code, name, &whole, Format::best([picture]), Options::default())?;
    write_image(code, name, name, picture, &part((0, 0), (picture.width, picture.height), size))
}

fn write_image(code: &mut String, name: &str, texture: &str, picture: &Picture, part: &str) -> Result<()> {
    writeln!(
        code,
        "pub static {name}: ::porpoise::image::Image = ::porpoise::image::Image {{ \
         texture: &{texture}_TEXTURE, size: ({}, {}), part: {part} }};",
        picture.width, picture.height
    )?;
    Ok(())
}

/// Returns the left, top, right and bottom of an image on its sheet. 32768 is the full width or height.
pub fn part(spot: Spot, size: Size, sheet: Size) -> String {
    let along = |place: usize, whole: usize| (place * 32768 + whole / 2) / whole;
    let (left, top) = (along(spot.0, sheet.0), along(spot.1, sheet.1));
    let (right, bottom) = (along(spot.0 + size.0, sheet.0), along(spot.1 + size.1, sheet.1));
    format!("[{left}, {top}, {right}, {bottom}]")
}

const SHEETS: [(usize, usize); 9] =
    [(64, 64), (128, 64), (128, 128), (256, 128), (256, 256), (512, 256), (512, 512), (1024, 512), (1024, 1024)];

impl Layout {
    /// Returns the smallest sheet that holds everything, or `None` if the largest does not.
    pub fn of(sizes: &[Size]) -> Option<Layout> {
        SHEETS.iter().find_map(|&size| Some(Layout { size, spots: shelves(sizes, size)? }))
    }
}

/// Finds a position for each size, in rows, the highest first. One pixel stays free on every side for the repeated edge.
fn shelves(sizes: &[Size], (width, height): Size) -> Option<Vec<Spot>> {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns sizes from 1 to 100 that look random. The same seed gives the same sizes.
    fn sizes(seed: usize, many: usize) -> Vec<Size> {
        let number = |i: usize| (i.wrapping_mul(7919) ^ (i >> 3)).wrapping_mul(2_654_435_761) >> 7;
        (0..many).map(|i| (1 + number(seed * 1000 + i) % 100, 1 + number(seed * 1000 + i + 500) % 100)).collect()
    }

    #[test]
    fn leaves_two_dots_between_pictures_and_one_at_the_edge() {
        for seed in 0..50 {
            let sizes = sizes(seed, 1 + seed);
            let Layout { size: (width, height), spots } = Layout::of(&sizes).expect("they fit");
            let all: Vec<_> = spots.iter().zip(&sizes).map(|(&(x, y), &(w, h))| (x, y, x + w, y + h)).collect();
            for (i, a) in all.iter().enumerate() {
                assert!(a.0 >= 1 && a.1 >= 1 && a.2 < width && a.3 < height, "{a:?} leaves {width}×{height}");
                for b in &all[i + 1..] {
                    let apart = a.2 + 2 <= b.0 || b.2 + 2 <= a.0 || a.3 + 2 <= b.1 || b.3 + 2 <= a.1;
                    assert!(apart, "{a:?} and {b:?} are too close, with seed {seed}");
                }
            }
        }
    }

    #[test]
    fn takes_the_smallest_sheet_that_is_large_enough() {
        assert_eq!(Layout::of(&[(62, 62)]).unwrap().size, (64, 64));
        assert_eq!(Layout::of(&[(63, 62)]).unwrap().size, (128, 64));
        assert_eq!(
            Layout::of(&[(30, 5), (30, 40), (30, 5), (30, 40)]).unwrap().size,
            (64, 64),
            "high ones share a row"
        );
        assert!(Layout::of(&[(256, 256); 17]).is_none());
    }

    #[test]
    fn begins_another_sheet_when_one_is_full() {
        let pictures: Vec<_> = (0..10).map(|i| (format!("P{i}"), Picture::blank(256, 256))).collect();
        assert_eq!(fill_sheet(&pictures).1, 9);
    }

    #[test]
    fn shows_only_the_picture_itself() {
        assert_eq!(part((1, 1), (62, 30), (64, 64)), "[512, 512, 32256, 15872]");
        assert_eq!(part((0, 0), (64, 64), (64, 64)), "[0, 0, 32768, 32768]");
    }
}
