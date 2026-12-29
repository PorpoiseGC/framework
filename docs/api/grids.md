<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Grids

Maps made of squares: levels, boards, puzzles.

From [`crates/porpoise/src/grid.rs`](../../crates/porpoise/src/grid.rs).

## `Grid`

A board of equal squares, with one value in each.

### `from_text`

From a text file with one letter for each square. Short lines are filled up with spaces.

```rust,ignore
fn from_text(text: &str) -> Grid<char>
```

### `new`

A board with the same value in every square.

```rust,ignore
fn new(width: i32, height: i32, all: T) -> Grid<T>
```

### `width`

How many squares across.

```rust,ignore
fn width(&self) -> i32
```

### `height`

How many squares down.

```rust,ignore
fn height(&self) -> i32
```

### `get`

The value of a square, or `None` outside the board.

```rust,ignore
fn get(&self, x: i32, y: i32) -> Option<&T>
```

### `get_mut`

The same, to change it.

```rust,ignore
fn get_mut(&mut self, x: i32, y: i32) -> Option<&mut T>
```

### `set`

Changes a square. Outside the board nothing happens.

```rust,ignore
fn set(&mut self, x: i32, y: i32, value: T)
```

### `iter`

Every square with its place: `for (x, y, cell) in board.iter() { … }`.

```rust,ignore
fn iter(&self) -> impl Iterator<Item = (i32, i32, &T)>
```

### `row`

One row, from the left. Outside the board it is empty.

```rust,ignore
fn row(&self, y: i32) -> &[T]
```

### `touching`

The squares that a box touches, with their places. `at` is its middle, `half` half its size.

```rust,ignore
fn touching(&self, at: Vec2, half: Vec2, size: impl Number) -> impl Iterator<Item = (i32, i32, &T)>
```

### `cells_on_screen`

Only the squares that can be on the screen, when the top left corner of the screen is at `view`.

```rust,ignore
fn cells_on_screen(&self, view: Vec2, size: impl Number) -> impl Iterator<Item = (i32, i32, &T)>
```

### `raycast`

Looks along a line, square by square, until one is solid. `None` when the line leaves the board first.

```rust,ignore
fn raycast(
    &self, from: Vec2, direction: Vec2, size: impl Number, solid: impl Fn(&T) -> bool,
) -> Option<RayHit>
```

### `move_and_slide`

Moves a box through the map and stops it at solid squares. `at` is its middle, `half` half its size. Says what it touched.

```rust,ignore
fn move_and_slide(
    &self, at: &mut Vec2, speed: &mut Vec2, half: Vec2, size: impl Number, solid: impl Fn(&T) -> bool,
) -> Contacts
```

## `RayHit`

Where a look or a shot met something.

```rust,ignore
struct RayHit {
    at: Vec2,
    cell: (i32, i32),
    /// How far it went.
    distance: f32,
}
```

## `Contacts`

Which sides of a box met a wall.

```rust,ignore
struct Contacts {
    left: bool,
    right: bool,
    ceiling: bool,
    ground: bool,
}
```
