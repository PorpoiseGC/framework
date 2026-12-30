//! Controllers. Buttons have the names printed on them.
use crate::{
    color::rgb,
    math::{Vec2, vec2},
    shapes::{page_width, rectangle},
    state::state,
    sys,
};

/// The buttons, by the names that are printed on them. The D-pad is `UP`, `DOWN`, `LEFT` and `RIGHT`.
#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Button {
    A = 0x100,
    B = 0x200,
    X = 0x400,
    Y = 0x800,
    START = 0x1000,
    Z = 0x10,
    R = 0x20,
    L = 0x40,
    UP = 8,
    DOWN = 4,
    LEFT = 1,
    RIGHT = 2,
}

const DEAD: f32 = 15.0; // what a resting stick may show
const FULL: f32 = 72.0; // what a worn stick still reaches
const PUSHED: f32 = 180.0; // what a shoulder button reaches
const MENU: f32 = 0.6; // how far a stick goes to count as a direction
const FIRST: u8 = 23; // 0.38 s until a held direction repeats
const AGAIN: u8 = 7; // then every 0.11 s
const MISSING: u8 = 30; // half a second without an answer

/// One controller, as `player(2)` gives it. It also has `stick`, `c_stick`, `left` and `right`, and in `raw` exactly what the controller says.
#[derive(Default, Clone, Copy)]
pub struct Port {
    pub held: u16,
    pub was: u16,
    /// Went down since the last picture, even if it is up again.
    tapped: u16,
    pub stick: Vec2,
    pub c_stick: Vec2,
    pub left: f32,
    pub right: f32,
    /// Exactly what the controller says, for a game with a feel of its own. Here up is positive, and triggers go to 255.
    pub raw: sys::Pad,
    /// Whether it ever answered, and for how many updates it did not.
    seen: bool,
    silent: u8,
    repeat: [Repeat; 2],
    rumble: Rumble,
}
#[derive(Default, Clone, Copy)]
struct Repeat {
    towards: i8,
    wait: u8,
    now: i8,
}
#[derive(Default, Clone, Copy)]
struct Rumble {
    left: u16,
    strength: f32,
    credit: f32,
    on: bool,
    begun: bool,
}
#[derive(Default)]
pub struct Inputs {
    pub ports: [Port; 4],
    quiet: bool,
}
/// Leaves it to the game to say that no controller is there.
pub fn hide_controller_message() {
    state().inputs.quiet = true;
}
/// Porpoise says it by itself, on top of everything.
pub(crate) fn tell() {
    if player(1).is_missing() && !state().inputs.quiet {
        rectangle(0, 0, page_width(), 40, rgb(150, 90, 20));
        crate::center!(7, "Plug a controller into port 1");
    }
}

impl Repeat {
    fn step(&mut self, towards: i8) {
        self.now = 0;
        if towards != self.towards {
            self.towards = towards;
            self.wait = FIRST;
            self.now = towards;
        } else if towards != 0 {
            self.wait -= 1;
            if self.wait == 0 {
                self.wait = AGAIN;
                self.now = towards;
            }
        }
    }
}
/// A round dead zone, and full speed on a worn stick. Up is negative, as on the screen.
fn even(x: i8, y: i8) -> Vec2 {
    let raw = vec2(x as f32, -(y as f32));
    let length = raw.length();
    if length < DEAD {
        return vec2(0, 0);
    }
    raw * (((length - DEAD) / (FULL - DEAD)).min(1.0) / length)
}

