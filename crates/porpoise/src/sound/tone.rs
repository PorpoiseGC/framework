//! The settings of a sound, and the speakers that play it.
use crate::{
    camera::Camera,
    math::{FloatExt, Number, Vec3, atan2, cos, sin},
};

/// The settings of a sound: its volumes, its pitch and its effects.
///
/// Start from [`Tone::new`], or from a position in the world with [`Tone::from_place`]. Then chain the settings that you need, in any order.
///
/// # Examples
/// ```ignore
/// use porpoise::sound::{Tone, play_as};
///
/// play_as(COIN, Tone::new().volume(0.5).pitch(1.2).echo(0.4));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive] // so that a new setting breaks no game
pub struct Tone {
    /// The volume of the left speaker, before `volume` multiplies it.
    pub left: f32,
    /// The volume of the right speaker, before `volume` multiplies it.
    pub right: f32,
    /// The volume of the whole sound and its echo.
    pub volume: f32,
    /// How far behind the player the sound is, from 0.0 to 1.0.
    pub behind: f32,
    /// The factor for the playback speed.
    pub pitch: f32,
    /// The frequency in Hz above which the sound gets quieter, or 0.0 for no filter.
    pub low_pass: f32,
    /// The volume of the echo, before `volume` multiplies it.
    pub echo: f32,
    /// The delay in seconds before the sound starts.
    pub wait: f32,
    /// Whether the sound may replace louder ones that are not important.
    pub is_important: bool,
    /// How many copies of the sound may play at the same time.
    pub max_copies: u32,
}

impl Default for Tone {
    fn default() -> Tone {
        Tone::new()
    }
}

impl Tone {
    /// Returns a tone that plays the sound as it is in the file.
    ///
    /// The function is `const`, and so are the settings. So a tone can be a constant of your game.
    ///
    /// # Examples
    /// ```ignore
    /// use porpoise::sound::Tone;
    ///
    /// const FAR_AWAY: Tone = Tone::new().volume(0.3).low_pass(2000.0);
    /// ```
    pub const fn new() -> Tone {
        Tone {
            left: 1.0,
            right: 1.0,
            volume: 1.0,
            behind: 0.0,
            pitch: 1.0,
            low_pass: 0.0,
            echo: 0.0,
            wait: 0.0,
            is_important: false,
            max_copies: 4,
        }
    }
    /// Sets the volume of the whole sound and its echo, from 0.0 (silent) to 2.0. The default is 1.0, as loud as the file.
    ///
    /// The volumes from [`stereo_volume`](Tone::stereo_volume), [`echo`](Tone::echo) and [`from_place`](Tone::from_place) are multiplied by this one.
    pub const fn volume(mut self, volume: f32) -> Tone {
        self.volume = volume.clamp(0.0, 2.0);
        self
    }
    /// Sets the volume of the left and the right speaker, each from 0.0 to 2.0. The default is 1.0.
    pub const fn stereo_volume(mut self, left: f32, right: f32) -> Tone {
        (self.left, self.right) = (left.clamp(0.0, 2.0), right.clamp(0.0, 2.0));
        self
    }
    /// Sets how far behind the player the sound is, from 0.0 (in front, the default) to 1.0 (directly behind).
    ///
    /// The setting has an effect only with [`Speakers::Surround`], and only for a sound with one channel. [`from_place`](Tone::from_place) sets it for you.
    pub const fn behind(mut self, behind: f32) -> Tone {
        self.behind = behind.clamp(0.0, 1.0);
        self
    }
    /// Sets the factor for the playback speed, above 0.0. 2.0 is one octave higher, and takes half the time. The default is 1.0.
    pub const fn pitch(mut self, pitch: f32) -> Tone {
        self.pitch = pitch;
        self
    }
    /// Makes the sound dull: everything above this frequency in Hz gets quieter. The default is 0.0, which turns the filter off.
    pub const fn low_pass(mut self, hertz: f32) -> Tone {
        self.low_pass = hertz;
        self
    }
    /// Sets the volume of the echo, from 0.0 (none, the default) to 2.0. All sounds share one echo.
    pub const fn echo(mut self, volume: f32) -> Tone {
        self.echo = volume.clamp(0.0, 2.0);
        self
    }
    /// Delays the start of the sound by this many seconds. The setting has no effect on a sound that already plays.
    pub const fn wait(mut self, seconds: f32) -> Tone {
        self.wait = seconds;
        self
    }
    /// Lets the sound replace louder ones that are not important. Use it for speech, or for a warning that the player must hear.
    pub const fn important(mut self) -> Tone {
        self.is_important = true;
        self
    }
    /// Sets how many copies of the sound may play at the same time. The default is 4.
    ///
    /// One more replaces the quietest copy. If several copies are the quietest, it replaces the oldest of them. A [`LoopingSound`](super::LoopingSound) does not count.
    pub const fn max_copies(mut self, count: u32) -> Tone {
        self.max_copies = count;
        self
    }
    /// Returns the tone with every volume multiplied by `share` and by the volume of the whole sound.
    pub(super) fn at(self, share: f32) -> Tone {
        let share = share * self.volume;
        Tone { left: self.left * share, right: self.right * share, echo: self.echo * share, volume: 1.0, ..self }
    }

