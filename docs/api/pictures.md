<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Pictures

Draw images, and rotate, scale and tint them.

Included in `porpoise::prelude`. New to this? Read [Drawing](../drawing.md) first.

| Draw a file from assets |  |
| --- | --- |
| [`assets!`](#assets) | Makes a constant for each file in the folder `assets`: `ship.png` becomes `SHIP`. |
| [`draw`](#draw) | Draws an image or a model at a position. |
| [`Image`](#image) | An image from the `assets` folder, or one frame of a sprite sheet. |
| [`Image::billboard`](#imagebillboard) | Returns the image as something that stands in the world and faces the camera. |
| [`Image::width`](#imagewidth) | Returns the width in pixels. |
| [`Image::height`](#imageheight) | Returns the height in pixels. |
| [`Image::frame`](#imageframe) | Returns one frame of a sprite sheet with `across` frames in a row and `down` rows. |
| [`Image::scale`](#imagescale) | Multiplies the size: 2.0 is twice as large. |
| [`Image::rotate`](#imagerotate) | Rotates clockwise, in degrees. |
| [`Image::tint`](#imagetint) | Multiplies the colors by this color. |
| [`Image::fade`](#imagefade) | Multiplies the opacity: 0 is invisible, and 1 changes nothing. |
| [`Image::glow`](#imageglow) | Adds the colors to what is behind the image, for sparks and fire. |
| [`Image::mirror`](#imagemirror) | Swaps left and right. |
| [`Image::anchor_top_left`](#imageanchor_top_left) | Puts the top left corner at the position, and not the middle. |
| [`Image::size`](#imagesize) | Sets the width and height in pixels. |
| [`Sprite`](#sprite) | An image with a size, a rotation and a tint, such as `SHIP.scale(2.0).rotate(45.0)`. |

| Draw particles |  |
| --- | --- |
| [`Particles`](#particles) | All particles that use one image. |
| [`Particles::new`](#particlesnew) | Returns an empty set of particles. |
| [`Particles::gravity`](#particlesgravity) | Sets how fast the particles fall, in pixels per update, added in each update. |
| [`Particles::burst`](#particlesburst) | Adds `many` particles that fly from a position in all directions. |
| [`Particles::update`](#particlesupdate) | Moves the particles. |
| [`Particles::draw`](#particlesdraw) | Draws the particles. |
| [`Particles::count`](#particlescount) | Returns how many particles are alive. |

| Paint a picture while the game runs |  |
| --- | --- |
| [`Canvas`](#canvas) | An image that your code paints. |
| [`Canvas::new`](#canvasnew) | Returns a transparent canvas. |
| [`Canvas::from_blocks`](#canvasfrom_blocks) | Returns a canvas from bytes that are already in the order of the graphics chip. |
| [`Canvas::sharp`](#canvassharp) | Keeps hard edges between the pixels when you draw the canvas larger. |
| [`Canvas::width`](#canvaswidth) | Returns the width in pixels. |
| [`Canvas::height`](#canvasheight) | Returns the height in pixels. |
| [`Canvas::set`](#canvasset) | Paints one pixel. |
| [`Canvas::fill`](#canvasfill) | Paints the whole canvas in one color. |
| [`Canvas::paint`](#canvaspaint) | Paints every pixel with the color that a function returns for its position. |
| [`Canvas::image`](#canvasimage) | Returns the canvas as an image, to scale, rotate or tint it: `draw(self.map.image().scale(8.0), at)`. |

## Draw a file from assets

### `assets!`

Makes a constant for each file in the folder `assets`: `ship.png` becomes `SHIP`.

Write it once, at the top of `lib.rs`. The `build.rs` of the game must call `porpoise_build::assets()`.

### `draw`

```rust,ignore
fn draw<D: Drawable>(what: D, at: impl Into<D::At>)
```

Draws an image or a model at a position. An image has its middle there. The position is on the screen for an image, and in the world for a model.

**Panics**

Panics for a model, a mesh or a billboard if `camera` was not called before.

### `Image`

```rust,ignore
struct Image
```

An image from the `assets` folder, or one frame of a sprite sheet.

| Field | Type | Meaning |
| --- | --- | --- |
| `texture` | `&'static sys::Texture` | The texture that the image is on. |
| `size` | `(u16, u16)` | The width and height, in pixels. |
| `part` | `[u16; 4]` | The left, top, right and bottom on the texture, where 32768 is the full width or height. |

#### `Image::billboard`

```rust,ignore
fn billboard(self, high: impl Number) -> Billboard
```

Returns the image as something that stands in the world and faces the camera. `high` is its height in units of the world, and the position is its foot: `draw(TREE.billboard(2.0), vec3(0, 0, -5))`.

#### `Image::width`

```rust,ignore
fn width(self) -> f32
```

Returns the width in pixels.

#### `Image::height`

```rust,ignore
fn height(self) -> f32
```

Returns the height in pixels.

#### `Image::frame`

```rust,ignore
fn frame(self, number: impl Number, across: u16, down: u16) -> Image
```

Returns one frame of a sprite sheet with `across` frames in a row and `down` rows. Frames count from 0 at the top left. After the last frame comes the first again.

#### `Image::scale`

```rust,ignore
fn scale(self, by: f32) -> Sprite
```

Multiplies the size: 2.0 is twice as large.

#### `Image::rotate`

```rust,ignore
fn rotate(self, degrees: f32) -> Sprite
```

Rotates clockwise, in degrees. Several rotations add up.

#### `Image::tint`

```rust,ignore
fn tint(self, color: Color) -> Sprite
```

Multiplies the colors by this color. `WHITE` changes nothing. Replaces an earlier `tint`, and keeps a `fade`.

#### `Image::fade`

```rust,ignore
fn fade(self, amount: f32) -> Sprite
```

Multiplies the opacity: 0 is invisible, and 1 changes nothing. Several fades multiply.

#### `Image::glow`

```rust,ignore
fn glow(self) -> Sprite
```

Adds the colors to what is behind the image, for sparks and fire.

#### `Image::mirror`

```rust,ignore
fn mirror(self) -> Sprite
```

Swaps left and right.

#### `Image::anchor_top_left`

```rust,ignore
fn anchor_top_left(self) -> Sprite
```

Puts the top left corner at the position, and not the middle.

#### `Image::size`

```rust,ignore
fn size(self, width: f32, height: f32) -> Sprite
```

Sets the width and height in pixels. Replaces an earlier `scale` or `mirror`.

### `Sprite`

```rust,ignore
struct Sprite
```

An image with a size, a rotation and a tint, such as `SHIP.scale(2.0).rotate(45.0)`.

It has every method of `Image`, apart from `width`, `height` and `frame`.

## Draw particles

### `Particles`

```rust,ignore
struct Particles
```

All particles that use one image. Keep it in your scene, and call `update` and `draw` once each.

#### `Particles::new`

```rust,ignore
fn new(image: Image) -> Particles
```

Returns an empty set of particles. Each particle will show this image.

#### `Particles::gravity`

```rust,ignore
fn gravity(mut self, gravity: f32) -> Particles
```

Sets how fast the particles fall, in pixels per update, added in each update. The default is 0.12. With 0 they do not fall.

#### `Particles::burst`

```rust,ignore
fn burst(&mut self, many: usize, at: impl Into<Vec2>, tint: Color)
```

Adds `many` particles that fly from a position in all directions. Each lives for 20 to 45 updates. At most 512 exist at once, and the rest are left out.

#### `Particles::update`

```rust,ignore
fn update(&mut self)
```

Moves the particles. Call it once in `update`.

#### `Particles::draw`

```rust,ignore
fn draw(&self)
```

Draws the particles. Call it once in `draw`.

#### `Particles::count`

```rust,ignore
fn count(&self) -> usize
```

Returns how many particles are alive.

## Paint a picture while the game runs

### `Canvas`

```rust,ignore
struct Canvas
```

An image that your code paints. Draw it as you draw one from `assets`: `draw(&self.map, vec2(320, 240))`.

#### `Canvas::new`

```rust,ignore
fn new(width: u16, height: u16) -> Canvas
```

Returns a transparent canvas. In memory, both sides are rounded up to a multiple of 4. The largest side is 1024.

#### `Canvas::from_blocks`

```rust,ignore
fn from_blocks(width: u16, height: u16, bytes: &[u8]) -> Option<Canvas>
```

Returns a canvas from bytes that are already in the order of the graphics chip. That is RGB565 in tiles of 4 by 4 pixels, high byte first. Returns `None` if there are too few bytes.

RGB565 has no transparency, so every color that you paint on this canvas is opaque.

#### `Canvas::sharp`

```rust,ignore
fn sharp(mut self) -> Canvas
```

Keeps hard edges between the pixels when you draw the canvas larger.

#### `Canvas::width`

```rust,ignore
fn width(&self) -> u16
```

Returns the width in pixels.

#### `Canvas::height`

```rust,ignore
fn height(&self) -> u16
```

Returns the height in pixels.

#### `Canvas::set`

```rust,ignore
fn set(&mut self, x: impl Number, y: impl Number, color: Color)
```

Paints one pixel. Outside the canvas, it does nothing.

#### `Canvas::fill`

```rust,ignore
fn fill(&mut self, color: Color)
```

Paints the whole canvas in one color.

#### `Canvas::paint`

```rust,ignore
fn paint(&mut self, mut color: impl FnMut(i32, i32) -> Color)
```

Paints every pixel with the color that a function returns for its position. An example: `map.paint(|x, y| if wall(x, y) { OFF_WHITE } else { BLACK })`.

#### `Canvas::image`

```rust,ignore
fn image(&self) -> Image
```

Returns the canvas as an image, to scale, rotate or tint it: `draw(self.map.image().scale(8.0), at)`. After a change, waits until the graphics chip has finished.

Made from [`crates/porpoise/src/graphics/image.rs`](../../crates/porpoise/src/graphics/image.rs), [`crates/porpoise/src/graphics/mod.rs`](../../crates/porpoise/src/graphics/mod.rs), [`crates/porpoise/src/graphics/canvas.rs`](../../crates/porpoise/src/graphics/canvas.rs), [`crates/porpoise/src/graphics/billboard.rs`](../../crates/porpoise/src/graphics/billboard.rs), [`crates/porpoise/src/graphics/particles.rs`](../../crates/porpoise/src/graphics/particles.rs).
