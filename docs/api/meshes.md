<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Meshes

Build 3D shapes while the game runs, such as mazes, hills and worlds of blocks.

Included in `porpoise::prelude`. New to this? Read [3D](../3d.md) first.

| Build a model while the game runs |  |
| --- | --- |
| [`MeshBuilder`](#meshbuilder) | Collects the faces of a mesh. |
| [`MeshBuilder::new`](#meshbuildernew) | Returns an empty mesh with plain colors. |
| [`MeshBuilder::with`](#meshbuilderwith) | Returns an empty mesh whose faces show an image, or one frame of it. |
| [`MeshBuilder::unlit`](#meshbuilderunlit) | Shows the colors as they are, without light and shade. |
| [`MeshBuilder::face`](#meshbuilderface) | Adds a face with four corners, counter-clockwise as seen from the front. |
| [`MeshBuilder::face_with_image`](#meshbuilderface_with_image) | Adds a face with another image from the same sprite sheet. |
| [`MeshBuilder::face_with_colors`](#meshbuilderface_with_colors) | Adds a face with a color at each corner. |
| [`MeshBuilder::face_with_uvs`](#meshbuilderface_with_uvs) | Adds a face whose corners each have a color and a position on the texture. |
| [`MeshBuilder::block`](#meshbuilderblock) | Adds a box between two opposite corners. |
| [`MeshBuilder::is_empty`](#meshbuilderis_empty) | Returns `true` if the mesh has no faces. |
| [`MeshBuilder::build`](#meshbuilderbuild) | Turns the faces into a list that the graphics chip can read. |

| Draw a mesh |  |
| --- | --- |
| [`Mesh`](#mesh) | A finished mesh. |
| [`Mesh::model`](#meshmodel) | Returns the mesh as a model, to rotate, tint or scale it. |
| [`Mesh::is_empty`](#meshis_empty) | Returns `true` if the mesh has no faces. |

## Build a model while the game runs

### `MeshBuilder`

```rust,ignore
struct MeshBuilder
```

Collects the faces of a mesh. `MeshBuilder::new()` uses plain colors, and `MeshBuilder::with(BRICKS)` an image.

#### `MeshBuilder::new`

```rust,ignore
fn new() -> MeshBuilder
```

Returns an empty mesh with plain colors.

#### `MeshBuilder::with`

```rust,ignore
fn with(image: Image) -> MeshBuilder
```

Returns an empty mesh whose faces show an image, or one frame of it.

#### `MeshBuilder::unlit`

```rust,ignore
fn unlit(mut self) -> MeshBuilder
```

Shows the colors as they are, without light and shade.

#### `MeshBuilder::face`

```rust,ignore
fn face(&mut self, corners: [Vec3; 4], color: Color)
```

Adds a face with four corners, counter-clockwise as seen from the front. Start at the bottom left, so that an image stands upright.

#### `MeshBuilder::face_with_image`

```rust,ignore
fn face_with_image(&mut self, corners: [Vec3; 4], color: Color, image: Option<Image>)
```

Adds a face with another image from the same sprite sheet. For one frame of `TILES`: `mesh.face_with_image(corners, WHITE, Some(TILES.frame(3, 4, 4)))`.

**Panics**

Panics if the image is on another texture than the images before it.

#### `MeshBuilder::face_with_colors`

```rust,ignore
fn face_with_colors(&mut self, corners: [Vec3; 4], colors: [Color; 4], image: Option<Image>)
```

Adds a face with a color at each corner. The colors blend into each other, for soft shadows where walls meet.

**Panics**

Panics if the image is on another texture than the images before it.

#### `MeshBuilder::face_with_uvs`

```rust,ignore
fn face_with_uvs(&mut self, corners: [(Vec3, Color, Vec2); 4])
```

Adds a face whose corners each have a color and a position on the texture. On the texture, 1 is the full width or height. More than 1 repeats a texture that was made with `repeat`.

#### `MeshBuilder::block`

```rust,ignore
fn block(&mut self, low: Vec3, high: Vec3, color: Color)
```

Adds a box between two opposite corners.

#### `MeshBuilder::is_empty`

```rust,ignore
fn is_empty(&self) -> bool
```

Returns `true` if the mesh has no faces.

#### `MeshBuilder::build`

```rust,ignore
fn build(self) -> Mesh
```

Turns the faces into a list that the graphics chip can read. This takes time, so do not call it in every update.

Rounds each position, by up to 0.001 in a mesh whose coordinates are at most 60, and by more in a larger one. When two meshes of different size share an edge, a thin gap can show there. Multiples of 1/16 are kept exactly up to 2000, so use them for a shared edge.

## Draw a mesh

### `Mesh`

```rust,ignore
struct Mesh
```

A finished mesh. Draw it with `draw(&self.maze, position)`, or rotate it first: `self.maze.model().rotate(20.0)`.

#### `Mesh::model`

```rust,ignore
fn model(&self) -> Model
```

Returns the mesh as a model, to rotate, tint or scale it.

#### `Mesh::is_empty`

```rust,ignore
fn is_empty(&self) -> bool
```

Returns `true` if the mesh has no faces.

Made from [`crates/porpoise/src/graphics/mesh.rs`](../../crates/porpoise/src/graphics/mesh.rs).
