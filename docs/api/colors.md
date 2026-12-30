<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Colors

Make colors, change their opacity and mix them.

Included in `porpoise::prelude`. New to this? Read [Drawing](../drawing.md) first.

| Make a color |  |
| --- | --- |
| [`rgb`](#rgb) | Returns an opaque color from red, green and blue, each from 0 to 255. |
| [`Color`](#color) | A color with an opacity: red, green, blue and alpha, one byte each. |
| [`Color::percent`](#colorpercent) | Multiplies the opacity by a percentage, from 0 to 100. |
| [`Color::fade`](#colorfade) | Multiplies the opacity: 0 is invisible, and 1 changes nothing. |
| [`Color::mix`](#colormix) | Blends this color with another one: 0 returns this color, and 1 the other. |

| Use a named color |  |
| --- | --- |
| [Constants](#use-a-named-color) | Each with its value. |

## Make a color

### `rgb`

```rust,ignore
const fn rgb(red: u8, green: u8, blue: u8) -> Color
```

Returns an opaque color from red, green and blue, each from 0 to 255.

### `Color`

```rust,ignore
struct Color
```

A color with an opacity: red, green, blue and alpha, one byte each.

#### `Color::percent`

```rust,ignore
const fn percent(self, solid: u32) -> Color
```

Multiplies the opacity by a percentage, from 0 to 100. The class `bg-white/10` uses it.

#### `Color::fade`

```rust,ignore
fn fade(self, amount: f32) -> Color
```

Multiplies the opacity: 0 is invisible, and 1 changes nothing. Other values are limited to this range.

#### `Color::mix`

```rust,ignore
fn mix(self, other: Color, amount: f32) -> Color
```

Blends this color with another one: 0 returns this color, and 1 the other. Other values are limited to this range.

## Use a named color

| Name | Red, green and blue, or meaning |
| --- | --- |
| `OFF_WHITE` | The white of text, a little darker than [`WHITE`]. |
| `WHITE` | Full white. An image or a texture that you tint with it keeps its colors. |
| `BLACK` | Black. |
| `GRAY` | A bluish gray. |
| `NIGHT` | A very dark blue, the default background. |
| `RED` | A light red. |
| `ORANGE` | Orange. |
| `GOLD` | A light gold, the default accent color. |
| `GREEN` | Green. |
| `BLUE` | Blue. |
| `SKY` | A light blue. |
| `PURPLE` | Purple. |
| `PINK` | Pink. |
| `BROWN` | Brown. |
| `ACCENT` | Stands for the color that `accent` chose. Use it for images, shapes and text, also with `fade`. It does not work in a mesh, a model or a `Canvas`. |

Made from [`crates/porpoise/src/graphics/color.rs`](../../crates/porpoise/src/graphics/color.rs).
