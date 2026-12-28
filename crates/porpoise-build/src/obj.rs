//! Reads OBJ files, which most 3D programs can write, and the MTL files with their colours.
use crate::Result;
use std::{collections::HashMap, fs, path::Path};

#[derive(Clone)]
pub struct Material {
    pub colour: [f32; 4],
    pub picture: Option<String>,
}
#[derive(Clone, Copy)]
pub struct Corner {
    pub at: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}
pub type Triangle = [Corner; 3];

/// The triangles that share a material.
pub struct Group {
    pub material: Material,
    pub triangles: Vec<Triangle>,
}

#[derive(Default)]
struct Lists {
    places: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
}

pub fn read(file: &Path) -> Result<Vec<Group>> {
    let words = fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut lists = Lists::default();
    let mut materials = HashMap::new();
    let mut groups = vec![Group::new(Material { colour: [0.8, 0.8, 0.8, 1.0], picture: None })];
    for (number, line) in words.lines().enumerate() {
        let wrong = |e: String| format!("{} line {}: {e}", file.display(), number + 1);
        let (what, rest) = split(line);
        match what {
            "v" => lists.places.push(numbers(rest).map_err(wrong)?),
            "vn" => lists.normals.push(numbers(rest).map_err(wrong)?),
            "vt" => lists.uvs.push(numbers(rest).map_err(wrong)?),
            "f" => {
                let triangles = lists.face(rest).map_err(wrong)?;
                groups.last_mut().expect("there is always one").triangles.extend(triangles);
            }
            "mtllib" => read_materials(&file.with_file_name(rest), &mut materials)?,
            "usemtl" => {
                let material = materials.get(rest).cloned();
                groups.push(Group::new(material.ok_or_else(|| wrong(format!("{rest} is not in the .mtl file")))?));
            }
            _ => {}
        }
    }
    groups.retain(|group| !group.triangles.is_empty());
    Ok(groups)
}

impl Group {
    fn new(material: Material) -> Group {
        Group { material, triangles: Vec::new() }
    }
}

impl Lists {
    /// A face with any number of corners, as triangles that all start at the first corner.
    fn face(&self, words: &str) -> std::result::Result<Vec<Triangle>, String> {
        let corners = words.split_whitespace().map(|word| self.corner(word)).collect::<Option<Vec<Corner>>>();
        let corners = corners.ok_or("a corner that does not exist")?;
        let fan = corners.windows(2).skip(1).map(|two| [corners[0], two[0], two[1]]);
        Ok(fan.map(with_normals).collect())
    }

    /// Three numbers with slashes: which place, which spot on the picture, which normal. The last two may be missing.
    fn corner(&self, word: &str) -> Option<Corner> {
        let mut parts = word.split('/');
        let at = *pick(&self.places, parts.next())?;
        let uv = pick(&self.uvs, parts.next()).copied().unwrap_or_default();
        let normal = pick(&self.normals, parts.next()).copied().unwrap_or_default();
        Some(Corner { at, normal, uv })
    }
}

/// OBJ counts from 1, or backwards from the end with numbers below zero.
fn pick<'a, T>(list: &'a [T], number: Option<&str>) -> Option<&'a T> {
    let number: isize = number?.parse().ok()?;
    let index = if number < 0 { list.len().checked_add_signed(number)? } else { (number as usize).checked_sub(1)? };
    list.get(index)
}

/// Without normals in the file, the triangle is flat.
fn with_normals(mut triangle: Triangle) -> Triangle {
    if triangle[0].normal == [0.0; 3] {
        let [a, b, c] = triangle.map(|corner| corner.at);
        let side = |to: [f32; 3]| -> [f32; 3] { std::array::from_fn(|i| to[i] - a[i]) };
        let (p, q) = (side(b), side(c));
        let cross = [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]];
        let length = cross.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-9);
        triangle.iter_mut().for_each(|corner| corner.normal = cross.map(|v| v / length));
    }
    triangle
}

fn split(line: &str) -> (&str, &str) {
    let (what, rest) = line.trim().split_once(char::is_whitespace).unwrap_or((line.trim(), ""));
    (what, rest.trim())
}

/// The first `N` numbers of a line.
fn numbers<const N: usize>(words: &str) -> std::result::Result<[f32; N], String> {
    let all: Vec<f32> = words.split_whitespace().take(N).map_while(|word| word.parse().ok()).collect();
    all.try_into().map_err(|_| format!("{N} numbers are needed here, not \"{words}\""))
}

fn read_materials(file: &Path, to: &mut HashMap<String, Material>) -> Result<()> {
    println!("cargo::rerun-if-changed={}", file.display());
    let words = fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut name = String::new();
    for line in words.lines() {
        let (what, rest) = split(line);
        if what == "newmtl" {
            name = rest.to_string();
            to.insert(name.clone(), Material { colour: [1.0; 4], picture: None });
        }
        let Some(material) = to.get_mut(&name) else { continue };
        match what {
            "Kd" => material.colour[..3].copy_from_slice(&numbers::<3>(rest)?),
            "d" => [material.colour[3]] = numbers(rest)?,
            "map_Kd" => material.picture = Some(rest.to_string()),
            _ => {}
        }
    }
    Ok(())
}
