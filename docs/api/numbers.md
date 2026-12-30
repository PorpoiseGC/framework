<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Numbers, places and chance

Whole numbers and decimals, used alike.

From [`crates/porpoise/src/math/number.rs`](../../crates/porpoise/src/math/number.rs), [`crates/porpoise/src/math/vec2.rs`](../../crates/porpoise/src/math/vec2.rs), [`crates/porpoise/src/math/vec3.rs`](../../crates/porpoise/src/math/vec3.rs), [`crates/porpoise/src/math/matrix.rs`](../../crates/porpoise/src/math/matrix.rs), [`crates/porpoise/src/random.rs`](../../crates/porpoise/src/random.rs), [`crates/porpoise/src/list.rs`](../../crates/porpoise/src/list.rs).

## `FloatExt`

What `core` leaves out: square roots, sines and friends.

```rust,ignore
trait FloatExt
```

### `sqrt`

The square root.

```rust,ignore
fn sqrt(self) -> f32
```

### `floor`

The whole number at or below this: -0.5 becomes -1.

```rust,ignore
fn floor(self) -> f32
```

### `round`

The nearest whole number. A half goes away from 0: -0.5 becomes -1.

```rust,ignore
fn round(self) -> f32
```

### `sin_degrees`

The sine of an angle in degrees.

```rust,ignore
fn sin_degrees(self) -> f32
```

### `cos_degrees`

The cosine of an angle in degrees.

```rust,ignore
fn cos_degrees(self) -> f32
```

### `move_towards`

Moves towards a goal by at most `step`.

```rust,ignore
fn move_towards(self, goal: impl Number, step: impl Number) -> f32
```

### `lerp`

A part of the way to a goal: 0.1 is a tenth of what is left.

```rust,ignore
fn lerp(self, goal: impl Number, part: f32) -> f32
```

### `follow`

Runs after a goal, fast when it is far away and slowly when it is near. Call it in every update. `speed` 3 takes about a second, and 9 a third of one.

```rust,ignore
fn follow(self, goal: impl Number, speed: f32) -> f32
```

## `smoothstep`

Starts and stops gently. `part` goes from 0 to 1, and so does the answer.

```rust,ignore
fn smoothstep(part: f32) -> f32
```

## `ease_out_back`

Grows from 0 to 1 and a little past it before it rests: for words and pictures that pop up. `part` goes from 0 to 1.

```rust,ignore
fn ease_out_back(part: f32) -> f32
```

## `Vec2`

A place on the screen, 640 across and 480 down, or a distance.

```rust,ignore
struct Vec2 {
    x: f32,
    y: f32,
}
```

### `length`

How long it is, when it is a distance or a speed.

```rust,ignore
fn length(self) -> f32
```

### `direction`

The same direction, one long. Nothing stays nothing.

```rust,ignore
fn direction(self) -> Vec2
```

### `dot`

How far one goes along the other, times how long that is: nothing when they are square to each other.

```rust,ignore
fn dot(self, other: Vec2) -> f32
```

### `near`

Whether two places are closer than this, in pixels.

```rust,ignore
fn near(self, other: impl Into<Vec2>, distance: impl Number) -> bool
```

### `move_by`

Moves it, by so much each way.

```rust,ignore
fn move_by(&mut self, x: impl Number, y: impl Number)
```

### `keep_on_screen`

Keeps the place a little inside the edges.

```rust,ignore
fn keep_on_screen(&mut self)
```

### `is_off_screen`

Far enough outside that nobody sees it any more.

```rust,ignore
fn is_off_screen(self) -> bool
```

### `is_below_screen`

Fell out at the bottom.

```rust,ignore
fn is_below_screen(self) -> bool
```

### `rotated`

Turned clockwise about the top left corner, in degrees. For a direction or a speed.

```rust,ignore
fn rotated(self, degrees: impl Number) -> Vec2
```

### `angle`

Which way it points, in degrees clockwise from the right.

```rust,ignore
fn angle(self) -> f32
```

### `lerp`

Part of the way to another place: 0 is this one, 1 is the other.

