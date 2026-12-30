//! Turning values into bytes and back, the same on every machine.
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use core::fmt::{self, Display, Formatter, Write};

/// Something that can be kept. The bytes are the same on every machine.
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be saved",
    note = "numbers, bool, String, and lists and maps of those can"
)]
pub trait Saveable: Sized {
    /// What the card says about the value, so that it is never read as something else. A type of your own can have a name: `TypeName::new("Ship")`. Without one, nothing is checked.
    const TYPE: TypeName = TypeName::UNKNOWN;
    fn write(&self, to: &mut Vec<u8>);
    fn read(from: &mut &[u8]) -> Option<Self>;
}

/// The name of a type on the memory card. It is written here and does not come from the compiler, so it is the same in every build.
#[derive(Clone, Copy)]
pub struct TypeName(Name);

#[derive(Clone, Copy)]
enum Name {
    Unknown,
    Plain(&'static str),
    List(&'static TypeName),
    Array(&'static TypeName, usize),
    Map(&'static TypeName, &'static TypeName),
}

impl TypeName {
    /// Such a value is read without a check.
    pub const UNKNOWN: TypeName = TypeName(Name::Unknown);

    /// A name for a type of your own. Change it when the bytes get another meaning.
    pub const fn new(name: &'static str) -> TypeName {
        TypeName(Name::Plain(name))
    }
    /// A list of something unknown is unknown too.
    pub(super) fn is_known(&self) -> bool {
        match self.0 {
            Name::Unknown => false,
            Name::Plain(name) => !name.is_empty(),
            Name::List(item) | Name::Array(item, _) => item.is_known(),
            Name::Map(key, value) => key.is_known() && value.is_known(),
        }
    }
    /// Whether it is written like this. It asks for no memory, because a game may load a value in every frame.
    pub(super) fn is(&self, written: &str) -> bool {
        let mut left = Left(written);
        write!(left, "{self}").is_ok() && left.0.is_empty()
    }
}

impl Display for TypeName {
    fn fmt(&self, to: &mut Formatter) -> fmt::Result {
        match self.0 {
            Name::Unknown => to.write_str("?"),
            Name::Plain(name) => to.write_str(name),
            Name::List(item) => write!(to, "Vec<{item}>"),
            Name::Array(item, length) => write!(to, "[{item}; {length}]"),
            Name::Map(key, value) => write!(to, "BTreeMap<{key}, {value}>"),
        }
    }
}

/// What is left of a text after the words that were written into it. Other words are an error.
struct Left<'a>(&'a str);

impl Write for Left<'_> {
    fn write_str(&mut self, words: &str) -> fmt::Result {
        self.0 = self.0.strip_prefix(words).ok_or(fmt::Error)?;
        Ok(())
    }
}

macro_rules! plain {
    ($($kind:ty)+) => {
        $(impl Saveable for $kind {
            const TYPE: TypeName = TypeName::new(stringify!($kind));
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
    const TYPE: TypeName = TypeName::new("bool");
    fn write(&self, to: &mut Vec<u8>) {
        to.push(*self as u8);
    }
    fn read(from: &mut &[u8]) -> Option<bool> {
        Some(u8::read(from)? != 0)
    }
}

impl Saveable for usize {
    const TYPE: TypeName = TypeName::new("usize");
    fn write(&self, to: &mut Vec<u8>) {
        (*self as u32).write(to);
    }
    fn read(from: &mut &[u8]) -> Option<usize> {
        Some(u32::read(from)? as usize)
    }
}

impl<T: Saveable> Saveable for Vec<T> {
    const TYPE: TypeName = TypeName(Name::List(&T::TYPE));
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
    const TYPE: TypeName = TypeName::new("String");
    fn write(&self, to: &mut Vec<u8>) {
        self.len().write(to);
        to.extend(self.as_bytes());
    }
    fn read(from: &mut &[u8]) -> Option<String> {
        String::from_utf8(Vec::read(from)?).ok()
    }
}

impl<T: Saveable + Copy + Default, const N: usize> Saveable for [T; N] {
    const TYPE: TypeName = TypeName(Name::Array(&T::TYPE, N));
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
    const TYPE: TypeName = TypeName(Name::Map(&K::TYPE, &T::TYPE));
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
