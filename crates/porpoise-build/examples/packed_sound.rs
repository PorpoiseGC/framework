//! Prints a packed sound for `tool/check_mixer.py`, which plays it through the engine's own mixer.
use porpoise_build::{Packed, pack_samples};

const LENGTH: usize = 700;
const LOOP_START: usize = 280; // where a pack begins

fn main() {
    // It bends all the time, so a wrong guess is heard at once. After the end it goes on as at the start of the repeat.
    let turn = std::f32::consts::TAU / (LENGTH - LOOP_START) as f32;
    let wave = |i: usize| (i as f32 * turn * 5.0).sin() * 9000.0 + (i as f32 * turn * 12.0).sin() * 3000.0;
    let samples: Vec<i16> = (0..LENGTH).map(|i| wave(i) as i16).collect();
    let Packed { bytes, guesses, before } = pack_samples(&samples, LOOP_START);
    println!("enum {{ LENGTH = {LENGTH}, LOOP_START = {LOOP_START} }};");
    println!("static const int16_t original[] = {{{}}};", list(&samples));
    println!("static const uint8_t packed[] = {{{}}};", list(&bytes));
    println!("static const int16_t guesses[] = {{{}}};", list(&guesses));
    println!("static const int16_t before[] = {{{}}};", list(&before));
}

fn list<T: ToString>(numbers: &[T]) -> String {
    numbers.iter().map(T::to_string).collect::<Vec<_>>().join(", ")
}
