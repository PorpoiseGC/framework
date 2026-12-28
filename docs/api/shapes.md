<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Shapes and the whole picture

Rectangles and lines, and what holds for the whole picture.

From [`crates/porpoise/src/graphics/shapes.rs`](../../crates/porpoise/src/graphics/shapes.rs).

## `rectangle`

A filled rectangle, placed by its top left corner.

```rust,ignore
fn rectangle(x: impl Number, y: impl Number, width: impl Number, height: impl Number, colour: Colour)
```

## `gradient`

A rectangle that goes from one colour at the top to another at the bottom.

```rust,ignore
fn gradient(x: impl Number, y: impl Number, width: impl Number, height: impl Number, top: Colour, bottom: Colour)
```

## `shape`

Any shape with four corners, given clockwise or the other way round.

```rust,ignore
fn shape(corners: [Point; 4], colour: Colour)
```

## `polygon`

A filled shape with any number of corners, given in order. It may not have dents.

```rust,ignore
fn polygon(corners: &[Point], colour: Colour)
```

## `circle`

A filled circle.

```rust,ignore
fn circle(middle: impl Into<Point>, radius: impl Number, colour: Colour)
```

## `blend`

The same with a colour at each corner, which flow into each other.

```rust,ignore
fn blend(corners: [Point; 4], colours: [Colour; 4])
```

## `behind`

What is drawn in here goes behind everything with depth that is there already. For a background this is quicker than drawing it first, because what is covered costs nothing.

```rust,ignore
fn behind(draw: impl FnOnce())
```

## `wide_screen`

For a wide TV, which makes the picture a third wider. From here on the page is 853 wide and not 640, and everything keeps its shape.

```rust,ignore
fn wide_screen(wide: bool)
```

## `page_width`

640, or 853 on a wide screen.

```rust,ignore
fn page_width() -> f32
```

## `line`

A straight line.

```rust,ignore
fn line(from: impl Into<Point>, to: impl Into<Point>, thickness: impl Number, colour: Colour)
```

## `scroll`

Moves everything flat that is drawn after this: `scroll(self.view)` puts this place in the top left corner. Go back to `scroll((0, 0))` for the words on top. It starts at 0 for every scene.

```rust,ignore
fn scroll(to: impl Into<Point>)
```

## `dim`

Darkens everything drawn so far, for a pause menu: 0 not at all, 1 to black.

```rust,ignore
fn dim(amount: f32)
```

## `accent`

The program's own colour, for titles and the chosen row of a menu, until it is changed again. It is gold at first. Use it elsewhere as `ACCENT`, or as `text-accent` in a view.

```rust,ignore
fn accent(colour: Colour)
```

## `background`

The colour behind everything, until it is changed again.

```rust,ignore
fn background(colour: Colour)
```
