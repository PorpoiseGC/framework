<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Grids

Levels and boards made of equal squares.

Included in `porpoise::prelude`, except for the entries that show a `use` line. New to this? Read [Tile maps](../tile-maps.md) first.

| Make and read a grid |  |
| --- | --- |
| [`Grid`](#grid) | A level or a board made of equal squares (a tile map), with one value in each square. |
| [`Grid::from_text`](#gridfrom_text) | Makes a grid from a text, with one character for each square. |
| [`Grid::new`](#gridnew) | Makes a grid with the value `all` in every square. |
| [`Grid::width`](#gridwidth) | Returns the number of columns. |
| [`Grid::height`](#gridheight) | Returns the number of rows. |
| [`Grid::get`](#gridget) | Returns the value of a square, or `None` outside the grid. |
| [`Grid::get_mut`](#gridget_mut) | Returns the value of a square so that you can change it, or `None` outside the grid. |
| [`Grid::set`](#gridset) | Puts a value into a square. |
| [`Grid::iter`](#griditer) | Returns every square with its column and row: `for (x, y, cell) in board.iter()`. |
| [`Grid::row`](#gridrow) | Returns the values of one row, from left to right. |
| [`Grid::touching`](#gridtouching) | Returns the squares that a box covers, each with its column and row. |
| [`Grid::cells_on_screen`](#gridcells_on_screen) | Returns the squares that are on the screen, each with its column and row. |
| [`Grid::raycast`](#gridraycast) | Follows a line to the first solid square. |
| [`Grid::move_and_slide`](#gridmove_and_slide) | Moves a box by its speed and stops it at solid squares. |

| Read the result of a collision |  |
| --- | --- |
| [`Contacts`](#contacts) | Which sides of a box hit a solid square in [`Grid::move_and_slide`](#gridmove_and_slide). |
| [`RayHit`](#rayhit) | Where a line from [`Grid::raycast`](#gridraycast) met a solid square. |

## Make and read a grid

### `Grid`

```rust,ignore
struct Grid<T>
```

A level or a board made of equal squares (a tile map), with one value in each square.

Squares count from 0, from the top left. Functions with a parameter `size` take the size of a square in pixels.

**Example**

```rust
let mut board = Grid::new(10, 20, NIGHT);
board.set(4, 19, RED);
```

#### `Grid::from_text`

```rust,ignore
fn from_text(text: &str) -> Grid<char>
```

Makes a grid from a text, with one character for each square.

The longest line gives the width. Shorter lines are filled with spaces.

#### `Grid::new`

```rust,ignore
fn new(width: i32, height: i32, all: T) -> Grid<T>
```

Makes a grid with the value `all` in every square. `width` and `height` are in squares.

#### `Grid::width`

```rust,ignore
fn width(&self) -> i32
```

Returns the number of columns.

#### `Grid::height`

```rust,ignore
fn height(&self) -> i32
```

Returns the number of rows.

#### `Grid::get`

```rust,ignore
fn get(&self, x: i32, y: i32) -> Option<&T>
```

Returns the value of a square, or `None` outside the grid.

#### `Grid::get_mut`

```rust,ignore
fn get_mut(&mut self, x: i32, y: i32) -> Option<&mut T>
```

Returns the value of a square so that you can change it, or `None` outside the grid.

#### `Grid::set`

```rust,ignore
fn set(&mut self, x: i32, y: i32, value: T)
```

Puts a value into a square. Outside the grid, nothing happens.

#### `Grid::iter`

```rust,ignore
fn iter(&self) -> impl Iterator<Item = (i32, i32, &T)>
```

Returns every square with its column and row: `for (x, y, cell) in board.iter()`.

#### `Grid::row`

```rust,ignore
fn row(&self, y: i32) -> &[T]
```

Returns the values of one row, from left to right. Row 0 is at the top. Outside the grid, the result is empty.

#### `Grid::touching`

```rust,ignore
fn touching(&self, at: Vec2, half: Vec2, size: impl Number) -> impl Iterator<Item = (i32, i32, &T)>
```

Returns the squares that a box covers, each with its column and row.

`at` is the center of the box in pixels, and `half` is half its width and half its height. A square that only borders on the box is not in the result.

#### `Grid::cells_on_screen`

```rust,ignore
fn cells_on_screen(&self, view: Vec2, size: impl Number) -> impl Iterator<Item = (i32, i32, &T)>
```

Returns the squares that are on the screen, each with its column and row.

`view` is the position in the level of the top left corner of the screen, in pixels. The screen is [`page_width`](shapes.md#page_width) pixels wide, so more after `wide_screen(true)`, and 480 high.

#### `Grid::raycast`

```rust,ignore
fn raycast(
    &self, from: Vec2, direction: Vec2, size: impl Number, solid: impl Fn(&T) -> bool,
) -> Option<RayHit>
```

Follows a line to the first solid square. Returns `None` if the line leaves the grid first or starts outside it.

`from` is the start in pixels. `direction` can have any length, but with the length 0 the result is `None`, unless the start is in a solid square. `solid` returns `true` for a square that stops the line.

**Example**

```rust
let level = Grid::from_text(LEVEL);
let to_the_right = vec2(1, 0);
if let Some(hit) = level.raycast(vec2(80, 80), to_the_right, 32, |square| *square == '#') {
    log!("a wall after {} pixels", hit.distance);
}
```

#### `Grid::move_and_slide`

```rust,ignore
fn move_and_slide(
    &self, at: &mut Vec2, speed: &mut Vec2, half: Vec2, size: impl Number, solid: impl Fn(&T) -> bool,
) -> Contacts
```

Moves a box by its speed and stops it at solid squares. Returns which sides of the box hit one.

`at` is the center of the box in pixels, and `half` is half its width and half its height. `speed` is in pixels per update. In one update, the box moves by at most 2048 squares, even if its speed is higher. When a side hits a solid square, the speed in that direction becomes 0. `solid` returns `true` for a square that stops the box. There are no walls outside the grid.

**Panics**

In a development build, panics if a position, speed or size is infinite or not a number. In a release build, the box then does not move.

**Example**

```rust
let level = Grid::from_text(LEVEL);
let (mut position, mut speed) = (vec2(80, 40), vec2(0, 5));
let contacts = level.move_and_slide(&mut position, &mut speed, vec2(12, 14), 32, |square| *square == '#');
if contacts.ground {
    log!("on the ground");
}
```

## Read the result of a collision

### `Contacts`

```rust,ignore
struct Contacts
```

Which sides of a box hit a solid square in [`Grid::move_and_slide`](#gridmove_and_slide).

| Field | Type | Meaning |
| --- | --- | --- |
| `left` | `bool` | The left side hit a wall. |
| `right` | `bool` | The right side hit a wall. |
| `ceiling` | `bool` | The top hit a ceiling. |
| `ground` | `bool` | The bottom hit the ground. Allow a jump only then. |

### `RayHit`

```rust,ignore
use porpoise::grid::RayHit;

struct RayHit
```

Where a line from [`Grid::raycast`](#gridraycast) met a solid square.

| Field | Type | Meaning |
| --- | --- | --- |
| `at` | `Vec2` | The position where the line meets the square, in pixels. |
| `cell` | `(i32, i32)` | The column and the row of the square. |
| `distance` | `f32` | The distance from the start of the line, in pixels. |

Made from [`crates/porpoise/src/grid.rs`](../../crates/porpoise/src/grid.rs).
