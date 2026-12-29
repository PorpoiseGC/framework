<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Menus

Menus: a list of rows, and a row is one line of code. Porpoise moves, repeats, dims and draws.

From [`crates/porpoise/src/menu.rs`](../../crates/porpoise/src/menu.rs).

## `Menu`

The rows of a scene, in the order in which `Scene::menu` names them.

### `button`

True when A is pressed on it: `if menu.button("Play") { go(Play::default()); }`.

```rust,ignore
fn button(&mut self, label: impl Display) -> bool
```

### `button_with`

The same with a value at the right, such as a size: `menu.button_with(&file.name, format_args!("{} KB", file.size))`.

```rust,ignore
fn button_with(&mut self, label: impl Display, value: impl Display) -> bool
```

### `button_if`

The same as `button`, but it can be switched off.

```rust,ignore
fn button_if(&mut self, possible: bool, label: impl Display) -> bool
```

### `toggle`

On or off. True when it was changed just now. `value` is one of the scene, `&mut self.music`, or one that is kept, `MUSIC_ON`.

```rust,ignore
fn toggle(&mut self, label: impl Display, mut value: impl Setting<bool>) -> bool
```

### `slider`

A number between two others. True when it was changed just now.

```rust,ignore
fn slider(&mut self, label: impl Display, mut value: impl Setting<i32>, low: i32, high: i32) -> bool
```

### `select`

One from a list. `value` is its number. True when it was changed just now.

```rust,ignore
fn select(&mut self, label: impl Display, mut value: impl Setting<usize>, from: &[&str]) -> bool
```

### `text`

Words that cannot be chosen.

```rust,ignore
fn text(&mut self, words: impl Display)
```

### `start_at`

Which row is chosen when the menu opens.

```rust,ignore
fn start_at(&mut self, row: usize)
```

### `top`

How far down the first row is.

```rust,ignore
fn top(&mut self, y: impl Number)
```

### `column`

Puts the rows in a column, with their words at its left side.

```rust,ignore
fn column(&mut self, left: impl Number, width: impl Number)
```

### `visible_rows`

Shows only so many rows at once. The others scroll into view.

```rust,ignore
fn visible_rows(&mut self, rows: usize)
```

### `sounds`

What moving and choosing sound like.

```rust,ignore
fn sounds(&mut self, step: Sound, choose: Sound)
```

### `chosen`

Which row is chosen, counted from 0.

```rust,ignore
fn chosen(&self) -> usize
```
