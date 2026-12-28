//! Cuts a model into pieces that face about the same way and lie together, so that the console can leave out what nobody can see. Inside a piece, neighbours are joined into strips, which need one new corner for each triangle and not three.
use std::collections::{BTreeSet, HashMap};

/// A corner as the chip reads it: which place, the direction it faces, which colour, and the spot on the picture.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Corner {
    pub place: u16,
    pub normal: Normal,
    pub colour: u8,
    pub uv: [i16; 2],
}
/// The way a corner faces: itself, 64 long, or its number in the table of a shape that bends.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Normal {
    Way([i8; 3]),
    Number(u16),
}

pub type Face = [Corner; 3];

/// Faces that are drawn or left out together, and what the console needs to know to decide that.
pub struct Piece {
    pub strips: Vec<Vec<Corner>>,
    pub axis: [f32; 3],
    /// The corner that lies least far along the axis.
    pub near: f32,
    /// How far faces lean away from the axis, as a sine. More than 1: some face the other way, so it counts for nothing.
    pub lean: f32,
    pub middle: [f32; 3],
    pub radius: f32,
}

const WORTH_CUTTING: usize = 160; // faces; checking costs time too
const IN_A_PIECE: f32 = 60.0; // about how many faces there should be
const TOO_FEW: usize = 12;

/// `places` are the places by number, in the model's own units.
pub fn cut(faces: &[Face], places: &[[f32; 3]]) -> Vec<Piece> {
    let faces: Vec<Face> = faces.iter().filter(|face| has_area(face, places)).copied().collect();
    if faces.is_empty() {
        return Vec::new();
    }
    if faces.len() < WORTH_CUTTING {
        return vec![piece(&faces, places)];
    }
    let (flat, bent) = by_flatness(&faces, places);
    let cell = cell_size(&faces, places);
    let mut groups = by_key(bent, |face| {
        (main_direction(direction(face, places)), middle_of(face, places).map(|v| (v / cell).floor() as i32))
    });
    groups.sort_by_key(|(key, _)| *key);
    let bent = join_small(groups.into_iter().map(|((way, _), faces)| (way, faces)));
    flat.iter().chain(&bent).map(|faces| piece(faces, places)).collect()
}

/// A shape that bends stays in one piece, because nobody knows which way its faces will turn.
pub fn whole(faces: &[Face], places: &[[f32; 3]]) -> Piece {
    piece(faces, places)
}

/// Many faces of a machine or a building face exactly one way. Together they are the easiest to leave out: the eye only has to be behind them. The second list has all other faces.
fn by_flatness(faces: &[Face], places: &[[f32; 3]]) -> (Vec<Vec<Face>>, Vec<Face>) {
    let mut groups = by_key(faces.to_vec(), |face| direction(face, places).map(|v| (v * 200.0).round() as i32));
    groups.sort_by_key(|(way, _)| *way);
    let (mut flat, mut bent) = (Vec::new(), Vec::new());
    for (_, group) in groups {
        if group.len() < TOO_FEW {
            bent.extend(group);
            continue;
        }
        let cell = 2.0 * cell_size(&group, places);
        let mut squares = by_key(group, |face| middle_of(face, places).map(|v| (v / cell).floor() as i32));
        squares.sort_by_key(|(square, _)| *square);
        flat.extend(join_small(squares.into_iter().map(|(_, faces)| (0, faces))));
    }
    (flat, bent)
}

fn by_key<K: Eq + std::hash::Hash>(faces: Vec<Face>, key: impl Fn(&Face) -> K) -> Vec<(K, Vec<Face>)> {
    let mut groups: HashMap<K, Vec<Face>> = HashMap::new();
    for face in faces {
        groups.entry(key(&face)).or_default().push(face);
    }
    groups.into_iter().collect()
}

/// Small groups go together with others that face the same way. Each comes with the number of its way.
fn join_small(groups: impl Iterator<Item = (usize, Vec<Face>)>) -> Vec<Vec<Face>> {
    let mut out: Vec<Vec<Face>> = Vec::new();
    let mut leftover: HashMap<usize, Vec<Face>> = HashMap::new();
    for (way, faces) in groups {
        if faces.len() >= TOO_FEW {
            out.push(faces);
        } else {
            leftover.entry(way).or_default().extend(faces);
        }
    }
    let mut leftover: Vec<_> = leftover.into_iter().collect();
    leftover.sort_by_key(|(way, _)| *way);
    out.extend(leftover.into_iter().map(|(_, faces)| faces));
    out
}

