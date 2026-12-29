//! Tests in Dolphin: the program plays itself. Each picture that a test waits for is one that the TV shows, so everything is drawn, heard and saved for real. `tool/dolphin_tests.py` starts it and listens.
use crate::{
    input::{self, Button},
    save::{self, Label},
    scene::{self, Scene, Scenes},
    sound,
    state::{self, state},
    sys::{self, Pad, Pretend, console},
};
use alloc::{format, vec::Vec};
use core::fmt::Display;

const LONGEST_WORK: u32 = 600; // pictures that a card or a network may take
const LONGEST_LOOK: u32 = 6000; // pictures that the Mac may take to compare one. Dolphin can be fast
const FAILURE: &str = "@failure"; // the Mac keeps this picture and compares it with nothing

// In a film the picture stands still for so long, so that people can follow.
const BEFORE_A_BUTTON: u32 = 24;
const AFTER_A_START: u32 = 45; // and after a step
const AFTER_THE_END: u32 = 75; // here the game runs on, because nothing is tested any more

/// A test in the program. `it!` makes it, and the linker puts all of them in a row.
#[repr(C)]
pub struct Test {
    pub sentence: &'static str,
    /// The file and the line, which put the tests in the order in which people wrote them.
    pub place: (&'static str, u32),
    pub run: fn(),
}

unsafe extern "C" {
    #[link_name = "__start_porpoise_tests"]
    static FIRST: [u32; 0];
    #[link_name = "__stop_porpoise_tests"]
    static END: [u32; 0];
}

fn tests() -> &'static [Test] {
    let (first, end) = (&raw const FIRST as *const Test, &raw const END as *const Test);
    unsafe { core::slice::from_raw_parts(first, end.offset_from(first) as usize) }
}

/// How many pictures the TV has shown, which is the time in a film.
static mut SHOWN: u32 = 0;

fn moment() -> u32 {
    unsafe { SHOWN }
}

static mut LABEL: Option<&'static Label> = None;

fn label() -> &'static Label {
    unsafe { LABEL }.expect("the tests have not started")
}

/// Runs the tests that the Mac asked for, one after the other, and tells how each went. `from` is the first number, `only` a part of the sentence, and `numbers` a list such as `2,5`.
pub(crate) fn run_all(scenes: &'static Scenes) -> ! {
    unsafe { LABEL = Some(&scenes.label) };
    state::start();
    let mut tests: Vec<&Test> = tests().iter().collect();
    tests.sort_by_key(|test| test.place);
    let from = sys::argument("from").parse().unwrap_or(0);
    let only = sys::argument("only").replace('_', " "); // a setting cannot have spaces
    let numbers = sys::argument("numbers");
    let is_wanted = |number: usize| numbers.is_empty() || numbers.split(',').any(|one| one.parse() == Ok(number));
    for (number, test) in tests.into_iter().enumerate().skip(from) {
        if test.sentence.contains(&*only) && is_wanted(number) {
            run(number, test);
        }
    }
    sys::say("@test end");
    loop {
        show_picture();
    }
}

fn run(number: usize, test: &Test) {
    console(|c| *c = Pretend::new());
    sys::say(&format!("@test begin {number} {}", test.sentence));
    tell_film("begins", "");
    match sys::attempt(&mut || (test.run)()) {
        Ok(()) => sys::say("@test pass"),
        Err(place) => {
            let trouble = console(|c| core::mem::take(&mut c.trouble));
            trouble.lines().for_each(|line| sys::say(&format!("@test why {line}")));
            sys::say(&format!("@test fail {}", place.lines().last().unwrap_or("")));
            show_failure();
        }
    }
    if is_film() {
        let _ = sys::attempt(&mut || wait(AFTER_THE_END));
    }
    tell_film("ends", "");
    show_picture();
}

/// The screen at the moment when a test failed. When the game itself broke, drawing it may break again.
fn show_failure() {
    if pictures_are_saved() {
        state().queue.clear();
        let _ = sys::attempt(&mut || matches_screenshot(FAILURE));
    }
    sound::hush();
    state::start(); // what the broken one left behind is not touched again
}

