<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Numbers, places and chance

Whole numbers and decimals, used alike.

From [`crates/porpoise/src/math/number.rs`](../../crates/porpoise/src/math/number.rs), [`crates/porpoise/src/math/point.rs`](../../crates/porpoise/src/math/point.rs), [`crates/porpoise/src/math/place.rs`](../../crates/porpoise/src/math/place.rs), [`crates/porpoise/src/math/matrix.rs`](../../crates/porpoise/src/math/matrix.rs), [`crates/porpoise/src/random.rs`](../../crates/porpoise/src/random.rs), [`crates/porpoise/src/list.rs`](../../crates/porpoise/src/list.rs).

## `Decimal`

What `core` leaves out: square roots, sines and friends.

```rust,ignore
trait Decimal
```

### `root`

The square root.

```rust,ignore
fn root(self) -> f32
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

### `sine`

The sine of an angle in degrees.

```rust,ignore
fn sine(self) -> f32
```

### `cosine`

The cosine of an angle in degrees.

```rust,ignore
fn cosine(self) -> f32
```

### `towards`

Moves towards a goal by at most `step`.

```rust,ignore
fn towards(self, goal: impl Number, step: impl Number) -> f32
```

### `ease`

A part of the way to a goal: 0.1 is a tenth of what is left.

```rust,ignore
fn ease(self, goal: impl Number, part: f32) -> f32
```

### `follow`

Runs after a goal, fast when it is far away and slowly when it is near. Call it in every update. `speed` 3 takes about a second, and 9 a third of one.

```rust,ignore
fn follow(self, goal: impl Number, speed: f32) -> f32
```

### `growth`

e to the power of this: for things that grow or fade by the same share all the time.

```rust,ignore
fn growth(self) -> f32
```

## `glide`

Starts and stops gently. `part` goes from 0 to 1, and so does the answer.

```rust,ignore
fn glide(part: f32) -> f32
```

## `pop`

Grows from 0 to 1 and a little past it before it rests: for words and pictures that pop up. `part` goes from 0 to 1.

```rust,ignore
fn pop(part: f32) -> f32
```

## `Point`

A place on the screen, 640 across and 480 down, or a distance.

```rust,ignore
struct Point {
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
fn direction(self) -> Point
```

### `dot`

How far one goes along the other, times how long that is: nothing when they are square to each other.

```rust,ignore
fn dot(self, other: Point) -> f32
```

### `near`

Whether two places are closer than this, in pixels.

```rust,ignore
fn near(self, other: impl Into<Point>, distance: impl Number) -> bool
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

### `turned`

Turned clockwise about the top left corner, in degrees. For a direction or a speed.

```rust,ignore
fn turned(self, degrees: impl Number) -> Point
```

### `angle`

Which way it points, in degrees clockwise from the right.

```rust,ignore
fn angle(self) -> f32
```

### `mix`

Part of the way to another place: 0 is this one, 1 is the other.

```rust,ignore
fn mix(self, other: Point, amount: f32) -> Point
```

## `point`

A place on the screen, from whole numbers or decimals.

```rust,ignore
fn point(x: impl Number, y: impl Number) -> Point
```

## `Place`

A place in the world: x to the right, y up, z towards you.

```rust,ignore
struct Place {
    x: f32,
    y: f32,
    z: f32,
}
```

### `dot`

How far one goes along the other, times how long that is.

```rust,ignore
fn dot(self, o: Place) -> f32
```

### `cross`

The direction that is square to both.

```rust,ignore
fn cross(self, o: Place) -> Place
```

### `length`

How far it is from the middle of the world.

```rust,ignore
fn length(self) -> f32
```

### `direction`

The same direction, one long.

```rust,ignore
fn direction(self) -> Place
```

### `near`

Whether two places are closer than this.

```rust,ignore
fn near(self, other: Place, distance: impl Number) -> bool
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

### `towards`

Moves towards a goal by at most `step`.

```rust,ignore
fn towards(self, goal: Place, step: impl Number) -> Place
```

### `mix`

Part of the way to another place: 0 is this one, 1 is the other.

```rust,ignore
fn mix(self, other: Place, amount: f32) -> Place
```

## `place`

A place in the world, from whole numbers or decimals.

```rust,ignore
fn place(x: impl Number, y: impl Number, z: impl Number) -> Place
```

## `Matrix`

A turn and a move: three rows of four, as the graphics chip wants them.

### `after`

First `other`, then this.

```rust,ignore
fn after(&self, other: &Matrix) -> Matrix
```

### `apply`

Where a place comes to.

```rust,ignore
fn apply(&self, p: Place) -> Place
```

### `turn`

Only the turn, for directions.

```rust,ignore
fn turn(&self, p: Place) -> Place
```

### `undo`

The opposite of `apply`, for a matrix that only turns and moves.

```rust,ignore
fn undo(&self, p: Place) -> Place
```

### `turn_back`

The opposite of `turn`.

```rust,ignore
fn turn_back(&self, p: Place) -> Place
```

### `place`

Where it moves things to.

```rust,ignore
fn place(&self) -> Place
```

### `from_quaternion`

From a turn as four numbers, as 3D programs write it.

```rust,ignore
fn from_quaternion([x, y, z, w]: [f32; 4], to: Place) -> Matrix
```

### `turned`

Turns about z, then x, then y, in degrees, and then moves.

```rust,ignore
fn turned(x: f32, y: f32, z: f32, to: Place) -> Matrix
```

### `looking`

The world as an eye sees it, from a place to another. `up` is what is up for it.

```rust,ignore
fn looking(from: Place, at: Place, up: Place) -> Matrix
```

### `stretched`

Makes things larger along each axis before they are turned.

```rust,ignore
fn stretched(&self, by: Place) -> Matrix
```

## `random_seed`

Starts chance again from a number, so that the same game can be played twice.

```rust,ignore
fn random_seed(seed: u32)
```

## `random`

A number from `low` up to `high`: whole numbers give a whole one and may reach `high`, decimals give a decimal.

```rust,ignore
fn random<N: Range>(low: N, high: N) -> N
```

## `chance`

True about once in `times` calls.

```rust,ignore
fn chance(times: u32) -> bool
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
