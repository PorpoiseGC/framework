//! The controllers of a test. The functions without a number use controller 1.
use super::wait;
use crate::{
    input::Button,
    math::Number,
    scene,
    sys::{Pad, console},
};

/// One of the four controllers in a test. Get it from [`controller`].
///
/// Controller 1 is plugged in from the start. Every use of another one plugs it in.
pub struct Controller(usize);

/// Returns controller 1, 2, 3 or 4: `controller(2).press(A)`.
///
/// # Panics
/// Panics if `number` is not from 1 to 4.
pub fn controller(number: usize) -> Controller {
    assert!((1..=4).contains(&number), "controller {number} does not exist. Use 1 to 4");
    Controller(number - 1)
}

impl Controller {
    fn change(&self, change: impl FnOnce(&mut Pad)) {
        console(|c| {
            let pad = &mut c.pads[self.0];
            pad.connected = 1;
            change(pad);
        });
    }
    /// Presses a button and releases it. Takes 4 updates.
    #[track_caller]
    pub fn press(&self, button: Button) {
        #[cfg(target_os = "none")]
        super::show_press(button);
        self.hold(button);
        wait(2);
        self.release(button);
        wait(2);
    }
    /// Holds a button down until [`Controller::release`].
    pub fn hold(&self, button: Button) {
        self.change(|pad| pad.held |= button as i32);
    }
    /// Releases a button that `hold` holds down.
    pub fn release(&self, button: Button) {
        self.change(|pad| pad.held &= !(button as i32));
    }
    /// Holds the control stick at a position, from -1 to 1 on each axis.
    ///
    /// `x` is negative to the left, and `y` is negative upwards. The stick stays there until the next call: `(0, 0)` lets it go.
    pub fn push_stick(&self, x: impl Number, y: impl Number) {
        self.change(|pad| (pad.x, pad.y) = tilt(x, y));
    }
    /// Holds the yellow C-stick at a position, from -1 to 1 on each axis.
    ///
    /// `x` is negative to the left, and `y` is negative upwards. The stick stays there until the next call: `(0, 0)` lets it go.
    pub fn push_c_stick(&self, x: impl Number, y: impl Number) {
        self.change(|pad| (pad.cx, pad.cy) = tilt(x, y));
    }
    /// Holds the left and the right trigger, each from 0 (not pressed) to 1 (fully pressed).
    ///
    /// For the click at the end of a trigger, press `L` or `R`.
    pub fn pull_triggers(&self, left: impl Number, right: impl Number) {
        self.change(|pad| (pad.l, pad.r) = (squeeze(left), squeeze(right)));
    }
    /// Returns `true` if the motor of this controller is on in this frame.
    ///
    /// At less than full strength, the motor is on in only some of the frames.
    pub fn is_rumbling(&self) -> bool {
        console(|c| c.motor[self.0])
    }
    /// Plugs the controller in. Nothing is pressed.
    pub fn plug_in(&self) {
        self.change(|_| ());
    }
    /// Unplugs the controller, and releases everything on it.
    pub fn unplug(&self) {
        console(|c| c.pads[self.0] = Pad::default());
    }
}

/// Turns a position into the numbers that a controller sends, where up is positive.
fn tilt(x: impl Number, y: impl Number) -> (i8, i8) {
    ((x.float() * 100.0) as i8, (y.float() * -100.0) as i8)
}

fn squeeze(share: impl Number) -> u8 {
    (share.float() * 255.0) as u8
}

/// Presses a button of controller 1 and releases it. Takes 4 updates.
#[track_caller]
pub fn press(button: Button) {
    controller(1).press(button);
}

/// Holds a button of controller 1 down until [`release`].
pub fn hold(button: Button) {
    controller(1).hold(button);
}

/// Releases a button of controller 1 that [`hold`] holds down.
pub fn release(button: Button) {
    controller(1).release(button);
}

/// Holds the control stick of controller 1 at a position: `push_stick(1, 0)` is fully to the right.
///
/// Both numbers go from -1 to 1. `x` is negative to the left, and `y` is negative upwards. The stick stays there until the next call: `(0, 0)` lets it go.
pub fn push_stick(x: impl Number, y: impl Number) {
    controller(1).push_stick(x, y);
}

/// Holds the yellow C-stick of controller 1 at a position: `push_c_stick(0, -1)` is fully up.
///
/// Both numbers go from -1 to 1. `x` is negative to the left, and `y` is negative upwards. The stick stays there until the next call: `(0, 0)` lets it go.
pub fn push_c_stick(x: impl Number, y: impl Number) {
    controller(1).push_c_stick(x, y);
}

/// Holds the triggers of controller 1, each from 0 (not pressed) to 1 (fully pressed).
///
/// For the click at the end of a trigger, press `L` or `R`.
pub fn pull_triggers(left: impl Number, right: impl Number) {
    controller(1).pull_triggers(left, right);
}

/// Presses the Reset button of the console, which calls [`Scene::reset`](crate::scene::Scene::reset) of the scene on top. Takes 1 update.
///
/// A scene without its own `reset` then calls `quit`, which fails the test. During a fade, `reset` runs when the new scene is open, so call [`wait`] after it.
///
/// # Examples
/// ```ignore
/// struct Title;
/// impl Scene for Title {}
///
/// struct Play;
/// impl Scene for Play {
///     fn reset(&mut self) {
///         go(Title);
///     }
/// }
///
/// fn goes_to_the_title() {
///     use porpoise::testing::*;
///
///     start(Play);
///     press_reset();
///     expect(scene_name()).to_be("Title");
/// }
/// ```
#[track_caller]
pub fn press_reset() {
    scene::press_reset();
    wait(1);
}

/// Unplugs controller 1.
pub fn without_controller() {
    controller(1).unplug();
}
