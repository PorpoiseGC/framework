<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Views

Build screens with tags and classes, as in HTML with Tailwind. A scene lists its elements after every update. Porpoise then calculates their positions, moves the focus and draws them.

Included in `porpoise::prelude`. New to this? Read [Views](../views.md) first.

| Describe a screen |  |
| --- | --- |
| [`view!`](#view) | A screen from tags: `view!(ui, <column class="p-4">"Hello"</column>)` |
| [`view_file!`](#view_file) | A screen from a file in `views`: `view_file!(ui, "browse")` |
| [`Ui`](#ui) | The elements of a scene, in the order in which `Scene::view` adds them. |
| [`Ui::focused`](#uifocused) | Returns the number of the element that has the focus, counted from 0. |
| [`Ui::key`](#uikey) | Moves the focus back to the first element when `key` changes, for example to the number of another tab. |
| [`Ui::sounds`](#uisounds) | Sets the sounds for moving and for pressing A. |

| Draw inside a view |  |
| --- | --- |
| [`Rect`](#rect) | A rectangle on the screen, in pixels. |
| [`element_rect`](#element_rect) | Returns the position and size of the element with this name, so that `draw` can draw there. |

## Describe a screen

### `view!`

A screen from tags: `view!(ui, <column class="p-4">"Hello"</column>)`

### `view_file!`

A screen from a file in `views`: `view_file!(ui, "browse")`

### `Ui`

```rust,ignore
struct Ui
```

The elements of a scene, in the order in which `Scene::view` adds them.

#### `Ui::focused`

```rust,ignore
fn focused(&self) -> usize
```

Returns the number of the element that has the focus, counted from 0. Disabled elements count too, so a number stays the same when one is disabled.

#### `Ui::key`

```rust,ignore
fn key(&mut self, key: usize)
```

Moves the focus back to the first element when `key` changes, for example to the number of another tab. Call it before `view!`.

#### `Ui::sounds`

```rust,ignore
fn sounds(&mut self, step: Sound, choose: Sound)
```

Sets the sounds for moving and for pressing A. Call it before `view!`.

## Draw inside a view

### `Rect`

```rust,ignore
struct Rect
```

A rectangle on the screen, in pixels.

| Field | Type | Meaning |
| --- | --- | --- |
| `x` | `f32` | The left side. |
| `y` | `f32` | The top. |
| `width` | `f32` | The width. |
| `height` | `f32` | The height. |

### `element_rect`

```rust,ignore
fn element_rect(name: &str) -> Rect
```

Returns the position and size of the element with this name, so that `draw` can draw there. Write `<space name="bars" class="h-32" />`, and then `element_rect("bars")`.

If no element has the name, all numbers are 0. A debug build then logs the names that exist, once for each wrong name.

Made from [`crates/porpoise/src/view/mod.rs`](../../crates/porpoise/src/view/mod.rs), [`crates/porpoise/src/view/focus.rs`](../../crates/porpoise/src/view/focus.rs).
