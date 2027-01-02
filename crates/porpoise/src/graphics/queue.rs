//! Collects rectangles for the graphics chip. Neighbors with the same texture and blend go out in one batch.
use super::color::Color;
use crate::{
    math::Vec2,
    state::state,
    sys::{self, Blend, Texture},
};

/// Rectangles that share a texture and a blend.
pub struct Queue {
    corners: [sys::Corner; Queue::MOST],
    used: usize,
    texture: *const Texture,
    blend: Blend,
}

impl Queue {
    const MOST: usize = 4 * 256;

    /// Returns an empty queue.
    pub fn new() -> Queue {
        Queue {
            corners: [sys::Corner::default(); Queue::MOST],
            used: 0,
            texture: core::ptr::null(),
            blend: Blend::Normal,
        }
    }

    /// Removes what is waiting, without drawing it.
    pub fn clear(&mut self) {
        self.used = 0;
    }
}

/// Adds a rectangle. Its corners go clockwise from the top left, and `part` is the left, top, right and bottom on the texture.
pub(crate) fn push_quad(texture: &'static Texture, blend: Blend, corners: [Vec2; 4], part: [u16; 4], color: Color) {
    push_quad_of(texture, blend, corners, part, [color; 4]);
}

/// Adds a rectangle with a color at each corner.
pub(crate) fn push_quad_of(
    texture: &'static Texture, blend: Blend, corners: [Vec2; 4], part: [u16; 4], colors: [Color; 4],
) {
    let state = state();
    let queue = &mut state.queue;
    if !core::ptr::eq(queue.texture, texture) || queue.blend != blend || queue.used == Queue::MOST {
        flush();
        queue.texture = texture;
        queue.blend = blend;
    }
    let [left, top, right, bottom] = part;
    let in_picture = [(left, top), (right, top), (right, bottom), (left, bottom)];
    let slots = &mut queue.corners[queue.used..queue.used + 4];
    for (((slot, corner), (u, v)), color) in slots.iter_mut().zip(corners).zip(in_picture).zip(colors) {
        let at = corner - state.scroll;
        *slot = sys::Corner { x: sixteenths(at.x), y: sixteenths(at.y), color: color.or_accent(state.accent).0, u, v };
    }
    queue.used += 4;
}

/// Returns a position on the screen in sixteenths of a pixel, so that slow things move smoothly.
#[inline]
fn sixteenths(pixels: f32) -> i16 {
    (pixels * 16.0) as i16
}

/// Sends what is waiting if it uses this texture, because the texture is about to be removed.
pub(crate) fn forget(texture: *const sys::Texture) {
    let queue = &mut state().queue;
    if core::ptr::eq(queue.texture, texture) {
        flush();
        state().queue.texture = core::ptr::null();
    }
}

