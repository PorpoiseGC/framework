<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Text

Write text on the screen, choose a font, and measure text. The build draws the characters into a texture, so text takes no memory while the game runs.

Included in `porpoise::prelude`. New to this? Read [Text](../text.md) first.

| Draw text |  |
| --- | --- |
| [`text!`](#text-1) | Writes text that starts at a position: `text!(40, 30, "Stars {}", self.score)`. |
| [`right!`](#right) | Writes text that ends at a position: `right!(600, 30, "{}", self.score)`. |
| [`center!`](#center) | Writes text in the middle of the screen. |
| [`center_at!`](#center_at) | Writes text with its middle at a position, such as the label of a button: `center_at!(320, 200, "Play")`. |
| [`title!`](#title) | Writes large text in the middle of the screen, in the accent color. |
| [`paragraph`](#paragraph) | Writes a text on as many lines as it needs, none wider than `width` pixels. |

| Choose the font and the color |  |
| --- | --- |
| [`font`](#font) | Sets the font of the text that follows, until the end of `draw`, such as `font(&TINY)`. |
| [`text_color`](#text_color) | Sets the color of the text that follows, until the end of `draw`. |

| Measure and shorten text |  |
| --- | --- |
| [`truncate`](#truncate) | Shortens a text to a width in pixels. |
| [`Font`](#font-1) | A font at one size, such as `SMALL`. |
| [`Font::width`](#fontwidth) | Returns the width of a text in pixels, such as `BIG.width(format_args!("{score}"))`. |
| [`Font::truncate`](#fonttruncate) | Shortens a text to a width in pixels. |

## Draw text

### `text!`

Writes text that starts at a position: `text!(40, 30, "Stars {}", self.score)`. `y` is the top of the line, in pixels.

### `right!`

Writes text that ends at a position: `right!(600, 30, "{}", self.score)`.

### `center!`

Writes text in the middle of the screen. The first value is `y`: `center!(240, "Press Start")`.

### `center_at!`

Writes text with its middle at a position, such as the label of a button: `center_at!(320, 200, "Play")`.

### `title!`

Writes large text in the middle of the screen, in the accent color. The first value is `y`: `title!(80, "Moon Lander")`.

### `paragraph`

```rust,ignore
fn paragraph(x: impl Number, y: impl Number, width: impl Number, words: &str) -> f32
```

Writes a text on as many lines as it needs, none wider than `width` pixels. Returns the `y` below the last line.

## Choose the font and the color

### `font`

```rust,ignore
fn font(font: &'static Font)
```

Sets the font of the text that follows, until the end of `draw`, such as `font(&TINY)`. The default is `SMALL`.

### `text_color`

```rust,ignore
fn text_color(color: Color)
```

Sets the color of the text that follows, until the end of `draw`. The default is `OFF_WHITE`.

## Measure and shorten text

### `truncate`

```rust,ignore
fn truncate(words: &str, width: impl Number) -> String
```

Shortens a text to a width in pixels. If it is too long, the result ends in three dots: `text!(40, 30, "{}", truncate(&name, 300))`. Uses the font that `font` chose.

### `Font`

```rust,ignore
struct Font
```

A font at one size, such as `SMALL`. `letters` has its characters in the order of Unicode, from the space to at least `~`. The fonts `TINY` and `SMALL` go to `ÿ`.

| Field | Type | Meaning |
| --- | --- | --- |
| `texture` | `&'static sys::Texture` | The texture with the characters. |
| `height` | `u8` | The height of a line, in pixels. |
| `letters` | `&'static [Letter]` | The characters, starting with the space. |

#### `Font::width`

```rust,ignore
fn width(&self, words: Arguments) -> f32
```

Returns the width of a text in pixels, such as `BIG.width(format_args!("{score}"))`. If the text has several lines, returns the width of the longest.

#### `Font::truncate`

```rust,ignore
fn truncate(&self, words: &str, width: impl Number) -> String
```

Shortens a text to a width in pixels. If it is too long, the result ends in three dots.

Made from [`crates/porpoise/src/graphics/text.rs`](../../crates/porpoise/src/graphics/text.rs).