impl Inputs {
    /// Once in each picture: what the controllers say.
    pub(crate) fn update(&mut self, pads: &[sys::Pad; 4]) {
        for (number, (port, pad)) in self.ports.iter_mut().zip(pads).enumerate() {
            port.update(pad);
            port.rumble.drive(number);
        }
    }
    /// Once in each update, because a slow picture has more than one of them and everything that is counted here is counted in updates.
    pub(crate) fn step(&mut self) {
        self.ports.iter_mut().for_each(Port::step);
    }
    /// A press counts once, also when a slow picture is followed by two updates.
    pub(crate) fn settle(&mut self) {
        for port in &mut self.ports {
            port.was = port.held;
            port.tapped = 0;
            port.repeat.iter_mut().for_each(|r| r.now = 0);
        }
    }
}
impl Rumble {
    /// The motor is only on or off, so half strength is on in half of the pictures.
    fn drive(&mut self, port: usize) {
        let mut on = false;
        self.begun = self.left > 0;
        if self.begun {
            self.credit += self.strength;
            if self.credit >= 1.0 {
                self.credit -= 1.0;
                on = true;
            }
        }
        if on != self.on {
            self.on = on;
            sys::motor(port, on);
        }
    }
    /// It counts from the first picture that shakes, so that the shortest one is felt in a slow game too.
    fn step(&mut self) {
        if self.begun {
            self.left = self.left.saturating_sub(1);
        }
    }
}
impl Port {
    fn update(&mut self, pad: &sys::Pad) {
        self.seen |= pad.connected != 0;
        self.was = self.held;
        self.held = pad.held as u16;
        self.tapped = pad.pressed as u16;
        self.raw = *pad;
        self.stick = even(pad.x, pad.y);
        self.c_stick = even(pad.cx, pad.cy);
        self.left = (pad.l as f32 / PUSHED).min(1.0);
        self.right = (pad.r as f32 / PUSHED).min(1.0);
    }
    fn step(&mut self) {
        self.silent = if self.raw.connected != 0 { 0 } else { self.silent.saturating_add(1) };
        let across = self.direction(Button::LEFT, Button::RIGHT, self.stick.x);
        let down = self.direction(Button::UP, Button::DOWN, self.stick.y);
        self.repeat[0].step(across);
        self.repeat[1].step(down);
        self.rumble.step();
    }
    /// -1, 0 or 1 from a pair of buttons and the stick together.
    fn direction(&self, low: Button, high: Button, stick: f32) -> i8 {
        (self.held(high) || stick > MENU) as i8 - (self.held(low) || stick < -MENU) as i8
    }
    /// Went down just now.
    pub fn just_pressed(&self, button: Button) -> bool {
        (self.held & !self.was | self.tapped) & button as u16 != 0
    }
    /// Is down.
    pub fn held(&self, button: Button) -> bool {
        self.held & button as u16 != 0
    }
    /// Whether a controller is plugged in here.
    pub fn connected(&self) -> bool {
        self.seen && self.silent < MISSING
    }
    /// The first answer takes a moment after the console was switched on, so nobody should complain before.
    fn is_missing(&self) -> bool {
        self.silent >= MISSING
    }
}