```rust,ignore
fn lerp(self, other: Vec2, amount: f32) -> Vec2
```

## `vec2`

A place on the screen, from whole numbers or decimals.

```rust,ignore
fn vec2(x: impl Number, y: impl Number) -> Vec2
```

## `Vec3`

A place in the world: x to the right, y up, z towards you.

```rust,ignore
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}
```

### `dot`

How far one goes along the other, times how long that is.

```rust,ignore
fn dot(self, o: Vec3) -> f32
```

### `cross`

The direction that is square to both.

```rust,ignore
fn cross(self, o: Vec3) -> Vec3
```

### `length`

How far it is from the middle of the world.

```rust,ignore
fn length(self) -> f32
```

### `direction`

The same direction, one long.

```rust,ignore
fn direction(self) -> Vec3
```

### `near`

Whether two places are closer than this.

```rust,ignore
fn near(self, other: Vec3, distance: impl Number) -> bool
```

### `move_by`

Moves it, by so much each way.

```rust,ignore
fn move_by(&mut self, x: impl Number, y: impl Number, z: impl Number)
```

### `heading`

How far to turn a model so that it looks this way. Models look away from you, along -z.

```rust,ignore
fn heading(self) -> f32
```

### `move_towards`

Moves towards a goal by at most `step`.

```rust,ignore
fn move_towards(self, goal: Vec3, step: impl Number) -> Vec3
```

### `lerp`

Part of the way to another place: 0 is this one, 1 is the other.

```rust,ignore
fn lerp(self, other: Vec3, amount: f32) -> Vec3
```

## `vec3`

A place in the world, from whole numbers or decimals.

```rust,ignore
fn vec3(x: impl Number, y: impl Number, z: impl Number) -> Vec3
```

## `Matrix`

A turn and a move: three rows of four, as the graphics chip wants them.

### `after`

First `other`, then this.

```rust,ignore
fn after(&self, other: &Matrix) -> Matrix
```

### `transform_point`

Where a place comes to.

```rust,ignore
fn transform_point(&self, p: Vec3) -> Vec3
```

### `rotate`

Only the turn, for directions.

```rust,ignore
fn rotate(&self, p: Vec3) -> Vec3
```

### `inverse_transform_point`

The opposite of `apply`, for a matrix that only turns and moves.

```rust,ignore
fn inverse_transform_point(&self, p: Vec3) -> Vec3
```

### `inverse_rotate`

The opposite of `rotate`.

```rust,ignore
fn inverse_rotate(&self, p: Vec3) -> Vec3
```

### `position`

Where it moves things to.

```rust,ignore
fn position(&self) -> Vec3
```

### `from_quaternion`

From a turn as four numbers, as 3D programs write it.

```rust,ignore
fn from_quaternion([x, y, z, w]: [f32; 4], to: Vec3) -> Matrix
```

### `rotated`

Turns about z, then x, then y, in degrees, and then moves.

```rust,ignore
fn rotated(x: f32, y: f32, z: f32, to: Vec3) -> Matrix
```

### `look_at`

The world as an eye sees it, from a place to another. `up` is what is up for it.

```rust,ignore
fn look_at(from: Vec3, at: Vec3, up: Vec3) -> Matrix
```

### `scaled`

Makes things larger along each axis before they are turned.

```rust,ignore
fn scaled(&self, by: Vec3) -> Matrix
```

## `set_random_seed`

Starts chance again from a number, so that the same game can be played twice.

```rust,ignore
fn set_random_seed(seed: u32)
```

## `random`

A number from `low` up to `high`: whole numbers give a whole one and may reach `high`, decimals give a decimal.

```rust,ignore
fn random<N: Range>(low: N, high: N) -> N
```

## `one_in`

True about once in `times` calls.

```rust,ignore
fn one_in(times: u32) -> bool
```

## `List`

What game code often wants from a list.

```rust,ignore
trait List<T>
```

### `remove_if`

Takes out everything that fits the question, and says how many that were.

```rust,ignore
fn remove_if(&mut self, question: impl FnMut(&T) -> bool) -> i32
```
