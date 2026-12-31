//! Tests of the test functions: they must fail when they should, and say what is wrong.
use super::*;
use crate::{
    input::{player, rumble_player},
    prelude::*,
    sound::Sound,
};
use core::fmt::Display;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Returns the message of a check that must fail.
#[track_caller]
fn why(check: impl FnOnce()) -> String {
    let problem = catch_unwind(AssertUnwindSafe(check)).expect_err("this check should have failed");
    let words = problem.downcast::<String>().map(|words| *words);
    words.unwrap_or_else(|other| other.downcast_ref::<&str>().expect("a panic has words").to_string())
}

#[track_caller]
fn expect_words(message: String, words: impl Display) {
    assert!(message.contains(&words.to_string()), "\"{words}\" is missing in: {message}");
}

const fn sound(name: &'static str) -> Sound {
    Sound { channels: &[], length: 1, rate: 48_000, loop_start: None, name, place: 0 }
}
const BEEP: Sound = sound("BEEP");
const BOOM: Sound = sound("BOOM");
const TUNE: Sound = sound("TUNE");

struct Talk;
impl Scene for Talk {
    fn enter(&mut self) {
        play_music(TUNE);
    }
    fn update(&mut self) {
        if just_pressed(A) {
            play(BEEP);
        }
        if just_pressed(B) {
            play_with(BOOM, 0.0, 1.0);
        }
    }
    fn draw(&self) {
        crate::text!(20, 20, "Stars 12");
        crate::text!(20, 60, "Lives 3");
    }
}
struct Other;
impl Scene for Other {
    fn draw(&self) {}
}

it!("finds words that are on the screen, and shows the screen when they are not", {
    start(Talk);
    see("Stars");
    see("tars 1");
    dont_see("Coins");

    let message = why(|| see("Coins"));
    expect_words(message.clone(), "\"Coins\" is not on the screen");
    expect_words(message.clone(), "  Stars 12\n  Lives 3");

    let message = why(|| dont_see("Lives"));
    expect_words(message.clone(), "\"Lives\" is on the screen, and should not be");
    expect_words(message, "  Stars 12\n  Lives 3");
});

it!("does not find words that begin on one line and end on another", {
    start(Talk);
    expect_words(why(|| see("Stars 12\nLives 3")), "is not on the screen");
});

it!("says so when there are no words at all", {
    start(Other);
    expect_words(why(|| see("Stars")), "(no text)");
});

it!("hears only a sound that was played loud enough to be heard", {
    start(Talk);
    expect_words(why(|| hear(BEEP)), "The sound \"BEEP\" was not played. These were: []");
    press(A);
    hear(BEEP);
    press(B);
    let message = why(|| hear(BOOM));
    expect_words(message.clone(), "The sound \"BOOM\" was not played");
    expect_words(message, "BEEP");
    expect((times_heard(BEEP), times_heard(BOOM))).to_be((1, 1));
});

it!("hears only the music that plays now", {
    start(Talk);
    hear_music(TUNE);
    expect_words(why(|| hear_music(BEEP)), "Expected the music \"BEEP\". Playing: TUNE");
});

it!("says which scene is on top when a test asks for another", {
    start(Talk);
    current_scene::<Talk>();
    expect_words(why(|| _ = current_scene::<Other>()), "The scene on top is Talk, not Other");
    expect_words(why(|| _ = current_scene_mut::<Other>()), "The scene on top is Talk, not Other");
});

it!("says which controller port does not exist", {
    for number in [0, 5] {
        expect_words(why(|| _ = player(number)), format!("there is no controller port {number}"));
        expect_words(why(|| rumble_player(number, 1.0, 1)), format!("there is no controller port {number}"));
    }
});

it!("compares two values", {
    expect(3).to_be(3);
    expect(3).not().to_be(4);
    expect_words(why(|| _ = expect(3).to_be(4)), "Expected 3 to be 4");
    expect_words(why(|| _ = expect(3).not().to_be(3)), "Expected 3 not to be 3");
});

it!("compares with a limit, which itself is not above or below", {
    expect(3.5).to_be_greater_than(3).to_be_less_than(4);
    expect_words(why(|| _ = expect(3).to_be_greater_than(3)), "Expected 3 to be greater than 3");
    expect_words(why(|| _ = expect(3).to_be_less_than(3)), "Expected 3 to be less than 3");
    expect_words(why(|| _ = expect(3).not().to_be_less_than(4)), "Expected 3 not to be less than 4");
});

it!("allows decimals a hundredth, and a thousandth of large ones", {
    expect(1.0).to_be_close_to(1.009);
    expect(1000.0).to_be_close_to(1000.9);
    expect_words(why(|| _ = expect(1.0).to_be_close_to(1.02)), "Expected 1.0 to be close to 1.02");
    expect_words(why(|| _ = expect(1000.0).to_be_close_to(1002)), "Expected 1000.0 to be close to 1002");
    expect_words(why(|| _ = expect(1.0).not().to_be_close_to(1)), "Expected 1.0 not to be close to 1");
});

it!("never passes for a number that is none", {
    for check in [
        || _ = expect(f32::NAN).to_be(f32::NAN),
        || _ = expect(f32::NAN).to_be_close_to(f32::NAN),
        || _ = expect(f32::NAN).to_be_greater_than(0),
        || _ = expect(f32::NAN).to_be_less_than(0),
    ] {
        expect_words(why(check), "Expected NaN to be");
    }
});
