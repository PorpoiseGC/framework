//! Models: lists of commands that the graphics chip reads by itself.
use crate::{
    Result, data,
    obj::{self, Group, Triangle},
    pad, picture,
    texture::{self, Format, Options},
};
use std::{fmt::Write, path::Path};

/// What each corner carries besides its place, as in `engine/engine.h`.
const NORMALS: u8 = 1;
const COLOURS: u8 = 2;
const TEXTURE: u8 = 4;

const TRIANGLES: u8 = 0x90 | 1; // the chip's command, with the layout for models
const MOST: usize = 20_000; // triangles in one command
const WHITE: u32 = !0;

/// One part of a model, which shares a texture.
struct Part {
    name: String,
    texture: Option<String>,
    colour: u32,
    kind: u8,
}

/// Writes a constant for an OBJ file.
pub fn write(code: &mut String, name: &str, file: &Path) -> Result<()> {
    let groups = obj::read(file)?;
    let places = || groups.iter().flat_map(|group| group.triangles.iter().flatten()).map(|corner| corner.at);
    let largest = places().flatten().fold(0.001f32, |most, v| most.max(v.abs()));
    let scale = largest / 1.9999; // places are sent as numbers between -2 and 2
    let reach = places().map(|at| at.iter().map(|v| v * v).sum::<f32>().sqrt()).fold(0.0, f32::max);

    let (plain, pictured): (Vec<_>, Vec<_>) = groups.iter().partition(|group| group.material.picture.is_none());
    let mut parts = Vec::new();
    if !plain.is_empty() {
        parts.push(write_plain(code, name, &plain, scale)?);
    }
    for (number, group) in pictured.into_iter().enumerate() {
        parts.push(write_pictured(code, &format!("{name}_{number}"), group, file, scale)?);
    }

    let parts: String = parts.iter().map(Part::code).collect();
    writeln!(
        code,
        "pub static {name}_SHAPE: ::kit::model::Shape = ::kit::model::Shape {{ \
         parts: &[{parts}], reach: {reach:?}, scale: {scale:?} }};\n\
         pub static {name}: ::kit::model::Model = ::kit::model::Model::new(&{name}_SHAPE);"
    )?;
    Ok(())
}

/// Plain colours go in the corners, so a model with ten colours is still one part.
fn write_plain(code: &mut String, name: &str, groups: &[&Group], scale: f32) -> Result<Part> {
    let first = packed(groups[0].material.colour);
    let one_colour = groups.iter().all(|group| packed(group.material.colour) == first);
    let (kind, colour) = if one_colour { (NORMALS, first) } else { (NORMALS | COLOURS, WHITE) };
    let triangles = groups.iter().flat_map(|group| {
        let colour = packed(group.material.colour);
        group.triangles.iter().map(move |triangle| (triangle, colour))
    });
    data(code, &format!("{name}_LIST"), &commands(triangles, kind, scale))?;
    Ok(Part { name: name.into(), texture: None, colour, kind })
}

fn write_pictured(code: &mut String, name: &str, group: &Group, file: &Path, scale: f32) -> Result<Part> {
    let picture_file = file.with_file_name(group.material.picture.as_deref().unwrap_or_default());
    println!("cargo::rerun-if-changed={}", picture_file.display());
    let picture = picture::read(&picture_file)?;
    // The chip only repeats, and only makes smaller, what has sides of 2, 4, 8, 16 and so on.
    let even = picture.width.is_power_of_two() && picture.height.is_power_of_two();
    let options = Options { repeat: even, smaller_copies: even };
    texture::write(code, name, &picture, Format::best([&picture]), options)?;

    let kind = NORMALS | TEXTURE;
    let triangles = group.triangles.iter().map(|triangle| (triangle, WHITE));
    data(code, &format!("{name}_LIST"), &commands(triangles, kind, scale))?;
    Ok(Part { name: name.into(), texture: Some(format!("{name}_TEXTURE")), colour: WHITE, kind })
}

impl Part {
    fn code(&self) -> String {
        let Part { name, colour, kind, .. } = self;
        let texture = self.texture.as_ref().map_or("::core::ptr::null()".into(), |texture| format!("&{texture}"));
        format!(
            "::kit::sys::Part {{ list: {name}_LIST.0.as_ptr(), bytes: {name}_LIST.0.len() as u32, \
             texture: {texture}, colour: {colour}, kind: {kind} }},"
        )
    }
}

fn packed(colour: [f32; 4]) -> u32 {
    u32::from_be_bytes(colour.map(|part| (part.clamp(0.0, 1.0) * 255.0).round() as u8))
}

/// The chip counts clockwise as the front, and OBJ files the other way round, so the last two corners change places.
fn commands<'a>(triangles: impl Iterator<Item = (&'a Triangle, u32)>, kind: u8, scale: f32) -> Vec<u8> {
    let place = |v: f32| (v / scale * 16384.0).round().clamp(-32768.0, 32767.0) as i16;
    let triangles: Vec<_> = triangles.collect();
    let mut out = Vec::new();
    for some in triangles.chunks(MOST) {
        out.push(TRIANGLES);
        out.extend((some.len() as u16 * 3).to_be_bytes());
        for (triangle, colour) in some {
            for corner in [triangle[0], triangle[2], triangle[1]] {
                out.extend(corner.at.iter().flat_map(|&v| place(v).to_be_bytes()));
                out.extend(corner.normal.map(|v| (v * 64.0).round() as i8 as u8));
                if kind & COLOURS != 0 {
                    out.extend(colour.to_be_bytes());
                }
                if kind & TEXTURE != 0 {
                    let [u, v] = [corner.uv[0], 1.0 - corner.uv[1]]; // pictures start at the top, and OBJ at the bottom
                    out.extend([u, v].iter().flat_map(|&t| ((t * 1024.0) as i16).to_be_bytes()));
                }
            }
        }
    }
    pad(&mut out);
    out
}
