//! Models: from OBJ files to lists of commands that the graphics chip reads by itself.
use crate::{Result, data, pixels};
use std::{collections::HashMap, fmt::Write, fs, path::Path};

#[derive(Clone, Default)]
struct Material {
    colour: [f32; 4],
    picture: Option<String>,
}
type Corner = ([f32; 3], [f32; 3], [f32; 2]);
const NORMALS: u8 = 1;
const COLOURS: u8 = 2;
const TEXTURE: u8 = 4;

pub fn obj(code: &mut String, name: &str, file: &Path) -> Result<()> {
    let words = fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let (mut v, mut vt, mut vn) = (Vec::<[f32; 3]>::new(), Vec::<[f32; 2]>::new(), Vec::<[f32; 3]>::new());
    let mut materials: HashMap<String, Material> = HashMap::new();
    let white = Material { colour: [0.8, 0.8, 0.8, 1.0], picture: None };
    let mut groups: Vec<(Material, Vec<[Corner; 3]>)> = vec![(white, Vec::new())];
    for (number, line) in words.lines().enumerate() {
        let wrong = |e: &str| format!("{} line {}: {e}", file.display(), number + 1);
        let mut parts = line.split_whitespace();
        let what = parts.next().unwrap_or("");
        if what == "mtllib" {
            read_materials(&file.with_file_name(line[6..].trim()), &mut materials)?;
            continue;
        }
        if what == "usemtl" {
            let m = materials.get(line[6..].trim()).ok_or_else(|| wrong("this material is not in the .mtl file"))?;
            groups.push((m.clone(), Vec::new()));
            continue;
        }
        if what == "f" {
            let mut corners = Vec::new();
            for corner in parts {
                let mut index = corner.split('/');
                let mut pick = |many: usize| -> Option<usize> {
                    let i: i64 = index.next()?.parse().ok()?;
                    Some(if i < 0 { many as i64 + i } else { i - 1 } as usize)
                };
                let at = pick(v.len()).and_then(|i| v.get(i)).ok_or_else(|| wrong("a corner that does not exist"))?;
                let uv = pick(vt.len()).and_then(|i| vt.get(i)).copied().unwrap_or([0.0; 2]);
                let normal = pick(vn.len()).and_then(|i| vn.get(i)).copied().unwrap_or([0.0; 3]);
                corners.push((*at, normal, uv));
            }
            for i in 2..corners.len() {
                let mut t = [corners[0], corners[i - 1], corners[i]];
                if t[0].1 == [0.0; 3] {
                    let n = face(&t);
                    t.iter_mut().for_each(|c| c.1 = n);
                }
                groups.last_mut().unwrap().1.push(t);
            }
            continue;
        }
        if !matches!(what, "v" | "vt" | "vn") {
            continue;
        }
        let n: Vec<f32> =
            parts.map(|p| p.parse().map_err(|_| wrong("this should be a number"))).collect::<Result<_>>()?;
        match (what, n.as_slice()) {
            ("v", [x, y, z, ..]) => v.push([*x, *y, *z]),
            ("vn", [x, y, z, ..]) => vn.push([*x, *y, *z]),
            ("vt", [x, y, ..]) => vt.push([*x, *y]),
            _ => return Err(wrong("numbers are missing")),
        }
    }
    groups.retain(|g| !g.1.is_empty());
    let corners = || groups.iter().flat_map(|g| g.1.iter().flatten());
    let most = corners().flat_map(|c| c.0).fold(0.001f32, |a, b| a.max(b.abs()));
    let scale = most / 1.9999;
    let reach = corners().map(|c| c.0.iter().map(|x| x * x).sum::<f32>().sqrt()).fold(0.0, f32::max);
    // Plain colours go in the corners, so a model with ten colours is still one piece.
    let (plain, pictured): (Vec<_>, Vec<_>) = groups.iter().partition(|g| g.0.picture.is_none());
    let mut parts = String::new();
    if !plain.is_empty() {
        let one = plain.iter().all(|g| g.0.colour == plain[0].0.colour);
        let kind = if one { NORMALS } else { NORMALS | COLOURS };
        let list = list(plain.iter().flat_map(|g| g.1.iter().map(|t| (t, g.0.colour))), kind, scale);
        data(code, &format!("{name}_LIST"), &list);
        write!(parts, "::kit::sys::Part {{ list: {name}_LIST.0.as_ptr(), bytes: {}, texture: ::core::ptr::null(), colour: {:#x}, kind: {kind} }},", list.len(), if one { packed(plain[0].0.colour) } else { !0 }).unwrap();
    }
    for (i, (m, triangles)) in pictured.into_iter().enumerate() {
        let picture = pixels::read(&file.with_file_name(m.picture.as_ref().unwrap()))?;
        let format = pixels::best(&picture);
        println!("cargo::rerun-if-changed={}", file.with_file_name(m.picture.as_ref().unwrap()).display());
        let repeat = picture.width.is_power_of_two() && picture.height.is_power_of_two();
        pixels::texture(code, &format!("{name}_{i}"), &picture, format, repeat, repeat);
        let list = list(triangles.iter().map(|t| (t, m.colour)), NORMALS | TEXTURE, scale);
        data(code, &format!("{name}_LIST_{i}"), &list);
        write!(parts, "::kit::sys::Part {{ list: {name}_LIST_{i}.0.as_ptr(), bytes: {}, texture: &{name}_{i}_TEXTURE, colour: 0xffffffff, kind: {} }},", list.len(), NORMALS | TEXTURE).unwrap();
    }
    writeln!(code, "pub static {name}_SHAPE: ::kit::model::Shape = ::kit::model::Shape {{ parts: &[{parts}], reach: {reach:?}, scale: {scale:?} }};\npub static {name}: ::kit::model::Model = ::kit::model::Model::new(&{name}_SHAPE);").unwrap();
    Ok(())
}
fn face(t: &[Corner; 3]) -> [f32; 3] {
    let side = |b: usize| -> [f32; 3] { std::array::from_fn(|i| t[b].0[i] - t[0].0[i]) };
    let (a, b) = (side(1), side(2));
    let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let l = n.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
    n.map(|x| x / l)
}
fn packed(c: [f32; 4]) -> u32 {
    u32::from_be_bytes(c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8))
}

