//! The one record the kit keeps. A console has one of everything, so this is one thing too.
use crate::{colour::*, input::Inputs, model::View, scene::Stage, sys, text::Pen};
use alloc::boxed::Box;

pub struct Kit {
    pub stage: Stage,
    pub inputs: Inputs,
    pub queue: Queue,
    pub view: View,
    pub pen: Pen,
    pub scroll: crate::math::Point,
    pub saved: crate::save::Saved,
    pub dice: u32,
    pub background: Colour,
    pub voices: crate::sound::Voices,
    pub counts: Counts,
}

/// What a picture cost. Dolphin counts these exactly, although it cannot time them.
#[derive(Default, Clone, Copy)]
pub struct Counts {
    pub batches: u32,
    pub corners: u32,
    pub models: u32,
    pub hidden: u32,
}

/// Rectangles that share a picture and a blend are sent together.
pub struct Queue {
    pub corners: [sys::Corner; Queue::MOST],
    pub used: usize,
    pub texture: *const sys::Texture,
    pub blend: i32,
}
impl Queue {
    pub const MOST: usize = 4 * 256;
}

impl Kit {
    fn new() -> Kit {
        Kit {
            stage: Stage::default(),
            inputs: Inputs::default(),
            view: View::default(),
            pen: Pen::default(),
            scroll: Default::default(),
            voices: Default::default(),
            saved: Default::default(),
            counts: Counts::default(),
            queue: Queue {
                corners: [sys::Corner::default(); Queue::MOST],
                used: 0,
                texture: core::ptr::null(),
                blend: 0,
            },
            dice: 0x2F6E_2B17,
            background: NIGHT,
        }
    }
}

#[cfg(target_os = "none")]
static mut KIT: *mut Kit = core::ptr::null_mut();
/// Only one thread ever runs game code, and nothing holds on to this between calls.
#[cfg(target_os = "none")]
#[inline]
pub fn kit() -> &'static mut Kit {
    unsafe { &mut *KIT }
}
#[cfg(target_os = "none")]
pub fn start() {
    unsafe { KIT = Box::leak(Box::new(Kit::new())) }
}

#[cfg(not(target_os = "none"))]
std::thread_local! { static KIT: core::cell::Cell<*mut Kit> = const { core::cell::Cell::new(core::ptr::null_mut()) }; }
#[cfg(not(target_os = "none"))]
pub fn kit() -> &'static mut Kit {
    if KIT.get().is_null() {
        start();
    }
    unsafe { &mut *KIT.get() }
}
#[cfg(not(target_os = "none"))]
pub fn start() {
    KIT.set(Box::leak(Box::new(Kit::new())))
}
