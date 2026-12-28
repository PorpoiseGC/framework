//! Tests that read like the game. A test starts a scene, presses buttons, and looks at the screen.
//!
//! ```ignore
//! it!("pauses", { start(Play::default()); press(START); see("Paused"); });
//! ```
use crate::prelude::*;
pub use crate::save::Card;
pub use kit_macros::it;

use crate::{
    save::Label,
    scene, state,
    state::kit,
    sys::{self, console},
};
use std::fmt::{Debug, Display};

/// Switches a fresh console on and shows a scene.
#[track_caller]
pub fn start(first: impl Scene) {
    console(|c| {
        *c = sys::Pretend::new();
    });
    state::start();
    begin(first);
}
#[track_caller]
fn begin(first: impl Scene) {
    crate::save::read(&LABEL);
    let name = std::any::type_name_of_val(&first).rsplit("::").next().unwrap();
    scene::begin(Box::new(first), name, 0);
    picture();
}
const LABEL: Label = Label { file: "test", title: "Test", icon: None };
fn picture() {
    console(|c| {
        c.words.clear();
        c.pictures.clear();
        c.models.clear();
    });
    scene::draw_all();
    crate::save::tell();
    crate::input::tell();
}
fn step() {
    kit().inputs.update(&sys::pads());
    scene::update_once();
    crate::save::look(&LABEL);
}

/// Lets the game run for so many updates; 60 are a second.
#[track_caller]
pub fn wait(updates: u32) {
    for _ in 0..updates {
        step();
    }
    picture();
}
/// Presses a button and lets go again.
#[track_caller]
pub fn press(button: Button) {
    hold(button);
    wait(2);
    release(button);
    wait(2);
}
pub fn hold(button: Button) {
    console(|c| c.pads[0].held |= button as i32);
}
pub fn release(button: Button) {
    console(|c| c.pads[0].held &= !(button as i32));
}
/// Holds the stick: `push_stick(1, 0)` is all the way to the right, and up is negative.
pub fn push_stick(x: impl Number, y: impl Number) {
    console(|c| {
        c.pads[0].x = (x.float() * 100.0) as i8;
        c.pads[0].y = (y.float() * -100.0) as i8;
    });
}
/// Switches the console off and on again. What was saved is still there.
#[track_caller]
pub fn restart(first: impl Scene) {
    let card = console(|c| core::mem::take(&mut c.card));
    console(|c| {
        let says = c.card_says;
        *c = sys::Pretend::new();
        c.card = card;
        c.card_says = says;
    });
    state::start();
    begin(first);
}
/// The memory card is not there, or full, or damaged: `with_card(Card::Full)`.
pub fn with_card(card: Card) {
    console(|c| c.card_says = card);
}
/// Puts a file on the SD card. Without any, there is no card.
pub fn with_file(path: &str, bytes: &[u8]) {
    console(|c| {
        c.files.get_or_insert_default().insert(path.to_string(), bytes.to_vec());
    });
}
/// What is on a memory card, for programs that use `kit::cards`.
pub fn with_card_files(slot: crate::cards::Slot, blocks: u32, free: u32, files: &[(&str, &str, u32, &str)]) {
    let mut text = format!("{blocks}\t{free}\n");
    for (game, name, size, title) in files {
        text += &format!("{game}\t{name}\t{size}\t{title}\t-\n");
    }
    console(|c| c.cards[slot as usize] = Some(text.into_bytes()));
}
/// Somebody opens a page of the console's own site. Look at the answer with `page()`.
pub fn visit(path: &str) {
    console(|c| c.visits.push(format!("GET {path} HTTP/1.1\r\n\r\n")));
}
/// The last page that was sent.
pub fn page() -> String {
    console(|c| c.pages.last().cloned().unwrap_or_default())
}
/// What an address on the network answers.
pub fn with_page(address: &str, bytes: &[u8]) {
    console(|c| {
        c.web.insert(address.to_string(), bytes.to_vec());
    });
}
/// Pulls the controller out.
pub fn without_controller() {
    console(|c| c.pads[0].connected = 0);
}