/// The chip counts clockwise as the front, and OBJ files the other way round, so the last two corners change places.
fn list<'a>(triangles: impl Iterator<Item = (&'a [Corner; 3], [f32; 4])>, kind: u8, scale: f32) -> Vec<u8> {
    let all: Vec<_> = triangles.collect();
    let mut out = Vec::new();
    for some in all.chunks(20_000) {
        out.push(0x91);
        out.extend((some.len() as u16 * 3).to_be_bytes());
        for (t, colour) in some {
            for (at, normal, uv) in [t[0], t[2], t[1]] {
                for x in at {
                    out.extend(((x / scale * 16384.0).round().clamp(-32768.0, 32767.0) as i16).to_be_bytes());
                }
                for x in normal {
                    out.push((x * 64.0).round() as i8 as u8);
                }
                if kind & COLOURS != 0 {
                    out.extend(packed(*colour).to_be_bytes());
                }
                if kind & TEXTURE != 0 {
                    out.extend(((uv[0] * 1024.0) as i16).to_be_bytes());
                    out.extend((((1.0 - uv[1]) * 1024.0) as i16).to_be_bytes());
                }
            }
        }
    }
    while out.len() % 32 != 0 {
        out.push(0);
    }
    out
}

fn read_materials(file: &Path, to: &mut HashMap<String, Material>) -> Result<()> {
    println!("cargo::rerun-if-changed={}", file.display());
    let words = fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut name = String::new();
    for line in words.lines() {
        let (what, rest) = line.trim().split_once(char::is_whitespace).unwrap_or((line.trim(), ""));
        let rest = rest.trim();
        match what {
            "newmtl" => {
                name = rest.to_string();
                to.insert(name.clone(), Material { colour: [1.0; 4], picture: None });
            }
            "Kd" => {
                let n: Vec<f32> = rest.split_whitespace().filter_map(|p| p.parse().ok()).collect();
                if let (Some(m), [r, g, b]) = (to.get_mut(&name), n.as_slice()) {
                    m.colour = [*r, *g, *b, m.colour[3]];
                }
            }
            "d" => {
                if let (Some(m), Ok(d)) = (to.get_mut(&name), rest.parse()) {
                    m.colour[3] = d;
                }
            }
            "map_Kd" => {
                if let Some(m) = to.get_mut(&name) {
                    m.picture = Some(rest.to_string());
                }
            }
            _ => {}
        }
    }
    Ok(())
}
