//! The mixer: `engine/sound.c`.
use crate::sound::{Sound, Start};
use core::ptr;

/// As in `engine/engine.h`.
#[repr(C)]
#[derive(Clone, Copy)]
struct EngineTrack {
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
    repeat_from: i32,
    tracks: i32,
    track: [EngineTrack; 2],
}

unsafe extern "C" {
    fn eng_play(starts: *const EngineStart, count: i32);
    fn eng_voice_volume(voice: i32, left: i32, right: i32);
    fn eng_voice_stop(voice: i32);
    fn eng_voice_busy(voice: i32) -> i32;
    fn eng_sound_late() -> i32;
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
    let Sound { tracks, length, repeat_from, .. } = start.sound;
    let track = |side: usize| match tracks.get(side) {
        Some(track) => {
            EngineTrack { packed: track.packed.as_ptr(), guesses: track.guesses.as_ptr(), before: track.before }
        }
        None => EngineTrack { packed: ptr::null(), guesses: ptr::null(), before: [0; 2] },
    };
    EngineStart {
        voice: start.voice,
        left: start.volume.0,
        right: start.volume.1,
        pitch: start.pitch,
        length: length as i32,
        repeat_from: if start.repeats { repeat_from.unwrap_or(0) as i32 } else { -1 },
        tracks: tracks.len() as i32,
        track: [track(0), track(1)],
    }
}

/// All of them begin at the same moment.
pub fn play<const N: usize>(starts: [Start; N]) {
    let starts = starts.each_ref().map(for_engine);
    unsafe { eng_play(starts.as_ptr(), N as i32) }
}

pub fn volume(voice: i32, (left, right): (i32, i32)) {
    unsafe { eng_voice_volume(voice, left, right) }
}

pub fn silence(voice: i32) {
    unsafe { eng_voice_stop(voice) }
}

pub fn busy(voice: i32) -> bool {
    unsafe { eng_voice_busy(voice) != 0 }
}

/// How often the mixer came too late, since the start.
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

/// Left and right in turn. The caller has looked whether they fit.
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
