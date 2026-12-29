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
