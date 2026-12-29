<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Scenes

Scenes: the title, the game, the pause menu. One is on top, and only that one is updated.

From [`crates/porpoise/src/scene/mod.rs`](../../crates/porpoise/src/scene/mod.rs).

## `Scene`

A screen of the game. `update` runs 60 times for each second of play, on every TV; `draw` shows the result.

```rust,ignore
trait Scene: Any
```

### `enter`

Once, when the scene opens.

```rust,ignore
fn enter(&mut self)
```

### `resume`

The scene that was open on top of this one has closed.

```rust,ignore
fn resume(&mut self)
```

### `update`

Decides what happens, 60 times for each second of play.

```rust,ignore
fn update(&mut self)
```

### `draw`

Shows it. It cannot change the scene.

```rust,ignore
fn draw(&self)
```

### `view`

What is on the screen, when it is described and not drawn: `view!(ui, <column>…</column>)`. `draw` comes on top of it.

```rust,ignore
fn view(&mut self, ui: &mut Ui)
```

### `menu`

The rows of a menu, if this scene has one: `if menu.button("Play") { … }`.

```rust,ignore
fn menu(&mut self, menu: &mut Menu)
```

### `is_overlay`

See-through scenes, such as a pause menu, are drawn over the one below.

```rust,ignore
fn is_overlay(&self) -> bool
```

## `go`

Goes to another scene, after this update. What was open before is gone.

```rust,ignore
fn go(scene: impl Scene)
```

## `fade_to`

The same, but the picture goes dark in between.

```rust,ignore
fn fade_to(scene: impl Scene)
```

## `open`

Opens a scene on top. The one below waits.

```rust,ignore
fn open(scene: impl Scene)
```

## `close`

Closes the scene on top, and the one below goes on.

```rust,ignore
fn close()
```

## `quit`

Ends the program, and goes back to where it was started from. What was saved is on the memory card by then. The Reset button does the same.

```rust,ignore
fn quit()
```

## `every`

True once in so many updates: `every(60)` is once a second.

```rust,ignore
fn every(updates: u32) -> bool
```

## `update_count`

How many updates there have been.

```rust,ignore
fn update_count() -> u32
```

## `scenes!`

The list of scenes; the first one is where the game starts. Each needs `Default` or `#[derive(Default)]`.

## `log!`

A line in the log on the Mac.
