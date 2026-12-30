//! Decides which element has the focus. The stick moves it to the nearest element in its direction.
use super::{Choice, Node, Ui};
use crate::{input, sound::play};

/// How many times worse a pixel to the side is than a pixel ahead.
const SIDEWAYS: f32 = 3.0;

/// Identifies an element, also when others appear or disappear before it. It holds the place in the code that adds the element, and how many times that place has added one before.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Id {
    place: u32,
    turn: u32,
}

#[derive(Default)]
pub(super) struct Focus {
    /// Its number among the elements that can have the focus, from 0.
    at: usize,
    id: Id,
    count: usize,
    /// The element that the template wants to start with.
    wanted: Option<Id>,
    settled: bool,
    key: usize,
    live: bool,
    go: bool,
    /// -1 for left or 1 for right, for an element that they change.
    side: i32,
}

impl Ui {
    /// Returns the number of the element that has the focus, counted from 0. Disabled elements count too, so a number stays the same when one is disabled.
    pub fn focused(&self) -> usize {
        self.focus.at
    }
    /// Moves the focus back to the first element when `key` changes, for example to the number of another tab. Call it before `view!`.
    pub fn key(&mut self, key: usize) {
        if self.focus.key != key {
            self.focus = Focus { key, live: false, ..Focus::default() };
            self.lists.clear();
        }
    }

    pub(super) fn is_focused(&self, node: usize) -> bool {
        self.nodes[node].focus.is_some() && self.has_focus(self.nodes[node].id)
    }
    pub(super) fn has_focus(&self, id: Id) -> bool {
        id == self.focus.id
    }
    /// Returns whether the player pressed A on the element with the focus.
    pub(super) fn is_chosen(&self) -> bool {
        self.focus.live && self.focus.go
    }
    pub(super) fn sideways(&self) -> i32 {
        self.focus.side
    }
    pub(super) fn sound(&self, choose: bool) {
        if let Some((step, chosen)) = self.sounds {
            play(if choose { chosen } else { step });
        }
    }
    /// Returns the number of the next element that can have the focus, or none while it is disabled, and its identity.
    pub(super) fn next_focus(&mut self, choice: &Choice) -> (Option<usize>, Id) {
        let number = self.focus.count;
        self.focus.count += 1;
        let before = self.nodes.iter().rev().find(|node| node.id.place == choice.place);
        let id = Id { place: choice.place, turn: before.map_or(0, |node| node.id.turn + 1) };
        if choice.first && !choice.off && !self.focus.settled {
            self.focus.wanted = Some(id);
        }
        ((!choice.off).then_some(number), id)
    }

    pub(super) fn move_focus(&mut self, live: bool) {
        self.focus.live = live;
        self.focus.go = live && self.focus.count > 0 && input::just_pressed(input::Button::A);
        self.focus.count = 0;
        self.focus.side = 0;
        if !live {
            return;
        }
        let mut across = input::menu_x();
        if (0..self.nodes.len()).any(|node| self.nodes[node].sideways && self.is_focused(node)) {
            self.focus.side = core::mem::take(&mut across);
        }
        for (axis, step) in [(1, input::menu_y()), (0, across)] {
            if let Some(next) = (step != 0).then(|| self.nearest(axis, step as f32)).flatten() {
                (self.focus.at, self.focus.id) = next;
                self.sound(false);
            }
        }
    }

    /// Returns the nearest element in a direction. One that is straight ahead comes before all that are to the side. Up from the first one goes to the last one, and down from the last one to the first.
    fn nearest(&self, axis: usize, step: f32) -> Option<(usize, Id)> {
        let here = self.nodes.iter().find(|node| node.focus.is_some() && self.has_focus(node.id))?;
        let end = |node: &Node, axis: usize| node.start[axis] + node.size[axis];
        let middle = |node: &Node, axis: usize| node.start[axis] + node.size[axis] / 2.0;
        let others = self
            .nodes
            .iter()
            .filter(|node| !self.has_focus(node.id) && self.is_in_reach(node, here))
            .filter_map(|node| Some((node, node.focus?)));
        let ways = others.map(|(node, number)| {
            let ahead = (middle(node, axis) - middle(here, axis)) * step;
            let aside = (middle(node, 1 - axis) - middle(here, 1 - axis)).abs();
            let other = 1 - axis;
            let is_straight = node.start[other] < end(here, other) - 1.0 && here.start[other] < end(node, other) - 1.0;
            Way { ahead, is_straight, far: ahead + aside * SIDEWAYS, to: (number, node.id) }
        });
        let ahead = ways
            .clone()
            .filter(|way| way.ahead > 1.0)
            .min_by(|a, b| b.is_straight.cmp(&a.is_straight).then(a.far.total_cmp(&b.far)));
        let last = |way: &Way| (way.is_straight, if step < 0.0 { way.to.0 as i32 } else { -(way.to.0 as i32) });
        let round = || ways.filter(|way| axis == 1 && way.ahead < -1.0).max_by_key(last);
        ahead.or_else(round).map(|way| way.to)
    }

    /// Returns whether the focus can go to an element. A row that is scrolled out of view can only be reached from its own list.
    fn is_in_reach(&self, node: &Node, from: &Node) -> bool {
        !node.outside || node.list == from.list
    }

    /// Runs after all elements are added. If the element with the focus is missing or disabled, moves the focus to the one before it, or else to the first. Returns `true` if it moved.
    pub(super) fn settle_focus(&mut self) -> bool {
        let before = (self.focus.at, self.focus.id);
        let id = self.focus.wanted.take().unwrap_or(before.1);
        let choices = self.nodes.iter().filter_map(|node| Some((node.focus?, node.id)));
        let same = choices.clone().find(|choice| choice.1 == id);
        let one_before = || choices.clone().take_while(|choice| choice.0 <= before.0).last();
        let now = same.or_else(one_before).or_else(|| choices.clone().next());
        self.focus.settled |= now.is_some(); // a list can come later, for example from a memory card
        (self.focus.at, self.focus.id) = now.unwrap_or_default();
        before != (self.focus.at, self.focus.id)
    }
}

/// The way from one element to another.
struct Way {
    ahead: f32,
    is_straight: bool,
    far: f32,
    to: (usize, Id),
}
