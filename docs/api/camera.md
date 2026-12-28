<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Camera and light

The eye: where it is, what it looks at, and what can be seen from there.

From [`crates/porpoise/src/graphics/camera.rs`](../../crates/porpoise/src/graphics/camera.rs), [`crates/porpoise/src/graphics/smooth.rs`](../../crates/porpoise/src/graphics/smooth.rs).

## `Camera`

Where the eye is, what it looks at, and the light.

```rust,ignore
struct Camera {
    eye: Place,
    at: Place,
    up: Place,
    angle: f32,
    near: f32,
    far: f32,
    shade: Colour,
    fog: Option<(f32, f32, Colour)>,
    middle: Point,
}
```

### `new`

An eye at one place that looks at another.

```rust,ignore
fn new(eye: Place, at: Place) -> Camera
```

### `angle`

How much it sees from top to bottom, in degrees. Less brings things nearer, like a zoom.

```rust,ignore
fn angle(mut self, degrees: f32) -> Camera
```

### `range`

How near and how far things are still drawn.

```rust,ignore
fn range(mut self, near: f32, far: f32) -> Camera
```

### `middle`

Where on the screen the place it looks at is, for a picture that leaves room for words.

```rust,ignore
fn middle(mut self, at: Point) -> Camera
```

### `fog`

Far things turn into this colour.

```rust,ignore
fn fog(mut self, from: f32, to: f32, colour: Colour) -> Camera
```

### `light`

Which way the light comes from, its colour, and the colour of the shade.

```rust,ignore
fn light(self, from: Place, sun: Colour, shade: Colour) -> Camera
```

### `dark`

No light yet, only the colour of the shade. Then up to three of the lights below.

```rust,ignore
fn dark(mut self, shade: Colour) -> Camera
```

### `sun`

A light from far away, which comes from this direction everywhere.

```rust,ignore
fn sun(self, from: Place, colour: Colour) -> Camera
```

### `lamp`

A light at a place in the world. Across a large face it falls off.

```rust,ignore
fn lamp(self, at: Place, colour: Colour) -> Camera
```

### `headlight`

A light that comes from the eye.

```rust,ignore
fn headlight(self, colour: Colour) -> Camera
```

### `ray_through`

The line from the eye through a point on the screen. `ray_through` does this for the camera that is in use.

```rust,ignore
fn ray_through(&self, at: Point) -> Ray
```

### `on_screen`

Where this camera shows a place in the world. `on_screen` does this for the camera that is in use.

```rust,ignore
fn on_screen(&self, at: Place) -> Option<Point>
```

## `camera`

Looks into the world. Models drawn after this are seen from here.

```rust,ignore
fn camera(camera: Camera)
```

## `on_screen`

Where a place in the world is on the screen, or `None` when it is behind the eye.

```rust,ignore
fn on_screen(at: Place) -> Option<Point>
```

## `Ray`

A straight line from somewhere into the world: what a shot or a pointer goes along. `way` is one long.

```rust,ignore
struct Ray {
    from: Place,
    way: Place,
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
fn enters(self, middle: Place, half: Place) -> Option<f32>
```

## `ray_through`

The line from the eye through a point on the screen, to find out what is under a pointer.

```rust,ignore
fn ray_through(at: Point) -> Ray
```

## `smooth`

Draws the part of the picture with depth, with smooth edges. What `draw` draws must not depend on anything that is not in the other three, or it will not be seen:

- `eye`: the camera. `draw` needs no other.
- `moved`: everything that moves by itself, each as a number of pixels. The faster it goes, the less of the past is kept, or it would leave a trail.
- `state`: everything else, such as what is chosen. When it changes, the past is dropped.

```rust,ignore
fn smooth(eye: Camera, moved: &[f32], state: &[i32], draw: impl FnOnce())
```