/// A cube of this size holds about the right number of faces that face one way, for a surface that bends around a box.
fn cell_size(faces: &[Face], places: &[[f32; 3]]) -> f32 {
    let (low, high) = bounds(faces, places);
    let largest = (0..3).map(|i| high[i] - low[i]).fold(1e-6, f32::max);
    let pieces = faces.len() as f32 / IN_A_PIECE;
    largest / (pieces / 6.0).sqrt().max(1.0)
}

fn piece(faces: &[Face], places: &[[f32; 3]]) -> Piece {
    let directions: Vec<_> = faces.iter().map(|face| direction(face, places)).collect();
    let sum = directions.iter().fold([0.0; 3], |sum, way| add(sum, *way));
    let axis = one_long(sum);
    let least = directions.iter().map(|way| dot(*way, axis)).fold(1.0, f32::min) - 0.001;
    let lean = if least > 0.0 { (1.0 - least * least).sqrt() } else { 2.0 };
    let corners = || faces.iter().flatten().map(|corner| places[corner.place as usize]);
    let (low, high) = bounds(faces, places);
    let middle: [f32; 3] = std::array::from_fn(|i| (low[i] + high[i]) / 2.0);
    let far = |place: [f32; 3]| length(sub(place, middle));
    Piece {
        strips: strips(faces),
        axis,
        near: corners().map(|place| dot(place, axis)).fold(f32::MAX, f32::min),
        lean,
        middle,
        radius: corners().map(far).fold(0.0, f32::max),
    }
}

/// Starts where the fewest neighbours are left, so that no face stays behind alone. From there it follows neighbours for as long as it can, from each of the three sides, and keeps the longest.
fn strips(faces: &[Face]) -> Vec<Vec<Corner>> {
    let mut by_edge: HashMap<(Corner, Corner), Vec<usize>> = HashMap::new();
    for (number, face) in faces.iter().enumerate() {
        for side in 0..3 {
            by_edge.entry((face[side], face[(side + 1) % 3])).or_default().push(number);
        }
    }
    let by_edge = &by_edge;
    let mut used = vec![false; faces.len()];
    let neighbours = |number: usize| {
        let face = faces[number];
        (0..3).filter_map(move |side| by_edge.get(&(face[(side + 1) % 3], face[side]))).flatten().copied()
    };
    let mut waiting: BTreeSet<(usize, usize)> = (0..faces.len()).map(|n| (neighbours(n).count(), n)).collect();
    let mut left: Vec<usize> = (0..faces.len()).map(|n| neighbours(n).count()).collect();
    let mut out = Vec::new();
    while let Some(&(_, number)) = waiting.first() {
        let longest = (0..3)
            .map(|side| follow(number, side, faces, by_edge, &used))
            .max_by_key(|(strip, _)| strip.len())
            .expect("a face has three sides");
        for face in longest.1 {
            used[face] = true;
            waiting.remove(&(left[face], face));
            for other in neighbours(face).filter(|other| !used[*other]) {
                waiting.remove(&(left[other], other));
                left[other] = left[other].saturating_sub(1);
                waiting.insert((left[other], other));
            }
        }
        out.push(longest.0);
    }
    out
}

fn follow(
    start: usize, side: usize, faces: &[Face], by_edge: &HashMap<(Corner, Corner), Vec<usize>>, used: &[bool],
) -> (Vec<Corner>, Vec<usize>) {
    let face = faces[start];
    let mut strip = vec![face[side], face[(side + 1) % 3], face[(side + 2) % 3]];
    let mut taken = vec![start];
    loop {
        // Every second face of a strip turns the other way round, and the chip knows that.
        let (last, before) = (strip[strip.len() - 1], strip[strip.len() - 2]);
        let edge = if taken.len() % 2 == 1 { (last, before) } else { (before, last) };
        let free = |face: &&usize| !used[**face] && !taken.contains(*face);
        let Some(&next) = by_edge.get(&edge).and_then(|all| all.iter().find(free)) else { break };
        let new = (0..3).find(|&i| (faces[next][i], faces[next][(i + 1) % 3]) == edge).expect("it has this edge");
        strip.push(faces[next][(new + 2) % 3]);
        taken.push(next);
    }
    (strip, taken)
}

fn bounds(faces: &[Face], places: &[[f32; 3]]) -> ([f32; 3], [f32; 3]) {
    let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
    for corner in faces.iter().flatten() {
        for i in 0..3 {
            low[i] = low[i].min(places[corner.place as usize][i]);
            high[i] = high[i].max(places[corner.place as usize][i]);
        }
    }
    (low, high)
}

/// The nearest of 26: towards the sides, the edges and the corners of a cube.
fn main_direction(way: [f32; 3]) -> usize {
    let all = (0..27).filter(|i| *i != 13).map(|i| (i, one_long([i % 3, i / 3 % 3, i / 9].map(|v| v as f32 - 1.0))));
    let best = all.max_by(|a, b| dot(a.1, way).total_cmp(&dot(b.1, way)));
    best.expect("there are 26").0
}

