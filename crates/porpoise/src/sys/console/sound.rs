//! The mixer: `engine/sound.c`.
use crate::{
    sound::Sound,
    sys::{Aligned, Mix, Start},
};
use core::ptr;

const TRACK_1: i32 = 60; // the voice of track 1

/// The layout matches `engine/engine.h`.
#[repr(C)]
#[derive(Clone, Copy)]
struct EngineChannel {
    packed: *const u8,
    guesses: *const i16,
    before: [i16; 2],
}

#[repr(C)]
struct EngineStart {
    voice: i32,
    left: i32,
    right: i32,
    pitch: u32,
    length: i32,
    loop_start: i32,
    channels: i32,
    channel: [EngineChannel; 2],
    place: [u32; 2],
    plain: i32,
    low_pass: i32,
    echo: i32,
    wait: i32,
    is_music: i32,
    track: i32,
    cost: i32,
    is_paused: i32,
}

#[repr(C)]
struct EngineChange {
    voice: i32,
    left: i32,
    right: i32,
    echo: i32,
    pitch: u32,
    low_pass: i32,
    cost: i32,
}

unsafe extern "C" {
    fn eng_play(starts: *const EngineStart, count: i32);
    fn eng_voice_stop(voice: i32);
    fn eng_voice_busy(voice: i32) -> i32;
    fn eng_sound_restarts() -> u32;
    fn eng_sound_replies() -> u32;
    fn eng_sound_reloads() -> u32;
    fn eng_sound_unfinished() -> u32;
    fn eng_sound_unfinished_voice() -> i32;
    fn eng_sound_late() -> i32;
    fn eng_voice_change(change: *const EngineChange);
    fn eng_voice_pause(voice: i32, paused: i32);
    fn eng_sound_mono(mono: i32);
    fn eng_sound_is_mono() -> i32;
    fn eng_all_sounds(volume: i32, low_pass: i32);
    fn eng_sound_chip_load() -> i32;
    fn eng_sound_chip_room() -> i32;
    fn eng_sound_memory_left() -> u32;
    fn eng_sound_without_room() -> i32;
    fn eng_sound_memory_take(bytes: u32) -> u32;
    fn eng_sound_memory_give(place: u32);
    fn eng_sound_memory_write(place: u32, data: *const i16, bytes: u32);
    fn eng_track_open(guesses: *const i16, rate: i32) -> i32;
    fn eng_track_close(track: i32);
    fn eng_track_free_packs(track: i32) -> i32;
    fn eng_track_push(track: i32, packs: *const u8, count: i32);
    fn eng_track_finish(track: i32);
    fn eng_track_waiting(track: i32) -> i32;
    fn eng_track_gaps(track: i32) -> i32;
    fn eng_stream_open(rate: i32);
    fn eng_stream_close();
    fn eng_stream_free_samples() -> i32;
    fn eng_stream_push(samples: *const i16, count: i32);
    fn eng_stream_finish();
    fn eng_stream_samples_played() -> u32;
    fn eng_stream_waiting() -> i32;
    fn eng_stream_pause(paused: i32);
    fn eng_stream_volume(volume: i32);
}

fn for_engine(start: &Start) -> EngineStart {
    let Sound { channels, length, loop_start, place, .. } = start.sound;
    let Mix { volume: (left, right), echo, pitch, low_pass, cost } = start.mix;
    let channel = |side: usize| match channels.get(side) {
        Some(channel) => {
            EngineChannel { packed: channel.packed.as_ptr(), guesses: channel.guesses.as_ptr(), before: channel.before }
        }
        None => EngineChannel { packed: ptr::null(), guesses: ptr::null(), before: [0; 2] },
    };
    EngineStart {
        voice: start.voice,
        left,
        right,
        pitch,
        length: length as i32,
        loop_start: if start.repeats { loop_start.unwrap_or(0) as i32 } else { -1 },
        channels: channels.len().max(1) as i32,
        channel: [channel(0), channel(1)],
        place: [place, 0],
        plain: (place != 0) as i32,
        low_pass,
        echo,
        wait: start.wait as i32,
        is_music: (start.voice == 0) as i32,
        track: 0,
        cost: cost as i32,
        is_paused: 0,
    }
}

/// Starts all of these sounds at the same moment.
pub fn play<const N: usize>(starts: [Start; N]) {
    let starts = starts.each_ref().map(for_engine);
    unsafe { eng_play(starts.as_ptr(), N as i32) }
}

pub fn silence(voice: i32) {
    unsafe { eng_voice_stop(voice) }
}

pub fn busy(voice: i32) -> bool {
    unsafe { eng_voice_busy(voice) != 0 }
}

/// How many times the mixer reloaded its program and how many of those blocks lacked the chip's final write.
pub fn mixer_reloads() -> (u32, u32) {
    unsafe { (eng_sound_reloads(), eng_sound_unfinished()) }
}

