//! What stays when the console is off. Each value has a name: `save("best", 12)`, and later `load("best", 0)`.
use super::other_save::Question;
pub use super::saveable::{Saveable, TypeName};
use crate::{
    color::rgb,
    shapes::{page_width, rectangle},
    state::state,
    sys,
};
use alloc::{
    borrow::ToOwned,
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec::Vec,
};

const TELL: u16 = 240; // updates that trouble stays on the screen: four seconds

/// The start of a save that knows its types. One of Porpoise 0.1.0 starts with how many values it has, which is never as much as this.
const WITH_TYPES: [u8; 4] = [0xFF, b'P', b'S', 2];

/// A value on the card: what type it had, or nothing when nobody knows, and its bytes.
struct Value {
    kind: String,
    bytes: Vec<u8>,
    /// Whether the log already said that the game asks for another type.
    told: bool,
}

impl Value {
    fn new<T: Saveable>(bytes: Vec<u8>) -> Value {
        let kind = if T::TYPE.is_known() { T::TYPE.to_string() } else { String::new() };
        Value { kind, bytes, told: false }
    }
    fn is_a(&self, kind: TypeName) -> bool {
        self.kind.is_empty() || !kind.is_known() || kind.is(&self.kind)
    }
}

impl Saveable for Value {
    fn write(&self, to: &mut Vec<u8>) {
        self.kind.write(to);
        self.bytes.write(to);
    }
    fn read(from: &mut &[u8]) -> Option<Value> {
        Some(Value { kind: Saveable::read(from)?, bytes: Saveable::read(from)?, told: false })
    }
}

/// Keeps a value under a name.
pub fn save<T: Saveable>(name: &str, value: T) {
    let mut bytes = Vec::new();
    value.write(&mut bytes);
    let saved = &mut state().saved;
    let is_same = |old: &Value| old.bytes == bytes && (!T::TYPE.is_known() || T::TYPE.is(&old.kind));
    if !saved.values.get(name).is_some_and(is_same) {
        saved.values.insert(name.to_owned(), Value::new::<T>(bytes));
        saved.changed = true;
    }
}

/// The value with this name, or the second one if nothing was saved yet. The same when a value of another type was saved, and then a development build says so in its log.
pub fn load<T: Saveable>(name: &str, otherwise: T) -> T {
    let Some(value) = state().saved.values.get_mut(name) else { return otherwise };
    if !value.is_a(T::TYPE) {
        if cfg!(debug_assertions) && !core::mem::replace(&mut value.told, true) {
            sys::say(&format!(
                "\"{name}\" was saved as {} and is loaded as {}, so the game gets the value for the first start. Give a value of a new type a new name",
                value.kind,
                T::TYPE
            ));
        }
        return otherwise;
    }
    T::read(&mut value.bytes.as_slice()).unwrap_or(otherwise)
}

/// A value that is kept, with its name and what it is before anybody saved it, in one place. `const BEST: Saved<i32> = Saved::new("best", 0);`
#[derive(Clone, Copy)]
pub struct Saved<T> {
    name: &'static str,
    otherwise: T,
}

impl<T: Saveable + Clone> Saved<T> {
    /// Its name on the card, and its value until something is saved.
    pub const fn new(name: &'static str, otherwise: T) -> Saved<T> {
        Saved { name, otherwise }
    }
    /// What was saved last, or the first value.
    pub fn load(&self) -> T {
        load(self.name, self.otherwise.clone())
    }
    /// Keeps this from now on.
    pub fn save(&self, value: T) {
        save(self.name, value);
    }
}

/// What a row of a menu can change: a value of the scene, as `&mut self.speed`, or one that is kept, as `SPEED`.
pub trait Setting<T> {
    fn now(&self) -> T;
    fn change(&mut self, value: T);
}
impl<T: Copy> Setting<T> for &mut T {
    fn now(&self) -> T {
        **self
    }
    fn change(&mut self, value: T) {
        **self = value;
    }
}
impl<T: Saveable + Clone> Setting<T> for Saved<T> {
    fn now(&self) -> T {
        self.load()
    }
    fn change(&mut self, value: T) {
        self.save(value);
    }
}

/// What the memory card said last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum CardStatus {
    Ready,
    #[default]
    NoSave,
    Missing,
    Full,
    Damaged,
    WrongDevice,
    Failed,
    Busy,
    /// The card has a save of this game that was not read, because the card came in later. It is left as it is until `read_again()` or `replace_save()`.
    Unread,
}

impl CardStatus {
    /// What to tell the player, or nothing when all is well.
    pub fn message(self) -> &'static str {
        match self {
            CardStatus::Ready | CardStatus::NoSave | CardStatus::Busy => "",
            CardStatus::Missing => "No memory card in slot A. Nothing is kept",
            CardStatus::Full => "The memory card is full. Nothing is kept",
            CardStatus::Damaged => "The save is damaged. It is left as it is",
            CardStatus::WrongDevice => "Slot A does not hold a memory card",
            CardStatus::Failed => "The memory card did not answer. Nothing is kept",
            CardStatus::Unread => "This card has another save. Nothing is kept",
        }
    }
}

/// Everything that is kept, and how the memory card is doing.
#[derive(Default)]
pub struct Store {
    values: BTreeMap<String, Value>,
    card: CardStatus,
    changed: bool,
    read_again: bool,
    /// Whether the next write may replace a save that is damaged or was not read.
    replace: bool,
    question: Option<Question>,
    /// The player wants to go on without saving, so nobody asks again while this card is in.
    is_answered: bool,
    /// The player loaded another save, so the game begins again.
    start_again: bool,
    tell: u16,
    quiet: bool,
    label: Option<&'static Label>,
}

