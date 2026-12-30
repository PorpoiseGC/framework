//! Finds stages that share a texture coordinate and read textures of different sizes, in a debug build.
use core::array::from_fn;

const STAGES: usize = 16;
const MAPS: usize = 8;
const COORDINATES: usize = 8;

/// What one [`draw`](super::draw) has set. What an earlier one set is unknown, and is not checked.
pub(super) struct Coordinates {
    count: usize,
    /// The coordinate and the map of each stage.
    orders: [Option<(u8, u8)>; STAGES],
    /// The size of the texture on each map.
    sizes: [Option<(u16, u16)>; MAPS],
    /// Coordinates whose size the game sets itself. They can be shared.
    by_hand: [bool; COORDINATES],
    changed: bool,
}

impl Coordinates {
    #[inline]
    pub(super) fn new() -> Coordinates {
        Coordinates {
            count: STAGES,
            orders: [None; STAGES],
            sizes: [None; MAPS],
            by_hand: [false; COORDINATES],
            changed: false,
        }
    }
    #[cfg_attr(debug_assertions, inline(never))]
    #[cfg_attr(not(debug_assertions), inline)]
    pub(super) fn stages(&mut self, count: u8) {
        if cfg!(debug_assertions) {
            self.count = count as usize;
            self.changed = true;
        }
    }
    #[cfg_attr(debug_assertions, inline(never))]
    #[cfg_attr(not(debug_assertions), inline)]
    pub(super) fn order(&mut self, stage: u8, coordinate: Option<u8>, map: Option<u8>) {
        if cfg!(debug_assertions) {
            self.orders[stage as usize] = coordinate.zip(map);
            self.changed = true;
        }
    }
    #[cfg_attr(debug_assertions, inline(never))]
    #[cfg_attr(not(debug_assertions), inline)]
    pub(super) fn texture(&mut self, map: u8, size: (u16, u16)) {
        if cfg!(debug_assertions) {
            self.sizes[map as usize] = Some(size);
            self.changed = true;
        }
    }
    #[cfg_attr(debug_assertions, inline(never))]
    #[cfg_attr(not(debug_assertions), inline)]
    pub(super) fn scale(&mut self, coordinate: u8, by_hand: bool) {
        if cfg!(debug_assertions) {
            self.by_hand[coordinate as usize] = by_hand;
            self.changed = true;
        }
    }
    /// Stops the game if two stages cannot share their coordinate.
    #[inline]
    #[track_caller]
    pub(super) fn check(&mut self) {
        if cfg!(debug_assertions) && core::mem::take(&mut self.changed) {
            self.compare();
        }
    }
    #[inline(never)]
    #[track_caller]
    fn compare(&self) {
        let read: [_; STAGES] = from_fn(|stage| {
            let (coordinate, map) = self.orders[stage].filter(|(coordinate, _)| !self.by_hand[*coordinate as usize])?;
            Some((coordinate, self.sizes[map as usize]?))
        });
        for later in 1..self.count {
            let Some((coordinate, size)) = read[later] else { continue };
            for (stage, before) in read[..later].iter().enumerate() {
                if let Some((same, other)) = before
                    && *same == coordinate
                    && *other != size
                {
                    panic!(
                        "stages {stage} and {later} share texture coordinate {coordinate}, but their textures have {}x{} and {}x{} pixels. Give each its own coordinate, or call tex_coord_scale",
                        other.0, other.1, size.0, size.1
                    );
                }
            }
        }
    }
}
