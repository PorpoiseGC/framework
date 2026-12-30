//! Turns models into lists of commands that the graphics chip reads by itself.
use crate::{
    Result, data,
    obj::{self, Group, Material},
    pad,
    picture::{self, Picture},
    pieces::{self, Corner, Face, Normal, Piece},
    texture::{self, Format, Options},
};
use std::{collections::HashMap, fmt::Write, path::Path};

/// What each corner has besides its position, as in `crates/porpoise/engine/engine.h`.
const NORMALS: u8 = 1;
const COLORS: u8 = 2;
const TEXTURE: u8 = 4;
const NUMBERED_NORMALS: u8 = 16;
const NUMBERED: u8 = 8;

const LAYOUT: u8 = 1; // the vertex layout for models
const TRIANGLES: u8 = 0x90 | LAYOUT;
const STRIP: u8 = 0x98 | LAYOUT;
const MOST_CORNERS: usize = 60_000; // in one command, a multiple of three
const WHITE: u32 = !0;

/// A model for [`Assets::model`](crate::Assets::model). List the corners of a triangle counter-clockwise, as seen from the front.
#[derive(Default)]
pub struct Geometry {
    /// The triangles, in any order.
    pub triangles: Vec<Triangle>,
    /// Red, green, blue and opacity, each from 0 to 255. At most 256 colors.
    pub colors: Vec<[u8; 4]>,
}
#[derive(Clone, Copy)]
/// One triangle of a model.
pub struct Triangle {
    /// The positions of the three corners.
    pub places: [[f32; 3]; 3],
    /// The direction that each corner faces, with a length of 1.
    pub normals: [[f32; 3]; 3],
    /// The position of each corner on a texture, where 1 is its full width or height.
    pub uvs: [[f32; 2]; 3],
    /// The number of its color in `colors`, from 0.
    pub color: u8,
}

/// Writes a constant for an OBJ file.
pub fn write_obj(code: &mut String, name: &str, file: &Path) -> Result<()> {
    let (plain, pictured): (Vec<_>, Vec<_>) =
        obj::read(file)?.into_iter().partition(|group| group.material.picture.is_none());
    let mut parts = Vec::new();
    if !plain.is_empty() {
        parts.push((geometry_of(&plain)?, None));
    }
    for group in pictured {
        let picture_file = file.with_file_name(group.material.picture.as_deref().unwrap_or_default());
        println!("cargo::rerun-if-changed={}", picture_file.display());
        parts.push((geometry_of(&[group])?, Some(picture::read(&picture_file)?)));
    }
    write(code, name, &parts).map_err(|e| format!("{} {e}", file.display()).into())
}

/// Turns each material into one color. A material with a texture gets white, so its `Kd` has no effect.
fn geometry_of(groups: &[Group]) -> Result<Geometry> {
    let mut out = Geometry::default();
    for group in groups {
        let color = bytes_of(&group.material);
        let number = out.colors.iter().position(|other| *other == color).unwrap_or_else(|| {
            out.colors.push(color);
            out.colors.len() - 1
        });
        let color = u8::try_from(number).map_err(|_| "has more than 256 colors")?;
        out.triangles.extend(group.triangles.iter().map(|corners| Triangle {
            places: corners.map(|corner| corner.at),
            normals: corners.map(|corner| corner.normal),
            uvs: corners.map(|corner| corner.uv),
            color,
        }));
    }
    Ok(out)
}

