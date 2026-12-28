//! Models: lists of commands that the graphics chip reads by itself.
use crate::{
    Result, data,
    obj::{self, Group, Material},
    pad,
    picture::{self, Picture},
    pieces::{self, Corner, Face, Normal, Piece},
    texture::{self, Format, Options},
};
use std::{collections::HashMap, fmt::Write, path::Path};

/// What each corner carries besides its place, as in `crates/porpoise/engine/engine.h`.
const NORMALS: u8 = 1;
const COLOURS: u8 = 2;
const TEXTURE: u8 = 4;
const NUMBERED_NORMALS: u8 = 16;
const NUMBERED: u8 = 8;

const LAYOUT: u8 = 1; // the chip's layout for models
const TRIANGLES: u8 = 0x90 | LAYOUT;
const STRIP: u8 = 0x98 | LAYOUT;
const MOST_CORNERS: usize = 60_000; // in one command; a multiple of three
const WHITE: u32 = !0;

/// A shape as it comes from a file or from a game's own `build.rs`. Triangles are counter-clockwise when seen from their front, as in most 3D programs.
#[derive(Default)]
pub struct Geometry {
    pub triangles: Vec<Triangle>,
    /// Red, green, blue and how solid.
    pub colours: Vec<[u8; 4]>,
}
#[derive(Clone, Copy)]
pub struct Triangle {
    pub places: [[f32; 3]; 3],
    pub normals: [[f32; 3]; 3],
    pub uvs: [[f32; 2]; 3],
    /// The number of a colour.
    pub colour: u8,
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

/// Each material becomes one colour. With a picture that is only what the picture is multiplied with.
fn geometry_of(groups: &[Group]) -> Result<Geometry> {
    let mut out = Geometry::default();
    for group in groups {
        let colour = bytes_of(&group.material);
        let number = out.colours.iter().position(|other| *other == colour).unwrap_or_else(|| {
            out.colours.push(colour);
            out.colours.len() - 1
        });
        let colour = u8::try_from(number).map_err(|_| "has more than 256 colours")?;
        out.triangles.extend(group.triangles.iter().map(|corners| Triangle {
            places: corners.map(|corner| corner.at),
            normals: corners.map(|corner| corner.normal),
            uvs: corners.map(|corner| corner.uv),
            colour,
        }));
    }
    Ok(out)
}

fn bytes_of(material: &Material) -> [u8; 4] {
    if material.picture.is_some() {
        return [255; 4];
    }
    material.colour.map(|part| (part.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Writes `NAME`, with a part for each picture. All parts share one table of places.
pub fn write(code: &mut String, name: &str, parts: &[(Geometry, Option<Picture>)]) -> Result<()> {
    let all = || parts.iter().flat_map(|(shape, _)| &shape.triangles).flat_map(|triangle| triangle.places);
    let largest = all().flatten().fold(0.001f32, |most, v| most.max(v.abs()));
    let scale = largest / 1.9999; // places are sent as numbers between -2 and 2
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
        // The chip only repeats, and only makes smaller, what has sides of 2, 4, 8, 16 and so on.
        let even = picture.width.is_power_of_two() && picture.height.is_power_of_two();
        let options = Options { repeat: even, smaller_copies: even };
        texture::write(code, name, picture, Format::best([picture]), options)?;
        texture = format!("&{name}_TEXTURE");
        kind |= TEXTURE;
    }
    let colours: Vec<u32> = shape.colours.iter().map(|colour| u32::from_be_bytes(*colour)).collect();
    let one_colour = colours.len() < 2;
    let colour = if one_colour { colours.first().copied().unwrap_or(WHITE) } else { WHITE };
    let mut palette = "::core::ptr::null()".to_string();
    if !one_colour {
        palette = format!("{}.0.as_ptr()", write_colours(code, name, &shape.colours)?);
        kind |= COLOURS;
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
         palette: {palette}, colour: {colour}, kind: {kind}, pieces: {name}_PIECES }},"
    ))
}

