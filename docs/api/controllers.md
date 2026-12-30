<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Controllers

Controllers. Buttons have the names printed on them.

From [`crates/porpoise/src/input.rs`](../../crates/porpoise/src/input.rs).

## `Button`

The buttons, by the names that are printed on them. The D-pad is `UP`, `DOWN`, `LEFT` and `RIGHT`.

```rust,ignore
enum Button {
    A = 0x100,
    B = 0x200,
    X = 0x400,
    Y = 0x800,
    START = 0x1000,
    Z = 0x10,
    R = 0x20,
    L = 0x40,
    UP = 8,
    DOWN = 4,
    LEFT = 1,
    RIGHT = 2,
}
```

## `Port`

One controller, as `player(2)` gives it. It also has `stick`, `c_stick`, `left` and `right`, and in `raw` exactly what the controller says.

### `just_pressed`

Went down just now.

```rust,ignore
fn just_pressed(&self, button: Button) -> bool
```

### `held`

Is down.

```rust,ignore
fn held(&self, button: Button) -> bool
```

### `connected`

Whether a controller is plugged in here.

```rust,ignore
fn connected(&self) -> bool
```

## `hide_controller_message`

Leaves it to the game to say that no controller is there.

```rust,ignore
fn hide_controller_message()
```

## `player`

One of the four controllers, 1 to 4. The short words below all mean controller 1.

```rust,ignore
fn player(number: usize) -> &'static Port
```

## `just_pressed`

Went down just now.

```rust,ignore
fn just_pressed(button: Button) -> bool
```

## `held`

Is down.

```rust,ignore
fn held(button: Button) -> bool
```

## `stick`

Where the stick is: x and y from -1 to 1, up is negative.

```rust,ignore
fn stick() -> Vec2
```

## `c_stick`

The same for the yellow C-stick.

```rust,ignore
fn c_stick() -> Vec2
```

## `trigger_left`

How far the shoulder button is pushed, 0 to 1.

```rust,ignore
fn trigger_left() -> f32
```

## `trigger_right`

The same for the right one.

```rust,ignore
fn trigger_right() -> f32
```

## `connected`

Whether controller 1 is plugged in.

```rust,ignore
fn connected() -> bool
```

## `menu_x`

-1, 0 or 1 when the stick or the D-pad says left or right. Repeats while it is held.

```rust,ignore
fn menu_x() -> i32
```

## `menu_y`

-1, 0 or 1 for up and down.

```rust,ignore
fn menu_y() -> i32
```

## `rumble`

Shakes the controller: how hard, 0 to 1, and for how many updates. It always stops by itself.

```rust,ignore
fn rumble(strength: f32, updates: u16)
```

## `rumble_player`

The same for another controller, 1 to 4.

```rust,ignore
fn rumble_player(number: usize, strength: f32, updates: u16)
```
