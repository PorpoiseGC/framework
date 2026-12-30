//! Keep values on the memory card in slot A. Each value has a name: `save("best", 12)`, and later `load("best", 0)`.
//!
//! Porpoise reads the save before the first scene opens, and writes it in the background. Numbers, `bool`, `String`, lists and maps can be saved.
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

const TELL: u16 = 240; // frames that a message stays on the screen: four seconds

/// The first bytes of a save in which each value has a type. A save from Porpoise 0.1.0 starts with its number of values, which is never as high as this.
const WITH_TYPES: [u8; 4] = [0xFF, b'P', b'S', 2];

/// A value on the card.
struct Value {
    /// The name of its type, or an empty text when the type is unknown.
    kind: String,
    bytes: Vec<u8>,
    /// Whether the log already has the message that the game loads another type.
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

/// Saves a value under a name: `save("best", 12)`.
///
/// After that, [`load`] returns the new value. Porpoise writes it to the memory card in the background, after this frame. If the value is the same as before, nothing is written.
///
/// Call it when something happens, such as at the end of a level. If the card cannot be written, the value stays in memory until the console is switched off.
///
/// # Examples
/// ```ignore
/// save("best", 12);
/// save("names", vec!["Ann".to_string(), "Bo".to_string()]);
/// ```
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

/// Returns the value with this name, or `otherwise` if nothing was saved under it.
///
/// It also returns `otherwise` when the saved value has another type. A debug build then writes a message to the log. The length of an array is part of its type: `[i32; 3]` and `[i32; 4]` are two types. A value that Porpoise 0.1.0 saved has no type, so it is not checked.
///
/// # Examples
/// ```ignore
/// let best = load("best", 0);
/// let names: Vec<String> = load("names", vec![]);
/// ```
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

/// A saved value with its name and its first value.
///
/// Use it when several places of your code need the same value. A row of a menu can change it directly.
///
/// # Examples
/// ```ignore
/// const BEST: Saved<i32> = Saved::new("best", 0);
///
/// if score > BEST.load() {
///     BEST.save(score);
/// }
/// ```
#[derive(Clone, Copy)]
pub struct Saved<T> {
    name: &'static str,
    otherwise: T,
}

impl<T: Saveable + Clone> Saved<T> {
    /// Creates it from the name on the card and the value to use until something is saved.
    pub const fn new(name: &'static str, otherwise: T) -> Saved<T> {
        Saved { name, otherwise }
    }
    /// Returns the value that was saved last, or the first value. It works like [`load`].
    pub fn load(&self) -> T {
        load(self.name, self.otherwise.clone())
    }
    /// Saves a new value. It works like [`save`].
    pub fn save(&self, value: T) {
        save(self.name, value);
    }
}

/// A value that a row of a menu can change: a field of the scene, such as `&mut self.speed`, or a [`Saved`], such as `SPEED`.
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

/// The state of the save on the memory card in slot A. Get it from [`card_status`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum CardStatus {
    /// The save was read or written.
    Ready,
    /// The card has no save of this game yet.
    #[default]
    NoSave,
    /// Slot A is empty.
    Missing,
    /// The card has no room for the save, or for one more file.
    Full,
    /// The save cannot be read: it is damaged, or a newer version of Porpoise wrote it. It stays on the card until `replace_save()`.
    Damaged,
    /// Slot A has something other than a memory card.
    WrongDevice,
    /// The card reported another error.
    Failed,
    /// Porpoise is writing the save.
    Busy,
    /// The card has a save that the game has not read, because the player changed the card. It stays on the card until `read_again()` or `replace_save()`.
    Unread,
}

impl CardStatus {
    /// Returns a text for the player, or an empty text when nothing is wrong.
    ///
    /// For example, `Full` gives "The memory card is full. Nothing is kept".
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

/// All saved values, and the state of the memory card.
#[derive(Default)]
pub struct Store {
    values: BTreeMap<String, Value>,
    card: CardStatus,
    changed: bool,
    read_again: bool,
    /// Whether the next write may replace a save that is damaged or was not read.
    replace: bool,
    question: Option<Question>,
    /// The player chose to go on without saving, so Porpoise does not ask again while this card is in.
    is_answered: bool,
    /// The player chose to load another save, so the game starts again.
    start_again: bool,
    tell: u16,
    quiet: bool,
    label: Option<&'static Label>,
}

/// The file of the save, and what the console's own menu shows for it.
pub struct Label {
    pub file: &'static str,
    pub title: &'static str,
    pub icon: Option<&'static [u8]>,
}

/// Returns the state of the save on the memory card.
///
/// It changes when Porpoise reads or writes the save, and not when the player pulls the card out. Porpoise already shows problems to the player. Use this function with [`hide_card_messages`] to show them yourself.
pub fn card_status() -> CardStatus {
    state().saved.card
}

/// Hides Porpoise's messages about the memory card, and its question about a save that the game has not read.
///
/// Call it once, in `enter` of your first scene. Then show [`CardStatus::message`] yourself. When [`card_status`] is `CardStatus::Unread`, ask the player, and call [`read_again`] or [`replace_save`].
///
/// # Examples
/// ```ignore
/// use porpoise::save::{card_status, hide_card_messages};
///
/// hide_card_messages();
/// let problem = card_status().message();
/// ```
pub fn hide_card_messages() {
    state().saved.quiet = true;
    state().saved.question = None;
}

/// Returns `true` while Porpoise still has to write or read the save.
///
/// Use it to show "Do not switch off". While Porpoise asks the player about another save, it is `false`.
pub fn card_is_busy() -> bool {
    let saved = &state().saved;
    saved.question.is_none() && (saved.changed || saved.read_again || saved.card == CardStatus::Busy)
}

/// Writes all values in memory to the card again, for example after the player made room on it.
///
/// It does not replace a damaged save. If the card has a save that the game has not read, Porpoise asks the player.
pub fn save_again() {
    state().saved.changed = true;
    state().saved.is_answered = false;
}

/// Reads the save on the card again, and replaces all values in memory.
///
/// Values that were not written yet are lost. If the card has no save or cannot be read, [`load`] then returns its defaults. A scene that copied a value earlier still has the old one, and may save it. So go to your first scene as soon as [`card_is_busy`] is `false`.
pub fn read_again() {
    let saved = &mut state().saved;
    saved.read_again = true;
    saved.changed = false;
}

/// Replaces the save on the card with the values in memory.
///
/// It also replaces a save that is damaged or that the game has not read. The old save is lost, so ask the player first.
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
        saved.values = old; // the save that the player chose cannot be read, so the game keeps its own values
        saved.start_again = false;
        saved.tell = TELL;
    }
}

