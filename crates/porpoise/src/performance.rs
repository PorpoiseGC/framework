//! See how long a frame takes, and find out what makes it slow, also on a console.
//!
//! Dolphin shows the time of your computer and not of a console, and has none for the graphics chip. Compare its counts, and read times on a GameCube.
use crate::{
    color::{Color, RED, WHITE},
    prelude::TINY,
    queue::flush,
    shapes::rectangle,
    state::{State, state},
    sys,
    text::write,
};
use alloc::{string::String, vec::Vec};
use core::fmt::Write;

const MOST_LINES: u32 = 3000; // about 500 KB in the log, in an hour of slow frames
const MOST_KEPT: usize = 60; // about 10 KB
const MOST_ZONES_IN_A_LINE: usize = 3;
const PANEL: Color = Color(0x0000_00B0);

/// A named part of a frame, from [`zone`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Zone {
    /// As given to [`zone`].
    pub name: &'static str,
    /// The time of the processor, in microseconds.
    pub cpu: u32,
    /// The vertices that were sent to the chip. Those in a display list count only with [`Gx::count`](crate::gx::Gx::count).
    pub vertices: u32,
    /// The triangles that they make.
    pub triangles: u32,
    /// The pixels that passed the depth test. 0 unless [`count_pixels`] is on.
    pub pixels: u32,
}

/// How long one frame took, in microseconds, from [`last_frame`].
#[repr(C)] // the same fields as `FrameTimes` in engine/engine.h
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct FrameTimes {
    /// All updates before this frame.
    pub update: u32,
    /// The processor's part of the drawing.
    pub draw: u32,
    /// From the first command to the graphics chip until it has drawn everything.
    pub gpu: u32,
    /// How long the processor waited for the graphics chip.
    pub wait: u32,
    /// The frames of the TV until this frame was seen: 1 when nothing was missed.
    pub shown: u32,
    /// The number of the frame, from the start of the program.
    pub count: u32,
}

/// The last full second. Each time is the longest of the second, in milliseconds.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct FrameStats {
    /// The frames that the player saw.
    pub fps: u32,
    /// The frames of the TV that showed an old frame again, since the start.
    pub missed: u32,
    /// The longest time that one frame stayed on the TV. 16.7 is the best at 60 frames a second.
    pub longest: f32,
    /// All updates before a frame.
    pub update: f32,
    /// The processor's part of the drawing.
    pub draw: f32,
    /// From the first command to the graphics chip until it has drawn everything. It includes time in which the chip waits for the processor.
    pub gpu: f32,
}

/// What a frame waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    /// The processor needs longer.
    Cpu,
    /// The graphics chip needs longer.
    Gpu,
}

impl FrameStats {
    /// Returns which side probably needs longer. It is an estimate: the longest times of a second can come from different frames, and the time of the graphics chip includes waiting. If it is the graphics chip, draw fewer triangles or pixels. If it is the processor, calculate less.
    pub fn limit(&self) -> Limit {
        // The chip ends a little after the processor even when it waits for every command.
        if self.gpu > (self.update + self.draw) * 1.1 { Limit::Gpu } else { Limit::Cpu }
    }
}

#[derive(Default)]
pub struct Performance {
    pub(crate) overlaps: bool,
    /// Draws the numbers. Only a game that asks for them has the code for it.
    panel: Option<fn()>,
    /// Writes a line about a slow second.
    log: Option<fn(&Second, Late)>,
    counts_pixels: bool,
    stats: FrameStats,
    seen: u32,
    zones: Vec<Zone>,
    done: Vec<Zone>,
    /// The scene that was drawn last.
    scene: &'static str,
    second: Second,
    seconds: u32,
    lines: u32,
    kept: Vec<String>,
}

/// What is collected until a second is full.
#[derive(Default)]
struct Second {
    tv_frames: u32,
    frames: u32,
    missed: u32,
    longest: u32,
    worst: FrameTimes,
    /// The latest frame of the second. Only the log needs it.
    late: Option<Late>,
}

/// One frame that came too late, with everything that belongs to it.
struct Late {
    scene: &'static str,
    times: FrameTimes,
    zones: Vec<Zone>,
    words: String,
}

