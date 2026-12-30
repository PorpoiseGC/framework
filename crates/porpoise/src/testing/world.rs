//! Set up cards, files and the network for a test. Call these functions before `start`, unless their text says otherwise.
use super::only_on_the_mac;
use crate::{
    cards::Slot,
    files::FileError,
    save::{CardStatus, Saveable},
    sys::{PretendCard, console},
};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

/// Sets the state of the memory card in slot A: `with_card(CardStatus::Full)`.
///
/// Use `Missing`, `Full`, `Damaged` or `WrongDevice`. Without this call, the card works and has no save. Works in Dolphin too.
#[track_caller]
pub fn with_card(card: CardStatus) {
    console(|c| (c.card_state, c.card_is_pretended) = (card, true));
}

/// Makes the game slow: from now on, it runs this many updates for each frame.
///
/// `updates` is from 1, a game that is fast enough, to 6, the most that Porpoise runs for one frame. The controllers are read once for each frame. Call it after `start`. `restart` sets the number back to 1.
///
/// # Panics
/// Panics if `updates` is not from 1 to 6.
pub fn updates_per_frame(updates: u32) {
    assert!((1..=6).contains(&updates), "updates_per_frame takes a number from 1 to 6, and this is {updates}");
    console(|c| c.updates_per_frame = updates);
}

/// Puts another memory card into slot A while the game runs: `insert_other_card("best", 50)`.
///
/// The card has a save of this game with only this value, and the game has not read that save. Call it after `start`. Does not work in Dolphin.
#[track_caller]
pub fn insert_other_card(name: &str, value: impl Saveable) {
    only_on_the_mac("insert_other_card");
    let card = crate::save::with_one_value(name, value);
    console(|c| (c.card, c.card_state) = (card, CardStatus::Ready));
}

/// Puts a file on the SD card: `with_file("music/song.wav", b"RIFF")`.
///
/// Call it once for each file. A test without files has no SD card. Does not work in Dolphin.
#[track_caller]
pub fn with_file(path: &str, bytes: &[u8]) {
    only_on_the_mac("with_file");
    console(|c| {
        c.files.get_or_insert_default().insert(path.to_string(), bytes.to_vec());
    });
}

/// Puts a memory card with files into a slot, for programs that use `porpoise::cards`.
///
/// `blocks` is the size of the card, and `free` is what is left, in blocks of 8 KB. Each file has the code of its game, its name, its size in blocks and its title. Does not work in Dolphin.
///
/// # Examples
/// ```ignore
/// use porpoise::{cards::Slot, testing::with_card_files};
///
/// with_card_files(Slot::A, 59, 55, &[("DKITHB", "kites", 4, "Paper Kites")]);
/// ```
#[track_caller]
pub fn with_card_files(slot: Slot, blocks: u32, free: u32, files: &[(&str, &str, u32, &str)]) {
    only_on_the_mac("with_card_files");
    let line = |(game, name, size, title): &(&str, &str, u32, &str)| format!("{game}\t{name}\t{size}\t{title}\t-");
    let files = files.iter().map(line).collect();
    console(|c| c.cards[slot as usize] = Some(PretendCard { blocks, free, files }));
}

/// Makes every later copy and delete on a memory card fail with this error. Does not work in Dolphin.
#[track_caller]
pub fn with_card_work_failing(why: FileError) {
    only_on_the_mac("with_card_work_failing");
    console(|c| c.card_work_fails = Some(why));
}

/// Returns the copies and deletes that the program asked for, in their order.
///
/// Each is a text such as `Copy ADKITHBkites`: the slot, the code of the game and the name of the file. Does not work in Dolphin.
#[track_caller]
pub fn card_operations() -> Vec<String> {
    only_on_the_mac("card_operations");
    console(|c| c.card_operations.clone())
}

/// Opens a page of the program's `WebServer`, as a browser does: `visit("/")`.
///
/// Let the program answer with `wait(2)`, and then read the answer with [`page`]. Does not work in Dolphin.
#[track_caller]
pub fn visit(path: &str) {
    only_on_the_mac("visit");
    console(|c| c.requests.push(format!("GET {path} HTTP/1.1\r\n\r\n")));
}

/// Sends a form to the program's `WebServer`: `send_form("/message", "text=Hello")`.
///
/// `form` has the fields as a browser sends them: `name=Ann&age=7`. Read the answer with [`page`]. Does not work in Dolphin.
#[track_caller]
pub fn send_form(path: &str, form: &str) {
    only_on_the_mac("send_form");
    console(|c| c.requests.push(format!("POST {path} HTTP/1.1\r\nContent-Length: {}\r\n\r\n{form}", form.len())));
}

/// Removes the network, so `fetch` answers `FileError::NoNetwork`. Does not work in Dolphin.
#[track_caller]
pub fn without_network() {
    only_on_the_mac("without_network");
    console(|c| c.without_network = true);
}

/// Returns the last answer of the program's `WebServer`, or an empty text if there was none. Does not work in Dolphin.
#[track_caller]
pub fn page() -> String {
    only_on_the_mac("page");
    console(|c| c.pages.last().cloned().unwrap_or_default())
}

/// Sets what `fetch` gets from an address. Every other address answers `FileError::NotFound`. Does not work in Dolphin.
#[track_caller]
pub fn with_page(address: &str, bytes: &[u8]) {
    only_on_the_mac("with_page");
    console(|c| {
        c.web.insert(address.to_string(), bytes.to_vec());
    });
}

/// Sets what `last_program` returns, as if this program had run before. For launchers. Does not work in Dolphin.
#[track_caller]
pub fn with_last_program(path: &str) {
    only_on_the_mac("with_last_program");
    console(|c| c.last_program = path.to_string());
}
/// Returns the program that the code started with `start_program` or `start_program_with_back_buttons`, or `None` if it started none. Does not work in Dolphin.
#[track_caller]
pub fn started_program() -> Option<String> {
    only_on_the_mac("started_program");
    console(|c| c.started.clone())
}
