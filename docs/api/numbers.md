<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Math and random numbers

Vectors, matrices and functions for decimal numbers. Angles are in degrees, except for [`sin`](#sin), [`cos`](#cos), [`atan2`](#atan2) and [`exp`](#exp), which are those of C.

Included in `porpoise::prelude`. New to this? Read [Movement and math](../movement.md) first.

| Work with points on the screen |  |
| --- | --- |
| [`vec2`](#vec2) | Makes a [`Vec2`](#vec2-1) from integers or decimals. |
| [`Vec2`](#vec2-1) | A position, a distance or a speed on the screen, in pixels. |
| [`Vec2::length`](#vec2length) | Returns the length of the vector, such as the distance `(a - b).length()` in pixels. |
| [`Vec2::direction`](#vec2direction) | Returns a vector with this direction and the length 1 (normalized). |
| [`Vec2::dot`](#vec2dot) | Returns the dot product. |
| [`Vec2::near`](#vec2near) | Returns `true` if the distance to `other` is less than `distance` pixels. |
| [`Vec2::move_by`](#vec2move_by) | Adds `x` and `y` to the position, in pixels. |
| [`Vec2::keep_on_screen`](#vec2keep_on_screen) | Moves the position to at least 20 pixels inside the edges of the screen. |
| [`Vec2::is_off_screen`](#vec2is_off_screen) | Returns `true` if the position is more than 40 pixels outside the screen. |
| [`Vec2::is_below_screen`](#vec2is_below_screen) | Returns `true` if the position is more than 20 pixels below the screen (`y` above 500). |
| [`Vec2::rotated`](#vec2rotated) | Returns the direction or speed, turned clockwise by an angle in degrees. |
| [`Vec2::angle`](#vec2angle) | Returns the angle of the vector in degrees, clockwise from the right. |
| [`Vec2::lerp`](#vec2lerp) | Returns a point between two points. |

| Work with positions in a 3D world |  |
| --- | --- |
| [`vec3`](#vec3) | Makes a [`Vec3`](#vec3-1) from integers or decimals. |
| [`Vec3`](#vec3-1) | A position, a distance or a direction in a 3D world. |
| [`Vec3::dot`](#vec3dot) | Returns the dot product. |
| [`Vec3::cross`](#vec3cross) | Returns the cross product: a vector at a right angle to both. |
| [`Vec3::length`](#vec3length) | Returns the length of the vector, such as the distance `(a - b).length()`. |
| [`Vec3::direction`](#vec3direction) | Returns a vector with this direction and the length 1 (normalized). |
| [`Vec3::fast_direction`](#vec3fast_direction) | Returns almost the same as [`direction`](#vec3direction), more than 3 times as fast. |
| [`Vec3::near`](#vec3near) | Returns `true` if the distance to `other` is less than `distance`, in units of the world. |
| [`Vec3::move_by`](#vec3move_by) | Adds `x`, `y` and `z` to the position. |
| [`Vec3::heading`](#vec3heading) | Returns the angle in degrees that turns a model into this direction, around the vertical axis. |
| [`Vec3::move_towards`](#vec3move_towards) | Returns a position that is closer to `goal` by at most `step`, and never past it. |
| [`Vec3::lerp`](#vec3lerp) | Returns a point between two points. |
| [`Matrix`](#matrix) | A rotation and a move in a 3D world: three rows of four numbers. |
| [`Matrix::after`](#matrixafter) | Returns a matrix that applies `other` first, and then this one. |
| [`Matrix::transform_point`](#matrixtransform_point) | Returns the position to which the matrix moves the point `p`. |
| [`Matrix::transform_points`](#matrixtransform_points) | Moves many points at once, about 3 times as fast as [`transform_point`](#matrixtransform_point) for each one. |
| [`Matrix::rotate`](#matrixrotate) | Rotates a direction, without the move. |
| [`Matrix::inverse_transform_point`](#matrixinverse_transform_point) | Undoes [`transform_point`](#matrixtransform_point). |
| [`Matrix::inverse_rotate`](#matrixinverse_rotate) | Undoes [`rotate`](#matrixrotate). |
| [`Matrix::position`](#matrixposition) | Returns the move, which is the position of an object with this matrix. |
| [`Matrix::from_quaternion`](#matrixfrom_quaternion) | Makes a matrix from a quaternion `[x, y, z, w]` of length 1, and a move to `to`. |
| [`Matrix::rotated`](#matrixrotated) | Makes a matrix that rotates around the z axis, then x, then y, and then moves to `to`. |
| [`Matrix::look_at`](#matrixlook_at) | Makes the view matrix of a camera at `from` that looks at `at`. |
| [`Matrix::scaled`](#matrixscaled) | Returns a matrix that scales along each axis first, and then does what this one does. |

| Get random numbers |  |
| --- | --- |
| [`random`](#random) | Returns a random number from `low` to `high`. |
| [`one_in`](#one_in) | Returns `true` in about one of `times` calls, such as `one_in(60)` for about once a second in `update`. |
| [`set_random_seed`](#set_random_seed) | Sets the seed of [`random`](#random) and [`one_in`](#one_in). |

| Calculate with decimals |  |
| --- | --- |
| [`FloatExt`](#floatext) | Functions for `f32`: movement towards a goal, and the math that Rust has only in its standard library. |
| [`FloatExt::sqrt`](#floatextsqrt) | Returns the square root. |
| [`FloatExt::floor`](#floatextfloor) | Rounds down to a whole number: 1.7 becomes 1.0, and -0.5 becomes -1.0. |
| [`FloatExt::round`](#floatextround) | Rounds to the nearest whole number. |
| [`FloatExt::sin_degrees`](#floatextsin_degrees) | Returns the sine of an angle in degrees, from -1.0 to 1.0. |
| [`FloatExt::cos_degrees`](#floatextcos_degrees) | Returns the cosine of an angle in degrees, from -1.0 to 1.0. |
| [`FloatExt::move_towards`](#floatextmove_towards) | Returns a number that is closer to `goal` by at most `step`, and never past it. |
| [`FloatExt::lerp`](#floatextlerp) | Returns the number between this one and `goal`. |
| [`FloatExt::follow`](#floatextfollow) | Returns a number that is closer to `goal`, with smaller steps the nearer it is. |
| [`smoothstep`](#smoothstep) | Returns a curve from 0.0 to 1.0 that starts and stops gently. |
| [`ease_out_back`](#ease_out_back) | Returns a curve from 0.0 to 1.0 that first goes a little past 1.0. |

| Calculate with radians |  |
| --- | --- |
| [`sin`](#sin) | Returns the sine of an angle in radians. |
| [`cos`](#cos) | Returns the cosine of an angle in radians. |
| [`atan2`](#atan2) | Returns the angle of a direction in radians, from -π to π. |
| [`exp`](#exp) | Returns e to the power of `x`. |
| [`pow`](#pow) | Returns `base` to the power of `x`. |

| Change a list |  |
| --- | --- |
| [`List`](#list) | An extra method for every `Vec`. |
| [`List::remove_if`](#listremove_if) | Removes every item for which `question` returns `true`. |

## Work with points on the screen

### `vec2`

```rust,ignore
fn vec2(x: impl Number, y: impl Number) -> Vec2
```

Makes a [`Vec2`](#vec2-1) from integers or decimals.

### `Vec2`

```rust,ignore
struct Vec2
```

A position, a distance or a speed on the screen, in pixels.

The screen is 640 pixels wide, or 853 after `wide_screen(true)`, and 480 high. `x` grows to the right, and `y` grows downwards. You can add and subtract two vectors, and multiply one by a number.

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | `f32` | The horizontal part. It grows to the right. |
| `y` | `f32` | The vertical part. It grows downwards. |

**Example**

```rust
let mut ship = vec2(320, 240);
let speed = vec2(2, 0);
ship += speed * 3;
```

#### `Vec2::length`

```rust,ignore
fn length(self) -> f32
```

Returns the length of the vector, such as the distance `(a - b).length()` in pixels.

#### `Vec2::direction`

```rust,ignore
fn direction(self) -> Vec2
```

Returns a vector with this direction and the length 1 (normalized).

Multiply it by a speed. A vector of length 0 has no direction, and stays as it is.

#### `Vec2::dot`

```rust,ignore
fn dot(self, other: Vec2) -> f32
```

Returns the dot product.

The result is positive when both point roughly the same way, 0 at a right angle, and negative when they point apart.

#### `Vec2::near`

```rust,ignore
fn near(self, other: impl Into<Vec2>, distance: impl Number) -> bool
```

Returns `true` if the distance to `other` is less than `distance` pixels.

#### `Vec2::move_by`

```rust,ignore
fn move_by(&mut self, x: impl Number, y: impl Number)
```

Adds `x` and `y` to the position, in pixels.

#### `Vec2::keep_on_screen`

```rust,ignore
fn keep_on_screen(&mut self)
```

Moves the position to at least 20 pixels inside the edges of the screen.

The screen is [`page_width`](shapes.md#page_width) pixels wide, so more after `wide_screen(true)`, and 480 high.

#### `Vec2::is_off_screen`

```rust,ignore
fn is_off_screen(self) -> bool
```

Returns `true` if the position is more than 40 pixels outside the screen.

The screen is [`page_width`](shapes.md#page_width) pixels wide, so more after `wide_screen(true)`, and 480 high.

#### `Vec2::is_below_screen`

```rust,ignore
fn is_below_screen(self) -> bool
```

Returns `true` if the position is more than 20 pixels below the screen (`y` above 500).

#### `Vec2::rotated`

```rust,ignore
fn rotated(self, degrees: impl Number) -> Vec2
```

Returns the direction or speed, turned clockwise by an angle in degrees.

#### `Vec2::angle`

```rust,ignore
fn angle(self) -> f32
```

Returns the angle of the vector in degrees, clockwise from the right.

0 is right, 90 is down, 180 is left, and -90 is up.

#### `Vec2::lerp`

```rust,ignore
fn lerp(self, other: Vec2, amount: f32) -> Vec2
```

Returns a point between two points.

`amount` 0.0 is the point itself, 0.5 is halfway, and 1.0 is `other`.

## Work with positions in a 3D world

### `vec3`

```rust,ignore
fn vec3(x: impl Number, y: impl Number, z: impl Number) -> Vec3
```

Makes a [`Vec3`](#vec3-1) from integers or decimals.

### `Vec3`

```rust,ignore
struct Vec3
```

A position, a distance or a direction in a 3D world.

`x` grows to the right, `y` grows upwards, and `z` grows towards the viewer. You choose what one unit means, for example a meter.

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | `f32` | It grows to the right. |
| `y` | `f32` | It grows upwards. |
| `z` | `f32` | It grows towards the viewer. |

#### `Vec3::dot`

```rust,ignore
fn dot(self, o: Vec3) -> f32
```

Returns the dot product.

The result is positive when both point roughly the same way, 0 at a right angle, and negative when they point apart.

#### `Vec3::cross`

```rust,ignore
fn cross(self, o: Vec3) -> Vec3
```

Returns the cross product: a vector at a right angle to both.

#### `Vec3::length`

```rust,ignore
fn length(self) -> f32
```

Returns the length of the vector, such as the distance `(a - b).length()`.

#### `Vec3::direction`

```rust,ignore
fn direction(self) -> Vec3
```

Returns a vector with this direction and the length 1 (normalized).

A vector of length 0 has no direction, and stays as it is.

#### `Vec3::fast_direction`

```rust,ignore
fn fast_direction(self) -> Vec3
```

Returns almost the same as [`direction`](#vec3direction), more than 3 times as fast.

Use it for what you only draw, such as the normals of a surface that moves. On the console, the last digits differ from those of `direction`, so a game that decides something with them can go differently in a test on your computer.

#### `Vec3::near`

```rust,ignore
fn near(self, other: Vec3, distance: impl Number) -> bool
```

Returns `true` if the distance to `other` is less than `distance`, in units of the world.

#### `Vec3::move_by`

```rust,ignore
fn move_by(&mut self, x: impl Number, y: impl Number, z: impl Number)
```

Adds `x`, `y` and `z` to the position.

#### `Vec3::heading`

```rust,ignore
fn heading(self) -> f32
```

Returns the angle in degrees that turns a model into this direction, around the vertical axis.

A model with the angle 0 looks away from the viewer, along negative `z`.

#### `Vec3::move_towards`

```rust,ignore
fn move_towards(self, goal: Vec3, step: impl Number) -> Vec3
```

Returns a position that is closer to `goal` by at most `step`, and never past it.

#### `Vec3::lerp`

```rust,ignore
fn lerp(self, other: Vec3, amount: f32) -> Vec3
```

Returns a point between two points.

`amount` 0.0 is the point itself, 0.5 is halfway, and 1.0 is `other`.

### `Matrix`

```rust,ignore
struct Matrix
```

A rotation and a move in a 3D world: three rows of four numbers.

The first three columns are the rotation, and the last one is the move. The graphics chip uses this layout.

#### `Matrix::after`

```rust,ignore
fn after(&self, other: &Matrix) -> Matrix
```

Returns a matrix that applies `other` first, and then this one.

#### `Matrix::transform_point`

```rust,ignore
fn transform_point(&self, p: Vec3) -> Vec3
```

Returns the position to which the matrix moves the point `p`.

#### `Matrix::transform_points`

```rust,ignore
fn transform_points(&self, points: &mut [Vec3])
```

Moves many points at once, about 3 times as fast as [`transform_point`](#matrixtransform_point) for each one.

Use it for points that you only draw. On the console, the last digits differ from those of `transform_point`, so a game that decides something with them can go differently in a test on your computer.

#### `Matrix::rotate`

```rust,ignore
fn rotate(&self, p: Vec3) -> Vec3
```

Rotates a direction, without the move.

#### `Matrix::inverse_transform_point`

```rust,ignore
fn inverse_transform_point(&self, p: Vec3) -> Vec3
```

Undoes [`transform_point`](#matrixtransform_point). Works only for a matrix without a scale.

#### `Matrix::inverse_rotate`

```rust,ignore
fn inverse_rotate(&self, p: Vec3) -> Vec3
```

Undoes [`rotate`](#matrixrotate). Works only for a matrix without a scale.

#### `Matrix::position`

```rust,ignore
fn position(&self) -> Vec3
```

Returns the move, which is the position of an object with this matrix.

#### `Matrix::from_quaternion`

```rust,ignore
fn from_quaternion([x, y, z, w]: [f32; 4], to: Vec3) -> Matrix
```

Makes a matrix from a quaternion `[x, y, z, w]` of length 1, and a move to `to`.

#### `Matrix::rotated`

```rust,ignore
fn rotated(x: f32, y: f32, z: f32, to: Vec3) -> Matrix
```

Makes a matrix that rotates around the z axis, then x, then y, and then moves to `to`. The angles are in degrees.

#### `Matrix::look_at`

```rust,ignore
fn look_at(from: Vec3, at: Vec3, up: Vec3) -> Matrix
```

Makes the view matrix of a camera at `from` that looks at `at`. `up` is the direction that is up in the image.

#### `Matrix::scaled`

```rust,ignore
fn scaled(&self, by: Vec3) -> Matrix
```

Returns a matrix that scales along each axis first, and then does what this one does.

## Get random numbers

### `random`

```rust,ignore
fn random<N: Range>(low: N, high: N) -> N
```

Returns a random number from `low` to `high`.

With integers, both `low` and `high` can come up. With decimals, the result is any number between them. `low` must not be above `high`.

**Example**

```rust
let dice = random(1, 6);
let size = random(0.5, 1.5);
```

### `one_in`

```rust,ignore
fn one_in(times: u32) -> bool
```

Returns `true` in about one of `times` calls, such as `one_in(60)` for about once a second in `update`.

With 0 or 1, the result is always `true`.

### `set_random_seed`

```rust,ignore
fn set_random_seed(seed: u32)
```

Sets the seed of [`random`](#random) and [`one_in`](#one_in). The same seed gives the same numbers in the same order.

Without this call, each start of the game has another seed. In tests, the seed is always the same.

## Calculate with decimals

### `FloatExt`

```rust,ignore
trait FloatExt
```

Functions for `f32`: movement towards a goal, and the math that Rust has only in its standard library.

The GameCube has no standard library. These functions are in the prelude, so `x.sqrt()` works as usual.

**Example**

```rust
let mut x: f32 = 0.0;
x = x.move_towards(100, 2); // 2.0
x = x.follow(100, 5.0);
```

#### `FloatExt::sqrt`

```rust,ignore
fn sqrt(self) -> f32
```

Returns the square root.

#### `FloatExt::floor`

```rust,ignore
fn floor(self) -> f32
```

Rounds down to a whole number: 1.7 becomes 1.0, and -0.5 becomes -1.0.

#### `FloatExt::round`

```rust,ignore
fn round(self) -> f32
```

Rounds to the nearest whole number. A half is rounded away from 0: 0.5 becomes 1.0, and -0.5 becomes -1.0.

#### `FloatExt::sin_degrees`

```rust,ignore
fn sin_degrees(self) -> f32
```

Returns the sine of an angle in degrees, from -1.0 to 1.0.

#### `FloatExt::cos_degrees`

```rust,ignore
fn cos_degrees(self) -> f32
```

Returns the cosine of an angle in degrees, from -1.0 to 1.0.

#### `FloatExt::move_towards`

```rust,ignore
fn move_towards(self, goal: impl Number, step: impl Number) -> f32
```

Returns a number that is closer to `goal` by at most `step`, and never past it.

Call it in every update for a constant speed: `x = x.move_towards(goal, 2)`.

#### `FloatExt::lerp`

```rust,ignore
fn lerp(self, goal: impl Number, part: f32) -> f32
```

Returns the number between this one and `goal`. `part` 0.0 is this number, 0.5 is halfway, and 1.0 is the goal.

A `part` below 0.0 or above 1.0 goes past the ends.

#### `FloatExt::follow`

```rust,ignore
fn follow(self, goal: impl Number, speed: f32) -> f32
```

Returns a number that is closer to `goal`, with smaller steps the nearer it is.

Call it in every update: `x = x.follow(goal, 5.0)`. With a `speed` of 3.0, 95% of the way takes a second. With 9.0, it takes a third of a second.

### `smoothstep`

```rust,ignore
fn smoothstep(part: f32) -> f32
```

Returns a curve from 0.0 to 1.0 that starts and stops gently.

`part` is how much of the animation is over, from 0.0 to 1.0. Values outside are moved to the nearest end.

### `ease_out_back`

```rust,ignore
fn ease_out_back(part: f32) -> f32
```

Returns a curve from 0.0 to 1.0 that first goes a little past 1.0.

Use it for things that pop up. The highest value is about 1.1. `part` is how much of the animation is over, from 0.0 to 1.0. Values outside are moved to the nearest end.

**Example**

```rust
draw(STAR.scale(ease_out_back(0.5)), vec2(320, 240));
```

## Calculate with radians

### `sin`

```rust,ignore
fn sin(x: f32) -> f32
```

Returns the sine of an angle in radians. The error is below 0.000001, for angles of up to a million.

### `cos`

```rust,ignore
fn cos(x: f32) -> f32
```

Returns the cosine of an angle in radians. The error is below 0.000001, for angles of up to a million.

### `atan2`

```rust,ignore
fn atan2(y: f32, x: f32) -> f32
```

Returns the angle of a direction in radians, from -π to π.

### `exp`

```rust,ignore
fn exp(x: f32) -> f32
```

Returns e to the power of `x`.

### `pow`

```rust,ignore
fn pow(base: f32, x: f32) -> f32
```

Returns `base` to the power of `x`.

## Change a list

### `List`

```rust,ignore
trait List<T>
```

An extra method for every `Vec`.

#### `List::remove_if`

```rust,ignore
fn remove_if(&mut self, question: impl FnMut(&T) -> bool) -> i32
```

Removes every item for which `question` returns `true`. Returns how many it removed.

**Example**

```rust
let mut stars = vec![vec2(100, 530), vec2(200, 100)];
let missed = stars.remove_if(|star| star.is_below_screen()); // 1
```

Made from [`crates/porpoise/src/math/mod.rs`](../../crates/porpoise/src/math/mod.rs), [`crates/porpoise/src/math/exact.rs`](../../crates/porpoise/src/math/exact.rs), [`crates/porpoise/src/math/number.rs`](../../crates/porpoise/src/math/number.rs), [`crates/porpoise/src/math/vec2.rs`](../../crates/porpoise/src/math/vec2.rs), [`crates/porpoise/src/math/vec3.rs`](../../crates/porpoise/src/math/vec3.rs), [`crates/porpoise/src/math/matrix.rs`](../../crates/porpoise/src/math/matrix.rs), [`crates/porpoise/src/random.rs`](../../crates/porpoise/src/random.rs), [`crates/porpoise/src/list.rs`](../../crates/porpoise/src/list.rs).