fn direction(face: &Face, places: &[[f32; 3]]) -> [f32; 3] {
    one_long(across(face, places))
}
/// Faces are clockwise here, so this points out of the front.
fn across(face: &Face, places: &[[f32; 3]]) -> [f32; 3] {
    let [a, b, c] = face.map(|corner| places[corner.place as usize]);
    let (p, q) = (sub(c, a), sub(b, a));
    [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]]
}
fn has_area(face: &Face, places: &[[f32; 3]]) -> bool {
    length(across(face, places)) > 1e-12
}
fn middle_of(face: &Face, places: &[[f32; 3]]) -> [f32; 3] {
    let sum = face.iter().fold([0.0; 3], |sum, corner| add(sum, places[corner.place as usize]));
    sum.map(|v| v / 3.0)
}
fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}
fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|i| a[i] * b[i]).sum()
}
fn length(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}
fn one_long(a: [f32; 3]) -> [f32; 3] {
    let long = length(a).max(1e-20);
    a.map(|v| v / long)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{PI, TAU};

    /// A ball of many faces, clockwise from outside.
    fn ball(rings: usize) -> (Vec<Face>, Vec<[f32; 3]>) {
        let mut places = Vec::new();
        let around = rings * 2;
        for ring in 0..=rings {
            for step in 0..around {
                let (a, b) = (ring as f32 / rings as f32 * PI, step as f32 / around as f32 * TAU);
                places.push([a.sin() * b.cos(), a.cos(), a.sin() * b.sin()]);
            }
        }
        let corner = |ring: usize, step: usize| Corner {
            place: (ring * around + step % around) as u16,
            normal: Normal::Way([0; 3]),
            colour: 0,
            uv: [0; 2],
        };
        let mut faces = Vec::new();
        for ring in 0..rings {
            for step in 0..around {
                let four =
                    [corner(ring, step), corner(ring, step + 1), corner(ring + 1, step + 1), corner(ring + 1, step)];
                faces.push([four[0], four[2], four[1]]);
                faces.push([four[0], four[3], four[2]]);
            }
        }
        for face in &mut faces {
            let out = middle_of(face, &places);
            if dot(across(face, &places), out) < 0.0 {
                face.swap(1, 2);
            }
        }
        (faces, places)
    }

    /// The faces of a strip, each the right way round.
    fn unpack(strip: &[Corner]) -> Vec<Face> {
        let turn = |(i, three): (usize, &[Corner])| {
            if i % 2 == 0 { [three[0], three[1], three[2]] } else { [three[1], three[0], three[2]] }
        };
        strip.windows(3).enumerate().map(turn).collect()
    }
    fn sorted(face: Face) -> [u16; 3] {
        let mut all = face.map(|corner| corner.place);
        while all[0] != *all.iter().min().unwrap() {
            all.rotate_left(1);
        }
        all
    }

    #[test]
    fn keeps_every_face_and_its_front() {
        let (faces, places) = ball(16);
        let pieces = cut(&faces, &places);
        let mut before: Vec<_> = faces.iter().filter(|f| has_area(f, &places)).map(|f| sorted(*f)).collect();
        let mut after: Vec<_> = pieces.iter().flat_map(|p| &p.strips).flat_map(|s| unpack(s)).map(sorted).collect();
        before.sort();
        after.sort();
        assert_eq!(before, after);
    }

    #[test]
    fn needs_far_fewer_corners() {
        let (faces, places) = ball(24);
        let corners: usize = cut(&faces, &places).iter().flat_map(|p| &p.strips).map(|s| s.len()).sum();
        assert!(corners < faces.len() * 2, "{corners} corners for {} faces", faces.len());
    }

    #[test]
    fn never_leaves_out_a_face_that_shows() {
        let (faces, places) = ball(20);
        let pieces = cut(&faces, &places);
        let mut left_out = 0;
        for eye in [[3.0, 0.0, 0.0], [0.5, 1.2, -0.9], [0.0, -8.0, 0.1], [1.0, 1.0, 1.0]] {
            for piece in &pieces {
                let behind = piece.near - dot(piece.axis, eye) - piece.lean * piece.radius;
                let hidden = behind >= 0.0 && behind >= piece.lean * length(sub(piece.middle, eye));
                left_out += hidden as usize;
                for face in piece.strips.iter().flat_map(|strip| unpack(strip)) {
                    let to_eye = sub(eye, places[face[0].place as usize]);
                    assert!(!hidden || dot(direction(&face, &places), to_eye) <= 1e-4);
                }
            }
        }
        assert!(left_out > pieces.len(), "only {left_out} of {} pieces were left out", 4 * pieces.len());
    }
}