/// All words on the screen, one line each.
pub fn console_words() -> String {
    screen()
}
fn screen() -> String {
    console(|c| {
        if c.words.is_empty() {
            "  (no words)".into()
        } else {
            c.words.iter().map(|w| format!("  {w}")).collect::<Vec<_>>().join("\n")
        }
    })
}
/// These words are on the screen.
#[track_caller]
pub fn see(words: impl Display) {
    let words = words.to_string();
    if !console(|c| c.words.iter().any(|w| w.contains(&words))) {
        panic!("\n\"{words}\" is not on the screen. This is:\n{}\n", screen());
    }
}
#[track_caller]
pub fn dont_see(words: impl Display) {
    let words = words.to_string();
    if console(|c| c.words.iter().any(|w| w.contains(&words))) {
        panic!("\n\"{words}\" is on the screen, and should not be:\n{}\n", screen());
    }
}
/// How many of this picture are on the screen.
pub fn count(image: Image) -> usize {
    console(|c| {
        c.pictures.iter().filter(|(t, part, _)| *t == image.texture as *const _ as usize && *part == image.part).count()
    })
}
/// This sound was played.
#[track_caller]
pub fn hear(sound: Sound) {
    if !console(|c| c.sounds.iter().any(|(name, volume)| *name == sound.name && *volume > 0)) {
        panic!(
            "\nThe sound \"{}\" was not played. These were: {:?}\n",
            sound.name,
            console(|c| c.sounds.iter().map(|s| s.0).collect::<Vec<_>>())
        );
    }
}
/// The name of the scene on top.
pub fn scene() -> &'static str {
    kit().stage.name()
}
/// The scene on top, to look inside: `the::<Play>().lives`.
#[track_caller]
pub fn the<S: Scene>() -> &'static S {
    let top = kit().stage.top().expect("no scene is open");
    (top as &dyn std::any::Any).downcast_ref::<S>().unwrap_or_else(|| {
        panic!("\nThe scene on top is {}, not {}\n", scene(), std::any::type_name::<S>().rsplit("::").next().unwrap())
    })
}

/// Says what a value should be: `expect(score).to_be(3)`.
pub fn expect<T>(value: T) -> Expect<T> {
    Expect { value, not: false }
}
pub struct Expect<T> {
    value: T,
    not: bool,
}
impl<T> Expect<T> {
    /// The opposite of what follows.
    #[allow(clippy::should_implement_trait)]
    pub fn not(mut self) -> Self {
        self.not = !self.not;
        self
    }
    #[track_caller]
    fn check(self, right: bool, value: String, words: String) -> Self {
        if right == self.not {
            panic!("\nExpected {value} {}to be {words}\n", if self.not { "not " } else { "" });
        }
        self
    }
}
impl<T: Debug> Expect<T> {
    #[track_caller]
    pub fn to_be<U: Debug>(self, wanted: U) -> Self
    where
        T: PartialEq<U>,
    {
        let (right, value) = (self.value == wanted, format!("{:?}", self.value));
        self.check(right, value, format!("{wanted:?}"))
    }
}
impl<T: Number + Debug> Expect<T> {
    #[track_caller]
    pub fn to_be_above(self, low: impl Number) -> Self {
        let (right, value) = (self.value.float() > low.float(), format!("{:?}", self.value));
        self.check(right, value, format!("above {}", low.float()))
    }
    #[track_caller]
    pub fn to_be_below(self, high: impl Number) -> Self {
        let (right, value) = (self.value.float() < high.float(), format!("{:?}", self.value));
        self.check(right, value, format!("below {}", high.float()))
    }
    #[track_caller]
    pub fn to_be_near(self, wanted: impl Number) -> Self {
        let gap = (self.value.float() - wanted.float()).abs();
        let value = format!("{:?}", self.value);
        self.check(gap <= 0.01 + wanted.float().abs() * 0.001, value, format!("near {}", wanted.float()))
    }
}
