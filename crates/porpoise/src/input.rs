//! Read buttons, sticks and triggers, and make a controller rumble.
//!
//! Functions without a port number read the controller in port 1. For the other ports, start with [`player`].
use crate::{
    color::rgb,
    math::{Vec2, vec2},
    shapes::{page_width, rectangle},
    state::state,
    sys,
};

/// A button of the controller.
///
/// Each button has the name that is printed on it. After `use porpoise::prelude::*;` you can write `A` for `Button::A`.
#[allow(clippy::upper_case_acronyms)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Button {
    /// The large green button.
    A = 0x100,
    /// The small red button.
    B = 0x200,
    /// The gray button to the right of A.
    X = 0x400,
    /// The gray button above A.
    Y = 0x800,
    /// The button in the middle, also called Start/Pause.
    START = 0x1000,
    /// The purple button above the right trigger.
    Z = 0x10,
    /// The click at the end of the right trigger. For how far it is pressed, see [`trigger_right`].
    R = 0x20,
    /// The click at the end of the left trigger. For how far it is pressed, see [`trigger_left`].
    L = 0x40,
    /// Up on the D-pad.
    UP = 8,
    /// Down on the D-pad.
    DOWN = 4,
    /// Left on the D-pad.
    LEFT = 1,
    /// Right on the D-pad.
    RIGHT = 2,
}

const DEAD_ZONE: f32 = 15.0; // of 127: a stick that nobody touches can report this much
const FULL_STICK: f32 = 72.0; // of 127: a worn stick still reaches this
const FULL_TRIGGER: f32 = 180.0; // of 255: a trigger that is fully pressed reaches this
const MENU_STICK: f32 = 0.6; // from here on, a stick counts as a direction in a menu
const REPEAT_DELAY: u8 = 23; // updates until a held direction repeats: 0.38 s
const REPEAT_EVERY: u8 = 7; // updates between the repeats after that: 0.12 s
const MISSING_AFTER: u8 = 30; // updates without an answer until a controller counts as unplugged: 0.5 s

/// The controller in one of the four ports.
///
/// Get it from [`player`] in every update. Do not create one yourself.
#[derive(Default, Clone, Copy)]
pub struct Port {
    /// The buttons that are down, one bit for each. Use the method `held` to ask for one.
    pub held: u16,
    /// The buttons that were down in the last update.
    pub was: u16,
    /// The buttons that went down since the last frame, even if they are up again.
    tapped: u16,
    /// The position of the control stick, as [`stick`] returns it for port 1.
    pub stick: Vec2,
    /// The position of the yellow C-stick, as [`c_stick`] returns it for port 1.
    pub c_stick: Vec2,
    /// How far the left trigger is pressed, from 0.0 (not at all) to 1.0 (fully).
    pub left: f32,
    /// How far the right trigger is pressed, from 0.0 (not at all) to 1.0 (fully).
    pub right: f32,
    /// The values of the controller without a dead zone. The sticks are `x`, `y`, `cx` and `cy`, from -128 to 127, and up is positive. The triggers are `l` and `r`, from 0 to 255.
    pub raw: sys::Pad,
    /// Whether a controller ever answered in this port.
    seen: bool,
    /// For how many updates it has not answered.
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
/// Turns off the built-in message "Plug a controller into port 1".
///
/// Call it once, for example in `enter` of your first scene. Use it when your game shows a message of its own, or needs no controller in port 1. You cannot turn the message on again.
pub fn hide_controller_message() {
    state().inputs.quiet = true;
}
/// Draws the message about a missing controller, on top of everything else.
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
            self.wait = REPEAT_DELAY;
            self.now = towards;
        } else if towards != 0 {
            self.wait -= 1;
            if self.wait == 0 {
                self.wait = REPEAT_EVERY;
                self.now = towards;
            }
        }
    }
}
/// Applies a round dead zone, and lets a worn stick reach 1.0. Up is negative, as on the screen.
fn even(x: i8, y: i8) -> Vec2 {
    let raw = vec2(x as f32, -(y as f32));
    let length = raw.length();
    if length < DEAD_ZONE {
        return vec2(0, 0);
    }
    raw * (((length - DEAD_ZONE) / (FULL_STICK - DEAD_ZONE)).min(1.0) / length)
}

