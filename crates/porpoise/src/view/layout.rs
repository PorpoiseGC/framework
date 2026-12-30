//! Calculates the position and size of each element, with the rules of flexbox. First every element says how large it wants to be, from the inside out. Then every box divides its space, from the outside in. Widths come first, because the height of a text depends on its width.
use super::{
    Kind, Node, Ui,
    class::{Along, Place, Size, Spread},
};
use crate::shapes::page_width;
use core::ops::Range;

const PAGE_HEIGHT: f32 = 480.0;
/// The size of a toggle's switch, in pixels.
const LAMP: [f32; 2] = [30.0, 14.0];
/// The size of a slider's bar, in pixels.
const BAR: [f32; 2] = [120.0, 6.0];
const ACROSS: usize = 0;
const DOWN: usize = 1;

impl Ui {
    pub(super) fn arrange(&mut self) {
        if self.nodes.is_empty() {
            return;
        }
        let mut lists = 0;
        for (axis, page) in [(ACROSS, page_width()), (DOWN, PAGE_HEIGHT)] {
            for at in (0..self.nodes.len()).rev() {
                self.nodes[at].size[axis] = self.wish(at, axis);
            }
            (self.nodes[0].start[axis], self.nodes[0].size[axis]) = (0.0, page);
            for at in 0..self.nodes.len() {
                self.share(at, axis);
                if self.nodes[at].style.scroll && axis == DOWN {
                    self.scroll(at, lists);
                    lists += 1;
                }
            }
        }
    }

