//! What stays when the console is off. Each value has a name: `save("best", 12)`, and later `load("best", 0)`.
use crate::state::kit;
use alloc::{borrow::ToOwned, collections::BTreeMap, string::String, vec::Vec};

/// Something that can be kept. The bytes are the same on every machine.
#[diagnostic::on_unimplemented(message = "`{Self}` cannot be saved", note = "numbers, bool, String and lists of those can")]
pub trait Keep: Sized { fn write(&self, to: &mut Vec<u8>); fn read(from: &mut &[u8]) -> Option<Self>; }
macro_rules! plain { ($($kind:ty)+) => { $(impl Keep for $kind {
    fn write(&self, to: &mut Vec<u8>) { to.extend(self.to_be_bytes()); }
    fn read(from: &mut &[u8]) -> Option<$kind> { let (now, rest) = from.split_at_checked(size_of::<$kind>())?; *from = rest; Some(<$kind>::from_be_bytes(now.try_into().ok()?)) }
})+ } }
plain!(i32 u32 i16 u16 u8 i8 f32 i64 u64);
impl Keep for bool { fn write(&self, to: &mut Vec<u8>) { to.push(*self as u8); } fn read(from: &mut &[u8]) -> Option<bool> { Some(u8::read(from)? != 0) } }
impl Keep for usize { fn write(&self, to: &mut Vec<u8>) { (*self as u32).write(to); } fn read(from: &mut &[u8]) -> Option<usize> { Some(u32::read(from)? as usize) } }
impl<T: Keep> Keep for Vec<T> { fn write(&self, to: &mut Vec<u8>) { self.len().write(to); for one in self { one.write(to); } } fn read(from: &mut &[u8]) -> Option<Vec<T>> { let many = usize::read(from)?; if many > from.len() { return None; } (0..many).map(|_| T::read(from)).collect() } }
impl Keep for String { fn write(&self, to: &mut Vec<u8>) { self.len().write(to); to.extend(self.as_bytes()); } fn read(from: &mut &[u8]) -> Option<String> { String::from_utf8(Vec::read(from)?).ok() } }
impl<T: Keep + Copy + Default, const N: usize> Keep for [T; N] { fn write(&self, to: &mut Vec<u8>) { for one in self { one.write(to); } } fn read(from: &mut &[u8]) -> Option<[T; N]> { let mut all = [T::default(); N]; for one in &mut all { *one = T::read(from)?; } Some(all) } }

#[derive(Default)]
pub struct Saved { pub values: BTreeMap<String, Vec<u8>>, pub changed: bool }

/// Keeps a value under a name.
pub fn save<T: Keep>(name: &str, value: T) { let mut bytes = Vec::new(); value.write(&mut bytes); let saved = &mut kit().saved; if saved.values.get(name) != Some(&bytes) { saved.values.insert(name.to_owned(), bytes); saved.changed = true; } }
/// The value with this name, or the second one if nothing was saved yet.
pub fn load<T: Keep>(name: &str, otherwise: T) -> T { kit().saved.values.get(name).and_then(|bytes| T::read(&mut bytes.as_slice())).unwrap_or(otherwise) }
