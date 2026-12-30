//! Pauses the game after each press, so that every run of a script gives the same screenshots.
//!
//! A script turns it on with the setting `pause_after`: the number of updates that the game runs before it pauses.
use crate::{save, state::state, sys};
use alloc::format;

const PRESS_UPDATES: u32 = 4; // how long a button stays down: too short for a menu to repeat it

#[derive(Default)]
pub struct Still {
    /// The updates that run after each change of the controllers. 0 turns the pauses off.
    run: u32,
    left: u32,
    pads: [sys::Pad; 4],
    pauses: u32,
}

pub(super) fn begin() {
    let still = &mut state().still;
    still.run = sys::argument("pause_after").parse().unwrap_or(0);
    still.left = still.run;
}

impl Still {
    pub(super) fn is_wanted(&self) -> bool {
        self.run > 0
    }

    /// Returns the controllers for the next update, or `None` while the game is paused.
    ///
    /// The game also waits for cards and networks, because the time that they take is different in every run.
    pub(super) fn next(&mut self, pads: &[sys::Pad; 4]) -> Option<[sys::Pad; 4]> {
        if pads[0].connected == 0 {
            return None; // a controller answers a moment after the start
        }
        for (known, now) in self.pads.iter_mut().zip(pads) {
            known.connected = now.connected;
        }
        if self.left == 0 {
            self.left = self.updates_for(pads);
            // Several updates get these pads, and a press must count in only one of them.
            self.pads = pads.map(|pad| sys::Pad { pressed: 0, ..pad });
        }
        if self.left == 0 || sys::work_beside_the_game() || save::card_is_busy() {
            return None;
        }
        self.left -= 1;
        if self.left == 0 {
            self.pauses += 1;
            sys::say(&format!("@paused {}", self.pauses)); // tool/game_session.py listens
        }
        Some(self.pads)
    }

    fn updates_for(&self, pads: &[sys::Pad; 4]) -> u32 {
        let pairs = || self.pads.iter().zip(pads);
        if pairs().any(|(before, now)| now.held & !before.held != 0) {
            PRESS_UPDATES
        } else if pairs().any(|(before, now)| moved(before, now)) {
            self.run
        } else {
            0
        }
    }
}

fn moved(before: &sys::Pad, now: &sys::Pad) -> bool {
    let hands = |pad: &sys::Pad| (pad.held, pad.x, pad.y, pad.cx, pad.cy, pad.l, pad.r);
    hands(before) != hands(now)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{input::Button, testing::*};

    fn pads(held: u16, x: i8) -> [sys::Pad; 4] {
        let mut pads = [sys::Pad::default(); 4];
        pads[0] = sys::Pad { connected: 1, held: held as i32, x, ..sys::Pad::default() };
        pads
    }
    /// Returns how many updates the game runs before it pauses.
    fn updates(still: &mut Still, pads: [sys::Pad; 4]) -> usize {
        (0..100).take_while(|_| still.next(&pads).is_some()).count()
    }

    it!("runs for a while after the start, and then pauses", {
        let mut still = Still { run: 30, left: 30, ..Still::default() };
        expect(updates(&mut still, pads(0, 0))).to_be(30);
        expect(updates(&mut still, pads(0, 0))).to_be(0);
    });

    it!("runs a little after a press, and longer after a stick or a release", {
        let mut still = Still { run: 30, ..Still::default() };
        expect(updates(&mut still, pads(Button::A as u16, 0))).to_be(PRESS_UPDATES as usize);
        expect(updates(&mut still, pads(0, 0))).to_be(30);
        expect(updates(&mut still, pads(0, 90))).to_be(30);
    });

    it!("leaves out the press between two frames, which the held button already says", {
        let mut still = Still { run: 30, ..Still::default() };
        let mut pads = pads(Button::A as u16, 0);
        pads[0].pressed = Button::A as i32;
        expect((0..PRESS_UPDATES).all(|_| still.next(&pads).is_some_and(|pads| pads[0].pressed == 0))).to_be(true);
    });

    it!("waits for the controller", {
        let mut still = Still { run: 30, left: 30, ..Still::default() };
        expect(updates(&mut still, [sys::Pad::default(); 4])).to_be(0);
    });
}