impl Inputs {
    /// Takes what the controllers report. Call it once for each frame.
    pub(crate) fn update(&mut self, pads: &[sys::Pad; 4]) {
        for (number, (port, pad)) in self.ports.iter_mut().zip(pads).enumerate() {
            port.update(pad);
            port.rumble.drive(number);
        }
    }
    /// Counts the time of repeats and rumble. Call it once for each update: a slow frame has several updates.
    pub(crate) fn step(&mut self) {
        self.ports.iter_mut().for_each(Port::step);
    }
    /// Forgets the presses of this update, so that a press counts once when a slow frame has several updates.
    pub(crate) fn settle(&mut self) {
        for port in &mut self.ports {
            port.was = port.held;
            port.tapped = 0;
            port.repeat.iter_mut().for_each(|r| r.now = 0);
        }
    }
}
impl Rumble {
    /// Switches the motor for this frame. A motor is only on or off, so half strength means on in half of the frames.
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
    /// Counts an update. The time starts with the first frame in which the motor runs, so that a rumble of one update is felt in a slow game too.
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
        self.left = (pad.l as f32 / FULL_TRIGGER).min(1.0);
        self.right = (pad.r as f32 / FULL_TRIGGER).min(1.0);
    }
    fn step(&mut self) {
        self.silent = if self.raw.connected != 0 { 0 } else { self.silent.saturating_add(1) };
        let across = self.direction(Button::LEFT, Button::RIGHT, self.stick.x);
        let down = self.direction(Button::UP, Button::DOWN, self.stick.y);
        self.repeat[0].step(across);
        self.repeat[1].step(down);
        self.rumble.step();
    }
    /// Returns -1, 0 or 1 from a pair of buttons and the stick together.
    fn direction(&self, low: Button, high: Button, stick: f32) -> i8 {
        (self.held(high) || stick > MENU_STICK) as i8 - (self.held(low) || stick < -MENU_STICK) as i8
    }
    /// Returns `true` if the player pressed `button` since the last update. See the function [`just_pressed`].
    pub fn just_pressed(&self, button: Button) -> bool {
        (self.held & !self.was | self.tapped) & button as u16 != 0
    }
    /// Returns `true` while the player holds `button` down.
    pub fn held(&self, button: Button) -> bool {
        self.held & button as u16 != 0
    }
    /// Returns `true` while a controller is plugged into this port.
    ///
    /// It becomes `false` when the controller has not answered for half a second.
    pub fn connected(&self) -> bool {
        self.seen && self.silent < MISSING_AFTER
    }
    /// Returns `true` after half a second without an answer. A controller needs a moment to answer after the console was switched on.
    fn is_missing(&self) -> bool {
        self.silent >= MISSING_AFTER
    }
}