/// Dolphin is much faster when it does not save each picture. Then a test that needs one runs again later.
fn pictures_are_saved() -> bool {
    !sys::argument("pictures").is_empty()
}

/// Shows a scene, on a console that knows nothing yet. What an earlier test saved is not read.
#[track_caller]
pub fn start(first: impl Scene) {
    if console(|c| core::mem::replace(&mut c.is_on, true)) {
        console(|c| *c = Pretend { is_on: true, ..Pretend::new() });
    }
    begin_again();
    scene::begin(first);
    show_picture();
    pause_film(AFTER_A_START);
}

/// Starts the program again: `restart(Title::default)`. What was saved is read from the memory card, as after switching the console on.
#[track_caller]
pub fn restart<S: Scene>(first: impl FnOnce() -> S) {
    wait_for_work();
    begin_again();
    console(|c| c.pads = Pretend::new().pads);
    if console(|c| c.has_saved && !c.card_is_pretended) {
        save::read(label());
    }
    scene::begin(first());
    show_picture();
    pause_film(AFTER_A_START);
}

fn begin_again() {
    sound::hush();
    state::end();
    state::start();
}

/// Lets the game run for so many updates; 60 are a second. A slow game, with more than one `updates_per_frame`, finishes its last frame.
#[track_caller]
pub fn wait(updates: u32) {
    let in_a_frame = console(|c| c.updates_per_frame).max(1);
    for _ in 0..updates.div_ceil(in_a_frame) {
        wait_for_work();
        state().inputs.update(&console(|c| c.pads));
        (0..in_a_frame).for_each(|_| scene::update_once());
        show_picture();
    }
}

/// Cards and networks take no time in the game, because their time is never the same.
#[track_caller]
fn wait_for_work() {
    for _ in 0..LONGEST_WORK {
        if !sys::work_beside_the_game() && !save::card_is_busy() {
            return;
        }
        show_picture();
    }
    panic!("\nThe card or the network did not answer in {} seconds\n", LONGEST_WORK / 60);
}

/// One picture on the TV, of how things are now. Returns what the real controllers do, which is how the Mac answers.
fn show_picture() -> [Pad; 4] {
    sys::still_alive();
    sys::frame_begin();
    let pads = sys::pads();
    unsafe { SHOWN += sys::tv().1 as u32 };
    console(|c| {
        c.words.clear();
        c.pictures.clear();
        c.models.clear();
    });
    scene::draw_all();
    save::look(label());
    save::wants_new_start(); // a test has no first scene, so the open one goes on
    save::tell();
    input::tell();
    crate::queue::flush();
    sys::frame_end(state().background);
    pads
}

/// The screen must look like the approved picture with this name.
#[track_caller]
pub fn matches_screenshot(name: &str) {
    if !pictures_are_saved() {
        sys::say("@test later");
        return;
    }
    sys::say(&format!("@test look {name}"));
    for answer in [true, false] {
        let mut left = LONGEST_LOOK;
        while (show_picture()[0].held != 0) != answer {
            left -= 1;
            assert!(left > 0, "\nNobody looked at the picture \"{name}\"\n");
        }
    }
}

/// What happens next, as a line under a film.
pub fn caption(what: impl Display) {
    tell_film("step", what);
    pause_film(AFTER_A_START);
}

/// In a film there is a moment before each button. The game does not run meanwhile, so the test stays the same.
pub(super) fn show_press(button: Button) {
    pause_film(BEFORE_A_BUTTON);
    if is_film() {
        tell_film("press", format_args!("{button:?}"));
    }
}

fn pause_film(pictures: u32) {
    if is_film() {
        (0..pictures).for_each(|_| _ = show_picture());
    }
}

fn is_film() -> bool {
    !sys::argument("film").is_empty()
}

/// `tool/film.py` writes these below the picture.
fn tell_film(kind: &str, what: impl Display) {
    sys::say(&format!("@film {} {kind} {what}", moment()));
}

/// What the pretend console can do and a real one cannot.
#[track_caller]
pub(super) fn only_on_the_mac(what: &str) {
    panic!("\n{what} is for tests on the Mac. In Dolphin the SD card is real, and comes from the game's card.py\n");
}
