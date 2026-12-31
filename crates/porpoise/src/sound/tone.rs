//! How a sound is heard: how loud, from where, how high and how clear.
use crate::{
    camera::Camera,
    math::{FloatExt, Number, Vec3, atan2, cos, sin},
};

/// How a sound is heard. Start from the default, or from a place in the world with [`Tone::from_place`].
///
/// # Examples
/// ```ignore
/// use porpoise::sound::{Tone, play_as};
///
/// play_as(COIN, Tone { left: 0.3, right: 0.8, echo: 0.4, ..Tone::default() });
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    /// The volume of the left speaker, from 0.0 to 2.0.
    pub left: f32,
    /// The volume of the right speaker, from 0.0 to 2.0.
    pub right: f32,
    /// How far behind the player it is, from 0.0 (between the speakers in front) to 1.0 (right behind). Only [`Speakers::Surround`] plays it from there. A sound with two channels always comes from the front.
    pub behind: f32,
    /// A factor above 0: 2.0 is one octave higher.
    pub pitch: f32,
    /// The frequency in Hz above which the sound gets quieter, or 0.0 to leave it as it is.
    pub low_pass: f32,
    /// How loud it goes into the echo, from 0.0 to 2.0.
    pub echo: f32,
    /// The seconds until it starts. A sound that already plays ignores it.
    pub wait: f32,
}

impl Default for Tone {
    fn default() -> Tone {
        Tone { left: 1.0, right: 1.0, behind: 0.0, pitch: 1.0, low_pass: 0.0, echo: 0.0, wait: 0.0 }
    }
}

impl Tone {
    /// Returns how the camera hears a sound at a place in the world.
    ///
    /// The sound is quieter with distance, louder on its side, and duller far away and behind you. `near` is the distance at which it has half its volume. At 14 times that distance it is silent.
    ///
    /// # Examples
    /// ```ignore
    /// use porpoise::sound::{Tone, play_as};
    ///
    /// let camera = Camera::new(vec3(0, 2, 6), vec3(0, 2, 0));
    /// play_as(COIN, Tone::from_place(&camera, vec3(3, 0, 0), 10));
    /// ```
    pub fn from_place(camera: &Camera, place: Vec3, near: impl Number) -> Tone {
        let (there, ahead) = (place - camera.eye, (camera.at - camera.eye).direction());
        let right = ahead.cross(camera.up).direction();
        Tone::from_direction(Vec3 { x: there.dot(right), y: there.dot(right.cross(ahead)), z: there.dot(ahead) }, near)
    }
    /// Returns how a sound at a place is heard, as seen by the player.
    ///
    /// In `there`, `x` goes to the right, `y` up and `z` ahead. Use it when your game does not draw with a [`Camera`]. The rest is as in [`Tone::from_place`].
    pub fn from_direction(there: Vec3, near: impl Number) -> Tone {
        let near = near.float().max(0.001);
        let far = there.length();
        // A sound that is very near is all around, so that it does not jump from one side to the other when it passes.
        let wide = (far / (near * 0.3)).clamp(0.0, 1.0);
        let side = there.x / far.max(0.001) * wide;
        let turn = atan2(there.x.abs(), there.z).to_degrees();
        let back = ((turn - 90.0) / 90.0).clamp(0.0, 1.0) * wide;
        let gain = 1.0 / (1.0 + (far / near) * (far / near)) * ((14.0 - far / near) / 7.0).clamp(0.0, 1.0);
        let share = |side: f32| gain * (1.0 + 0.92 * side).sqrt();
        let clear = (1.0 - 0.6 * back) * (1.0 - 0.6 * (far / (near * 9.0)).clamp(0.0, 1.0));
        Tone {
            left: share(-side),
            right: share(side),
            behind: ((turn - FRONT) / (180.0 - FRONT)).clamp(0.0, 1.0) * wide,
            low_pass: if clear > 0.99 { 0.0 } else { 18_000.0 * clear },
            ..Tone::default()
        }
    }
}

/// The speakers that the player has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Speakers {
    /// One speaker, or a player who hears with one ear. Both sides play the same.
    Mono = 0,
    /// Two speakers or headphones.
    #[default]
    Stereo = 1,
    /// A receiver with Dolby Pro Logic II and speakers behind the player. Without such a receiver, sounds from behind seem to have no clear place.
    Surround = 2,
}

impl Speakers {
    /// The names for a row of a menu, in the order of the numbers.
    pub const NAMES: [&str; 3] = ["Mono", "Stereo", "Surround"];
}

impl From<usize> for Speakers {
    /// Returns the speakers with this number, as in `speakers() as usize`. A number that does not exist is `Stereo`.
    fn from(number: usize) -> Speakers {
        [Speakers::Mono, Speakers::Stereo, Speakers::Surround].get(number).copied().unwrap_or_default()
    }
}

