<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Views

Screens that are described and not placed: `view!(ui, <column class="p-4 gap-2">…</column>)`. A scene names its elements after every update, as it does with the rows of a menu. Porpoise finds their places, moves the focus and draws them.

From [`crates/porpoise/src/view/mod.rs`](../../crates/porpoise/src/view/mod.rs), [`crates/porpoise/src/view/focus.rs`](../../crates/porpoise/src/view/focus.rs).

## `view!`

A screen from tags: `view!(ui, <column class="p-4">"Hello"</column>)`

## `view_file!`

A screen from a file in `views`: `view_file!(ui, "browse")`

## `Ui`

The elements of a scene, in the order in which `Scene::view` names them.

### `focused`

Which of the elements that can be chosen has the focus, counted from 0. Those that are switched off count too, so a number stays the same when that changes.

```rust,ignore
fn focused(&self) -> usize
```

### `key`

When this changes, as from one tab to another, the focus starts again at the first element.

```rust,ignore
fn key(&mut self, key: usize)
```

### `sounds`

What moving and choosing sound like.

```rust,ignore
fn sounds(&mut self, step: Sound, choose: Sound)
```

## `Rect`

A part of the page.

```rust,ignore
struct Rect {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}
```

## `element_rect`

Where the element with this name is, so that `draw` can put something of its own there: `<space name="bars" class="h-32" />`, and then `element_rect("bars")`.

```rust,ignore
fn element_rect(name: &str) -> Rect
```