    /// Returns the direct children of an element.
    pub(super) fn inside(&self, at: usize) -> impl Iterator<Item = usize> + Clone + '_ {
        let end = self.nodes[at].end;
        let mut next = at + 1;
        core::iter::from_fn(move || {
            let this = next;
            (this < end).then(|| next = self.nodes[this].end)?;
            Some(this)
        })
    }

    fn wish(&self, at: usize, axis: usize) -> f32 {
        let node = &self.nodes[at];
        if let Size::Dots(dots) = node.style.size[axis] {
            return dots;
        }
        let content = match &node.kind {
            Kind::Words(range) => self.size_of_words(node, range, axis),
            Kind::Picture(image) => [image.width(), image.height()][axis],
            Kind::Lamp(_) => LAMP[axis],
            Kind::Bar(_) => BAR[axis],
            Kind::Box if node.style.along as usize == axis => self.wish_in_line(at, axis),
            Kind::Box => self.inside(at).map(|part| self.nodes[part].size[axis]).fold(0.0, f32::max),
        };
        content + node.style.before[axis] + node.style.after[axis]
    }

    fn wish_in_line(&self, at: usize, axis: usize) -> f32 {
        let gap = self.nodes[at].style.gap;
        self.inside(at).map(|part| self.nodes[part].size[axis] + gap).reduce(|a, b| a + b).map_or(0.0, |sum| sum - gap)
    }

    fn size_of_words(&self, node: &Node, range: &Range<usize>, axis: usize) -> f32 {
        let (words, font) = (&self.words[range.clone()], node.style.letters);
        if axis == ACROSS {
            return font.width(format_args!("{words}"));
        }
        let lines = if node.style.truncate { 1 } else { font.lines(words, node.room(ACROSS)).count() };
        lines as f32 * font.height as f32
    }

    /// Gives the children of a box their size and position.
    fn share(&mut self, at: usize, axis: usize) {
        if self.nodes[at].kind != Kind::Box {
            return;
        }
        if self.nodes[at].style.along as usize == axis {
            self.share_in_line(at, axis);
        } else {
            self.share_side_by_side(at, axis);
        }
    }

    /// Divides the space along the line that the children are in.
    fn share_in_line(&mut self, at: usize, axis: usize) {
        let room = self.nodes[at].room(axis);
        let (mut used, mut growing, mut count) = (0.0, 0, 0);
        let mut part = at + 1;
        while part < self.nodes[at].end {
            let node = &mut self.nodes[part];
            if let Size::Share(share) = node.style.size[axis] {
                node.size[axis] = room * share;
            }
            if node.style.grow {
                growing += 1;
                if node.style.from_nothing {
                    node.size[axis] = 0.0;
                }
            }
            used += node.size[axis];
            count += 1;
            part = node.end;
        }
        let style = self.nodes[at].style;
        let left = room - used - style.gap * (count as f32 - 1.0).max(0.0);
        let more = if growing > 0 { left.max(0.0) / growing as f32 } else { 0.0 };
        let spare = if growing > 0 { 0.0 } else { left.max(0.0) };
        let (lead, between) = match style.justify {
            Spread::Start => (0.0, 0.0),
            Spread::Middle => (spare / 2.0, 0.0),
            Spread::End => (spare, 0.0),
            Spread::Between => (0.0, if count > 1 { spare / (count as f32 - 1.0) } else { 0.0 }),
        };
        let mut place = self.nodes[at].start[axis] + style.before[axis] + lead;
        let mut too_much = (-left).max(0.0);
        let mut part = at + 1;
        while part < self.nodes[at].end {
            let node = &mut self.nodes[part];
            if node.style.grow {
                node.size[axis] += more;
            }
            if node.style.truncate && axis == ACROSS {
                let less = too_much.min(node.size[axis]);
                node.size[axis] -= less;
                too_much -= less;
            }
            node.start[axis] = place;
            place += node.size[axis] + style.gap + between;
            part = node.end;
        }
    }

    /// Divides the space across the line: each child has all of it for itself.
    fn share_side_by_side(&mut self, at: usize, axis: usize) {
        let around = &self.nodes[at];
        let (room, start) = (around.room(axis), around.start[axis] + around.style.before[axis]);
        // In a stack, `justify` is horizontal and `items` vertical, so that both can be set.
        let items = match (around.style.along, around.style.justify) {
            (Along::Stack, Spread::Middle) if axis == ACROSS => Place::Middle,
            (Along::Stack, Spread::End) if axis == ACROSS => Place::End,
            _ => around.style.items,
        };
        let mut part = at + 1;
        while part < self.nodes[at].end {
            let node = &mut self.nodes[part];
            node.size[axis] = match node.style.size[axis] {
                Size::Share(share) => room * share,
                Size::Fit if items == Place::Stretch && matches!(node.kind, Kind::Box | Kind::Words(_)) => room,
                _ => node.size[axis].min(room),
            };
            let spare = room - node.size[axis];
            node.start[axis] = start
                + match items {
                    Place::Start | Place::Stretch => 0.0,
                    Place::Middle => spare / 2.0,
                    Place::End => spare,
                };
            part = node.end;
        }
    }

    /// Scrolls a list that is too long, so that the chosen row is in the middle if possible. Shows only whole rows, so that nothing has to be cut off. `number` counts the lists.
    fn scroll(&mut self, at: usize, number: usize) {
        self.lists.resize(self.lists.len().max(number + 1), 0.0);
        let top = self.nodes[at].start[DOWN] + self.nodes[at].style.before[DOWN];
        let room = self.nodes[at].room(DOWN);
        let rows = self.inside(at).map(|part| (self.nodes[part].start[DOWN] - top, self.nodes[part].size[DOWN]));
        let long = rows.clone().last().map_or(0.0, |(start, high)| start + high);
        let chosen = self.inside(at).find(|part| (*part..self.nodes[*part].end).any(|i| self.is_focused(i)));
        let middle = |part: usize| {
            let row = &self.nodes[part];
            row.start[DOWN] + row.size[DOWN] / 2.0 - top - room / 2.0
        };
        let wanted = chosen.map_or(self.lists[number], middle);
        let last = rows.clone().find(|(start, _)| *start >= long - room - 0.5).map_or(0.0, |(start, _)| start);
        let first = rows.take_while(|(start, _)| *start <= wanted.max(0.0) + 0.5).last();
        let moved = first.map_or(0.0, |(start, _)| start).min(last);
        let mut part = at + 1;
        while part < self.nodes[at].end {
            let row = &mut self.nodes[part];
            row.start[DOWN] -= moved;
            let outside = row.start[DOWN] < top - 0.5 || row.start[DOWN] + row.size[DOWN] > top + room + 0.5;
            let end = row.end;
            for node in &mut self.nodes[part..end] {
                (node.outside, node.list) = (outside, number + 1);
            }
            part = end;
        }
        self.lists[number] = moved;
        self.nodes[at].scrolled = (moved, long.max(room));
    }
}