fn pack(values: &BTreeMap<String, Value>) -> Vec<u8> {
    let mut bytes = WITH_TYPES.to_vec();
    values.write(&mut bytes);
    bytes
}

/// Reads a save, also one from Porpoise 0.1.0. That format is the same without types, and a value gets its type when the game saves it again.
fn unpack(mut bytes: &[u8]) -> Option<BTreeMap<String, Value>> {
    if let Some(mut values) = bytes.strip_prefix(&WITH_TYPES) {
        return Saveable::read(&mut values);
    }
    let old: BTreeMap<String, Vec<u8>> = Saveable::read(&mut bytes)?;
    Some(old.into_iter().map(|(name, bytes)| (name, Value { kind: String::new(), bytes, told: false })).collect())
}

/// Checks once in each frame whether the card has finished, and then starts the next read or write.
pub(crate) fn look(label: &'static Label) {
    let saved = &mut state().saved;
    if saved.question.is_some() {
        return;
    }
    if saved.card == CardStatus::Busy {
        saved.card = sys::card_state();
        match saved.card {
            CardStatus::Busy => {
                if saved.changed && !saved.read_again {
                    write(saved, label); // waits in the engine, so it reaches the card even if the game freezes now
                }
                return;
            }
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
    } else if saved.changed {
        write(saved, label);
    }
}

fn write(saved: &mut Store, label: &Label) {
    saved.changed = false;
    sys::card_write(label, &pack(&saved.values), core::mem::take(&mut saved.replace));
    saved.card = CardStatus::Busy;
}

/// Writes the last values before the program ends. It tries three times: a write can be running, then the card may have to be read, and then values can wait.
pub(crate) fn finish() {
    let Some(label) = state().saved.label else { return };
    for _ in 0..3 {
        look(label);
        sys::card_finish();
    }
}

/// Draws the question about another save, or a problem with the card as a line at the bottom.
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

/// The player's choice for a save that the game has not read.
pub(super) enum Answer {
    Keep,
    Load,
    Replace,
}

/// Runs the question about another save once in each update. Returns `true` while it is open, and then the game pauses.
pub(crate) fn ask() -> bool {
    let saved = &mut state().saved;
    let Some(question) = &mut saved.question else { return false };
    let Some(answer) = question.update() else { return true };
    saved.question = None;
    match answer {
        Answer::Keep => {
            saved.changed = false; // the values stay in memory, and the next `save` tries again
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

/// Returns `true` once after the player loaded another save. The game then starts again, because its scenes still have old values.
pub(crate) fn wants_new_start() -> bool {
    let saved = &mut state().saved;
    !saved.read_again && core::mem::take(&mut saved.start_again)
}

/// Takes the values that a test saved before `start`, as the bytes of a save. Returns `None` if it saved nothing.
#[cfg(watched)]
pub(crate) fn take_early() -> Option<Vec<u8>> {
    let saved = &mut state().saved;
    core::mem::take(&mut saved.changed).then(|| pack(&saved.values))
}

/// Gives a new state the values from [`take_early`]. They wait for the card like every new value.
#[cfg(all(watched, target_os = "none"))]
pub(crate) fn put_back(bytes: &[u8]) {
    let saved = &mut state().saved;
    saved.values = unpack(bytes).unwrap_or_default();
    saved.changed = true;
}

/// Returns the bytes of a save that has only this value.
#[cfg(watched)]
pub(crate) fn with_one_value<T: Saveable>(name: &str, value: T) -> Vec<u8> {
    let mut bytes = Vec::new();
    value.write(&mut bytes);
    pack(&[(name.to_owned(), Value::new::<T>(bytes))].into())
}