/// Runs a part of your drawing or your update, and measures it under a name.
///
/// The names appear in `porpoise perf`, in the log of slow frames, and in [`zones`]. Use a few large parts, such as "land" and "water". Two parts with the same name are added.
///
/// # Examples
/// ```ignore
/// use porpoise::performance::zone;
///
/// zone("ship", || draw(STAR, vec2(100, 100)));
/// ```
pub fn zone<R>(name: &'static str, work: impl FnOnce() -> R) -> R {
    flush();
    let counts_pixels = state().performance.counts_pixels;
    if counts_pixels {
        sys::pixels();
        unsafe { sys::gx::GX_ClearPixMetric() };
    }
    let before = state().counts;
    sys::game_zone(name, true);
    let start = sys::microseconds();
    let result = work();
    flush();
    let cpu = (sys::microseconds() - start) as u32;
    sys::game_zone(name, false);
    let pixels = if counts_pixels { sys::pixels() } else { 0 };
    let after = state().counts;
    let part = Zone {
        name,
        cpu,
        vertices: after.corners - before.corners,
        triangles: after.triangles - before.triangles,
        pixels,
    };
    let zones = &mut state().performance.zones;
    match zones.iter_mut().find(|zone| zone.name == name) {
        Some(zone) => zone.add(&part),
        None => zones.push(part),
    }
    result
}

impl Zone {
    fn add(&mut self, other: &Zone) {
        self.cpu += other.cpu;
        self.vertices += other.vertices;
        self.triangles += other.triangles;
        self.pixels += other.pixels;
    }
}

/// Returns the zones of the last frame, in the order in which they first ran. Those of its updates come before those of its drawing.
pub fn zones() -> Vec<Zone> {
    state().performance.done.clone()
}

/// Counts the pixels of each [`zone`]. It waits for the graphics chip before and after each one, so the game becomes slower, and its other times are not those of the normal game. The counts are exact in Dolphin.
pub fn count_pixels(on: bool) {
    state().performance.counts_pixels = on;
}

/// Returns the numbers of the last full second.
pub fn frame_stats() -> FrameStats {
    state().performance.stats
}

/// Returns the times of the last frame that the player saw, in microseconds.
///
/// A game with a large world can use them to draw less when a frame takes too long. Use them only in `draw`: the rules of a game must not depend on its speed.
pub fn last_frame() -> FrameTimes {
    sys::frame_times()
}

/// Shows the numbers of [`frame_stats`] at the top left, over everything. A menu can offer it, so that players can tell you their numbers.
pub fn show_frame_stats(on: bool) {
    state().performance.panel = on.then_some(draw_panel as fn());
}

/// Writes a line to the log for each second in which the TV had to show a frame twice.
///
/// The line has the number of missed frames. The rest is about one frame, the one that the player waited for longest: its times, its three slowest zones, and what [`Scene::describe`](crate::scene::Scene::describe) returned one update after it. If the scene changed in that update, the text is left out. The log stops after 3000 lines. It is off until you call it.
pub fn log_slow_frames(on: bool) {
    state().performance.log = on.then_some(log_second as fn(&Second, Late));
}

/// Returns the last 60 lines of [`log_slow_frames`], the oldest first. Write them to the SD card, because nobody sees the log of a console.
///
/// # Examples
/// ```ignore
/// use porpoise::performance::slow_frames;
///
/// write_file("slow.txt", slow_frames().join("\n").as_bytes());
/// ```
pub fn slow_frames() -> Vec<String> {
    state().performance.kept.clone()
}

/// Runs the next update while the graphics chip still draws the last frame.
///
/// Without it, one waits for the other. Turn it on when the update and the drawing together take longer than a frame, and each alone does not. The player then sees each frame up to one frame later.
///
/// Memory that the chip reads must not change in `update`. Porpoise's own images, meshes and models are safe. If you change a [`gx::Buffer`](crate::gx::Buffer), do it in `draw`, or call [`gx::wait`](crate::gx::wait) first.
pub fn overlap_frames(on: bool) {
    state().performance.overlaps = on;
}

fn ms(microseconds: u32) -> f32 {
    microseconds as f32 / 1000.0
}

/// A number of 0 or more with one digit after the point. The `{:.1}` of Rust needs 20 KB of code.
struct Tenths(f32);

impl core::fmt::Display for Tenths {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        let tenths = (self.0 * 10.0 + 0.5) as u32;
        write!(f, "{}.{}", tenths / 10, tenths % 10)
    }
}

