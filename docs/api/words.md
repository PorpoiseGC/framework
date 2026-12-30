<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Words

Words. The letters were made on the Mac, so a line costs four corners a letter and no memory.

From [`crates/porpoise/src/graphics/text.rs`](../../crates/porpoise/src/graphics/text.rs).

## `Font`

A font at one size. `letters` starts with the space and goes on in the order of Unicode, at least to `~`. Porpoise's own fonts go to `ÿ`.

### `width`

How wide these words would be: `BIG.width(format_args!("{score}"))`.

```rust,ignore
fn width(&self, words: Arguments) -> f32
```

### `truncate`

Words that fit in this width. When they are too long, their end becomes dots.

```rust,ignore
fn truncate(&self, words: &str, width: impl Number) -> String
```

## `text_color`

The color of the words that follow, until this scene has been drawn.

```rust,ignore
fn text_color(color: Color)
```

## `font`

The letters of the words that follow, until this scene has been drawn: `font(&TINY)`.

```rust,ignore
fn font(font: &'static Font)
```

## `truncate`

Words that fit in this width. When they are too long, their end becomes dots: `text!(40, 30, "{}", truncate(&name, 300))`.

```rust,ignore
fn truncate(words: &str, width: impl Number) -> String
```

## `paragraph`

Words on as many lines as they need, none wider than `width`. Returns where the next thing can go below them.

```rust,ignore
fn paragraph(x: impl Number, y: impl Number, width: impl Number, words: &str) -> f32
```

## `text!`

Words that start at a place: `text!(40, 30, "Stars {}", self.score)`.

## `right!`

Words that end at a place.

## `center!`

Words in the middle of the screen.

## `center_at!`

Words with their middle at a place, such as a button's.

## `title!`

Large words in the middle of the screen.