/// Returns the controller in port 1, 2, 3 or 4.
///
/// Ports count from 1, as on the console.
///
/// # Panics
/// Panics if `number` is not from 1 to 4.
///
/// # Examples
/// ```ignore
/// use porpoise::input::player;
///
/// if player(2).just_pressed(A) {
///     log!("player 2 is ready");
/// }
/// ```
#[track_caller]
pub fn player(number: usize) -> &'static Port {
    &state().inputs.ports[index_of(number)]
}
/// Returns the index of a port, which counts from 0.
#[track_caller]
fn index_of(number: usize) -> usize {
    assert!((1..=4).contains(&number), "there is no controller port {number}. Ports count from 1 to 4");
    number - 1
}
/// Returns `true` if the player pressed `button` since the last update.
///
/// Each press counts once, however long the player holds the button. Use it for a jump or a shot. A press is not lost when the button is up again before the next frame: `just_pressed` is `true` then, and `held` is `false`.
pub fn just_pressed(button: Button) -> bool {
    player(1).just_pressed(button)
}
/// Returns `true` while the player holds `button` down.
///
/// Use it for something that goes on, such as running. For one action for each press, use [`just_pressed`].
pub fn held(button: Button) -> bool {
    player(1).held(button)
}
/// Returns the position of the control stick, from -1.0 to 1.0 on each axis.
///
/// `x` is negative to the left, and `y` is negative when the player pushes up, because `y` grows downwards on the screen. The point is never longer than 1.0, so diagonal movement is not faster. Small movements around the middle count as 0 (the dead zone).
///
/// # Examples
/// ```ignore
/// ship += stick() * 5; // up to 5 pixels in each update
/// ```
pub fn stick() -> Vec2 {
    player(1).stick
}
/// Returns the position of the yellow C-stick, from -1.0 to 1.0 on each axis.
///
/// The signs and the dead zone are those of [`stick`].
pub fn c_stick() -> Vec2 {
    player(1).c_stick
}
/// Returns how far the left trigger is pressed, from 0.0 (not at all) to 1.0 (fully).
///
/// To ask for the click at the end, use `just_pressed(L)`.
pub fn trigger_left() -> f32 {
    player(1).left
}
/// Returns how far the right trigger is pressed, from 0.0 (not at all) to 1.0 (fully).
///
/// To ask for the click at the end, use `just_pressed(R)`.
pub fn trigger_right() -> f32 {
    player(1).right
}
/// Returns `true` while a controller is plugged into port 1.
///
/// It becomes `false` when the controller has not answered for half a second.
pub fn connected() -> bool {
    player(1).connected()
}
/// Returns -1 for a step to the left, 1 for a step to the right, and 0 for no step.
///
/// It reads the control stick and the D-pad. The first step comes at once. While the player holds the direction, the next one comes after 23 updates (0.38 seconds), and then one every 7 updates (0.12 seconds). Between the steps it returns 0.
///
/// # Examples
/// ```ignore
/// let mut column = 3;
/// column = (column + menu_x()).clamp(0, 9);
/// ```
pub fn menu_x() -> i32 {
    player(1).repeat[0].now as i32
}
/// Returns -1 for a step up, 1 for a step down, and 0 for no step.
///
/// It repeats while the player holds the direction, with the times of [`menu_x`].
pub fn menu_y() -> i32 {
    player(1).repeat[1].now as i32
}
/// Makes the controller in port 1 rumble for a number of updates.
///
/// `strength` goes from 0.0 to 1.0, and values outside are moved to the nearest end. `updates` is how long: 60 is one second. A new call replaces the one before, and `rumble(0.0, 0)` stops it.
///
/// Use at least 12 updates at full strength. A player hardly feels 6, and does not feel 3. A strength under 1.0 switches the motor off in some of the updates, so give it more time.
///
/// # Examples
/// ```ignore
/// rumble(1.0, 20); // a hit: strong, for a third of a second
/// ```
pub fn rumble(strength: f32, updates: u16) {
    rumble_player(1, strength, updates)
}
/// Makes the controller in port `number` rumble for a number of updates.
///
/// `number` goes from 1 to 4, as in [`player`]. `strength` and `updates` are those of [`rumble`].
///
/// # Panics
/// Panics if `number` is not from 1 to 4.
#[track_caller]
pub fn rumble_player(number: usize, strength: f32, updates: u16) {
    let rumble = &mut state().inputs.ports[index_of(number)].rumble;
    rumble.left = updates;
    rumble.strength = strength.clamp(0.0, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use std::vec::Vec;

    /// Runs `frames` frames of `worth` updates each. Returns the updates after which `each` was true.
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

    /// Starts the motor for `updates` updates, and returns in how many of them it was on.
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
