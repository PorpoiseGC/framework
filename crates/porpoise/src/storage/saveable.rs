//! Turning values into bytes and back, the same on every machine.
use alloc::{collections::BTreeMap, string::String, vec::Vec};

/// Something that can be kept. The bytes are the same on every machine.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be saved",
    note = "numbers, bool, String, and lists and maps of those can"
)]
pub trait Saveable: Sized {
    fn write(&self, to: &mut Vec<u8>);
    fn read(from: &mut &[u8]) -> Option<Self>;
}

macro_rules! plain {
    ($($kind:ty)+) => {
        $(impl Saveable for $kind {
            fn write(&self, to: &mut Vec<u8>) {
                to.extend(self.to_be_bytes());
            }
            fn read(from: &mut &[u8]) -> Option<$kind> {
                let (now, rest) = from.split_first_chunk()?;
                *from = rest;
                Some(<$kind>::from_be_bytes(*now))
            }
        })+
    };
}

plain!(i32 u32 i16 u16 u8 i8 f32 i64 u64);

impl Saveable for bool {
    fn write(&self, to: &mut Vec<u8>) {
        to.push(*self as u8);
    }
    fn read(from: &mut &[u8]) -> Option<bool> {
        Some(u8::read(from)? != 0)
    }
}

impl Saveable for usize {
    fn write(&self, to: &mut Vec<u8>) {
        (*self as u32).write(to);
    }
    fn read(from: &mut &[u8]) -> Option<usize> {
        Some(u32::read(from)? as usize)
    }
}

impl<T: Saveable> Saveable for Vec<T> {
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

impl Saveable for String {
    fn write(&self, to: &mut Vec<u8>) {
        self.len().write(to);
        to.extend(self.as_bytes());
    }
    fn read(from: &mut &[u8]) -> Option<String> {
        String::from_utf8(Vec::read(from)?).ok()
    }
}

impl<T: Saveable + Copy + Default, const N: usize> Saveable for [T; N] {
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

impl<K: Saveable + Ord, T: Saveable> Saveable for BTreeMap<K, T> {
    fn write(&self, to: &mut Vec<u8>) {
        self.len().write(to);
        for (key, value) in self {
            key.write(to);
            value.write(to);
        }
    }
    fn read(from: &mut &[u8]) -> Option<Self> {
        let many = usize::read(from)?;
        (0..many).map(|_| Some((K::read(from)?, T::read(from)?))).collect()
    }
}
