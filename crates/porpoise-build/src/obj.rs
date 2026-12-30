//! Reads OBJ files, which most 3D programs can export, and the MTL files with their colors.
use crate::Result;
use std::{collections::HashMap, fs, path::Path};

#[derive(Clone)]
pub struct Material {
    pub color: [f32; 4],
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
    let mut groups = vec![Group::new(Material { color: [0.8, 0.8, 0.8, 1.0], picture: None })];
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
    /// Splits a face with any number of corners into triangles that all start at the first corner.
    fn face(&self, words: &str) -> std::result::Result<Vec<Triangle>, String> {
        let corners = words.split_whitespace().map(|word| self.corner(word)).collect::<Option<Vec<Corner>>>();
        let corners = corners.ok_or("a corner that does not exist")?;
        let fan = corners.windows(2).skip(1).map(|two| [corners[0], two[0], two[1]]);
        Ok(fan.map(with_normals).collect())
    }

    /// Reads three numbers with slashes: the position, the position on the texture, and the normal. The last two can be missing.
    fn corner(&self, word: &str) -> Option<Corner> {
        let mut parts = word.split('/');
        let at = *pick(&self.places, parts.next())?;
        let uv = pick(&self.uvs, parts.next()).copied().unwrap_or_default();
        let normal = pick(&self.normals, parts.next()).copied().unwrap_or_default();
        Some(Corner { at, normal, uv })
    }
}

/// Returns an entry by its number. OBJ counts from 1, or backwards from the end with negative numbers.
fn pick<'a, T>(list: &'a [T], number: Option<&str>) -> Option<&'a T> {
    let number: isize = number?.parse().ok()?;
    let index = if number < 0 { list.len().checked_add_signed(number)? } else { (number as usize).checked_sub(1)? };
    list.get(index)
}

/// Adds normals if the file has none. The triangle is then flat.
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

/// Reads the first `N` numbers of a line.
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
            to.insert(name.clone(), Material { color: [1.0; 4], picture: None });
        }
        let Some(material) = to.get_mut(&name) else { continue };
        match what {
            "Kd" => material.color[..3].copy_from_slice(&numbers::<3>(rest)?),
            "d" => [material.color[3]] = numbers(rest)?,
            "map_Kd" => material.picture = Some(rest.to_string()),
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> Lists {
        Lists {
            places: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            normals: vec![[1.0, 0.0, 0.0]],
            uvs: vec![[0.0, 0.0], [0.5, 1.0]],
        }
    }
    fn places(face: &str) -> Vec<[[f32; 3]; 3]> {
        square().face(face).unwrap().iter().map(|triangle| triangle.map(|corner| corner.at)).collect()
    }
    /// Reads a model from files with this content. Each test needs a folder of its own.
    fn read_words(test: &str, model: &str, materials: &str) -> Result<Vec<Group>> {
        let folder = std::env::temp_dir().join(format!("porpoise-obj-{}-{test}", std::process::id()));
        fs::create_dir_all(&folder)?;
        fs::write(folder.join("ship.obj"), model)?;
        fs::write(folder.join("ship.mtl"), materials)?;
        let read = read(&folder.join("ship.obj"));
        fs::remove_dir_all(folder)?;
        read
    }

    #[test]
    fn counts_corners_from_1_and_backwards_from_the_end() {
        let [a, b, c, d] = square().places[..] else { panic!("a square") };
        assert_eq!(places("1 2 3"), [[a, b, c]]);
        assert_eq!(places("-4 -3 -1"), [[a, b, d]]);
    }

    #[test]
    fn makes_triangles_of_a_face_with_more_corners() {
        let [a, b, c, d] = square().places[..] else { panic!("a square") };
        assert_eq!(places("1 2 3 4"), [[a, b, c], [a, c, d]]);
    }

    #[test]
    fn refuses_a_corner_that_does_not_exist() {
        for face in ["0 1 2", "1 2 5", "1 2 -5", "1 2 x"] {
            assert_eq!(square().face(face).err().as_deref(), Some("a corner that does not exist"), "{face}");
        }
    }

    #[test]
    fn reads_the_spot_on_the_picture_and_the_normal_after_slashes() {
        let triangle = square().face("1/2/1 2//1 3/1/1").unwrap()[0];
        assert_eq!(triangle.map(|corner| corner.uv), [[0.5, 1.0], [0.0, 0.0], [0.0, 0.0]]);
        assert_eq!(triangle.map(|corner| corner.normal), [[1.0, 0.0, 0.0]; 3]);
    }

    #[test]
    fn makes_the_normal_of_a_flat_face_itself() {
        assert_eq!(square().face("1 2 3").unwrap()[0].map(|corner| corner.normal), [[0.0, 0.0, 1.0]; 3]);
        assert_eq!(square().face("3 2 1").unwrap()[0].map(|corner| corner.normal), [[0.0, 0.0, -1.0]; 3]);
    }

    #[test]
    fn gives_each_group_its_material() {
        let model = "mtllib ship.mtl\nv 0 0 0\nv 1 0 0\nv 0 1 0\nusemtl red\nf 1 2 3\nusemtl glass\nf 1 2 3\nf 3 2 1\n";
        let materials = "newmtl red\nKd 1 0 0\nnewmtl glass\nKd 0 0.5 1\nd 0.25\nmap_Kd glass.png\n";
        let groups = read_words("materials", model, materials).unwrap();
        let found: Vec<_> = groups.iter().map(|group| (group.material.color, group.triangles.len())).collect();
        assert_eq!(found, [([1.0, 0.0, 0.0, 1.0], 1), ([0.0, 0.5, 1.0, 0.25], 2)]);
        assert_eq!(groups[1].material.picture.as_deref(), Some("glass.png"));
    }

    #[test]
    fn names_the_line_with_a_mistake() {
        let problem = |model: &str| read_words("mistakes", model, "").err().expect("a mistake").to_string();
        assert!(
            problem("v 0 0 0\nv 1 zero 0").ends_with("ship.obj line 2: 3 numbers are needed here, not \"1 zero 0\"")
        );
        assert!(problem("v 0 0 0\n\nf 1 2 3").ends_with("ship.obj line 3: a corner that does not exist"));
        assert!(problem("usemtl gold").ends_with("ship.obj line 1: gold is not in the .mtl file"));
    }
}
