//! Sheets: small pictures share one texture, so that they can be drawn together.
use crate::{
    Result,
    picture::Picture,
    texture::{self, Format, Options},
};
use std::fmt::Write;

const SMALL: usize = 256; // a larger picture gets a texture of its own

type Size = (usize, usize);
type Spot = (usize, usize);

/// A size for the sheet that is large enough, and a spot for each picture on it.
pub struct Layout {
    pub size: Size,
    pub spots: Vec<Spot>,
}

/// Writes a constant for each picture.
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

/// Puts as many of the pictures on one sheet as fit, and says how many.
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

/// The chip wants sides that are a multiple of 4, so the texture can be a little larger than the picture.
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

/// Left, top, right and bottom as Porpoise wants them, where 32768 is the whole texture.
pub fn part(spot: Spot, size: Size, sheet: Size) -> String {
    let along = |place: usize, whole: usize| (place * 32768 + whole / 2) / whole;
    let (left, top) = (along(spot.0, sheet.0), along(spot.1, sheet.1));
    let (right, bottom) = (along(spot.0 + size.0, sheet.0), along(spot.1 + size.1, sheet.1));
    format!("[{left}, {top}, {right}, {bottom}]")
}

const SHEETS: [(usize, usize); 9] =
    [(64, 64), (128, 64), (128, 128), (256, 128), (256, 256), (512, 256), (512, 512), (1024, 512), (1024, 1024)];

impl Layout {
    /// The smallest sheet that holds everything, or `None` if not even the largest does.
    pub fn of(sizes: &[Size]) -> Option<Layout> {
        SHEETS.iter().find_map(|&size| Some(Layout { size, spots: shelves(sizes, size)? }))
    }
}

/// Finds a spot for each size, in rows, the highest first. One dot stays free on every side for the repeated edge.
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
