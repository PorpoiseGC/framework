//! Everything that Porpoise remembers between calls, in one struct.
use crate::{
    antialias::Antialias,
    camera::View,
    color::{Color, GOLD, NIGHT},
    gx,
    input::Inputs,
    math::Vec2,
    performance::Performance,
    queue::Queue,
    save::Store,
    scene::{ScreenWords, Stage, Still},
    sound::Voices,
    sys::Piece,
    text::Pen,
    view::Missing,
};
use alloc::{boxed::Box, vec::Vec};

/// The random seed of a test. A game on the console sets another one when it starts.
pub const DICE: u32 = 0x2F6E_2B17;

pub struct State {
    pub stage: Stage,
    pub inputs: Inputs,
    pub queue: Queue,
    /// What the vertices of `porpoise::gx` consist of.
    pub vertex_inputs: gx::Inputs,
    pub view: View,
    pub pen: Pen,
    pub screen_words: ScreenWords,
    pub still: Still,
    pub scroll: Vec2,
    pub background: Color,
    pub accent: Color,
    pub wide: bool,
    pub antialias: Antialias,
    pub saved: Store,
    pub voices: Voices,
    pub dice: u32,
    pub counts: Counts,
    pub performance: Performance,
    pub missing_elements: Vec<Missing>,
}

/// What a frame costs, for `porpoise perf`. The counts are exact in Dolphin, and its times are not.
#[derive(Default, Clone, Copy)]
pub struct Counts {
    pub batches: u32,
    /// Vertices of everything that is drawn.
    pub corners: u32,
    /// Triangles in the world, and not those of flat images and text.
    pub triangles: u32,
    pub models: u32,
    pub hidden: u32,
}

impl Counts {
    pub fn add(&mut self, piece: &Piece) {
        self.corners += piece.corners;
        self.triangles += piece.triangles;
    }
}

impl State {
    fn new() -> State {
        State {
            stage: Stage::default(),
            inputs: Inputs::default(),
            queue: Queue::new(),
            vertex_inputs: gx::Inputs::new(),
            view: View::default(),
            pen: Pen::default(),
            screen_words: ScreenWords::default(),
            still: Still::default(),
            scroll: Vec2::default(),
            background: NIGHT,
            accent: GOLD,
            wide: false,
            antialias: Antialias::default(),
            saved: Store::default(),
            voices: Voices::default(),
            dice: DICE,
            counts: Counts::default(),
            performance: Performance::default(),
            missing_elements: Vec::new(),
        }
    }
}

#[cfg(all(watched, target_os = "none"))]
pub use place::end;
pub use place::{start, state};

/// Only one thread runs game code. Do not keep what `state()` returns while a scene's own code runs, because that code reaches the state too: call `state()` again after it.
#[cfg(target_os = "none")]
mod place {
    use super::*;
    static mut STATE: *mut State = core::ptr::null_mut();

    #[inline]
    pub fn state() -> &'static mut State {
        unsafe { &mut *STATE }
    }
    pub fn start() {
        unsafe { STATE = Box::leak(Box::new(State::new())) }
    }
    /// Frees the state, because one program runs many tests.
    #[cfg(watched)]
    pub fn end() {
        if unsafe { !STATE.is_null() } {
            drop(unsafe { Box::from_raw(STATE) });
            unsafe { STATE = core::ptr::null_mut() };
        }
    }
}

/// Each test on the Mac has a thread of its own, and so a state of its own.
#[cfg(not(target_os = "none"))]
mod place {
    use super::*;
    use core::cell::Cell;
    std::thread_local! {
        static STATE: Cell<*mut State> = const { Cell::new(core::ptr::null_mut()) };
    }

    pub fn state() -> &'static mut State {
        if STATE.get().is_null() {
            start();
        }
        unsafe { &mut *STATE.get() }
    }
    pub fn start() {
        STATE.set(Box::leak(Box::new(State::new())));
    }
}
