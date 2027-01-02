# Performance

Find out why a frame takes too long, also when someone else plays your game on a console. The reference has [every function](api/performance.md).

A console shows 60 [frames](glossary.md#frame) a second, so the processor and the graphics chip each have 16.7 milliseconds for one. [Dolphin](glossary.md#dolphin) is as fast as your computer. Use it for the counts of [`porpoise perf`](scripts.md#measure-the-cost-of-a-frame), and read times on a console.

## Show the time of a frame

`show_frame_stats` shows the numbers of the last second on the screen. Put it in your options, so that players can tell you what they see:

```rust
use porpoise::performance::show_frame_stats;

show_frame_stats(true);
```

Reference: [`show_frame_stats`](api/performance.md#show_frame_stats)

| On the screen | Meaning |
|---|---|
| `58 fps, longest 33.3 ms` | The player saw 58 frames, and one of them stayed for two frames of the TV |
| `CPU 3.1 + 9.8` | The longest update and the longest drawing, in milliseconds |
| `GPU 17.2` | The longest time that the graphics chip needed |
| `missed 2, limit GPU` | Two frames came too late since the start, and the graphics chip is probably the slower side |

If the limit is the graphics chip, draw fewer triangles, or fewer transparent layers. If it is the processor, calculate less.

## Name the parts of a frame

`zone` measures a part of your drawing or your update. Use a few large parts:

```rust,draw
use porpoise::performance::zone;

zone("stars", || {
    for i in 0..40 {
        draw(STAR, vec2(i * 16, 100));
    }
});
```

Reference: [`zone`](api/performance.md#zone), [`draw`](api/pictures.md#draw), [`vec2`](api/numbers.md#vec2)

`zones()` returns the time, the vertices and the triangles of each part of the last frame. In a debug build, `porpoise perf` lists the zones too. `count_pixels(true)` also counts the pixels of each zone. The graphics chip then has to finish each zone before the next one starts, so use it only to measure.

## Write slow seconds to the log

`log_slow_frames` writes a line for each second in which a frame came too late. It writes nothing while the game is fast. `describe` of the open scene adds what helps you to repeat it:

```rust,scene
use porpoise::performance::{log_slow_frames, zone};

#[derive(Default)]
struct Flight {
    ship: Vec3,
}

impl Scene for Flight {
    fn enter(&mut self) {
        log_slow_frames(true);
    }

    fn draw(&self) {
        zone("ship", || draw(BOULDER, self.ship));
    }

    fn describe(&self) -> String {
        format!("ship at {:.0} {:.0} {:.0}", self.ship.x, self.ship.y, self.ship.z)
    }
}
```

Reference: [`log_slow_frames`](api/performance.md#log_slow_frames), [`draw`](api/pictures.md#draw), [`zone`](api/performance.md#zone)

The line has the number of [missed frames](glossary.md#missed-frame). Its times, its three slowest zones and your text are about one frame: the one that the player waited for longest. The log appears in the terminal while you develop. It stops after 3000 lines.

A console has no terminal. `slow_frames()` returns the last 60 lines, so write them to the SD card when the player pauses the game:

```rust
use porpoise::performance::slow_frames;

if just_pressed(START) {
    write_file("slow.txt", slow_frames().join("\n").as_bytes());
}
```

Reference: [`just_pressed`](api/controllers.md#just_pressed), [`write_file`](api/files.md#write_file), [`slow_frames`](api/performance.md#slow_frames)

## Give the graphics chip the whole frame

By default, the processor waits until the graphics chip has drawn a frame, and only then starts the next update. With `overlap_frames(true)`, it starts the next update at once. A game with 8 milliseconds of update and 14 of drawing then reaches 60 frames a second.

```rust
porpoise::performance::overlap_frames(true);
```

Reference: [`overlap_frames`](api/performance.md#overlap_frames)

The player sees each frame up to one frame later. If your game changes a [`gx::Buffer`](graphics-chip.md#keep-vertices-in-memory), do it in `draw`, because the chip may still read it during `update`.

## Calculate something large in the background

`spawn` runs a function while the game waits for the TV or for the graphics chip. The function must not draw, play sounds or read a controller. Take the result in a later update. If there is no memory for the work, `take` tries again each time, and the game goes on without the result:

```rust,scene
use porpoise::task::{Task, spawn};

#[derive(Default)]
struct Loading {
    heights: Task<Vec<f32>>,
}

impl Scene for Loading {
    fn enter(&mut self) {
        self.heights = spawn(|| (0..100_000).map(|i| (i as f32 * 0.1).sin_degrees()).collect());
    }

    fn update(&mut self) {
        if let Some(heights) = self.heights.take() {
            log!("{} heights are ready", heights.len());
        }
    }
}
```

Reference: [`spawn`](api/performance.md#spawn), [`FloatExt::sin_degrees`](api/numbers.md#floatextsin_degrees), [`Task::take`](api/performance.md#tasktake), [`log!`](api/scenes.md#log)

## Move many points at once

`transform_points` moves a whole list, about 3 times as fast as `transform_point` for each point. `fast_direction` does the same as `direction`, also in about a third of the time:

```rust
let mut sparks = [vec3(1, 0, 0), vec3(0, 1, 0), vec3(0, 0, 1)];
Matrix::rotated(0.0, 90.0, 0.0, vec3(0, 2, -5)).transform_points(&mut sparks);
let normal = (sparks[1] - sparks[0]).cross(sparks[2] - sparks[0]).fast_direction();
```

Reference: [`vec3`](api/numbers.md#vec3), [`Matrix::rotated`](api/numbers.md#matrixrotated), [`Matrix::transform_points`](api/numbers.md#matrixtransform_points), [`Vec3::cross`](api/numbers.md#vec3cross), [`Vec3::fast_direction`](api/numbers.md#vec3fast_direction)

Use both only for what you draw. Their last digits are different on the console and on your computer, so a rule of the game that depends on them can go differently in a test.

## Draw less when a frame takes too long

`last_frame()` returns the times of the last frame. A game with a large world can use them to draw fewer details. Follow these rules:

- **Change only what the player sees.** If the rules of the game depend on the speed, a recording or a second console gets another result.
- **Act on the limit.** Fewer triangles do not help a slow update.
- **Change slowly,** over several frames, or the details flicker.
