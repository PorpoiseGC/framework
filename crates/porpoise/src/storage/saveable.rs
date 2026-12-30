//! Turns values into bytes and back. The bytes are the same on the console and on the Mac.
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use core::fmt::{self, Display, Formatter, Write};

/// A type that [`save`](super::save::save) accepts: numbers, `bool`, `String`, and lists, arrays and maps of them.
///
/// Write it for a type of your own to save that type as one value. `write` adds the bytes to a list, and `read` takes the same bytes from the front.
///
/// # Examples
/// ```ignore
/// use porpoise::save::{Saveable, TypeName};
///
/// struct Ship {
///     fuel: i32,
///     has_shield: bool,
/// }
///
/// impl Saveable for Ship {
///     const TYPE: TypeName = TypeName::new("Ship");
///
///     fn write(&self, to: &mut Vec<u8>) {
///         self.fuel.write(to);
///         self.has_shield.write(to);
///     }
///
///     fn read(from: &mut &[u8]) -> Option<Self> {
///         Some(Ship { fuel: i32::read(from)?, has_shield: bool::read(from)? })
///     }
/// }
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be saved",
    note = "numbers, bool, String, and lists and maps of those can"
)]
pub trait Saveable: Sized {
    /// The name of the type on the card. `load` compares it, so a value is never read as another type. Without a name, nothing is checked.
    const TYPE: TypeName = TypeName::UNKNOWN;
    /// Adds the bytes of this value to the end of `to`.
    fn write(&self, to: &mut Vec<u8>);
    /// Takes the bytes of one value from the front of `from`. Returns `None` if they are not such a value, and then `load` returns its default.
    fn read(from: &mut &[u8]) -> Option<Self>;
}

/// The name of a type on the memory card, for [`Saveable::TYPE`].
///
/// The name does not come from the compiler, so it is the same in every build.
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
    /// No name. Such a value is read without a check.
    pub const UNKNOWN: TypeName = TypeName(Name::Unknown);

    /// Creates a name for a type of your own: `TypeName::new("Ship")`.
    ///
    /// Use another name when `write` changes, such as `"Ship 2"`. `load` then returns its default for an old value, and does not read wrong numbers.
    pub const fn new(name: &'static str) -> TypeName {
        TypeName(Name::Plain(name))
    }
    /// Whether the type has a name. A list of a type without a name has none either.
    pub(super) fn is_known(&self) -> bool {
        match self.0 {
            Name::Unknown => false,
            Name::Plain(name) => !name.is_empty(),
            Name::List(item) | Name::Array(item, _) => item.is_known(),
            Name::Map(key, value) => key.is_known() && value.is_known(),
        }
    }
    /// Whether the name is this text. It allocates no memory, because a game may load a value in every frame.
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

/// The rest of a text, after the texts that were written into it were removed from its front. Any other text is an error.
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
