//! What is around the console: cards, files and the network. A test puts these in before `start`.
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

/// The memory card is not there, or full, or damaged: `with_card(CardStatus::Full)`.
#[track_caller]
pub fn with_card(card: CardStatus) {
    console(|c| (c.card_state, c.card_is_pretended) = (card, true));
}

/// A game that draws too slowly: from now on so many updates go by between two frames, and the controllers are read once for all of them. 1 is a game that is fast enough, and 6 is the most that Porpoise ever does.
pub fn updates_per_frame(updates: u32) {
    assert!((1..=6).contains(&updates), "a frame has 1 to 6 updates");
    console(|c| c.updates_per_frame = updates);
}

/// Somebody puts another memory card in while the game runs. It has a save of the game from another day, with this value: `insert_other_card("best", 50)`.
#[track_caller]
pub fn insert_other_card(name: &str, value: impl Saveable) {
    only_on_the_mac("insert_other_card");
    let card = crate::save::with_one_value(name, value);
    console(|c| (c.card, c.card_state) = (card, CardStatus::Ready));
}

/// Puts a file on the SD card. Without any, there is no card.
#[track_caller]
pub fn with_file(path: &str, bytes: &[u8]) {
    only_on_the_mac("with_file");
    console(|c| {
        c.files.get_or_insert_default().insert(path.to_string(), bytes.to_vec());
    });
}

/// What is on a memory card, for programs that use `porpoise::cards`.
#[track_caller]
pub fn with_card_files(slot: Slot, blocks: u32, free: u32, files: &[(&str, &str, u32, &str)]) {
    only_on_the_mac("with_card_files");
    let line = |(game, name, size, title): &(&str, &str, u32, &str)| format!("{game}\t{name}\t{size}\t{title}\t-");
    let files = files.iter().map(line).collect();
    console(|c| c.cards[slot as usize] = Some(PretendCard { blocks, free, files }));
}

/// From now on copies and deletes on memory cards fail.
#[track_caller]
pub fn with_card_work_failing(why: FileError) {
    only_on_the_mac("with_card_work_failing");
    console(|c| c.card_work_fails = Some(why));
}

/// What the program asked the cards to do, such as `Copy ADKITHBkites`: the slot, the game and the name.
#[track_caller]
pub fn card_operations() -> Vec<String> {
    only_on_the_mac("card_operations");
    console(|c| c.card_operations.clone())
}

/// Somebody opens a page of the console's own site. Look at the answer with `page()`.
#[track_caller]
pub fn visit(path: &str) {
    only_on_the_mac("visit");
    console(|c| c.requests.push(format!("GET {path} HTTP/1.1\r\n\r\n")));
}

/// Somebody sends a form on a page: `send_form("/message", "words=Hello")`.
#[track_caller]
pub fn send_form(path: &str, form: &str) {
    only_on_the_mac("send_form");
    console(|c| c.requests.push(format!("POST {path} HTTP/1.1\r\nContent-Length: {}\r\n\r\n{form}", form.len())));
}

/// No network is found.
#[track_caller]
pub fn without_network() {
    only_on_the_mac("without_network");
    console(|c| c.without_network = true);
}

/// The last page that was sent.
#[track_caller]
pub fn page() -> String {
    only_on_the_mac("page");
    console(|c| c.pages.last().cloned().unwrap_or_default())
}

/// What an address on the network answers.
#[track_caller]
pub fn with_page(address: &str, bytes: &[u8]) {
    only_on_the_mac("with_page");
    console(|c| {
        c.web.insert(address.to_string(), bytes.to_vec());
    });
}

/// Another program ran before this one, for launchers.
#[track_caller]
pub fn with_last_program(path: &str) {
    only_on_the_mac("with_last_program");
    console(|c| c.last_program = path.to_string());
}
/// The program that was started with `start_program`.
#[track_caller]
pub fn started_program() -> Option<String> {
    only_on_the_mac("started_program");
    console(|c| c.started.clone())
}
