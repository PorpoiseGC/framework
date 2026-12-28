//! Which element the controller is on. A phone has a finger that can go anywhere; here the stick goes from one element to the nearest one in its direction.
use super::Ui;
use crate::{input, sound::play};

/// How much worse it is to be off to the side than to be far away.
const SIDEWAYS: f32 = 3.0;

#[derive(Default)]
pub(super) struct Focus {
    /// Counted from 0, among the elements that can have it.
    pub at: usize,
    count: usize,
    /// Where the template wants it when the screen opens.
    wanted: Option<usize>,
    settled: bool,
    key: usize,
    live: bool,
    go: bool,
}

impl Ui {
    /// Which of the elements that can have the focus has it, counted from 0.
    pub fn focused(&self) -> usize {
        self.focus.at
    }
    /// When this changes, as from one tab to another, the focus starts again at the first element.
    pub fn key(&mut self, key: usize) {
        if self.focus.key != key {
            self.focus = Focus { key, live: false, ..Focus::default() };
        }
    }

    pub(super) fn is_focused(&self, node: usize) -> bool {
        self.nodes[node].focus == Some(self.focus.at)
    }
    /// Whether A is pressed on the element with the focus.
    pub(super) fn is_chosen(&self) -> bool {
        let chosen = self.focus.live && self.focus.go;
        if let (true, Some((_, sound))) = (chosen, self.sounds) {
            play(sound);
        }
        chosen
    }
    /// The number of an element that can have the focus, or none while it is switched off.
    pub(super) fn next_focus(&mut self, off: bool, first: bool) -> Option<usize> {
        let number = self.focus.count;
        if first && !self.focus.settled {
            self.focus.wanted = Some(number);
        }
        self.focus.count += !off as usize;
        (!off).then_some(number)
    }

    pub(super) fn move_focus(&mut self, live: bool) {
        self.focus.live = live;
        self.focus.go = live && self.focus.count > 0 && input::pressed(input::Button::A);
        self.focus.count = 0;
        if !live {
            return;
        }
        for (axis, step) in [(1, input::menu_y()), (0, input::menu_x())] {
            if let Some(next) = (step != 0).then(|| self.nearest(axis, step as f32)).flatten() {
                self.focus.at = next;
                if let Some((sound, _)) = self.sounds {
                    play(sound);
                }
            }
        }
    }

    /// The nearest element in a direction. Up from the first one goes to the last one, and the other way round.
    fn nearest(&self, axis: usize, step: f32) -> Option<usize> {
        let here = self.nodes.iter().find(|node| node.focus == Some(self.focus.at))?;
        let middle = |node: &super::Node, axis: usize| node.start[axis] + node.size[axis] / 2.0;
        let others = self.nodes.iter().filter(|node| node.focus.is_some_and(|number| number != self.focus.at));
        let costs = others.map(|node| {
            let ahead = (middle(node, axis) - middle(here, axis)) * step;
            let aside = (middle(node, 1 - axis) - middle(here, 1 - axis)).abs();
            (ahead, aside * SIDEWAYS, node.focus)
        });
        let ahead = costs.clone().filter(|cost| cost.0 > 1.0).min_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)));
        let round = || {
            costs.clone().filter(|cost| axis == 1 && cost.0 < -1.0).min_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)))
        };
        ahead.or_else(round)?.2
    }

    /// After all elements are named: the one with the focus may have gone. True when it moved.
    pub(super) fn settle_focus(&mut self) -> bool {
        let before = self.focus.at;
        if let Some(wanted) = self.focus.wanted.take() {
            self.focus.at = wanted;
        }
        self.focus.at = self.focus.at.min(self.focus.count.saturating_sub(1));
        self.focus.settled |= self.focus.count > 0; // a list may come later, from a card
        self.focus.at != before
    }
}
