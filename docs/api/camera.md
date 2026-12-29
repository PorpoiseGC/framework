<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Camera and light

The eye: where it is, what it looks at, and what can be seen from there.

From [`crates/porpoise/src/graphics/camera.rs`](../../crates/porpoise/src/graphics/camera.rs), [`crates/porpoise/src/graphics/antialias.rs`](../../crates/porpoise/src/graphics/antialias.rs).

## `Camera`

Where the eye is, what it looks at, and the light.

```rust,ignore
struct Camera {
    eye: Vec3,
    at: Vec3,
    up: Vec3,
    fov: f32,
    near: f32,
    far: f32,
    shade: Color,
    fog: Option<(f32, f32, Color)>,
    screen_center: Vec2,
}
```

### `new`

An eye at one place that looks at another.

```rust,ignore
fn new(eye: Vec3, at: Vec3) -> Camera
```

### `fov`

How much it sees from top to bottom, in degrees. Less brings things nearer, like a zoom.

```rust,ignore
fn fov(mut self, degrees: f32) -> Camera
```

### `range`

How near and how far things are still drawn.

```rust,ignore
fn range(mut self, near: f32, far: f32) -> Camera
```

### `screen_center`

Where on the screen the place it looks at is, for a picture that leaves room for words.

```rust,ignore
fn screen_center(mut self, at: Vec2) -> Camera
```

### `fog`

Far things turn into this color.

```rust,ignore
fn fog(mut self, from: f32, to: f32, color: Color) -> Camera
```

### `light`

Which way the light comes from, its color, and the color of the shade.

```rust,ignore
fn light(self, from: Vec3, sun: Color, shade: Color) -> Camera
```

### `ambient`

No light yet, only the color of the shade. Then up to three of the lights below.

```rust,ignore
fn ambient(mut self, shade: Color) -> Camera
```

### `sun`

A light from far away, which comes from this direction everywhere.

```rust,ignore
fn sun(self, from: Vec3, color: Color) -> Camera
```

### `lamp`

A light at a place in the world. Across a large face it falls off.

```rust,ignore
fn lamp(self, at: Vec3, color: Color) -> Camera
```

### `headlight`

A light that comes from the eye.

```rust,ignore
fn headlight(self, color: Color) -> Camera
```

### `ray_through`

The line from the eye through a point on the screen. `ray_through` does this for the camera that is in use.

```rust,ignore
fn ray_through(&self, at: Vec2) -> Ray
```

### `world_to_screen`

Where this camera shows a place in the world. `world_to_screen` does this for the camera that is in use.

```rust,ignore
fn world_to_screen(&self, at: Vec3) -> Option<Vec2>
```

## `camera`

Looks into the world. Models drawn after this are seen from here.

```rust,ignore
fn camera(camera: Camera)
```

## `world_to_screen`

Where a place in the world is on the screen, or `None` when it is behind the eye.

```rust,ignore
fn world_to_screen(at: Vec3) -> Option<Vec2>
```

## `Ray`

A straight line from somewhere into the world: what a shot or a pointer goes along. `direction` is one long.

```rust,ignore
struct Ray {
    origin: Vec3,
    direction: Vec3,
}
```

### `seen_from`

The same line as seen by something that was turned and moved.

```rust,ignore
fn seen_from(self, thing: &Matrix) -> Ray
```

### `enters`

How far along it enters a box, given by its middle and half its size. 0 from inside, and `None` for a miss.

```rust,ignore
fn enters(self, middle: Vec3, half: Vec3) -> Option<f32>
```

## `ray_through`

The line from the eye through a point on the screen, to find out what is under a pointer.

```rust,ignore
fn ray_through(at: Vec2) -> Ray
```

## `antialias`

Draws the part of the picture with depth, with smooth edges. What `draw` draws must not depend on anything that is not in the other three, or it will not be seen:

- `eye`: the camera. `draw` needs no other.
- `moved`: everything that moves by itself, each as a number of pixels. The faster it goes, the less of the past is kept, or it would leave a trail.
- `state`: everything else, such as what is chosen. When it changes, the past is dropped.

```rust,ignore
fn antialias(eye: Camera, moved: &[f32], state: &[i32], draw: impl FnOnce())
```
