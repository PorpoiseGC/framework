//! The TV and the graphics chip: `engine/video.c` and `engine/gfx.c`.
use crate::{
    color::Color,
    math::Vec3,
    sys::{Blend, Corner, FrameTimes, Lamp, Look, Run, Surface, Texture},
};

unsafe extern "C" {
    fn eng_frame_begin();
    fn eng_frame_end(background: u32);
    fn eng_frame_update(begin: i32);
    fn eng_frame_draw();
    fn eng_frame_show();
    fn eng_frame_times(times: *mut FrameTimes);
    fn eng_tv(shown: *mut i32) -> i32;
    fn eng_flat(texture: *const Texture, corners: *const Corner, count: i32, blend: Blend);
    fn eng_space(projection: *const [[f32; 4]; 4], lamps: *const Lamp, count: i32, ambient: u32);
    fn eng_fog(start: f32, end: f32, near: f32, far: f32, color: u32);
    fn eng_model(place: *const [[f32; 4]; 3], normals: *const [[f32; 4]; 3], look: *const Look);
    fn eng_part(part: *const Surface, runs: *const Run, count: i32);
    fn eng_page(width: f32);
    fn eng_draw_behind(on: i32);
    fn eng_picture_bytes() -> u32;
    fn eng_keep_picture(pixels: *mut u8);
    fn eng_show_picture(pixels: *const u8, share: i32);
    fn eng_flush(memory: *const u8, bytes: u32);
    fn eng_wait_graphics();
    fn eng_pixels() -> u32;
    fn eng_pose(
        a: *const Pose, b: *const Pose, part: i32, places: *mut i16, place_count: i32, normals: *mut i8,
        normal_count: i32,
    );
    fn eng_points(matrix: *const [[f32; 4]; 3], points: *mut Vec3, count: i32);
    // In libogc2, with paired singles.
    fn ps_guMtxConcat(a: *const [[f32; 4]; 3], b: *const [[f32; 4]; 3], out: *mut [[f32; 4]; 3]);
    fn ps_guVecNormalize(from: *const Vec3, to: *mut Vec3);
    fn eng_board(
        corners: *const [[f32; 3]; 4], part: *const [u16; 4], texture: *const Texture, tint: u32, blend: Blend,
    );
}

/// Returns the frames that the TV shows in a second, and those that it showed since the last call.
pub fn tv() -> (i32, i32) {
    let mut shown = 0;
    let hz = unsafe { eng_tv(&mut shown) };
    (hz, shown)
}

pub fn frame_begin() {
    unsafe { eng_frame_begin() }
}

/// The update starts here, or ends.
pub fn frame_update(begin: bool) {
    unsafe { eng_frame_update(begin as i32) }
}

/// The updates are done, and drawing starts here.
pub fn frame_draw() {
    unsafe { eng_frame_draw() }
}

/// Waits until the chip has drawn the last frame, and shows it.
pub fn frame_show() {
    unsafe { eng_frame_show() }
}

/// Returns the times of the last frame that was shown.
pub fn frame_times() -> FrameTimes {
    let mut times = FrameTimes::default();
    unsafe { eng_frame_times(&mut times) }
    times
}

pub fn frame_end(background: Color) {
    unsafe { eng_frame_end(background.0) }
}

pub fn flat(texture: *const Texture, corners: &[Corner], blend: Blend) {
    unsafe { eng_flat(texture, corners.as_ptr(), corners.len() as i32, blend) }
}

pub fn space(projection: &[[f32; 4]; 4], lamps: &[Lamp], ambient: u32) {
    unsafe { eng_space(projection, lamps.as_ptr(), lamps.len() as i32, ambient) }
}

pub fn page(width: f32) {
    unsafe { eng_page(width) }
}

pub fn draw_behind(on: bool) {
    unsafe { eng_draw_behind(on as i32) }
}

pub fn picture_bytes() -> usize {
    unsafe { eng_picture_bytes() as usize }
}

/// Copies what was drawn so far. The memory must hold `picture_bytes` and start at a multiple of 32.
pub fn keep_picture(pixels: *mut u8) {
    unsafe { eng_keep_picture(pixels) }
}

pub fn show_picture(pixels: *const u8, share: u8) {
    unsafe { eng_show_picture(pixels, share as i32) }
}

pub fn fog(start: f32, end: f32, near: f32, far: f32, color: u32) {
    unsafe { eng_fog(start, end, near, far, color) }
}

/// Sets the position and the look of the next parts.
pub fn model(place: &[[f32; 4]; 3], normals: &[[f32; 4]; 3], look: &Look) {
    unsafe { eng_model(place, normals, look) }
}

pub fn part(part: &Surface, runs: &[Run]) {
    unsafe { eng_part(part, runs.as_ptr(), runs.len() as i32) }
}

pub fn board(corners: &[[f32; 3]; 4], part: &[u16; 4], texture: *const Texture, tint: u32, blend: Blend) {
    unsafe { eng_board(corners, part, texture, tint, blend) }
}

pub fn flush_memory(at: *const u8, bytes: usize) {
    unsafe { eng_flush(at, bytes as u32) }
}

/// Two lists of numbers, as `eng_pose` takes them.
#[repr(C)]
struct Pose {
    places: *const i16,
    normals: *const i8,
}

/// Blends two poses, and sends the result to main memory. The targets must start at a multiple of 32 and end with a whole line of the cache.
pub fn pose(a: (&[i16], &[i8]), b: (&[i16], &[i8]), part: i32, places: &mut [i16], normals: &mut [i8]) {
    let place_count = places.len().min(a.0.len()).min(b.0.len()) as i32;
    let normal_count = normals.len().min(a.1.len()).min(b.1.len()) as i32;
    let [a, b] = [a, b].map(|(places, normals)| Pose { places: places.as_ptr(), normals: normals.as_ptr() });
    unsafe { eng_pose(&a, &b, part, places.as_mut_ptr(), place_count, normals.as_mut_ptr(), normal_count) }
}

/// Moves points by a matrix.
pub fn points(matrix: &[[f32; 4]; 3], points: &mut [Vec3]) {
    unsafe { eng_points(matrix, points.as_mut_ptr(), points.len() as i32) }
}

/// Returns a matrix that applies `b` first, and then `a`. The last bits can differ from `Matrix::after`.
pub fn product(a: &[[f32; 4]; 3], b: &[[f32; 4]; 3]) -> [[f32; 4]; 3] {
    let mut out = [[0.0; 4]; 3];
    unsafe { ps_guMtxConcat(a, b, &mut out) }
    out
}

/// Returns a vector of length 1. The length of `from` must not be 0.
pub fn normalized(from: Vec3) -> Vec3 {
    let mut out = from;
    unsafe { ps_guVecNormalize(&from, &mut out) }
    out
}

pub fn wait_graphics() {
    unsafe { eng_wait_graphics() }
}

/// Returns the pixels that passed the depth test since the count was cleared. It waits for the graphics chip.
pub fn pixels() -> u32 {
    unsafe { eng_pixels() }
}