/// The first voice without a result at the last mixer reload, or -1 if none was found.
pub fn unfinished_voice() -> i32 {
    unsafe { eng_sound_unfinished_voice() }
}

pub fn sound_recoveries() -> (u32, u32) {
    unsafe { (eng_sound_restarts(), eng_sound_replies()) }
}

/// Returns how many times the mixer was too late since the start.
pub fn sound_late() -> u32 {
    unsafe { eng_sound_late() as u32 }
}

pub fn stream_open(rate: u32) {
    unsafe { eng_stream_open(rate as i32) }
}

pub fn stream_close() {
    unsafe { eng_stream_close() }
}

pub fn stream_free_samples() -> usize {
    unsafe { eng_stream_free_samples() as usize }
}

/// Adds samples, left and right in turn. The caller must check that they fit.
pub fn stream_push(pairs: &[[i16; 2]]) {
    unsafe { eng_stream_push(pairs.as_ptr().cast(), pairs.len() as i32) }
}

pub fn stream_finish() {
    unsafe { eng_stream_finish() }
}

pub fn stream_samples_played() -> u32 {
    unsafe { eng_stream_samples_played() }
}

pub fn stream_waiting() -> usize {
    unsafe { eng_stream_waiting() as usize }
}

pub fn stream_pause(paused: bool) {
    unsafe { eng_stream_pause(paused as i32) }
}

pub fn stream_volume(volume: i32) {
    unsafe { eng_stream_volume(volume) }
}

pub fn voice_change(voice: i32, Mix { volume: (left, right), echo, pitch, low_pass, cost }: Mix) {
    unsafe { eng_voice_change(&EngineChange { voice, left, right, echo, pitch, low_pass, cost: cost as i32 }) }
}

/// Fades a voice out and keeps its position in the sound, or fades it in from there.
pub fn voice_pause(voice: i32, paused: bool) {
    unsafe { eng_voice_pause(voice, paused as i32) }
}

pub fn is_mono() -> bool {
    unsafe { eng_sound_is_mono() != 0 }
}

pub fn set_mono(mono: bool) {
    unsafe { eng_sound_mono(mono as i32) }
}

pub fn all_sounds(volume: i32, low_pass: i32) {
    unsafe { eng_all_sounds(volume, low_pass) }
}

/// The longest block since the last call as a share of its time.
pub fn chip_load() -> f32 {
    unsafe { eng_sound_chip_load() as f32 / 1000.0 }
}

/// Returns how many steps of the sound chip's program are left for voices in each block.
pub fn chip_room() -> u32 {
    unsafe { eng_sound_chip_room().max(0) as u32 }
}

/// Returns how many sounds did not play since the start, because sound memory was full.
pub fn sounds_without_room() -> u32 {
    unsafe { eng_sound_without_room() as u32 }
}

pub fn sound_memory_take(bytes: usize) -> Option<u32> {
    let place = unsafe { eng_sound_memory_take(bytes as u32) };
    (place != 0).then_some(place)
}

pub fn sound_memory_left() -> u32 {
    unsafe { eng_sound_memory_left() }
}

pub fn sound_memory_give(place: u32) {
    unsafe { eng_sound_memory_give(place) }
}

/// Copies the first `bytes`, a multiple of 32.
pub fn sound_memory_write<const N: usize>(place: u32, samples: &Aligned<[i16; N]>, bytes: usize) {
    assert!(bytes <= N * 2);
    unsafe { eng_sound_memory_write(place, samples.0.as_ptr(), bytes as u32) }
}

pub fn track_open(guesses: &[[i16; 16]; 2], rate: u32) -> Option<i32> {
    let number = unsafe { eng_track_open(guesses.as_ptr().cast(), rate as i32) };
    (number > 0).then_some(number)
}

pub fn track_close(number: i32) {
    unsafe { eng_track_close(number) }
}

pub fn track_free_packs(number: i32) -> usize {
    unsafe { eng_track_free_packs(number) as usize }
}

/// Adds packs of 16 bytes, a multiple of 4. The caller must check that they fit.
pub fn track_push(number: i32, packs: &[u8]) {
    unsafe { eng_track_push(number, packs.as_ptr(), (packs.len() / 16) as i32) }
}

/// Needs 40 free packs.
pub fn track_finish(number: i32) {
    unsafe { eng_track_finish(number) }
}

pub fn track_waiting(number: i32) -> usize {
    unsafe { eng_track_waiting(number) as usize }
}

/// Whether the last sample of a finished track was played.
pub fn track_has_ended(number: i32) -> bool {
    unsafe { eng_voice_busy(TRACK_1 - 1 + number) == 0 }
}

pub fn track_gaps(number: i32) -> u32 {
    unsafe { eng_track_gaps(number) as u32 }
}