/// Counts the frame that the TV has just started to show. The main loop calls it before each drawing. `hz` is how many frames the TV shows in a second.
pub(crate) fn frame(hz: i32) {
    let times = sys::frame_times();
    let performance = &mut state().performance;
    if times.count == performance.seen {
        return;
    }
    let is_first = core::mem::replace(&mut performance.seen, times.count) == 0; // it includes the loading
    if is_first {
        return;
    }
    if performance.log.is_some() && performance.second.is_latest(&times) {
        let State { stage, performance, .. } = state();
        let scene = performance.scene;
        // An update has run since then. Another scene knows nothing about this frame.
        let words = if stage.name() == scene { stage.describe() } else { String::new() };
        performance.second.late = Some(Late { scene, times, zones: performance.done.clone(), words });
    }
    if state().performance.second.add(&times, hz as u32) {
        end_second(hz as u32);
    }
}

/// Keeps the zones and the scene of the frame that was just drawn, for when the TV shows it. The main loop calls it after each drawing.
fn end_zones() {
    let State { stage, performance, .. } = state();
    performance.scene = stage.name();
    core::mem::swap(&mut performance.done, &mut performance.zones);
    performance.zones.clear();
}

impl Second {
    /// Returns `true` if this frame came too late, and the player waited longer for it than for any other of this second.
    fn is_latest(&self, times: &FrameTimes) -> bool {
        let wait = |times: &FrameTimes| (times.shown, times.gpu.max(times.update + times.draw));
        times.shown > 1 && self.late.as_ref().is_none_or(|late| wait(times) > wait(&late.times))
    }
    /// Returns `true` when the second is full.
    fn add(&mut self, times: &FrameTimes, hz: u32) -> bool {
        let shown = times.shown.max(1);
        self.frames += 1;
        self.tv_frames += shown;
        self.missed += shown - 1;
        self.longest = self.longest.max(shown);
        self.worst.update = self.worst.update.max(times.update);
        self.worst.draw = self.worst.draw.max(times.draw);
        self.worst.gpu = self.worst.gpu.max(times.gpu);
        self.tv_frames >= hz
    }
}

fn end_second(hz: u32) {
    let performance = &mut state().performance;
    let mut second = core::mem::take(&mut performance.second);
    performance.seconds += 1;
    performance.stats = FrameStats {
        fps: second.frames,
        missed: performance.stats.missed + second.missed,
        longest: second.longest as f32 * 1000.0 / hz as f32,
        update: ms(second.worst.update),
        draw: ms(second.worst.draw),
        gpu: ms(second.worst.gpu),
    };
    if let Some(log) = performance.log
        && let Some(late) = second.late.take()
        && performance.lines <= MOST_LINES
    {
        performance.lines += 1;
        log(&second, late);
    }
}

fn log_second(second: &Second, Late { scene, times, mut zones, words }: Late) {
    let performance = &mut state().performance;
    if performance.lines > MOST_LINES {
        return sys::say("SLOW the log is full");
    }
    zones.sort_unstable_by_key(|zone| core::cmp::Reverse(zone.cpu));
    zones.truncate(MOST_ZONES_IN_A_LINE);
    let (stats, seconds) = (performance.stats, performance.seconds);
    let mut line = String::new();
    let _ = write!(
        line,
        "SLOW {seconds} s: {} frames, missed {}, longest {} ms = update {} draw {} gpu {}, {scene}",
        stats.fps,
        second.missed,
        Tenths(stats.longest),
        Tenths(ms(times.update)),
        Tenths(ms(times.draw)),
        Tenths(ms(times.gpu)),
    );
    for zone in &zones {
        let _ = write!(line, ", {} {}", zone.name, Tenths(ms(zone.cpu)));
    }
    if !words.is_empty() {
        let _ = write!(line, "; {words}");
    }
    sys::say(&line);
    if performance.kept.len() == MOST_KEPT {
        performance.kept.remove(0);
    }
    performance.kept.push(line);
}

/// Ends the drawing of the game: closes its zones, and draws the numbers for the player, if the game wants them.
pub(crate) fn tell() {
    end_zones();
    if let Some(draw) = state().performance.panel {
        draw();
    }
}

