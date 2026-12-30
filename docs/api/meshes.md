<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Meshes

Shapes built while the game runs: mazes, hills, worlds of blocks. Build them once, and draw them like a model.

From [`crates/porpoise/src/graphics/mesh.rs`](../../crates/porpoise/src/graphics/mesh.rs).

## `MeshBuilder`

Collects faces. `MeshBuilder::new()` has plain colors, `MeshBuilder::with(BRICKS)` a picture.

### `new`

An empty mesh with plain colors.

```rust,ignore
fn new() -> MeshBuilder
```

### `with`

Faces show a picture, or a part of one.

```rust,ignore
fn with(image: Image) -> MeshBuilder
```

### `unlit`

Shows colors as they are, without light and shade.

```rust,ignore
fn unlit(mut self) -> MeshBuilder
```

### `face`

A face with four corners, counter-clockwise as seen from its front. The picture stands upright when they start at the bottom left.

```rust,ignore
fn face(&mut self, corners: [Vec3; 4], color: Color)
```

### `face_with_image`

The same with another part of the same sheet: `mesh.face_with_image(…, OFF_WHITE, Some(TILES.frame(3, 4, 4)))`.

```rust,ignore
fn face_with_image(&mut self, corners: [Vec3; 4], color: Color, image: Option<Image>)
```

### `face_with_colors`

A face with a color at each corner, which flow into each other: for soft shadows where walls meet.

```rust,ignore
fn face_with_colors(&mut self, corners: [Vec3; 4], colors: [Color; 4], image: Option<Image>)
```

### `face_with_uvs`

A face whose corners each have a color and a spot on the picture, where 1 is its whole width. More than 1 repeats it, if its sides are 2, 4, 8, 16 and so on.

```rust,ignore
fn face_with_uvs(&mut self, corners: [(Vec3, Color, Vec2); 4])
```

### `block`

A box between two opposite corners.

```rust,ignore
fn block(&mut self, low: Vec3, high: Vec3, color: Color)
```

### `is_empty`

Nothing was put into it.

```rust,ignore
fn is_empty(&self) -> bool
```

### `build`

Turns the faces into a list that the graphics chip reads by itself. This costs some time, so not in every update.

```rust,ignore
fn build(self) -> Mesh
```

## `Mesh`

A finished shape. It is drawn with `draw(&self.maze, place)`, or as `self.maze.model().rotate(20)`.

### `model`

The same as a model, so that it can be turned, tinted and scaled.

```rust,ignore
fn model(&self) -> Model
```

### `is_empty`

Nothing was put into it.

```rust,ignore
fn is_empty(&self) -> bool
```
