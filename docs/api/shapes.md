<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Shapes and screen

Draw rectangles, circles, lines and gradients, and set what applies to the whole screen.

Included in `porpoise::prelude`. New to this? Read [Drawing](../drawing.md) first.

| Draw shapes |  |
| --- | --- |
| [`rectangle`](#rectangle) | Draws a filled rectangle. |
| [`circle`](#circle) | Draws a filled circle. |
| [`line`](#line) | Draws a straight line. |
| [`polygon`](#polygon) | Draws a filled shape with any number of corners, listed in order. |
| [`quad`](#quad) | Draws a filled shape with four corners. |
| [`gradient`](#gradient) | Draws a rectangle that changes from one color at the top to another at the bottom. |
| [`quad_gradient`](#quad_gradient) | Draws a shape with four corners and a color at each. |

| Change the whole screen |  |
| --- | --- |
| [`background`](#background) | Sets the color behind everything, until you change it again. |
| [`dim`](#dim) | Darkens everything drawn so far, for a pause menu. 0 changes nothing, and 1 is black. |
| [`accent`](#accent) | Sets the accent color, for titles and the chosen row of a menu, until you change it again. |
| [`scroll`](#scroll) | Moves everything in 2D that you draw after this call. |
| [`draw_behind`](#draw_behind) | Draws 2D images and shapes behind the 3D models that are already on the screen. |

| Support wide TVs |  |
| --- | --- |
| [`wide_screen`](#wide_screen) | Sets the page to 853 pixels wide for a 16:9 TV, or back to 640. |
| [`page_width`](#page_width) | Returns the width of the page in pixels: 640, or 853.33 after `wide_screen(true)`. |

## Draw shapes

### `rectangle`

```rust,ignore
fn rectangle(x: impl Number, y: impl Number, width: impl Number, height: impl Number, color: Color)
```

Draws a filled rectangle. `x` and `y` are its top left corner, in pixels.

### `circle`

```rust,ignore
fn circle(middle: impl Into<Vec2>, radius: impl Number, color: Color)
```

Draws a filled circle. `radius` is in pixels.

### `line`

```rust,ignore
fn line(from: impl Into<Vec2>, to: impl Into<Vec2>, thickness: impl Number, color: Color)
```

Draws a straight line. `thickness` is in pixels.

### `polygon`

```rust,ignore
fn polygon(corners: &[Vec2], color: Color)
```

Draws a filled shape with any number of corners, listed in order. It must be convex: no corner may point inwards.

### `quad`

```rust,ignore
fn quad(corners: [Vec2; 4], color: Color)
```

Draws a filled shape with four corners. List the corners in order around the shape, in either direction.

### `gradient`

```rust,ignore
fn gradient(x: impl Number, y: impl Number, width: impl Number, height: impl Number, top: Color, bottom: Color)
```

Draws a rectangle that changes from one color at the top to another at the bottom.

### `quad_gradient`

```rust,ignore
fn quad_gradient(corners: [Vec2; 4], colors: [Color; 4])
```

Draws a shape with four corners and a color at each. The colors blend into each other.

## Change the whole screen

### `background`

```rust,ignore
fn background(color: Color)
```

Sets the color behind everything, until you change it again. The default is `NIGHT`.

### `dim`

```rust,ignore
fn dim(amount: f32)
```

Darkens everything drawn so far, for a pause menu. 0 changes nothing, and 1 is black.

### `accent`

```rust,ignore
fn accent(color: Color)
```

Sets the accent color, for titles and the chosen row of a menu, until you change it again. The default is `GOLD`. Use the color as `ACCENT`, or as `text-accent` in a view.

### `scroll`

```rust,ignore
fn scroll(to: impl Into<Vec2>)
```

Moves everything in 2D that you draw after this call. The position `to` is then at the top left of the screen. Call `scroll((0, 0))` before you draw the score. Each scene starts at (0, 0).

### `draw_behind`

```rust,ignore
fn draw_behind(draw: impl FnOnce())
```

Draws 2D images and shapes behind the 3D models that are already on the screen. This is faster than drawing a background first, because the console skips the pixels that a model covers.

## Support wide TVs

### `wide_screen`

```rust,ignore
fn wide_screen(wide: bool)
```

Sets the page to 853 pixels wide for a 16:9 TV, or back to 640. A wide TV stretches the image by a third, so everything keeps its shape there.

### `page_width`

```rust,ignore
fn page_width() -> f32
```

Returns the width of the page in pixels: 640, or 853.33 after `wide_screen(true)`.

Made from [`crates/porpoise/src/graphics/shapes.rs`](../../crates/porpoise/src/graphics/shapes.rs).
