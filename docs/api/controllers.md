<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Controllers

Read buttons, sticks and triggers, and make a controller rumble.

Functions without a port number read the controller in port 1. For the other ports, start with [`player`](#player).

Included in `porpoise::prelude`, except for the entries that show a `use` line. New to this? Read [Controllers](../controllers.md) first.

| Read the first controller |  |
| --- | --- |
| [`just_pressed`](#just_pressed) | Returns `true` if the player pressed `button` since the last update. |
| [`held`](#held) | Returns `true` while the player holds `button` down. |
| [`stick`](#stick) | Returns the position of the control stick, from -1.0 to 1.0 on each axis. |
| [`c_stick`](#c_stick) | Returns the position of the yellow C-stick, from -1.0 to 1.0 on each axis. |
| [`trigger_left`](#trigger_left) | Returns how far the left trigger is pressed, from 0.0 (not at all) to 1.0 (fully). |
| [`trigger_right`](#trigger_right) | Returns how far the right trigger is pressed, from 0.0 (not at all) to 1.0 (fully). |
| [`Button`](#button) | A button of the controller. |

| Move through a menu or a grid |  |
| --- | --- |
| [`menu_x`](#menu_x) | Returns -1 for a step to the left, 1 for a step to the right, and 0 for no step. |
| [`menu_y`](#menu_y) | Returns -1 for a step up, 1 for a step down, and 0 for no step. |

| Make a controller rumble |  |
| --- | --- |
| [`rumble`](#rumble) | Makes the controller in port 1 rumble for a number of updates. |
| [`rumble_player`](#rumble_player) | Makes the controller in port `number` rumble for a number of updates. |

| Read any controller |  |
| --- | --- |
| [`player`](#player) | Returns the controller in port 1, 2, 3 or 4. |
| [`Port`](#port) | The controller in one of the four ports. |
| [`Port::just_pressed`](#portjust_pressed) | Returns `true` if the player pressed `button` since the last update. |
| [`Port::held`](#portheld) | Returns `true` while the player holds `button` down. |
| [`Port::connected`](#portconnected) | Returns `true` while a controller is plugged into this port. |

| Check for a missing controller |  |
| --- | --- |
| [`connected`](#connected) | Returns `true` while a controller is plugged into port 1. |
| [`hide_controller_message`](#hide_controller_message) | Turns off the built-in message "Plug a controller into port 1". |

## Read the first controller

### `just_pressed`

```rust,ignore
fn just_pressed(button: Button) -> bool
```

Returns `true` if the player pressed `button` since the last update.

Each press counts once, however long the player holds the button. Use it for a jump or a shot. A press is not lost when the button is up again before the next frame: `just_pressed` is `true` then, and `held` is `false`.

### `held`

```rust,ignore
fn held(button: Button) -> bool
```

Returns `true` while the player holds `button` down.

Use it for something that goes on, such as running. For one action for each press, use [`just_pressed`](#just_pressed).

### `stick`

```rust,ignore
fn stick() -> Vec2
```

Returns the position of the control stick, from -1.0 to 1.0 on each axis.

`x` is negative to the left, and `y` is negative when the player pushes up, because `y` grows downwards on the screen. The point is never longer than 1.0, so diagonal movement is not faster. Small movements around the middle count as 0 (the dead zone).

**Example**

```rust
ship += stick() * 5; // up to 5 pixels in each update
```

### `c_stick`

```rust,ignore
fn c_stick() -> Vec2
```

Returns the position of the yellow C-stick, from -1.0 to 1.0 on each axis.

The signs and the dead zone are those of [`stick`](#stick).

### `trigger_left`

```rust,ignore
fn trigger_left() -> f32
```

Returns how far the left trigger is pressed, from 0.0 (not at all) to 1.0 (fully).

To ask for the click at the end, use `just_pressed(L)`.

### `trigger_right`

```rust,ignore
fn trigger_right() -> f32
```

Returns how far the right trigger is pressed, from 0.0 (not at all) to 1.0 (fully).

To ask for the click at the end, use `just_pressed(R)`.

### `Button`

```rust,ignore
enum Button
```

A button of the controller.

Each button has the name that is printed on it. After `use porpoise::prelude::*;` you can write `A` for `Button::A`.

| Value | Meaning |
| --- | --- |
| `A` | The large green button. |
| `B` | The small red button. |
| `X` | The gray button to the right of A. |
| `Y` | The gray button above A. |
| `START` | The button in the middle, also called Start/Pause. |
| `Z` | The purple button above the right trigger. |
| `R` | The click at the end of the right trigger. For how far it is pressed, see [`trigger_right`](#trigger_right). |
| `L` | The click at the end of the left trigger. For how far it is pressed, see [`trigger_left`](#trigger_left). |
| `UP` | Up on the D-pad. |
| `DOWN` | Down on the D-pad. |
| `LEFT` | Left on the D-pad. |
| `RIGHT` | Right on the D-pad. |

## Move through a menu or a grid

### `menu_x`

```rust,ignore
fn menu_x() -> i32
```

Returns -1 for a step to the left, 1 for a step to the right, and 0 for no step.

It reads the control stick and the D-pad. The first step comes at once. While the player holds the direction, the next one comes after 23 updates (0.38 seconds), and then one every 7 updates (0.12 seconds). Between the steps it returns 0.

**Example**

```rust
let mut column = 3;
column = (column + menu_x()).clamp(0, 9);
```

### `menu_y`

```rust,ignore
fn menu_y() -> i32
```

Returns -1 for a step up, 1 for a step down, and 0 for no step.

It repeats while the player holds the direction, with the times of [`menu_x`](#menu_x).

## Make a controller rumble

### `rumble`

```rust,ignore
fn rumble(strength: f32, updates: u16)
```

Makes the controller in port 1 rumble for a number of updates.

`strength` goes from 0.0 to 1.0, and values outside are moved to the nearest end. `updates` is how long: 60 is one second. A new call replaces the one before, and `rumble(0.0, 0)` stops it.

Use at least 12 updates at full strength. A player hardly feels 6, and does not feel 3. A strength under 1.0 switches the motor off in some of the updates, so give it more time.

**Example**

```rust
rumble(1.0, 20); // a hit: strong, for a third of a second
```

### `rumble_player`

```rust,ignore
use porpoise::input::rumble_player;

fn rumble_player(number: usize, strength: f32, updates: u16)
```

Makes the controller in port `number` rumble for a number of updates.

`number` goes from 1 to 4, as in [`player`](#player). `strength` and `updates` are those of [`rumble`](#rumble).

**Panics**

Panics if `number` is not from 1 to 4.

## Read any controller

### `player`

```rust,ignore
use porpoise::input::player;

fn player(number: usize) -> &'static Port
```

Returns the controller in port 1, 2, 3 or 4.

Ports count from 1, as on the console.

**Panics**

Panics if `number` is not from 1 to 4.

**Example**

```rust
use porpoise::input::player;

if player(2).just_pressed(A) {
    log!("player 2 is ready");
}
```

### `Port`

```rust,ignore
use porpoise::input::Port;

struct Port
```

The controller in one of the four ports.

Get it from [`player`](#player) in every update. Do not create one yourself.

| Field | Type | Meaning |
| --- | --- | --- |
| `stick` | `Vec2` | The position of the control stick, as [`stick`](#stick) returns it for port 1. |
| `c_stick` | `Vec2` | The position of the yellow C-stick, as [`c_stick`](#c_stick) returns it for port 1. |
| `left` | `f32` | How far the left trigger is pressed, from 0.0 (not at all) to 1.0 (fully). |
| `right` | `f32` | How far the right trigger is pressed, from 0.0 (not at all) to 1.0 (fully). |
| `raw` | `sys::Pad` | The values of the controller without a dead zone. The sticks are `x`, `y`, `cx` and `cy`, from -128 to 127, and up is positive. The triggers are `l` and `r`, from 0 to 255. |

#### `Port::just_pressed`

```rust,ignore
fn just_pressed(&self, button: Button) -> bool
```

Returns `true` if the player pressed `button` since the last update. See the function [`just_pressed`](#just_pressed).

#### `Port::held`

```rust,ignore
fn held(&self, button: Button) -> bool
```

Returns `true` while the player holds `button` down.

#### `Port::connected`

```rust,ignore
fn connected(&self) -> bool
```

Returns `true` while a controller is plugged into this port.

It becomes `false` when the controller has not answered for half a second.

## Check for a missing controller

### `connected`

```rust,ignore
fn connected() -> bool
```

Returns `true` while a controller is plugged into port 1.

It becomes `false` when the controller has not answered for half a second.

### `hide_controller_message`

```rust,ignore
use porpoise::input::hide_controller_message;

fn hide_controller_message()
```

Turns off the built-in message "Plug a controller into port 1".

Call it once, for example in `enter` of your first scene. Use it when your game shows a message of its own, or needs no controller in port 1. You cannot turn the message on again.

Made from [`crates/porpoise/src/input.rs`](../../crates/porpoise/src/input.rs).