/// Sends what is waiting. Porpoise calls it before it draws anything else.
pub(crate) fn flush() {
    let state = state();
    if state.queue.used == 0 {
        return;
    }
    state.counts.batches += 1;
    state.counts.corners += state.queue.used as u32;
    state.vertex_inputs.forget();
    sys::flat(state.queue.texture, &state.queue.corners[..state.queue.used], state.queue.blend);
    state.queue.used = 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{color::*, math::vec2, prelude::*, testing::*};
    use alloc::vec::Vec;

    static STONE: Texture = Texture::PLAIN;
    static WATER: Texture = Texture { width: 8, ..Texture::PLAIN };

    /// Draws one frame with only this function, and returns what the chip was sent.
    fn drawn(with: fn()) -> Vec<(usize, Vec<sys::Corner>)> {
        struct Shown(fn());
        impl Scene for Shown {
            fn draw(&self) {
                self.0();
                flush();
            }
        }
        start(Shown(with));
        sys::console(|c| c.sent.clone())
    }
    fn square(texture: &'static Texture, x: i32) {
        let corners = [vec2(x, 0), vec2(x + 8, 0), vec2(x + 8, 8), vec2(x, 8)];
        push_quad(texture, Blend::Normal, corners, [1, 2, 3, 4], RED);
    }
    /// Returns the left edge, the right edge and the top of each line of text, in pixels.
    fn lines(with: fn()) -> Vec<(i16, i16, i16)> {
        let mut lines: Vec<(i16, i16, i16)> = Vec::new();
        for letter in drawn(with).iter().flat_map(|(_, corners)| corners.chunks(4)) {
            let (left, right, top) = (letter[0].x / 16, letter[2].x / 16, letter[0].y / 16);
            match lines.last_mut().filter(|line| (line.2 - top).abs() < 15) {
                Some(line) => *line = (line.0.min(left), line.1.max(right), line.2),
                None => lines.push((left, right, top)),
            }
        }
        lines
    }

    it!("sends each corner with its place in the texture and its color", {
        let sent = drawn(|| square(&STONE, 10));
        let corners: Vec<_> = sent[0].1.iter().map(|c| (c.x, c.y, c.u, c.v, c.color)).collect();
        expect(corners).to_be(vec![
            (160, 0, 1, 2, RED.0),
            (288, 0, 3, 2, RED.0),
            (288, 128, 3, 4, RED.0),
            (160, 128, 1, 4, RED.0),
        ]);
    });
    it!("keeps the order of what is drawn, and sends what shares a texture together", {
        let sent = drawn(|| {
            square(&STONE, 0);
            square(&STONE, 10);
            square(&WATER, 20);
            square(&STONE, 30);
        });
        let (stone, water) = (&raw const STONE as usize, &raw const WATER as usize);
        let found: Vec<_> =
            sent.iter().map(|(texture, corners)| (*texture, corners.len(), corners[0].x / 16)).collect();
        expect(found).to_be(vec![(stone, 8, 0), (water, 4, 20), (stone, 4, 30)]);
    });
    it!("loses nothing when more is drawn than it can hold", {
        let sent = drawn(|| (0..1000).for_each(|x| square(&STONE, x)));
        let places: Vec<_> = sent.iter().flat_map(|(_, corners)| corners.chunks(4)).map(|c| c[0].x / 16).collect();
        expect(places == (0..1000).collect::<Vec<i16>>()).to_be(true);
    });
    it!("writes words from a place, up to a place and around the middle", {
        let from = lines(|| crate::text!(100, 50, "HHHH"))[0];
        let to = lines(|| crate::right!(100, 50, "HHHH"))[0];
        let middle = lines(|| crate::center!(50, "HHHH"))[0];
        let near = |a: i16, b: i16| expect((a - b).abs() <= 3).to_be(true);
        near(from.0, 100);
        near(to.1, 100);
        near(middle.0 + middle.1, 640);
        expect(from.1 - from.0 > 30).to_be(true);
    });
    it!("breaks a line between two words, and in a word only when it is wider than the line", {
        let small = &crate::text::SMALL;
        let width = small.width(format_args!("HHHH HHHH H"));
        let cut = |words| small.lines(words, width).collect::<Vec<_>>();
        expect(cut("HHHH HHHH HHHH HHHH")).to_be(vec!["HHHH HHHH", "HHHH HHHH"]);
        expect(cut("HHHH\n HHHH")).to_be(vec!["HHHH", "HHHH"]);
        expect(cut("HHHHHHHHHHHHHHHHHH").len()).to_be(2);
    });
    it!("cuts a paragraph into lines that are not too wide, below each other", {
        let lines = lines(|| {
            crate::text::paragraph(50, 100, 200, "HHHH HHHH HHHH HHHH HHHH HHHH HHHHHHHHHHHHHHHHHHHHHHHHHHHHHH");
        });
        expect(lines.len() > 3).to_be(true);
        for (line, next) in lines.iter().zip(&lines[1..]) {
            expect(next.2 - line.2).to_be(crate::text::SMALL.height as i16);
        }
        for (left, right, _) in lines {
            expect(left >= 50 && right <= 252).to_be(true);
        }
    });
}
