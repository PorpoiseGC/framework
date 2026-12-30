//! Hands on the controllers. The short words mean controller 1, and `controller(2)` is somebody else's.
use super::wait;
use crate::{
    input::Button,
    math::Number,
    sys::{Pad, console},
};

/// One of the four controllers. Touching it plugs it in.
pub struct Controller(usize);

/// 1 to 4: `controller(2).press(A)`.
pub fn controller(number: usize) -> Controller {
    assert!((1..=4).contains(&number), "there are controllers 1 to 4");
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
    /// Presses a button and lets go again.
    #[track_caller]
    pub fn press(&self, button: Button) {
        #[cfg(target_os = "none")]
        super::show_press(button);
        self.hold(button);
        wait(2);
        self.release(button);
        wait(2);
    }
    /// Presses a button and keeps it down.
    pub fn hold(&self, button: Button) {
        self.change(|pad| pad.held |= button as i32);
    }
    /// Lets go of a button.
    pub fn release(&self, button: Button) {
        self.change(|pad| pad.held &= !(button as i32));
    }
    /// Holds the stick: `push_stick(1, 0)` is all the way to the right, and up is negative.
    pub fn push_stick(&self, x: impl Number, y: impl Number) {
        self.change(|pad| (pad.x, pad.y) = tilt(x, y));
    }
    /// Holds the C-stick, in the same way.
    pub fn push_c_stick(&self, x: impl Number, y: impl Number) {
        self.change(|pad| (pad.cx, pad.cy) = tilt(x, y));
    }
    /// Squeezes the shoulder buttons, each from 0 to 1.
    pub fn pull_triggers(&self, left: impl Number, right: impl Number) {
        self.change(|pad| (pad.l, pad.r) = (squeeze(left), squeeze(right)));
    }
    /// Whether its motor runs now.
    pub fn is_rumbling(&self) -> bool {
        console(|c| c.motor[self.0])
    }
    /// Puts it in, with nothing pressed.
    pub fn plug_in(&self) {
        self.change(|_| ());
    }
    /// Pulls it out.
    pub fn unplug(&self) {
        console(|c| c.pads[self.0] = Pad::default());
    }
}

/// As the controller sends it, where up is positive.
fn tilt(x: impl Number, y: impl Number) -> (i8, i8) {
    ((x.float() * 100.0) as i8, (y.float() * -100.0) as i8)
}

fn squeeze(share: impl Number) -> u8 {
    (share.float() * 255.0) as u8
}

/// Presses a button and lets go again.
#[track_caller]
pub fn press(button: Button) {
    controller(1).press(button);
}

/// Presses a button and keeps it down.
pub fn hold(button: Button) {
    controller(1).hold(button);
}

/// Lets go of a button.
pub fn release(button: Button) {
    controller(1).release(button);
}

/// Holds the stick: `push_stick(1, 0)` is all the way to the right, and up is negative.
pub fn push_stick(x: impl Number, y: impl Number) {
    controller(1).push_stick(x, y);
}

/// Holds the C-stick, in the same way.
pub fn push_c_stick(x: impl Number, y: impl Number) {
    controller(1).push_c_stick(x, y);
}

/// Squeezes the shoulder buttons, each from 0 to 1.
pub fn pull_triggers(left: impl Number, right: impl Number) {
    controller(1).pull_triggers(left, right);
}

/// Pulls controller 1 out.
pub fn without_controller() {
    controller(1).unplug();
}
