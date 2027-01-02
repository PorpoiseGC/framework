<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Camera and light

Set where the camera is, what it looks at and what lights the world.

Included in `porpoise::prelude`. New to this? Read [3D](../3d.md) first.

| Set the camera and the lights |  |
| --- | --- |
| [`camera`](#camera) | Sets the camera for the models that you draw after this call. |
| [`Camera`](#camera-1) | A camera: its position, what it looks at, and the light. |
| [`Camera::new`](#cameranew) | Returns a camera at one position that looks at another, with one white sun. |
| [`Camera::fov`](#camerafov) | Sets the angle that the camera sees from top to bottom, in degrees. |
| [`Camera::range`](#camerarange) | Sets the nearest and the farthest distance that is drawn. |
| [`Camera::screen_center`](#camerascreen_center) | Sets the point on the screen where the position that the camera looks at appears. |
| [`Camera::fog`](#camerafog) | Adds fog, which starts at the distance `from` and hides everything from the distance `to`. |
| [`Camera::light`](#cameralight) | Replaces all lights with one sun. |
| [`Camera::ambient`](#cameraambient) | Removes all lights and sets the color of the shade. |
| [`Camera::sun`](#camerasun) | Adds a light that comes from one direction everywhere. |
| [`Camera::lamp`](#cameralamp) | Adds a light at a position in the world. |
| [`Camera::headlight`](#cameraheadlight) | Adds a light at the position of the camera. |
| [`Camera::ray_through`](#cameraray_through) | Returns the ray from this camera through a point on the screen. |
| [`Camera::world_to_screen`](#cameraworld_to_screen) | Returns the point on the screen where this camera shows a position, or `None` if it is behind the camera. |

| Find what is at a point on the screen |  |
| --- | --- |
| [`ray_through`](#ray_through) | Returns the ray from the camera through a point on the screen, to find what is under a pointer. |
| [`world_to_screen`](#world_to_screen) | Returns the point on the screen for a position in the world, or `None` if it is behind the camera. |
| [`Ray`](#ray) | A straight line from a position into the world, such as the path of a shot. |
| [`Ray::seen_from`](#rayseen_from) | Returns this ray as seen from something that is rotated and moved by `thing`. |
| [`Ray::enters`](#rayenters) | Returns the distance at which the ray enters a box, or `None` if it misses. |

| Smooth the edges |  |
| --- | --- |
| [`antialias`](#antialias) | Draws a 3D scene with smooth edges. |

## Set the camera and the lights

### `camera`

```rust,ignore
fn camera(camera: Camera)
```

Sets the camera for the models that you draw after this call.

### `Camera`

```rust,ignore
struct Camera
```

A camera: its position, what it looks at, and the light.

| Field | Type | Meaning |
| --- | --- | --- |
| `eye` | `Vec3` | The position of the camera. |
| `at` | `Vec3` | The position that it looks at. |
| `up` | `Vec3` | The direction that is up on the screen. The default is (0, 1, 0). |
| `fov` | `f32` | The angle that it sees from top to bottom, in degrees. |
| `near` | `f32` | The nearest distance that is drawn. |
| `far` | `f32` | The farthest distance that is drawn. |
| `shade` | `Color` | The color of what no light reaches. |
| `fog` | `Option<(f32, f32, Color)>` | The distance where the fog starts, the distance where it hides everything, and its color. |
| `screen_center` | `Vec2` | The point on the screen where the position that it looks at appears. |

#### `Camera::new`

```rust,ignore
fn new(eye: Vec3, at: Vec3) -> Camera
```

Returns a camera at one position that looks at another, with one white sun.

#### `Camera::fov`

```rust,ignore
fn fov(mut self, degrees: f32) -> Camera
```

Sets the angle that the camera sees from top to bottom, in degrees. A smaller angle zooms in. The default is 45.

#### `Camera::range`

```rust,ignore
fn range(mut self, near: f32, far: f32) -> Camera
```

Sets the nearest and the farthest distance that is drawn. The defaults are 0.5 and 200.

`far` is not an exact edge. Porpoise leaves out a model, or a piece of a large model, that is clearly beyond `far`, and draws the others completely. The graphics chip cuts everything at four times `far`.

Triangles that cross `near` are slow: choose a `near` that no detailed model reaches.

#### `Camera::screen_center`

```rust,ignore
fn screen_center(mut self, at: Vec2) -> Camera
```

Sets the point on the screen where the position that the camera looks at appears. The default is the middle. Use it to leave space for text.

#### `Camera::fog`

```rust,ignore
fn fog(mut self, from: f32, to: f32, color: Color) -> Camera
```

Adds fog, which starts at the distance `from` and hides everything from the distance `to`.

#### `Camera::light`

```rust,ignore
fn light(self, from: Vec3, sun: Color, shade: Color) -> Camera
```

Replaces all lights with one sun. `from` is the direction that its light comes from, and `shade` the color of what it does not reach.

#### `Camera::ambient`

```rust,ignore
fn ambient(mut self, shade: Color) -> Camera
```

Removes all lights and sets the color of the shade. Add up to three lights after it.

#### `Camera::sun`

```rust,ignore
fn sun(self, from: Vec3, color: Color) -> Camera
```

Adds a light that comes from one direction everywhere. A camera has at most three lights, and more are ignored.

#### `Camera::lamp`

```rust,ignore
fn lamp(self, at: Vec3, color: Color) -> Camera
```

Adds a light at a position in the world. It does not get weaker with distance. Porpoise calculates light at each vertex, so divide large faces near a lamp. A camera has at most three lights, and more are ignored.

#### `Camera::headlight`

```rust,ignore
fn headlight(self, color: Color) -> Camera
```

Adds a light at the position of the camera. A camera has at most three lights, and more are ignored.

#### `Camera::ray_through`

```rust,ignore
fn ray_through(&self, at: Vec2) -> Ray
```

Returns the ray from this camera through a point on the screen. The function `ray_through` does this for the camera in use.

#### `Camera::world_to_screen`

```rust,ignore
fn world_to_screen(&self, at: Vec3) -> Option<Vec2>
```

Returns the point on the screen where this camera shows a position, or `None` if it is behind the camera. The function `world_to_screen` does this for the camera in use.

## Find what is at a point on the screen

### `ray_through`

```rust,ignore
fn ray_through(at: Vec2) -> Ray
```

Returns the ray from the camera through a point on the screen, to find what is under a pointer.

### `world_to_screen`

```rust,ignore
fn world_to_screen(at: Vec3) -> Option<Vec2>
```

Returns the point on the screen for a position in the world, or `None` if it is behind the camera. The point can be outside the screen.

### `Ray`

```rust,ignore
struct Ray
```

A straight line from a position into the world, such as the path of a shot.

| Field | Type | Meaning |
| --- | --- | --- |
| `origin` | `Vec3` | The position where it starts. |
| `direction` | `Vec3` | The direction, with a length of 1. |

#### `Ray::seen_from`

```rust,ignore
fn seen_from(self, thing: &Matrix) -> Ray
```

Returns this ray as seen from something that is rotated and moved by `thing`.

#### `Ray::enters`

```rust,ignore
fn enters(self, middle: Vec3, half: Vec3) -> Option<f32>
```

Returns the distance at which the ray enters a box, or `None` if it misses. `middle` is the middle of the box, and `half` is half its size. From inside, returns 0.

## Smooth the edges

### `antialias`

```rust,ignore
fn antialias(eye: Camera, moved: &[f32], state: &[i32], draw: impl FnOnce())
```

Draws a 3D scene with smooth edges. Everything that changes what `draw` shows must be in the other arguments, or the screen will not show the change:

- `eye`: the camera. Do not call `camera` in `draw`.
- `moved`: everything that moves, each as a number of pixels. The faster it moves, the less Porpoise blends, or it would leave a trail.
- `state`: everything else, such as what is chosen. When it changes, blending starts again.

Made from [`crates/porpoise/src/graphics/camera.rs`](../../crates/porpoise/src/graphics/camera.rs), [`crates/porpoise/src/graphics/antialias.rs`](../../crates/porpoise/src/graphics/antialias.rs).
