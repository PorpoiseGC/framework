//! Draws the elements at the positions from `layout.rs`.
use super::{Kind, Node, Ui, class::Place};
use crate::{color::GRAY, graphics::draw, math::vec2, shapes::rectangle, text::write};

const BAR: f32 = 4.0; // the width of a scroll bar, in pixels

impl Ui {
    pub(super) fn draw_nodes(&self) {
        let mut at = 0;
        while let Some(node) = self.nodes.get(at) {
            if node.outside {
                at = node.end;
                continue;
            }
            self.draw_node(node);
            at += 1;
        }
        // Last, so that no row covers them.
        self.nodes.iter().filter(|node| node.style.scroll).for_each(draw_bar);
    }

    fn draw_node(&self, node: &Node) {
        let ([x, y], [width, height], style) = (node.start, node.size, &node.style);
        if let Some(color) = style.back {
            rectangle(x, y, width, height, color);
        }
        let [left, top, right, bottom] = style.lines;
        for (x, y, width, height) in [
            (x, y, left, height),
            (x, y, width, top),
            (x + width - right, y, right, height),
            (x, y + height - bottom, width, bottom),
        ] {
            if width > 0.0 && height > 0.0 {
                rectangle(x, y, width, height, style.line_color);
            }
        }
        match &node.kind {
            Kind::Words(range) => draw_words(node, &self.words[range.clone()]),
            Kind::Picture(image) => draw(image.tint(style.ink).anchor_top_left().size(width, height), vec2(x, y)),
            Kind::Lamp(on) => {
                let half = width / 2.0;
                rectangle(x, y, width, height, style.ink.fade(if *on { 0.4 } else { 0.15 }));
                rectangle(if *on { x + half } else { x }, y, half, height, style.ink.fade(if *on { 1.0 } else { 0.5 }));
            }
            Kind::Bar(full) => {
                rectangle(x, y, width, height, style.ink.fade(0.2));
                rectangle(x, y, width * full, height, style.ink);
            }
            Kind::Box => {}
        }
    }
}

fn draw_words(node: &Node, words: &str) {
    let (style, font) = (&node.style, node.style.letters);
    let (left, room) = (node.start[0] + style.before[0], node.room(0));
    let (x, side) = match style.words {
        Place::Middle => (left + room / 2.0, 0.5),
        Place::End => (left + room, 1.0),
        Place::Start | Place::Stretch => (left, 0.0),
    };
    let mut y = node.start[1] + style.before[1];
    if style.truncate {
        let (words, dots) = font.fit(words, room + 0.5);
        write(x, y, side, font, style.ink, format_args!("{words}{dots}"));
        return;
    }
    for line in font.lines(words, room + 0.5) {
        write(x, y, side, font, style.ink, format_args!("{line}"));
        y += font.height as f32;
    }
}

/// Draws a scroll bar, which shows how much of a list is on the screen, and which part.
fn draw_bar(node: &Node) {
    let (moved, content) = node.scrolled;
    let room = node.room(1);
    if content <= room + 0.5 {
        return;
    }
    let (x, y) = (node.start[0] + node.size[0] - BAR, node.start[1] + node.style.before[1]);
    rectangle(x, y, BAR, room, GRAY.fade(0.2));
    rectangle(x, y + room * moved / content, BAR, room * room / content, GRAY);
}
