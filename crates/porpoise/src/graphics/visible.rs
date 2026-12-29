//! Decides which pieces of a model are worth sending to the graphics chip: not those that face away, and not those beside the picture.
use crate::{
    math::*,
    state::state,
    sys::{Part, Piece, Run},
};

const AT_ONCE: usize = 16;

/// What sees a model, in the model's own units.
pub struct Eye {
    at: Vec3,
    sides: [Vec3; 4],
    /// Stretched models are drawn whole: the angles of their faces are not what the numbers say.
    knows: bool,
}

impl Eye {
    /// `turned` goes from the model to the camera without its scale, and `sides` are those of the picture.
    pub fn new(rotated: &Matrix, scale: Vec3, sides: &[Vec3; 4]) -> Eye {
        Eye {
            at: rotated.inverse_transform_point(vec3(0, 0, 0)) / scale.x,
            sides: sides.map(|side| rotated.inverse_rotate(side)),
            knows: scale.x > 0.0 && scale.x == scale.y && scale.x == scale.z,
        }
    }

    fn sees(&self, piece: &Piece) -> bool {
        let to = place_of(piece.middle) - self.at;
        if self.sides.iter().any(|side| to.dot(*side) > piece.radius) {
            return false;
        }
        // The eye is behind the deepest corner. Faces that lean away from the axis need it to be further behind.
        let behind = piece.near - place_of(piece.axis).dot(self.at) - piece.lean * piece.radius;
        let hidden = behind >= 0.0 && behind * behind >= piece.lean * piece.lean * to.dot(to);
        !hidden
    }
}

fn place_of([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3 { x, y, z }
}

/// Gives what can be seen of a part, some runs at a time. Neighbours are joined, so the chip is asked less often.
pub fn each_run(part: &Part, eye: &Eye, mut draw: impl FnMut(&[Run])) {
    let counts = &mut state().counts;
    if part.pieces.len() < 2 || !eye.knows {
        part.pieces.iter().for_each(|piece| counts.add(piece));
        return draw(&[Run { list: part.list, bytes: part.bytes }]);
    }
    let mut runs = [Run { list: core::ptr::null(), bytes: 0 }; AT_ONCE];
    let mut used = 0;
    let mut end = u32::MAX; // where the last run ends in the list
    for piece in part.pieces.iter().filter(|piece| eye.sees(piece)) {
        counts.add(piece);
        if piece.start == end {
            runs[used - 1].bytes += piece.bytes;
        } else {
            if used == AT_ONCE {
                draw(&runs);
                used = 0;
            }
            runs[used] = Run { list: unsafe { part.list.add(piece.start as usize) }, bytes: piece.bytes };
            used += 1;
        }
        end = piece.start + piece.bytes;
    }
    if used > 0 {
        draw(&runs[..used]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use porpoise_build::pieces::{self, Corner, Face, Normal};

    const AROUND: usize = 32;
    const EVERYTHING: [Vec3; 4] = [Vec3 { x: 0.0, y: 0.0, z: 0.0 }; 4]; // sides that nothing is beside

    /// A ring, clockwise from outside. It faces every way, and also has faces that look at each other across the hole.
    fn ring() -> (Vec<Face>, Vec<[f32; 3]>) {
        let turn = 360.0 / AROUND as f32;
        let place = |i: usize| {
            let (long, short) = ((i / AROUND) as f32 * turn, (i % AROUND) as f32 * turn);
            let out = 2.0 + 0.8 * short.cos_degrees();
            [out * long.cos_degrees(), 0.8 * short.sin_degrees(), out * long.sin_degrees()]
        };
        let corner = |long: usize, short: usize| Corner {
            place: (long % AROUND * AROUND + short % AROUND) as u16,
            normal: Normal::Way([0; 3]),
            color: 0,
            uv: [0; 2],
        };
        let square = |i: usize| {
            let (long, short) = (i / AROUND, i % AROUND);
            let (a, b) = (corner(long, short), corner(long + 1, short + 1));
            [[a, corner(long + 1, short), b], [a, b, corner(long, short + 1)]]
        };
        let squares = AROUND * AROUND;
        ((0..squares).flat_map(square).collect(), (0..squares).map(place).collect())
    }
    fn on_the_console(piece: &pieces::Piece) -> Piece {
        let pieces::Piece { axis, near, lean, middle, radius, .. } = *piece;
        Piece { start: 0, bytes: 0, corners: 0, triangles: 0, axis, near, lean, middle, radius }
    }
    /// Whether an eye at this place is in front of any of its faces.
    fn shows(piece: &pieces::Piece, places: &[[f32; 3]], eye: Vec3) -> bool {
        let faces = piece.strips.iter().flat_map(|strip| strip.windows(3).enumerate());
        faces.into_iter().any(|(i, corners)| {
            let [a, b, c] = [0, 1, 2].map(|i| place_of(places[corners[i].place as usize]));
            let front = (c - a).cross(b - a).direction() * if i % 2 == 0 { 1.0 } else { -1.0 };
            front.dot(eye - a) > 0.0001
        })
    }
    fn places_around() -> Vec<Vec3> {
        let way = |i: i32| {
            let (up, around) = ((i * 37 % 180 - 90) as f32, (i * 101 % 360) as f32);
            vec3(up.cos_degrees() * around.cos_degrees(), up.sin_degrees(), up.cos_degrees() * around.sin_degrees())
        };
        (0..60).flat_map(|i| [0.5, 3.0, 4.0, 9.0, 60.0].map(|far| way(i) * far)).collect()
    }

    it!("never leaves out a piece that shows, and leaves out most of the others", {
        let (faces, places) = ring();
        let pieces = pieces::cut(&faces, &places);
        let (mut hidden, mut left_out) = (0, 0);
        for at in places_around() {
            let eye = Eye { at, sides: EVERYTHING, knows: true };
            for piece in &pieces {
                let is_sent = eye.sees(&on_the_console(piece));
                if shows(piece, &places, at) {
                    assert!(is_sent, "left out a piece that shows from {at:?}");
                } else {
                    hidden += 1;
                    left_out += !is_sent as i32;
                }
            }
        }
        expect(left_out * 100 / hidden).to_be_greater_than(60);
    });
}
