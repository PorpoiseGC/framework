<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Colors



From [`crates/porpoise/src/graphics/color.rs`](../../crates/porpoise/src/graphics/color.rs).

## `Color`

A color with how solid it is: red, green, blue and alpha, each 0 to 255.

### `percent`

How solid it is, in parts of a hundred, for `bg-white/10`.

```rust,ignore
const fn percent(self, solid: u32) -> Color
```

### `fade`

The same color, more or less see-through: 0 is gone, 1 is unchanged.

```rust,ignore
fn fade(self, amount: f32) -> Color
```

### `mix`

Part of the way to another color: 0 is this one, 1 is the other.

```rust,ignore
fn mix(self, other: Color, amount: f32) -> Color
```

## `rgb`

A solid color from red, green and blue, each 0 to 255.

```rust,ignore
const fn rgb(red: u8, green: u8, blue: u8) -> Color
```

## Constants

| Name | |
|---|---|
| `OFF_WHITE` | rgb(242, 244, 255) |
| `WHITE` | White all over, a little brighter than `OFF_WHITE`: a picture or a texture in this color stays as it is. |
| `BLACK` | rgb(0, 0, 0) |
| `GRAY` | rgb(140, 148, 170) |
| `NIGHT` | rgb(10, 12, 24) |
| `RED` | rgb(255, 92, 92) |
| `ORANGE` | rgb(255, 154, 60) |
| `GOLD` | rgb(255, 224, 102) |
| `GREEN` | rgb(110, 220, 130) |
| `BLUE` | rgb(96, 150, 255) |
| `SKY` | rgb(127, 227, 255) |
| `PURPLE` | rgb(180, 120, 255) |
| `PINK` | rgb(255, 130, 190) |
| `BROWN` | rgb(154, 106, 72) |
| `ACCENT` | The program's own color, which `accent` chooses: titles and the chosen row of a menu have it. Works for everything flat, and with `fade`, but not in a mesh, a model or a `Picture`. |