fn draw_panel() {
    let s = state().performance.stats;
    let (x, y, line) = (30, 24, TINY.height as i32);
    rectangle(x - 6, y - 4, 210, line * 3 + 8, PANEL);
    let color = if s.longest > 17.0 { RED } else { WHITE };
    write(x, y, 0.0, &TINY, color, format_args!("{} fps, longest {} ms", s.fps, Tenths(s.longest)));
    write(
        x,
        y + line,
        0.0,
        &TINY,
        WHITE,
        format_args!("CPU {} + {}, GPU {}", Tenths(s.update), Tenths(s.draw), Tenths(s.gpu)),
    );
    let limit = if s.limit() == Limit::Gpu { "GPU" } else { "CPU" };
    write(x, y + line * 2, 0.0, &TINY, WHITE, format_args!("missed {}, limit {limit}", s.missed));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        scene::{Scene, go},
        testing::*,
    };
    use std::string::ToString;

    struct Rest;
    impl Scene for Rest {
        fn describe(&self) -> String {
            "asleep".to_string()
        }
    }

    struct Fight;
    impl Scene for Fight {
        fn describe(&self) -> String {
            "9 enemies".to_string()
        }
    }

    /// Shows frames that took these many frames of the TV each.
    fn show(frames: &[u32]) {
        for shown in frames {
            sys::console(|c| {
                c.times = FrameTimes {
                    update: 2000,
                    draw: 5000,
                    gpu: 9000 * shown,
                    wait: 0,
                    shown: *shown,
                    count: c.times.count + 1,
                }
            });
            tell();
            frame(60);
        }
    }
    fn log() -> Vec<String> {
        sys::console(|c| c.log.clone())
    }

    it!("counts the frames of a second, and those that the TV had to repeat", {
        start(Fight);
        show(&[1; 61]);
        expect((frame_stats().fps, frame_stats().missed)).to_be((60, 0));
        show(&[2; 30]);
        let stats = frame_stats();
        expect((stats.fps, stats.missed)).to_be((30, 30));
        expect((stats.update, stats.draw, stats.gpu)).to_be((2.0, 5.0, 18.0));
        expect(stats.limit()).to_be(Limit::Gpu);
    });
    it!("writes a line for a slow second only, with the words of the scene", {
        start(Fight);
        log_slow_frames(true);
        show(&[1; 61]);
        expect(log().len()).to_be(0);
        show(&[1; 57]);
        zone("water", || ());
        show(&[3]);
        let line = log().pop().expect("a line");
        assert!(
            line.starts_with(
                "SLOW 2 s: 58 frames, missed 2, longest 50.0 ms = update 2.0 draw 5.0 gpu 27.0, Fight, water"
            ),
            "{line}"
        );
        assert!(line.ends_with("; 9 enemies"), "{line}");
        expect(slow_frames()).to_be(vec![line]);
    });
    it!("logs the times and the zones of one frame, and not the longest of several", {
        start(Fight);
        log_slow_frames(true);
        show(&[1; 61]);
        let late = |name: &'static str, update: u32, gpu: u32| {
            zone(name, || ());
            tell();
            sys::console(|c| {
                c.times = FrameTimes { update, draw: 1000, gpu, wait: 0, shown: 2, count: c.times.count + 1 }
            });
            frame(60);
        };
        late("land", 30_000, 4000);
        late("water", 1000, 40_000);
        late("sky", 20_000, 5000);
        show(&[1; 54]);
        let line = log().pop().expect("a line");
        assert!(line.contains("= update 1.0 draw 1.0 gpu 40.0, Fight, water 0.0; 9 enemies"), "{line}");
    });
    it!("names the scene that drew the late frame, also after a change", {
        start(Fight);
        log_slow_frames(true);
        show(&[1; 61]);
        go(Rest);
        wait(1);
        sys::console(|c| c.times = FrameTimes { shown: 2, count: c.times.count + 1, ..c.times });
        frame(60);
        show(&[1; 58]);
        let line = log().pop().expect("a line");
        assert!(line.ends_with(", Fight"), "{line}");
    });
    it!("returns zones that stay as they are in later frames", {
        start(Fight);
        zone("land", || ());
        show(&[1]);
        let before = zones();
        show(&[1, 1]);
        expect(before.len()).to_be(1);
    });
    it!("adds zones with the same name, and forgets them in the next frame", {
        start(Fight);
        for _ in 0..2 {
            zone("land", || state().counts.triangles += 10);
        }
        zone("water", || state().counts.triangles += 5);
        show(&[1]);
        let seen: Vec<_> = zones().iter().map(|zone| (zone.name, zone.triangles)).collect();
        expect(seen).to_be(vec![("land", 20), ("water", 5)]);
        show(&[1]);
        expect(zones().len()).to_be(0);
    });
}
