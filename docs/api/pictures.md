<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Pictures

Everything that ends up in the picture.

From [`crates/porpoise/src/graphics/mod.rs`](../../crates/porpoise/src/graphics/mod.rs), [`crates/porpoise/src/graphics/image.rs`](../../crates/porpoise/src/graphics/image.rs), [`crates/porpoise/src/graphics/canvas.rs`](../../crates/porpoise/src/graphics/canvas.rs), [`crates/porpoise/src/graphics/billboard.rs`](../../crates/porpoise/src/graphics/billboard.rs), [`crates/porpoise/src/graphics/particles.rs`](../../crates/porpoise/src/graphics/particles.rs).

## `draw`

Draws a picture at a point, or a model at a place.

```rust,ignore
fn draw<D: Drawable>(what: D, at: impl Into<D::At>)
```

## `Image`

A picture from the `assets` folder.

### `billboard`

Stands in the world, this high, and always faces the camera: `draw(TREE.billboard(2.0), vec3(0, 0, -5))`.

```rust,ignore
fn billboard(self, high: impl Number) -> Billboard
```

### `width`

How wide it is, in pixels.

```rust,ignore
fn width(self) -> f32
```

### `height`

How high it is, in pixels.

```rust,ignore
fn height(self) -> f32
```

### `frame`

One square of a sheet of equal pictures, counted from the top left.

```rust,ignore
fn frame(self, number: impl Number, across: u16, down: u16) -> Image
```

### `scale`

Larger or smaller: 2.0 is twice as large.

```rust,ignore
fn scale(self, by: f32) -> Sprite
```

### `rotate`

Turned clockwise, in degrees.

```rust,ignore
fn rotate(self, degrees: f32) -> Sprite
```

### `tint`

Colored. White changes nothing.

```rust,ignore
fn tint(self, color: Color) -> Sprite
```

### `fade`

More or less see-through: 0 is gone, 1 is solid.

```rust,ignore
fn fade(self, amount: f32) -> Sprite
```

### `glow`

Adds its light to what is behind it, for sparks and fire.

```rust,ignore
fn glow(self) -> Sprite
```

### `mirror`

Seen in a mirror, left for right.

```rust,ignore
fn mirror(self) -> Sprite
```

### `anchor_top_left`

Placed by its top left corner, and not by its middle.

```rust,ignore
fn anchor_top_left(self) -> Sprite
```

### `size`

Exactly this large, in pixels.

```rust,ignore
fn size(self, width: f32, height: f32) -> Sprite
```

## `Sprite`

A picture with a size, a turn and a tint: `SHIP.scale(2.0).rotate(45.0)`.

It has everything that `Image` has, apart from its size and `frame`.

## `Canvas`

A picture of its own. It can be painted, and drawn like one from `assets`.

### `new`

Clear all over. The sides are rounded up to a multiple of 4.

```rust,ignore
fn new(width: u16, height: u16) -> Canvas
```

### `from_blocks`

From bytes that a tool already put in the chip's order: RGB565, in blocks of 4 by 4.

```rust,ignore
fn from_blocks(width: u16, height: u16, bytes: &[u8]) -> Option<Canvas>
```

### `sharp`

Keeps the dots sharp when it is drawn larger.

```rust,ignore
fn sharp(mut self) -> Canvas
```

### `width`

How wide it is, in dots.

```rust,ignore
fn width(&self) -> u16
```

### `height`

How high it is, in dots.

```rust,ignore
fn height(&self) -> u16
```

### `set`

Paints one dot. Outside the picture nothing happens.

```rust,ignore
fn set(&mut self, x: impl Number, y: impl Number, color: Color)
```

### `fill`

Paints all of it in one color.

```rust,ignore
fn fill(&mut self, color: Color)
```

### `paint`

Paints many dots with a question for each: `picture.paint(|x, y| if on(x, y) { OFF_WHITE } else { BLACK })`.

```rust,ignore
fn paint(&mut self, mut color: impl FnMut(i32, i32) -> Color)
```

### `image`

To draw it larger, turned or tinted: `draw(self.screen.image().scale(8), at)`.

```rust,ignore
fn image(&self) -> Image
```

## `Particles`

Holds all particles of a scene. Update and draw it once.

### `new`

No particles yet. Each one will be this picture.

```rust,ignore
fn new(image: Image) -> Particles
```

### `gravity`

How hard they fall. 0 lets them float.

```rust,ignore
fn gravity(mut self, gravity: f32) -> Particles
```

### `burst`

So many at once, in all directions.

```rust,ignore
fn burst(&mut self, many: usize, at: impl Into<Vec2>, tint: Color)
```

### `update`

Moves them. Call it once in `update`.

```rust,ignore
fn update(&mut self)
```

### `draw`

Shows them. Call it once in `draw`.

```rust,ignore
fn draw(&self)
```

### `count`

How many there are now.

```rust,ignore
fn count(&self) -> usize
```

## `assets!`

Brings in the names of everything in the `assets` folder.