fn bytes_of(material: &Material) -> [u8; 4] {
    if material.picture.is_some() {
        return [255; 4];
    }
    material.color.map(|part| (part.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Writes the constant `name`, with a part for each texture. All parts share one table of positions.
pub fn write(code: &mut String, name: &str, parts: &[(Geometry, Option<Picture>)]) -> Result<()> {
    let all = || parts.iter().flat_map(|(shape, _)| &shape.triangles).flat_map(|triangle| triangle.places);
    let largest = all().flatten().fold(0.001f32, |most, v| most.max(v.abs()));
    let scale = largest / 1.9999; // positions are sent as numbers between -2 and 2
    let reach = all().map(|at| at.iter().map(|v| v * v).sum::<f32>().sqrt()).fold(0.0, f32::max);

    let mut table = Places { scale, numbers: HashMap::new(), places: Vec::new() };
    let mut lines = String::new();
    for (number, (shape, picture)) in parts.iter().enumerate() {
        lines += &write_part(code, &format!("{name}_{number}"), shape, picture.as_ref(), &mut table)?;
    }
    let mut places: Vec<u8> = table.places.iter().flatten().flat_map(|v| v.to_be_bytes()).collect();
    pad(&mut places);
    data(code, &format!("{name}_PLACES"), &places)?;
    writeln!(
        code,
        "pub static {name}_SHAPE: ::porpoise::model::Shape = ::porpoise::model::Shape {{ parts: &[{lines}], \
         places: {name}_PLACES.0.as_ptr(), normals: ::core::ptr::null(), reach: {reach:?}, scale: {scale:?} }};\n\
         pub static {name}: ::porpoise::model::Model = ::porpoise::model::Model::new(&{name}_SHAPE);"
    )?;
    Ok(())
}

/// Writes the data of one part, and returns the line that describes it.
fn write_part(
    code: &mut String, name: &str, shape: &Geometry, picture: Option<&Picture>, table: &mut Places,
) -> Result<String> {
    let mut kind = NORMALS | NUMBERED;
    let mut texture = "::core::ptr::null()".to_string();
    if let Some(picture) = picture {
        // The graphics chip only repeats and shrinks textures whose sides are powers of two.
        let even = picture.width.is_power_of_two() && picture.height.is_power_of_two();
        let options = Options { repeat: even, smaller_copies: even };
        texture::write(code, name, picture, Format::best([picture]), options)?;
        texture = format!("&{name}_TEXTURE");
        kind |= TEXTURE;
    }
    let colors: Vec<u32> = shape.colors.iter().map(|color| u32::from_be_bytes(*color)).collect();
    let one_color = colors.len() < 2;
    let color = if one_color { colors.first().copied().unwrap_or(WHITE) } else { WHITE };
    let mut palette = "::core::ptr::null()".to_string();
    if !one_color {
        palette = format!("{}.0.as_ptr()", write_colors(code, name, &shape.colors)?);
        kind |= COLORS;
    }

    let faces = shape.triangles.iter().map(|triangle| table.face(triangle, kind)).collect::<Result<Vec<Face>>>()?;
    let mut list = Vec::new();
    let mut pieces = String::new();
    for piece in pieces::cut(&faces, &table.in_units()) {
        let start = list.len();
        add_commands(&mut list, &piece, kind);
        pad(&mut list);
        let corners: usize = piece.strips.iter().map(Vec::len).sum();
        let triangles = corners - 2 * piece.strips.len();
        let (Piece { axis, near, lean, middle, radius, .. }, bytes) = (piece, list.len() - start);
        write!(
            pieces,
            "::porpoise::sys::Piece {{ start: {start}, bytes: {bytes}, corners: {corners}, triangles: {triangles}, \
             axis: {axis:?}, near: {near:?}, lean: {lean:?}, middle: {middle:?}, radius: {radius:?} }},"
        )?;
    }
    data(code, &format!("{name}_LIST"), &list)?;
    writeln!(code, "static {name}_PIECES: &[::porpoise::sys::Piece] = &[{pieces}];")?;
    Ok(format!(
        "::porpoise::sys::Part {{ list: {name}_LIST.0.as_ptr(), bytes: {name}_LIST.0.len() as u32, texture: {texture}, \
         palette: {palette}, color: {color}, kind: {kind}, pieces: {name}_PIECES }},"
    ))
}

/// Writes a table of colors and returns its name. Models with equal colors share a table.
fn write_colors(code: &mut String, name: &str, colors: &[[u8; 4]]) -> Result<String> {
    let mark = format!("// the colors {colors:?} are ");
    if let Some(at) = code.find(&mark) {
        let name = code[at + mark.len()..].lines().next().unwrap_or_default();
        return Ok(name.to_string());
    }
    let mut bytes = colors.as_flattened().to_vec();
    pad(&mut bytes);
    let name = format!("{name}_COLORS");
    data(code, &name, &bytes)?;
    writeln!(code, "{mark}{name}")?;
    Ok(name)
}

/// Returns a normal with a length of 64, as the graphics chip reads it.
fn to_chip(normal: [f32; 3]) -> [i8; 3] {
    normal.map(|v| (v * 64.0).round() as i8)
}

/// Writes a model in several poses. Corners that are equal in all poses share a number, so there is one list for all.
pub fn write_poses(code: &mut String, name: &str, poses: &[Geometry]) -> Result<()> {
    let first = poses.first().ok_or("a shape that bends needs poses")?;
    if poses.iter().any(|pose| pose.triangles.len() != first.triangles.len()) {
        return Err(format!("the poses of {name} do not have the same triangles").into());
    }
    let all = || poses.iter().flat_map(|pose| &pose.triangles).flat_map(|triangle| triangle.places);
    let largest = all().flatten().fold(0.001f32, |most, v| most.max(v.abs()));
    let scale = largest / 1.9999;
    let reach = all().map(|at| at.iter().map(|v| v * v).sum::<f32>().sqrt()).fold(0.0, f32::max);

    let (mut places, mut normals) = (Table::default(), Table::default());
    let mut faces: Vec<Face> = Vec::new();
    for number in 0..first.triangles.len() {
        let same = |i: usize| -> Result<Corner> {
            let place = poses.iter().map(|pose| in_steps(pose.triangles[number].places[i], scale)).collect();
            let normal = poses.iter().map(|pose| to_chip(pose.triangles[number].normals[i])).collect();
            let normal = Normal::Number(normals.number(normal)?);
            Ok(Corner { place: places.number(place)?, normal, color: first.triangles[number].color, uv: [0; 2] })
        };
        let corners = [0, 2, 1].map(same); // the front is clockwise here
        let [a, b, c] = corners;
        faces.push([a?, b?, c?]);
    }

    let units: Vec<[f32; 3]> = places.rows.iter().map(|row| row[0].map(|v| v as f32 / 16384.0 * scale)).collect();
    let piece = pieces::whole(&faces, &units);
    let kind = NORMALS | COLORS | NUMBERED | NUMBERED_NORMALS;
    let mut list = Vec::new();
    add_commands(&mut list, &piece, kind);
    pad(&mut list);
    data(code, &format!("{name}_LIST"), &list)?;
    let palette = write_colors(code, name, &first.colors)?;
    let by_pose = |pose: usize| {
        let places: Vec<i16> = places.rows.iter().flat_map(|row| row[pose]).collect();
        let normals: Vec<i8> = normals.rows.iter().flat_map(|row| row[pose]).collect();
        (format!("&{places:?}, "), format!("&{normals:?}, "))
    };
    let (places, normals): (String, String) = (0..poses.len()).map(by_pose).unzip();
    let corners: usize = piece.strips.iter().map(Vec::len).sum();
    let triangles = corners - 2 * piece.strips.len();
    writeln!(
        code,
        "static {name}_PIECES: &[::porpoise::sys::Piece] = &[::porpoise::sys::Piece {{ start: 0, bytes: {}, corners: {corners}, \
         triangles: {triangles}, axis: [0.0; 3], near: 0.0, lean: 2.0, middle: [0.0; 3], radius: {reach:?} }}];\n\
         pub static {name}: ::porpoise::morph::Poses = ::porpoise::morph::Poses {{ shape: ::porpoise::model::Shape {{ parts: \
         &[::porpoise::sys::Part {{ list: {name}_LIST.0.as_ptr(), bytes: {name}_LIST.0.len() as u32, texture: \
         ::core::ptr::null(), palette: {palette}.0.as_ptr(), color: {WHITE}, kind: {kind}, pieces: {name}_PIECES }}], \
         places: ::core::ptr::null(), normals: ::core::ptr::null(), reach: {reach:?}, scale: {scale:?} }}, places: \
         &[{places}], normals: &[{normals}] }};",
        list.len(),
    )?;
    Ok(())
}

/// Holds each value in all poses, each combination once.
struct Table<T> {
    numbers: HashMap<Vec<T>, u16>,
    rows: Vec<Vec<T>>,
}

impl<T> Default for Table<T> {
    fn default() -> Table<T> {
        Table { numbers: HashMap::new(), rows: Vec::new() }
    }
}

impl<T: Clone + Eq + std::hash::Hash> Table<T> {
    fn number(&mut self, row: Vec<T>) -> Result<u16> {
        if let Some(number) = self.numbers.get(&row) {
            return Ok(*number);
        }
        let number = u16::try_from(self.rows.len()).map_err(|_| "has more than 65536 corners. Cut it in two")?;
        self.numbers.insert(row.clone(), number);
        self.rows.push(row);
        Ok(number)
    }
}

/// Returns a position as the graphics chip reads it, between -2 and 2.
fn in_steps(at: [f32; 3], scale: f32) -> [i16; 3] {
    at.map(|v| (v / scale * 16384.0).round().clamp(-32768.0, 32767.0) as i16)
}

/// The positions of a model, each once.
struct Places {
    scale: f32,
    numbers: HashMap<[i16; 3], u16>,
    places: Vec<[i16; 3]>,
}

impl Places {
    fn number(&mut self, at: [f32; 3]) -> Result<u16> {
        let place = in_steps(at, self.scale);
        if let Some(number) = self.numbers.get(&place) {
            return Ok(*number);
        }
        let number = u16::try_from(self.places.len()).map_err(|_| "has more than 65536 corners. Cut it in two")?;
        self.numbers.insert(place, number);
        self.places.push(place);
        Ok(number)
    }

    /// Adds a triangle. The graphics chip takes clockwise as the front, and 3D programs the opposite, so the last two corners change places.
    fn face(&mut self, triangle: &Triangle, kind: u8) -> Result<Face> {
        let mut corners = Vec::with_capacity(3);
        for i in [0, 2, 1] {
            let [u, v] = triangle.uvs[i];
            let in_picture = [u, 1.0 - v].map(|t| (t * 1024.0) as i16); // images start at the top, and OBJ at the bottom
            corners.push(Corner {
                place: self.number(triangle.places[i])?,
                normal: Normal::Way(to_chip(triangle.normals[i])),
                color: if kind & COLORS != 0 { triangle.color } else { 0 },
                uv: if kind & TEXTURE != 0 { in_picture } else { [0; 2] },
            });
        }
        Ok([corners[0], corners[1], corners[2]])
    }

    /// Returns the positions in the model's units, after rounding.
    fn in_units(&self) -> Vec<[f32; 3]> {
        self.places.iter().map(|place| place.map(|v| v as f32 / 16384.0 * self.scale)).collect()
    }
}

/// Adds the commands for a piece. Strips of one triangle go together in one command.
fn add_commands(list: &mut Vec<u8>, piece: &Piece, kind: u8) {
    let (long, single): (Vec<_>, Vec<_>) = piece.strips.iter().partition(|strip| strip.len() > 3);
    for strip in long {
        // The next command starts with the last two corners again, at an even position, so that the front stays the front.
        let step = MOST_CORNERS - 2;
        for start in (0..strip.len() - 2).step_by(step) {
            add_command(list, STRIP, &strip[start..(start + MOST_CORNERS).min(strip.len())], kind);
        }
    }
    let single: Vec<Corner> = single.into_iter().flatten().copied().collect();
    for corners in single.chunks(MOST_CORNERS) {
        add_command(list, TRIANGLES, corners, kind);
    }
}

fn add_command(list: &mut Vec<u8>, command: u8, corners: &[Corner], kind: u8) {
    list.push(command);
    list.extend((corners.len() as u16).to_be_bytes());
    for corner in corners {
        list.extend(corner.place.to_be_bytes());
        match corner.normal {
            Normal::Way(way) => list.extend(way.map(|v| v as u8)),
            Normal::Number(number) => list.extend(number.to_be_bytes()),
        }
        if kind & COLORS != 0 {
            list.push(corner.color);
        }
        if kind & TEXTURE != 0 {
            list.extend(corner.uv.iter().flat_map(|v| v.to_be_bytes()));
        }
    }
}
