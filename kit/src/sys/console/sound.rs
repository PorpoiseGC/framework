//! The sound chip: `engine/sound.c`.

unsafe extern "C" {
    fn eng_play(voice: i32, samples: *const u8, bytes: u32, rate: i32, left: i32, right: i32, forever: i32);
    fn eng_voice_volume(voice: i32, left: i32, right: i32);
    fn eng_voice_stop(voice: i32);
    fn eng_voice_busy(voice: i32) -> i32;
    fn eng_stream_open(rate: i32);
    fn eng_stream_close();
    fn eng_stream_room() -> i32;
    fn eng_stream_push(samples: *const i16, count: i32);
    fn eng_stream_pause(paused: i32);
    fn eng_stream_volume(volume: i32);
}

pub fn play(voice: i32, samples: &'static [u8], rate: i32, volume: i32, forever: bool) {
    unsafe { eng_play(voice, samples.as_ptr(), samples.len() as u32, rate, volume, volume, forever as i32) }
}

pub fn volume(voice: i32, volume: i32) {
    unsafe { eng_voice_volume(voice, volume, volume) }
}

pub fn silence(voice: i32) {
    unsafe { eng_voice_stop(voice) }
}

pub fn busy(voice: i32) -> bool {
    unsafe { eng_voice_busy(voice) != 0 }
}

pub fn stream_open(rate: u32) {
    unsafe { eng_stream_open(rate as i32) }
}

pub fn stream_close() {
    unsafe { eng_stream_close() }
}

pub fn stream_room() -> usize {
    unsafe { eng_stream_room() as usize }
}

pub fn stream_push(samples: &[i16]) -> usize {
    let n = samples.len().min(stream_room());
    unsafe { eng_stream_push(samples.as_ptr(), n as i32) }
    n
}

pub fn stream_pause(paused: bool) {
    unsafe { eng_stream_pause(paused as i32) }
}

pub fn stream_volume(volume: i32) {
    unsafe { eng_stream_volume(volume) }
}
