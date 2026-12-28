//! The one record the kit keeps. A console has one of everything, so this is one thing too.
use crate::{
    camera::View,
    colour::{Colour, NIGHT},
    input::Inputs,
    math::Point,
    queue::Queue,
    save::Store,
    scene::{ScreenWords, Stage, Still},
    smooth::Smooth,
    sound::Voices,
    sys::Piece,
    text::Pen,
};
use alloc::boxed::Box;

pub struct Kit {
    pub stage: Stage,
    pub inputs: Inputs,
    pub queue: Queue,
    pub view: View,
    pub pen: Pen,
    pub screen_words: ScreenWords,
    pub still: Still,
    pub scroll: Point,
    pub background: Colour,
    pub wide: bool,
    pub smooth: Smooth,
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

impl Kit {
    fn new() -> Kit {
        Kit {
            stage: Stage::default(),
            inputs: Inputs::default(),
            queue: Queue::new(),
            view: View::default(),
            pen: Pen::default(),
            screen_words: ScreenWords::default(),
            still: Still::default(),
            scroll: Point::default(),
            background: NIGHT,
            wide: false,
            smooth: Smooth::default(),
            saved: Store::default(),
            voices: Voices::default(),
            dice: 0x2F6E_2B17,
            counts: Counts::default(),
        }
    }
}

#[cfg(all(watched, target_os = "none"))]
pub use place::end;
pub use place::{kit, start};

/// Only one thread ever runs game code, and nothing holds on to the record between calls.
#[cfg(target_os = "none")]
mod place {
    use super::*;
    static mut KIT: *mut Kit = core::ptr::null_mut();

    #[inline]
    pub fn kit() -> &'static mut Kit {
        unsafe { &mut *KIT }
    }
    pub fn start() {
        unsafe { KIT = Box::leak(Box::new(Kit::new())) }
    }
    /// Tests start many games in one program, so each gives its memory back.
    #[cfg(watched)]
    pub fn end() {
        if unsafe { !KIT.is_null() } {
            drop(unsafe { Box::from_raw(KIT) });
            unsafe { KIT = core::ptr::null_mut() };
        }
    }
}

/// On the Mac every test has a thread, and so a record, of its own.
#[cfg(not(target_os = "none"))]
mod place {
    use super::*;
    use core::cell::Cell;
    std::thread_local! {
        static KIT: Cell<*mut Kit> = const { Cell::new(core::ptr::null_mut()) };
    }

    pub fn kit() -> &'static mut Kit {
        if KIT.get().is_null() {
            start();
        }
        unsafe { &mut *KIT.get() }
    }
    pub fn start() {
        KIT.set(Box::leak(Box::new(Kit::new())));
    }
}