/// One of the four controllers, 1 to 4. The short words below all mean controller 1.
pub fn player(number: usize) -> &'static Port {
    &state().inputs.ports[(number - 1) & 3]
}
/// Went down just now.
pub fn just_pressed(button: Button) -> bool {
    player(1).just_pressed(button)
}
/// Is down.
pub fn held(button: Button) -> bool {
    player(1).held(button)
}
/// Where the stick is: x and y from -1 to 1, up is negative.
pub fn stick() -> Vec2 {
    player(1).stick
}
/// The same for the yellow C-stick.
pub fn c_stick() -> Vec2 {
    player(1).c_stick
}
/// How far the shoulder button is pushed, 0 to 1.
pub fn trigger_left() -> f32 {
    player(1).left
}
/// The same for the right one.
pub fn trigger_right() -> f32 {
    player(1).right
}
/// Whether controller 1 is plugged in.
pub fn connected() -> bool {
    player(1).connected()
}
/// -1, 0 or 1 when the stick or the D-pad says left or right. Repeats while it is held.
pub fn menu_x() -> i32 {
    player(1).repeat[0].now as i32
}
/// -1, 0 or 1 for up and down.
pub fn menu_y() -> i32 {
    player(1).repeat[1].now as i32
}
/// Shakes the controller: how hard, 0 to 1, and for how many updates. It always stops by itself.
pub fn rumble(strength: f32, updates: u16) {
    rumble_player(1, strength, updates)
}
/// The same for another controller, 1 to 4.
pub fn rumble_player(number: usize, strength: f32, updates: u16) {
    let rumble = &mut state().inputs.ports[(number - 1) & 3].rumble;
    rumble.left = updates;
    rumble.strength = strength.clamp(0.0, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use std::vec::Vec;

    /// Plays frames that are worth so many updates each. `each` looks after every update, and the answer is the updates in which it said yes.
    fn play(inputs: &mut Inputs, pad: sys::Pad, frames: u32, worth: u32, each: impl Fn(&Port) -> bool) -> Vec<u32> {
        let mut yes = Vec::new();
        for frame in 0..frames {
            inputs.update(&[pad; 4]);
            for update in 0..worth {
                inputs.step();
                if each(&inputs.ports[0]) {
                    yes.push(frame * worth + update);
                }
                inputs.settle();
            }
        }
        yes
    }

    fn right() -> sys::Pad {
        sys::Pad { connected: 1, x: 100, ..Default::default() }
    }

    /// What the motor does for one start of it.
    fn shaking(updates: u16, strength: f32, frames: u32, worth: u32) -> usize {
        let mut inputs = Inputs::default();
        inputs.ports[0].rumble = Rumble { left: updates, strength, ..Default::default() };
        play(&mut inputs, right(), frames, worth, |port| port.rumble.on).len()
    }

    it!("repeats a held direction as fast in a slow game", {
        for worth in 1..=3 {
            let steps = play(&mut Inputs::default(), right(), 42 / worth, worth, |port| port.repeat[0].now == 1);
            assert_eq!(steps, [0, 23, 30, 37], "{worth} updates in a frame");
        }
    });
    it!("rumbles as long in a slow game", {
        for worth in 1..=3 {
            assert_eq!(shaking(12, 1.0, 20, worth), 12, "{worth} updates in a frame");
        }
    });
    it!("rumbles in half of the updates for half the strength, also in a slow game", {
        for worth in 1..=3 {
            let on = shaking(60, 0.5, 60 / worth + 2, worth);
            assert!((27..=33).contains(&on), "on for {on} of 60 updates, with {worth} in a frame");
        }
    });
    it!("feels the shortest rumble when it starts before another update", {
        let mut inputs = Inputs::default();
        inputs.ports[0].rumble = Rumble { left: 1, strength: 1.0, ..Default::default() };
        inputs.step();
        expect(play(&mut inputs, right(), 2, 2, |port| port.rumble.on)).not().to_be([]);
    });
    it!("counts a press between two frames once", {
        let mut inputs = Inputs::default();
        let tap = sys::Pad { connected: 1, pressed: Button::A as i32, ..Default::default() };
        let taps = play(&mut inputs, tap, 1, 2, |port| port.just_pressed(Button::A) && !port.held(Button::A));
        expect(taps).to_be([0]);
        expect(play(&mut inputs, right(), 1, 2, |port| port.just_pressed(Button::A))).to_be([]);
    });

    struct Quiet;
    impl crate::scene::Scene for Quiet {
        fn draw(&self) {}
    }

    it!("gives nothing for a stick that rests a little off its middle", {
        expect(even(10, -10)).to_be(vec2(0, 0));
        expect(even(0, 14)).to_be(vec2(0, 0));
        expect(even(0, 20).length()).to_be_greater_than(0.0);
    });

    it!("moves up on the screen when the stick goes up", {
        expect(even(0, 127)).to_be(vec2(0, -1));
        expect(even(127, 0)).to_be(vec2(1, 0));
    });

    it!("shakes only the controller that was asked, and stops by itself", {
        start(Quiet);
        (1..=4).for_each(|number| controller(number).plug_in());
        let shaking = || [1, 2, 3, 4].map(|number| controller(number).is_rumbling());
        rumble_player(3, 1.0, 5);
        wait(1);
        expect(shaking()).to_be([false, false, true, false]);
        rumble(1.0, 2);
        wait(1);
        expect(shaking()).to_be([true, false, true, false]);
        wait(10);
        expect(shaking()).to_be([false; 4]);
    });
    it!("tells the player to plug in a controller, half a second after it is gone", {
        start(Quiet);
        without_controller();
        wait(29);
        dont_see("Plug a controller into port 1");
        wait(1);
        see("Plug a controller into port 1");
        controller(2).plug_in();
        wait(1);
        see("Plug a controller into port 1");
        controller(1).plug_in();
        wait(1);
        dont_see("Plug a controller into port 1");
    });
    it!("says nothing about controllers when the game does that itself", {
        start(Quiet);
        without_controller();
        wait(30);
        see("Plug a controller into port 1");
        hide_controller_message();
        wait(1);
        dont_see("Plug a controller into port 1");
    });
}