const FRONT: f32 = 30.0; // degrees from straight ahead to a speaker in front
const REAR: f32 = 110.0; // and to one behind
/// A receiver finds the place from how loud the two sides are, and from whether their waves go the same way. On a circle where 0 is only left and 90 only right, a rear speaker is this many degrees beyond its side, and right behind is 45.
const REAR_TURN: f32 = 29.3;
const BACK_TURN: f32 = 45.0;

/// Returns the volume of both sides. In surround, one of them is below 0 for a sound from behind, which turns its wave over.
pub(super) fn sides(tone: Tone, speakers: Speakers, is_stereo: bool) -> (f32, f32) {
    let behind = tone.behind.clamp(0.0, 1.0);
    if speakers != Speakers::Surround || is_stereo || behind == 0.0 {
        return (tone.left, tone.right);
    }
    let from_ahead = FRONT + behind * (180.0 - FRONT);
    let beyond = if from_ahead < REAR {
        (from_ahead - FRONT) / (REAR - FRONT) * REAR_TURN
    } else {
        REAR_TURN + (from_ahead - REAR) / (180.0 - REAR) * (BACK_TURN - REAR_TURN)
    };
    let (is_right, loud) = (tone.right > tone.left, (tone.left * tone.left + tone.right * tone.right).sqrt());
    let front = atan2(tone.left.min(tone.right), tone.left.max(tone.right)).to_degrees(); // from its own side to the middle
    let turn = front.lerp(-beyond, (behind * 4.0).min(1.0)).to_radians();
    let (own, other) = (loud * cos(turn), loud * sin(turn));
    if is_right { (other, own) } else { (own, other) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{math::vec3, testing::*};

    /// How loud a receiver plays front left, front right, center, rear left and rear right: Pro Logic II without its steering.
    fn receiver((left, right): (f32, f32)) -> [f32; 5] {
        const HALF: f32 = core::f32::consts::FRAC_1_SQRT_2;
        let (more, less) = (0.8718, 0.4899);
        [left, right, (left + right) * HALF, left * more - right * less, right * more - left * less].map(f32::abs)
    }
    fn loudest(speakers: [f32; 5]) -> usize {
        (0..5).max_by(|a, b| speakers[*a].total_cmp(&speakers[*b])).unwrap()
    }
    fn heard(turn: f32) -> Tone {
        let turn = turn.to_radians();
        Tone::from_direction(Vec3 { x: turn.sin() * 10.0, y: 0.0, z: turn.cos() * 10.0 }, 10)
    }

    it!("sends a sound to the speaker that is nearest to its place", {
        for (turn, speaker) in [(-110.0, 3), (110.0, 4), (-140.0, 3), (140.0, 4), (0.0, 2)] {
            let speakers = receiver(sides(heard(turn), Speakers::Surround, false));
            expect((turn, loudest(speakers))).to_be((turn, speaker));
        }
        // Right behind, both rear speakers play the same, and the one in the middle in front is silent.
        let [_, _, center, left, right] = receiver(sides(heard(180.0), Speakers::Surround, false));
        expect(center < 0.01 && (left - right).abs() < 0.01 && left > 0.5).to_be(true);
    });

    it!("moves around the player without a jump in the volume", {
        for turn in -178..178 {
            let (one, other) = (heard(turn as f32), heard(turn as f32 + 1.0));
            let (a, b) = (sides(one, Speakers::Surround, false), sides(other, Speakers::Surround, false));
            expect((turn, (a.0 - b.0).abs() < 0.06 && (a.1 - b.1).abs() < 0.06)).to_be((turn, true));
            expect((turn, (a.0.hypot(a.1) - one.left.hypot(one.right)).abs() < 0.001)).to_be((turn, true));
        }
    });

    it!("plays only from the front in stereo, and with two channels", {
        let tone = heard(150.0);
        expect(sides(tone, Speakers::Stereo, false)).to_be((tone.left, tone.right));
        expect(sides(tone, Speakers::Surround, true)).to_be((tone.left, tone.right));
    });

    it!("hears a place from the camera", {
        let camera = Camera::new(vec3(0, 2, 0), vec3(0, 2, 10)); // looks along z, so its right is -x
        let right = Tone::from_place(&camera, vec3(-10, 2, 0), 10);
        expect(right.right > right.left * 3.0).to_be(true);
        let near = Tone::from_place(&camera, vec3(0, 2, 1), 10);
        let far = Tone::from_place(&camera, vec3(0, 2, 10), 10);
        expect((near.left > 0.9, (far.left - 0.5).abs() < 0.001, far.behind)).to_be((true, true, 0.0));
        expect(Tone::from_place(&camera, vec3(0, 2, 141), 10).left).to_be(0.0);
        let back = Tone::from_place(&camera, vec3(0, 2, -10), 10);
        expect((back.behind > 0.99, back.low_pass < 8000.0 && back.low_pass > 0.0)).to_be((true, true));
        expect(Tone::from_place(&camera, camera.eye, 10).left.is_finite()).to_be(true);
    });
}