    /// Returns the tone of a sound at a position in the world, as the camera hears it.
    ///
    /// The farther away the sound is, the quieter and duller it gets. It is louder in the speaker on its side, and duller behind the camera. `near` is the distance at which the sound has half its volume. From 14 times that distance, it is silent.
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
    /// Returns the tone of a sound at a position relative to the player.
    ///
    /// Use this function when your game does not draw with a [`Camera`]. In `there`, `x` is the distance to the right, `y` up and `z` ahead. `near` is the distance at which the sound has half its volume. From 14 times that distance, it is silent.
    pub fn from_direction(there: Vec3, near: impl Number) -> Tone {
        let near = near.float().max(0.001);
        let far = there.length();
        // A very near sound plays from both speakers, so that it does not jump to the other side when it passes the player.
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
            ..Tone::new()
        }
    }
}

/// The speakers that the player has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Speakers {
    /// Both speakers play the same. For a TV with one speaker, or a player who hears with one ear.
    Mono = 0,
    /// Two speakers or headphones.
    #[default]
    Stereo = 1,
    /// A receiver with Dolby Pro Logic II and speakers behind the player. Without such a receiver, the player cannot tell where a sound from behind comes from.
    Surround = 2,
}

impl Speakers {
    /// The names for a menu, in the order of the numbers.
    pub const NAMES: [&str; 3] = ["Mono", "Stereo", "Surround"];
}

impl From<usize> for Speakers {
    /// Returns the speakers with this number, as in `speakers() as usize`. A number that does not exist is `Stereo`.
    fn from(number: usize) -> Speakers {
        [Speakers::Mono, Speakers::Stereo, Speakers::Surround].get(number).copied().unwrap_or_default()
    }
}

// The angle in degrees between straight ahead and a speaker.
const FRONT: f32 = 30.0;
const REAR: f32 = 110.0;
/// A surround receiver finds the direction of a sound from the volumes of the two sides, and from whether they have the same phase. On a circle where 0 is only left and 90 only right, a rear speaker is this many degrees beyond its side, and right behind is 45.
const REAR_TURN: f32 = 29.3;
const BACK_TURN: f32 = 45.0;

/// Returns the volume of both sides. In surround, one of them is negative for a sound from behind, which inverts its phase.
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
    let front = atan2(tone.left.min(tone.right), tone.left.max(tone.right)).to_degrees(); // the angle from the louder side towards the center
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

    it!("plays a sound loudest in the speaker that is nearest to its position", {
        for (turn, speaker) in [(-110.0, 3), (110.0, 4), (-140.0, 3), (140.0, 4), (0.0, 2)] {
            let speakers = receiver(sides(heard(turn), Speakers::Surround, false));
            expect((turn, loudest(speakers))).to_be((turn, speaker));
        }
        // Directly behind the player, both rear speakers play the same, and the center speaker in front is silent.
        let [_, _, center, left, right] = receiver(sides(heard(180.0), Speakers::Surround, false));
        expect(center < 0.01 && (left - right).abs() < 0.01 && left > 0.5).to_be(true);
    });

    it!("changes the volumes gradually when a sound moves around the player", {
        for turn in -178..178 {
            let (one, other) = (heard(turn as f32), heard(turn as f32 + 1.0));
            let (a, b) = (sides(one, Speakers::Surround, false), sides(other, Speakers::Surround, false));
            expect((turn, (a.0 - b.0).abs() < 0.06 && (a.1 - b.1).abs() < 0.06)).to_be((turn, true));
            expect((turn, (a.0.hypot(a.1) - one.left.hypot(one.right)).abs() < 0.001)).to_be((turn, true));
        }
    });

    it!("multiplies every volume by the volume of the sound, in any order", {
        let tone = Tone::new().volume(0.5).stereo_volume(1.0, 0.5).echo(0.4).at(0.5);
        expect((tone.left, tone.right, tone.echo)).to_be((0.25, 0.125, 0.1));
        expect(Tone::new().echo(0.4).stereo_volume(1.0, 0.5).volume(0.5).at(0.5)).to_be(tone);
        expect(Tone::new().volume(7.0).stereo_volume(-1.0, 1.0).at(1.0)).to_be(Tone::new().stereo_volume(0.0, 2.0));
    });

    it!("ignores `behind` in stereo, and for a sound with two channels", {
        let tone = heard(150.0);
        expect(sides(tone, Speakers::Stereo, false)).to_be((tone.left, tone.right));
        expect(sides(tone, Speakers::Surround, true)).to_be((tone.left, tone.right));
    });

    it!("calculates the tone of a position from the camera", {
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
