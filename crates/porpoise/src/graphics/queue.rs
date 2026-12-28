//! What waits to be sent to the graphics chip. Everything with the same picture and blend goes out in one piece.
use super::colour::Colour;
use crate::{
    math::Point,
    state::state,
    sys::{self, Blend, Texture},
};

/// Rectangles that share a picture and a blend.
pub struct Queue {
    corners: [sys::Corner; Queue::MOST],
    used: usize,
    texture: *const Texture,
    blend: Blend,
}

impl Queue {
    const MOST: usize = 4 * 256;

    pub fn new() -> Queue {
        Queue {
            corners: [sys::Corner::default(); Queue::MOST],
            used: 0,
            texture: core::ptr::null(),
            blend: Blend::Normal,
        }
    }

    /// Drops what is waiting.
    pub fn clear(&mut self) {
        self.used = 0;
    }
}

/// Adds a rectangle. Its corners go clockwise from the top left, and `part` is left, top, right and bottom in the picture.
pub(crate) fn quad(texture: &'static Texture, blend: Blend, corners: [Point; 4], part: [u16; 4], colour: Colour) {
    quad_of(texture, blend, corners, part, [colour; 4]);
}

/// The same with a colour for each corner.
pub(crate) fn quad_of(
    texture: &'static Texture, blend: Blend, corners: [Point; 4], part: [u16; 4], colours: [Colour; 4],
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
    for (((slot, corner), (u, v)), colour) in slots.iter_mut().zip(corners).zip(in_picture).zip(colours) {
        let at = corner - state.scroll;
        *slot =
            sys::Corner { x: sixteenths(at.x), y: sixteenths(at.y), colour: colour.or_accent(state.accent).0, u, v };
    }
    queue.used += 4;
}

/// Places on the screen are sent in sixteenths of a pixel, so slow things still move smoothly.
#[inline]
fn sixteenths(pixels: f32) -> i16 {
    (pixels * 16.0) as i16
}

/// Sends what is waiting if it still needs this picture, because the picture is going away.
pub(crate) fn forget(texture: *const sys::Texture) {
    let queue = &mut state().queue;
    if core::ptr::eq(queue.texture, texture) {
        flush();
        state().queue.texture = core::ptr::null();
    }
}

/// Sends what is waiting. Porpoise does this whenever something else is drawn.
pub(crate) fn flush() {
    let state = state();
    if state.queue.used == 0 {
        return;
    }
    state.counts.batches += 1;
    state.counts.corners += state.queue.used as u32;
    sys::flat(state.queue.texture, &state.queue.corners[..state.queue.used], state.queue.blend);
    state.queue.used = 0;
}