/// What the console shows about the save in its own menu.
pub struct Label {
    pub file: &'static str,
    pub title: &'static str,
    pub icon: Option<&'static [u8]>,
}

/// What the memory card said last. Porpoise already tells the player about trouble; ask this for a screen of your own.
pub fn card_status() -> CardStatus {
    state().saved.card
}

/// Leaves telling the player to the game, and also the question what to do with a save that was not read. A game that wants to save then looks for `CardStatus::Unread` and asks.
pub fn hide_card_messages() {
    state().saved.quiet = true;
    state().saved.question = None;
}

/// True while the card is being read or written, or is about to be.
pub fn card_is_busy() -> bool {
    let saved = &state().saved;
    saved.question.is_none() && (saved.changed || saved.read_again || saved.card == CardStatus::Busy)
}

/// Tries to save again, for example after the player put a card in.
pub fn save_again() {
    state().saved.changed = true;
    state().saved.is_answered = false;
}

/// Reads the card again, which also loads a save that was not read yet. What was not saved is lost. A scene that copied a value when it opened still has the old one and may save it, so go to your first scene once `card_is_busy()` is false.
pub fn read_again() {
    let saved = &mut state().saved;
    saved.read_again = true;
    saved.changed = false;
}

/// Writes over a save that is damaged, or that was not read. Ask the player first.
pub fn replace_save() {
    state().saved.replace = true;
    state().saved.changed = true;
}

pub(crate) fn read(label: &'static Label) {
    let saved = &mut state().saved;
    saved.label = Some(label);
    let mut bytes = Vec::new();
    let old = core::mem::take(&mut saved.values);
    saved.card = sys::card_read(label, &mut bytes);
    if saved.card == CardStatus::Ready {
        match unpack(&bytes) {
            Some(values) => saved.values = values,
            None => {
                saved.card = CardStatus::Damaged;
                sys::card_reject();
            }
        }
    }
    if saved.start_again && saved.card != CardStatus::Ready {
        saved.values = old; // the save that the player chose is gone, so the game goes on with its own
        saved.start_again = false;
        saved.tell = TELL;
    }
}

fn pack(values: &BTreeMap<String, Value>) -> Vec<u8> {
    let mut bytes = WITH_TYPES.to_vec();
    values.write(&mut bytes);
    bytes
}

/// Also reads what Porpoise 0.1.0 wrote, which is the same without types. Such a value gets its type when the game saves it again.
fn unpack(mut bytes: &[u8]) -> Option<BTreeMap<String, Value>> {
    if let Some(mut values) = bytes.strip_prefix(&WITH_TYPES) {
        return Saveable::read(&mut values);
    }
    let old: BTreeMap<String, Vec<u8>> = Saveable::read(&mut bytes)?;
    Some(old.into_iter().map(|(name, bytes)| (name, Value { kind: String::new(), bytes, told: false })).collect())
}

/// Once each frame: listens for the card's answer, and starts the next work when it is free.
pub(crate) fn look(label: &'static Label) {
    let saved = &mut state().saved;
    if saved.question.is_some() {
        return;
    }
    if saved.card == CardStatus::Busy {
        saved.card = sys::card_state();
        match saved.card {
            CardStatus::Busy => return,
            CardStatus::Unread if !saved.quiet && !saved.is_answered => {
                saved.question = Some(Question::default());
                return;
            }
            CardStatus::Unread => {}
            _ => saved.is_answered = false,
        }
        if !saved.card.message().is_empty() {
            saved.tell = TELL;
        }
    }
    if core::mem::take(&mut saved.read_again) {
        read(label);
    } else if core::mem::take(&mut saved.changed) {
        sys::card_write(label, &pack(&saved.values), core::mem::take(&mut saved.replace));
        saved.card = CardStatus::Busy;
    }
}

/// Before the program ends: writes what was saved a moment ago. At most one write is under way, one waits behind it, and the card may still have to be read.
pub(crate) fn finish() {
    let Some(label) = state().saved.label else { return };
    for _ in 0..3 {
        sys::card_finish();
        look(label);
    }
    sys::card_finish();
}

/// A line at the bottom for a few seconds, so trouble never passes in silence.
pub(crate) fn tell() {
    let saved = &mut state().saved;
    if let Some(question) = &saved.question {
        return question.draw();
    }
    if saved.tell == 0 {
        return;
    }
    saved.tell -= 1;
    if !saved.quiet {
        rectangle(0, 444, page_width(), 36, rgb(150, 90, 20));
        crate::center!(449, "{}", saved.card.message());
    }
}

/// What the player wants to do with a save that was not read.
pub(super) enum Answer {
    Keep,
    Load,
    Replace,
}

/// Once each update. True while the player is asked, and then the game stands still.
pub(crate) fn ask() -> bool {
    let saved = &mut state().saved;
    let Some(question) = &mut saved.question else { return false };
    let Some(answer) = question.update() else { return true };
    saved.question = None;
    match answer {
        Answer::Keep => {
            saved.changed = false; // the values stay in memory, and the next save tries again
            saved.is_answered = true;
            saved.tell = TELL;
        }
        Answer::Load => {
            read_again();
            saved.start_again = true;
        }
        Answer::Replace => replace_save(),
    }
    true
}

/// Whether the player loaded another save. The game then begins again, because its scenes still have values of the old one.
pub(crate) fn wants_new_start() -> bool {
    let saved = &mut state().saved;
    !saved.read_again && core::mem::take(&mut saved.start_again)
}

/// What a card has on which a game saved only this.
#[cfg(watched)]
pub(crate) fn with_one_value<T: Saveable>(name: &str, value: T) -> Vec<u8> {
    let mut bytes = Vec::new();
    value.write(&mut bytes);
    pack(&[(name.to_owned(), Value::new::<T>(bytes))].into())
}
