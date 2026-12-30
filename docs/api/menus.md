<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Menus

Make a menu with one line of code for each row. Porpoise moves between the rows, repeats and draws.

Included in `porpoise::prelude`. New to this? Read [Menus](../menus.md) first.

| Make a menu |  |
| --- | --- |
| [`Menu`](#menu) | The rows of a scene, in the order in which `Scene::menu` adds them. |
| [`Menu::button`](#menubutton) | Adds a button. |
| [`Menu::button_with`](#menubutton_with) | Adds a button with a second text at the right: `menu.button_with(&file.name, format_args!("{} KB", file.size))`. |
| [`Menu::button_if`](#menubutton_if) | Adds a button that is gray and cannot be chosen while `possible` is `false`. |
| [`Menu::toggle`](#menutoggle) | Adds a row that switches between on and off. |
| [`Menu::slider`](#menuslider) | Adds a number that left and right change by 1, from `low` to `high`. |
| [`Menu::select`](#menuselect) | Adds a choice from a list, which must not be empty. |
| [`Menu::text`](#menutext) | Adds text that cannot be chosen. |
| [`Menu::start_at`](#menustart_at) | Sets the row that is chosen when the menu opens, counted from 0. |
| [`Menu::top`](#menutop) | Sets the `y` of the first row, in pixels. |
| [`Menu::column`](#menucolumn) | Sets the left side and the width of the rows, in pixels, and puts the labels at the left. |
| [`Menu::visible_rows`](#menuvisible_rows) | Shows at most this many rows at once. |
| [`Menu::sounds`](#menusounds) | Sets the sounds for moving and for pressing A. |
| [`Menu::chosen`](#menuchosen) | Returns the number of the chosen row, from 0. |

## Make a menu

### `Menu`

```rust,ignore
struct Menu
```

The rows of a scene, in the order in which `Scene::menu` adds them.

#### `Menu::button`

```rust,ignore
fn button(&mut self, label: impl Display) -> bool
```

Adds a button. Returns `true` when the player presses A on it: `if menu.button("Play") { go(Play::default()); }`.

#### `Menu::button_with`

```rust,ignore
fn button_with(&mut self, label: impl Display, value: impl Display) -> bool
```

Adds a button with a second text at the right: `menu.button_with(&file.name, format_args!("{} KB", file.size))`. Returns `true` when the player presses A on it.

#### `Menu::button_if`

```rust,ignore
fn button_if(&mut self, possible: bool, label: impl Display) -> bool
```

Adds a button that is gray and cannot be chosen while `possible` is `false`. Returns `true` when the player presses A on it.

#### `Menu::toggle`

```rust,ignore
fn toggle(&mut self, label: impl Display, mut value: impl Setting<bool>) -> bool
```

Adds a row that switches between on and off. `value` is a field such as `&mut self.music`, or a saved value such as `MUSIC_ON`. Returns `true` in the update in which it changes.

#### `Menu::slider`

```rust,ignore
fn slider(&mut self, label: impl Display, mut value: impl Setting<i32>, low: i32, high: i32) -> bool
```

Adds a number that left and right change by 1, from `low` to `high`. Returns `true` in the update in which it changes.

#### `Menu::select`

```rust,ignore
fn select(&mut self, label: impl Display, mut value: impl Setting<usize>, from: &[&str]) -> bool
```

Adds a choice from a list, which must not be empty. `value` is the number of the choice, from 0. Returns `true` in the update in which it changes.

**Panics**

Panics if the list is empty.

#### `Menu::text`

```rust,ignore
fn text(&mut self, words: impl Display)
```

Adds text that cannot be chosen.

#### `Menu::start_at`

```rust,ignore
fn start_at(&mut self, row: usize)
```

Sets the row that is chosen when the menu opens, counted from 0.

#### `Menu::top`

```rust,ignore
fn top(&mut self, y: impl Number)
```

Sets the `y` of the first row, in pixels. The default is 220.

#### `Menu::column`

```rust,ignore
fn column(&mut self, left: impl Number, width: impl Number)
```

Sets the left side and the width of the rows, in pixels, and puts the labels at the left. The defaults are 120 and 400, with buttons in the middle.

#### `Menu::visible_rows`

```rust,ignore
fn visible_rows(&mut self, rows: usize)
```

Shows at most this many rows at once. The menu scrolls to the others.

#### `Menu::sounds`

```rust,ignore
fn sounds(&mut self, step: Sound, choose: Sound)
```

Sets the sounds for moving and for pressing A.

#### `Menu::chosen`

```rust,ignore
fn chosen(&self) -> usize
```

Returns the number of the chosen row, from 0.

Made from [`crates/porpoise/src/menu.rs`](../../crates/porpoise/src/menu.rs).
