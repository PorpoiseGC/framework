//! Runs tests inside the real program in Dolphin. The program shows a frame for each update of a test, so everything is drawn, played and saved for real. `tool/dolphin_tests.py` starts the program and reads its log.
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

const LONGEST_WORK: u32 = 600; // frames that a card or a network may take
const LONGEST_LOOK: u32 = 6000; // frames that the Mac may take to compare a screenshot. Dolphin runs faster than a console here
const FAILURE: &str = "@failure"; // tells the Mac to keep this screenshot and compare it with nothing

// Frames that a film pauses, so that people can follow.
const BEFORE_A_BUTTON: u32 = 24;
const AFTER_A_START: u32 = 45; // and after a caption
const AFTER_THE_END: u32 = 75; // the game runs on here, because the test is over

/// A test in the program. `it!` creates it, and the linker puts all tests in one array.
#[repr(C)]
pub struct Test {
    pub sentence: &'static str,
    /// The file and the line. They sort the tests in the order of the source code.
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
    // SAFETY: the linker sets both symbols, around a section that contains only values of `Test`.
    unsafe { core::slice::from_raw_parts(first, end.offset_from(first) as usize) }
}

/// The frames that the TV has shown, which is the time in a film.
static mut SHOWN: u32 = 0;

fn moment() -> u32 {
    unsafe { SHOWN }
}

static mut LABEL: Option<&'static Label> = None;

fn label() -> &'static Label {
    unsafe { LABEL }.expect("the tests have not started")
}

/// Runs the tests that the Mac asked for, and logs the result of each.
///
/// The settings are `from`, the number of the first test, `only`, a part of the name, and `numbers`, a list such as `2,5`.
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
    begin_again(); // so that a `load` before `start` finds no value of the test before this one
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

/// Saves a screenshot of the moment when a test failed. If the game crashed, drawing it can crash again.
fn show_failure() {
    if pictures_are_saved() {
        state().queue.clear();
        let _ = sys::attempt(&mut || matches_screenshot(FAILURE));
    }
    sound::hush();
    state::start(); // the crashed game may have left its state broken, so it is not freed
}

/// Whether Dolphin saves each frame in this run. It is much faster when it does not, so a test that needs a screenshot runs again later.
fn pictures_are_saved() -> bool {
    !sys::argument("pictures").is_empty()
}

/// Opens a scene and draws it. It does not read what an earlier test saved.
#[track_caller]
pub fn start(first: impl Scene) {
    let mut early = None;
    if console(|c| core::mem::replace(&mut c.is_on, true)) {
        console(|c| *c = Pretend { is_on: true, ..Pretend::new() });
    } else {
        early = save::take_early();
    }
    begin_again();
    if let Some(early) = early {
        save::put_back(&early);
    }
    scene::begin(first);
    show_picture();
    pause_film(AFTER_A_START);
}

/// Reads the memory card again and opens a scene, as after switching the console on: `restart(Title::default)`.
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

/// Runs the game for a number of updates, with a frame for each. One second of the game is 60 updates.
///
/// After [`updates_per_frame`], the game finishes its last frame, so up to 5 more updates can run.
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

/// Waits for cards and networks between two updates, because the time that they take is different in every run.
#[track_caller]
fn wait_for_work() {
    for _ in 0..LONGEST_WORK {
        if !sys::work_beside_the_game() && !save::card_is_busy() {
            return;
        }
        show_picture();
    }
    panic!("\nThe memory card, the SD card or the network did not answer within {} seconds\n", LONGEST_WORK / 60);
}

/// Shows one frame. Returns the real controllers: the Mac presses a button there to answer.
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
    save::wants_new_start(); // a test has no list of scenes, so the open scene stays
    save::tell();
    input::tell();
    crate::queue::flush();
    sys::frame_end(state().background);
    pads
}

/// Fails the test if the screen differs from the approved screenshot with this name.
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
            assert!(left > 0, "\nThe screenshot \"{name}\" was not compared in time. Run the test again\n");
        }
    }
}

/// Sets the text below the film that `porpoise film` makes, from this moment on.
pub fn caption(what: impl Display) {
    tell_film("step", what);
    pause_film(AFTER_A_START);
}

/// Pauses a film before a button is pressed. The game does not run meanwhile, so the test stays the same.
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

/// Logs a line for `tool/film.py`, which writes the text below the film.
fn tell_film(kind: &str, what: impl Display) {
    sys::say(&format!("@film {} {kind} {what}", moment()));
}

/// Fails a test that needs something which only the simulated console on the Mac has.
#[track_caller]
pub(super) fn only_on_the_mac(what: &str) {
    panic!(
        "\n`{what}` does not work in Dolphin. Remove `in_dolphin` from this test. To put files on the SD card, use the game's card.py\n"
    );
}
