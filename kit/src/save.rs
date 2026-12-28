//! What stays when the console is off. Each value has a name: `save("best", 12)`, and later `load("best", 0)`.
use crate::{state::kit, sys};
use alloc::{borrow::ToOwned, collections::BTreeMap, string::String, vec::Vec};

/// Something that can be kept. The bytes are the same on every machine.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be saved",
    note = "numbers, bool, String and lists of those can"
)]
pub trait Keep: Sized {
    fn write(&self, to: &mut Vec<u8>);
    fn read(from: &mut &[u8]) -> Option<Self>;
}
macro_rules! plain { ($($kind:ty)+) => { $(impl Keep for $kind {
    fn write(&self, to: &mut Vec<u8>) { to.extend(self.to_be_bytes()); }
    fn read(from: &mut &[u8]) -> Option<$kind> { let (now, rest) = from.split_at_checked(size_of::<$kind>())?; *from = rest; Some(<$kind>::from_be_bytes(now.try_into().ok()?)) }
})+ } }
plain!(i32 u32 i16 u16 u8 i8 f32 i64 u64);
impl Keep for bool {
    fn write(&self, to: &mut Vec<u8>) {
        to.push(*self as u8);
    }
    fn read(from: &mut &[u8]) -> Option<bool> {
        Some(u8::read(from)? != 0)
    }
}
impl Keep for usize {
    fn write(&self, to: &mut Vec<u8>) {
        (*self as u32).write(to);
    }
    fn read(from: &mut &[u8]) -> Option<usize> {
        Some(u32::read(from)? as usize)
    }
}
impl<T: Keep> Keep for Vec<T> {
    fn write(&self, to: &mut Vec<u8>) {
        self.len().write(to);
        for one in self {
            one.write(to);
        }
    }
    fn read(from: &mut &[u8]) -> Option<Vec<T>> {
        let many = usize::read(from)?;
        if many > from.len() {
            return None;
        }
        (0..many).map(|_| T::read(from)).collect()
    }
}
impl Keep for String {
    fn write(&self, to: &mut Vec<u8>) {
        self.len().write(to);
        to.extend(self.as_bytes());
    }
    fn read(from: &mut &[u8]) -> Option<String> {
        String::from_utf8(Vec::read(from)?).ok()
    }
}
impl<T: Keep + Copy + Default, const N: usize> Keep for [T; N] {
    fn write(&self, to: &mut Vec<u8>) {
        for one in self {
            one.write(to);
        }
    }
    fn read(from: &mut &[u8]) -> Option<[T; N]> {
        let mut all = [T::default(); N];
        for one in &mut all {
            *one = T::read(from)?;
        }
        Some(all)
    }
}

/// What the memory card said last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Card {
    Fine,
    #[default]
    NoSave,
    Missing,
    Full,
    Damaged,
    NotACard,
    Failed,
    Busy,
}
impl Card {
    /// What to tell the player, or nothing when all is well.
    pub fn trouble(self) -> &'static str {
        match self {
            Card::Fine | Card::NoSave | Card::Busy => "",
            Card::Missing => "No memory card in slot A. Nothing is kept",
            Card::Full => "The memory card is full. Nothing is kept",
            Card::Damaged => "The save is damaged. It is left as it is",
            Card::NotACard => "Slot A does not hold a memory card",
            Card::Failed => "The memory card did not answer. Nothing is kept",
        }
    }
}

#[derive(Default)]
pub struct Saved {
    pub values: BTreeMap<String, Vec<u8>>,
    pub changed: bool,
    pub card: Card,
    anyway: bool,
    told: u16,
    quiet: bool,
    reread: bool,
}
pub struct Label {
    pub file: &'static str,
    pub title: &'static str,
    pub icon: Option<&'static [u8]>,
}

/// What the memory card said last. The kit already tells the player about trouble; ask this for a screen of your own.
pub fn card() -> Card {
    kit().saved.card
}
/// Leaves telling the player to the game.
pub fn card_trouble_is_mine() {
    kit().saved.quiet = true;
}
/// True while the card is being read or written, or is about to be.
pub fn card_is_busy() -> bool {
    let saved = &kit().saved;
    saved.changed || saved.reread || saved.card == Card::Busy
}
/// Tries to save again, for example after the player put a card in.
pub fn save_again() {
    kit().saved.changed = true;
}
/// Reads the card again. What was not saved yet is lost.
pub fn read_again() {
    let saved = &mut kit().saved;
    saved.reread = true;
    saved.changed = false;
}
/// Writes over a damaged save. Ask the player first.
pub fn save_over_damaged() {
    kit().saved.anyway = true;
    kit().saved.changed = true;
}

pub(crate) fn read(label: &Label) {
    let saved = &mut kit().saved;
    let mut bytes = Vec::new();
    saved.card = sys::card_read(label, &mut bytes);
    if saved.card == Card::Fine {
        match BTreeMap::take(&bytes) {
            Some(values) => saved.values = values,
            None => saved.card = Card::Damaged,
        }
    }
}
trait Take: Sized {
    fn take(bytes: &[u8]) -> Option<Self>;
}
impl Take for BTreeMap<String, Vec<u8>> {
    fn take(mut bytes: &[u8]) -> Option<Self> {
        let many = usize::read(&mut bytes)?;
        (0..many).map(|_| Some((String::read(&mut bytes)?, Vec::read(&mut bytes)?))).collect()
    }
}
/// Once each picture: starts writing when something changed, and listens for the answer.
pub(crate) fn look(label: &Label) {
    let saved = &mut kit().saved;
    if saved.reread && saved.card != Card::Busy {
        saved.reread = false;
        saved.values.clear();
        read(label);
        return;
    }
    if saved.card == Card::Busy {
        saved.card = sys::card_state();
        if !saved.card.trouble().is_empty() {
            saved.told = 240;
        }
    }
    if saved.changed && saved.card != Card::Busy {
        saved.changed = false;
        let mut bytes = Vec::new();
        saved.values.len().write(&mut bytes);
        for (name, value) in &saved.values {
            name.write(&mut bytes);
            value.write(&mut bytes);
        }
        sys::card_write(label, &bytes, saved.anyway);
        saved.anyway = false;
        saved.card = Card::Busy;
    }
}
/// A line at the bottom for a few seconds, so trouble never passes in silence.
pub(crate) fn tell() {
    let saved = &mut kit().saved;
    if saved.told == 0 {
        return;
    }
    saved.told -= 1;
    if saved.quiet {
        return;
    }
    crate::draw::rectangle(0, 444, 640, 36, crate::colour::rgb(150, 90, 20));
    crate::center!(449, "{}", saved.card.trouble());
}

/// Keeps a value under a name.
pub fn save<T: Keep>(name: &str, value: T) {
    let mut bytes = Vec::new();
    value.write(&mut bytes);
    let saved = &mut kit().saved;
    if saved.values.get(name) != Some(&bytes) {
        saved.values.insert(name.to_owned(), bytes);
        saved.changed = true;
    }
}
/// The value with this name, or the second one if nothing was saved yet.
pub fn load<T: Keep>(name: &str, otherwise: T) -> T {
    kit().saved.values.get(name).and_then(|bytes| T::read(&mut bytes.as_slice())).unwrap_or(otherwise)
}
