//! The one record Porpoise keeps. A console has one of everything, so this is one thing too.
use crate::{
    antialias::Antialias,
    camera::View,
    color::{Color, GOLD, NIGHT},
    input::Inputs,
    math::Vec2,
    queue::Queue,
    save::Store,
    scene::{ScreenWords, Stage, Still},
    sound::Voices,
    sys::Piece,
    text::Pen,
};
use alloc::boxed::Box;

/// Where chance starts when nobody gives a seed.
pub const DICE: u32 = 0x2F6E_2B17;

pub struct State {
    pub stage: Stage,
    pub inputs: Inputs,
    pub queue: Queue,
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
}

/// What a picture cost. Dolphin counts these exactly, although it cannot time them.
#[derive(Default, Clone, Copy)]
pub struct Counts {
    pub batches: u32,
    /// Of pictures, words and models together.
    pub corners: u32,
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
        }
    }
}

#[cfg(all(watched, target_os = "none"))]
pub use place::end;
pub use place::{start, state};

/// Only one thread ever runs game code, and nothing holds on to the record between calls.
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
    /// Tests start many games in one program, so each gives its memory back.
    #[cfg(watched)]
    pub fn end() {
        if unsafe { !STATE.is_null() } {
            drop(unsafe { Box::from_raw(STATE) });
            unsafe { STATE = core::ptr::null_mut() };
        }
    }
}

/// On the Mac every test has a thread, and so a record, of its own.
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
