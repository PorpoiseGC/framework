<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Performance

See how long a frame takes, and find out what makes it slow, also on a console.

Dolphin shows the time of your computer and not of a console, and has none for the graphics chip. Compare its counts, and read times on a GameCube.

Not included in `porpoise::prelude`: each entry shows the `use` line that it needs. New to this? Read [Performance](../performance.md) first.

| See how long a frame takes |  |
| --- | --- |
| [`show_frame_stats`](#show_frame_stats) | Shows the numbers of [`frame_stats`](#frame_stats) at the top left, over everything. |
| [`frame_stats`](#frame_stats) | Returns the numbers of the last full second. |
| [`FrameStats`](#framestats) | The last full second. |
| [`FrameStats::limit`](#framestatslimit) | Returns which side probably needs longer. |
| [`Limit`](#limit) | What a frame waits for. |
| [`last_frame`](#last_frame) | Returns the times of the last frame that the player saw, in microseconds. |
| [`FrameTimes`](#frametimes) | How long one frame took, in microseconds, from [`last_frame`](#last_frame). |

| Find what is slow |  |
| --- | --- |
| [`zone`](#zone) | Runs a part of your drawing or your update, and measures it under a name. |
| [`zones`](#zones) | Returns the zones of the last frame, in the order in which they first ran. |
| [`Zone`](#zone-1) | A named part of a frame, from [`zone`](#zone). |
| [`count_pixels`](#count_pixels) | Counts the pixels of each [`zone`](#zone). |
| [`log_slow_frames`](#log_slow_frames) | Writes a line to the log for each second in which the TV had to show a frame twice. |
| [`slow_frames`](#slow_frames) | Returns the last 60 lines of [`log_slow_frames`](#log_slow_frames), the oldest first. |

| Do more in a frame |  |
| --- | --- |
| [`overlap_frames`](#overlap_frames) | Runs the next update while the graphics chip still draws the last frame. |
| [`spawn`](#spawn) | Starts work that takes longer than a frame, such as making a level. |
| [`Task`](#task) | The result of [`spawn`](#spawn). |
| [`Task::take`](#tasktake) | Returns the result once: `None` while the work goes on, and again after you took the result. |
| [`Task::is_busy`](#taskis_busy) | Returns `true` until you take the result, also when the result is ready. |

## See how long a frame takes

### `show_frame_stats`

```rust,ignore
use porpoise::performance::show_frame_stats;

fn show_frame_stats(on: bool)
```

Shows the numbers of [`frame_stats`](#frame_stats) at the top left, over everything. A menu can offer it, so that players can tell you their numbers.

### `frame_stats`

```rust,ignore
use porpoise::performance::frame_stats;

fn frame_stats() -> FrameStats
```

Returns the numbers of the last full second.

### `FrameStats`

```rust,ignore
use porpoise::performance::FrameStats;

struct FrameStats
```

The last full second. Each time is the longest of the second, in milliseconds.

| Field | Type | Meaning |
| --- | --- | --- |
| `fps` | `u32` | The frames that the player saw. |
| `missed` | `u32` | The frames of the TV that showed an old frame again, since the start. |
| `longest` | `f32` | The longest time that one frame stayed on the TV. 16.7 is the best at 60 frames a second. |
| `update` | `f32` | All updates before a frame. |
| `draw` | `f32` | The processor's part of the drawing. |
| `gpu` | `f32` | From the first command to the graphics chip until it has drawn everything. It includes time in which the chip waits for the processor. |

#### `FrameStats::limit`

```rust,ignore
fn limit(&self) -> Limit
```

Returns which side probably needs longer. It is an estimate: the longest times of a second can come from different frames, and the time of the graphics chip includes waiting. If it is the graphics chip, draw fewer triangles or pixels. If it is the processor, calculate less.

### `Limit`

```rust,ignore
use porpoise::performance::Limit;

enum Limit
```

What a frame waits for.

| Value | Meaning |
| --- | --- |
| `Cpu` | The processor needs longer. |
| `Gpu` | The graphics chip needs longer. |

### `last_frame`

```rust,ignore
use porpoise::performance::last_frame;

fn last_frame() -> FrameTimes
```

Returns the times of the last frame that the player saw, in microseconds.

A game with a large world can use them to draw less when a frame takes too long. Use them only in `draw`: the rules of a game must not depend on its speed.

### `FrameTimes`

```rust,ignore
use porpoise::performance::FrameTimes;

struct FrameTimes
```

How long one frame took, in microseconds, from [`last_frame`](#last_frame).

| Field | Type | Meaning |
| --- | --- | --- |
| `update` | `u32` | All updates before this frame. |
| `draw` | `u32` | The processor's part of the drawing. |
| `gpu` | `u32` | From the first command to the graphics chip until it has drawn everything. |
| `wait` | `u32` | How long the processor waited for the graphics chip. |
| `shown` | `u32` | The frames of the TV until this frame was seen: 1 when nothing was missed. |
| `count` | `u32` | The number of the frame, from the start of the program. |

## Find what is slow

### `zone`

```rust,ignore
use porpoise::performance::zone;

fn zone<R>(name: &'static str, work: impl FnOnce() -> R) -> R
```

Runs a part of your drawing or your update, and measures it under a name.

The names appear in `porpoise perf`, in the log of slow frames, and in [`zones`](#zones). Use a few large parts, such as "land" and "water". Two parts with the same name are added.

**Example**

```rust
use porpoise::performance::zone;

zone("ship", || draw(STAR, vec2(100, 100)));
```

### `zones`

```rust,ignore
use porpoise::performance::zones;

fn zones() -> Vec<Zone>
```

Returns the zones of the last frame, in the order in which they first ran. Those of its updates come before those of its drawing.

### `Zone`

```rust,ignore
use porpoise::performance::Zone;

struct Zone
```

A named part of a frame, from [`zone`](#zone).

| Field | Type | Meaning |
| --- | --- | --- |
| `name` | `&'static str` | As given to [`zone`](#zone). |
| `cpu` | `u32` | The time of the processor, in microseconds. |
| `vertices` | `u32` | The vertices that were sent to the chip. Those in a display list count only with [`Gx::count`](graphics-chip.md#gxcount). |
| `triangles` | `u32` | The triangles that they make. |
| `pixels` | `u32` | The pixels that passed the depth test. 0 unless [`count_pixels`](#count_pixels) is on. |

### `count_pixels`

```rust,ignore
use porpoise::performance::count_pixels;

fn count_pixels(on: bool)
```

Counts the pixels of each [`zone`](#zone). It waits for the graphics chip before and after each one, so the game becomes slower, and its other times are not those of the normal game. The counts are exact in Dolphin.

### `log_slow_frames`

```rust,ignore
use porpoise::performance::log_slow_frames;

fn log_slow_frames(on: bool)
```

Writes a line to the log for each second in which the TV had to show a frame twice.

The line has the number of missed frames. The rest is about one frame, the one that the player waited for longest: its times, its three slowest zones, and what [`Scene::describe`](scenes.md#scenedescribe) returned one update after it. If the scene changed in that update, the text is left out. The log stops after 3000 lines. It is off until you call it.

### `slow_frames`

```rust,ignore
use porpoise::performance::slow_frames;

fn slow_frames() -> Vec<String>
```

Returns the last 60 lines of [`log_slow_frames`](#log_slow_frames), the oldest first. Write them to the SD card, because nobody sees the log of a console.

**Example**

```rust
use porpoise::performance::slow_frames;

write_file("slow.txt", slow_frames().join("\n").as_bytes());
```

## Do more in a frame

### `overlap_frames`

```rust,ignore
use porpoise::performance::overlap_frames;

fn overlap_frames(on: bool)
```

Runs the next update while the graphics chip still draws the last frame.

Without it, one waits for the other. Turn it on when the update and the drawing together take longer than a frame, and each alone does not. The player then sees each frame up to one frame later.

Memory that the chip reads must not change in `update`. Porpoise's own images, meshes and models are safe. If you change a [`gx::Buffer`](graphics-chip.md#buffer), do it in `draw`, or call [`gx::wait`](graphics-chip.md#wait) first.

### `spawn`

```rust,ignore
use porpoise::task::spawn;

fn spawn<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Task<T>
```

Starts work that takes longer than a frame, such as making a level. It runs while the game waits for the TV and for the graphics chip, so it does not slow the game down.

The work can only calculate. It must not draw, play sounds, read the controllers, or call anything else of Porpoise except its math. Give it a copy of what it needs, and `move` it in.

A thread needs 64 KB. If they are not free, the log says so, and [`take`](#tasktake) tries again each time, so keep the task until you have its result.

**Panics**

If the work panics, the game stops with that message at its next update. An allocation that fails is a panic too, so make large results in parts.

**Example**

```rust
use porpoise::task::spawn;

let mut sum = spawn(|| (0..1_000_000).sum::<u64>()); // in enter
if let Some(sum) = sum.take() {
    log!("the sum is {sum}"); // in a later update
}
```

### `Task`

```rust,ignore
use porpoise::task::Task;

struct Task<T>
```

The result of [`spawn`](#spawn). Keep it in a field of your scene, and call [`take`](#tasktake) in every update.

`Task::default()` waits for nothing. If you drop it, the work goes on and its result is lost.

#### `Task::take`

```rust,ignore
fn take(&mut self) -> Option<T>
```

Returns the result once: `None` while the work goes on, and again after you took the result.

#### `Task::is_busy`

```rust,ignore
fn is_busy(&self) -> bool
```

Returns `true` until you take the result, also when the result is ready.

Made from [`crates/porpoise/src/performance.rs`](../../crates/porpoise/src/performance.rs), [`crates/porpoise/src/task.rs`](../../crates/porpoise/src/task.rs).