/// Models with the same colours share them. Returns the name of the data.
fn write_colours(code: &mut String, name: &str, colours: &[[u8; 4]]) -> Result<String> {
    let mark = format!("// the colours {colours:?} are ");
    if let Some(at) = code.find(&mark) {
        let name = code[at + mark.len()..].lines().next().unwrap_or_default();
        return Ok(name.to_string());
    }
    let mut bytes = colours.as_flattened().to_vec();
    pad(&mut bytes);
    let name = format!("{name}_COLOURS");
    data(code, &name, &bytes)?;
    writeln!(code, "{mark}{name}")?;
    Ok(name)
}

/// The way a corner faces, 64 long.
fn to_chip(normal: [f32; 3]) -> [i8; 3] {
    normal.map(|v| (v * 64.0).round() as i8)
}

/// A shape in several poses. Corners that are the same in all of them share their numbers, so there is one list for all.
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
            Ok(Corner { place: places.number(place)?, normal, colour: first.triangles[number].colour, uv: [0; 2] })
        };
        let corners = [0, 2, 1].map(same); // the front is clockwise here
        let [a, b, c] = corners;
        faces.push([a?, b?, c?]);
    }

    let units: Vec<[f32; 3]> = places.rows.iter().map(|row| row[0].map(|v| v as f32 / 16384.0 * scale)).collect();
    let piece = pieces::whole(&faces, &units);
    let kind = NORMALS | COLOURS | NUMBERED | NUMBERED_NORMALS;
    let mut list = Vec::new();
    add_commands(&mut list, &piece, kind);
    pad(&mut list);
    data(code, &format!("{name}_LIST"), &list)?;
    let palette = write_colours(code, name, &first.colours)?;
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
         pub static {name}: ::porpoise::bend::Poses = ::porpoise::bend::Poses {{ shape: ::porpoise::model::Shape {{ parts: \
         &[::porpoise::sys::Part {{ list: {name}_LIST.0.as_ptr(), bytes: {name}_LIST.0.len() as u32, texture: \
         ::core::ptr::null(), palette: {palette}.0.as_ptr(), colour: {WHITE}, kind: {kind}, pieces: {name}_PIECES }}], \
         places: ::core::ptr::null(), normals: ::core::ptr::null(), reach: {reach:?}, scale: {scale:?} }}, places: \
         &[{places}], normals: &[{normals}] }};",
        list.len(),
    )?;
    Ok(())
}

/// The same thing in every pose, each combination once.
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

/// Places are sent as numbers between -2 and 2.
fn in_steps(at: [f32; 3], scale: f32) -> [i16; 3] {
    at.map(|v| (v / scale * 16384.0).round().clamp(-32768.0, 32767.0) as i16)
}

/// The places of a shape, each once.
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

    /// The chip counts clockwise as the front, and 3D programs the other way round, so the last two corners change places.
    fn face(&mut self, triangle: &Triangle, kind: u8) -> Result<Face> {
        let mut corners = Vec::with_capacity(3);
        for i in [0, 2, 1] {
            let [u, v] = triangle.uvs[i];
            let in_picture = [u, 1.0 - v].map(|t| (t * 1024.0) as i16); // pictures start at the top, and OBJ at the bottom
            corners.push(Corner {
                place: self.number(triangle.places[i])?,
                normal: Normal::Way(to_chip(triangle.normals[i])),
                colour: if kind & COLOURS != 0 { triangle.colour } else { 0 },
                uv: if kind & TEXTURE != 0 { in_picture } else { [0; 2] },
            });
        }
        Ok([corners[0], corners[1], corners[2]])
    }

    /// The places as they were, after rounding.
    fn in_units(&self) -> Vec<[f32; 3]> {
        self.places.iter().map(|place| place.map(|v| v as f32 / 16384.0 * self.scale)).collect()
    }
}

/// Strips of one triangle go together in one command.
fn add_commands(list: &mut Vec<u8>, piece: &Piece, kind: u8) {
    let (long, single): (Vec<_>, Vec<_>) = piece.strips.iter().partition(|strip| strip.len() > 3);
    for strip in long {
        // The next command starts with the last two corners again, at an even place, so that the front stays the front.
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
        if kind & COLOURS != 0 {
            list.push(corner.colour);
        }
        if kind & TEXTURE != 0 {
            list.extend(corner.uv.iter().flat_map(|v| v.to_be_bytes()));
        }
    }
}
