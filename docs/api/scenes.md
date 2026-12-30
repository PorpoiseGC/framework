<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Scenes

Write the screens of your game, and move between them.

Several scenes can be open on top of each other. Porpoise updates only the one on top.

Included in `porpoise::prelude`, except for the entries that show a `use` line. New to this? Read [Scenes](../scenes.md) first.

| Write a scene |  |
| --- | --- |
| [`Scene`](#scene) | One screen of a game, such as a title, a level or a pause menu. |
| [`Scene::enter`](#sceneenter) | Runs once, when the scene opens, before its first `update` and `draw`. |
| [`Scene::resume`](#sceneresume) | Runs when the scene that was open on top of this one closes. |
| [`Scene::update`](#sceneupdate) | Changes the state of the scene. |
| [`Scene::draw`](#scenedraw) | Draws the scene, once for each frame. |
| [`Scene::view`](#sceneview) | Describes the screen with tags and classes: `view!(ui, <column>…</column>)`. |
| [`Scene::menu`](#scenemenu) | Adds the rows of a menu: `if menu.button("Play") { … }`. |
| [`Scene::describe`](#scenedescribe) | Returns text about the scene for the log of slow frames. |
| [`Scene::reset`](#scenereset) | Decides what the Reset button does. |
| [`Scene::is_overlay`](#sceneis_overlay) | Returns `true` to keep the scene below visible, as for a pause menu. |
| [`scenes!`](#scenes-1) | Lists the scenes of the game, first the one that it starts with: `scenes!(Title, Play);`. |

| Go to another scene |  |
| --- | --- |
| [`go`](#go) | Closes every open scene and opens this one. |
| [`fade_to`](#fade_to) | Closes every open scene and opens this one, with a fade to black and back. |
| [`open`](#open) | Opens a scene on top of the current one, after this `update`. |
| [`close`](#close) | Closes the scene on top, after this `update`. |
| [`quit`](#quit) | Ends the program, after everything that was saved is on the memory card. |

| Measure time |  |
| --- | --- |
| [`every`](#every) | Returns `true` in one of every `updates` updates: `every(60)` is once a second. |
| [`update_count`](#update_count) | Returns the number of updates since the game started, 60 for each second. |

| Write to the terminal |  |
| --- | --- |
| [`log!`](#log) | Writes a line to the log on your computer. |

## Write a scene

### `Scene`

```rust,ignore
trait Scene: Any
```

One screen of a game, such as a title, a level or a pause menu.

Implement it for a struct that holds the state of the screen. Every function is optional.

**Example**

```rust
#[derive(Default)]
struct Play {
    ship: Vec2,
}

impl Scene for Play {
    fn update(&mut self) {
        self.ship += stick() * 5;
    }

    fn draw(&self) {
        draw(SHIP, self.ship);
    }
}
```

#### `Scene::enter`

```rust,ignore
fn enter(&mut self)
```

Runs once, when the scene opens, before its first `update` and `draw`.

This function is optional.

#### `Scene::resume`

```rust,ignore
fn resume(&mut self)
```

Runs when the scene that was open on top of this one closes.

This function is optional.

#### `Scene::update`

```rust,ignore
fn update(&mut self)
```

Changes the state of the scene. Porpoise calls it 60 times a second, on every TV.

It does not run while another scene is on top. When the game draws fewer than 60 frames a second, it runs several times before a frame. Below 10 frames a second, the game slows down.

This function is optional.

#### `Scene::draw`

```rust,ignore
fn draw(&self)
```

Draws the scene, once for each frame. It cannot change the scene.

This function is optional.

#### `Scene::view`

```rust,ignore
fn view(&mut self, ui: &mut Ui)
```

Describes the screen with tags and classes: `view!(ui, <column>…</column>)`.

Porpoise calls it after each `update`, and draws the result below what `draw` draws.

This function is optional.

#### `Scene::menu`

```rust,ignore
fn menu(&mut self, menu: &mut Menu)
```

Adds the rows of a menu: `if menu.button("Play") { … }`.

Porpoise calls it after each `update`, and draws the menu on top of what `draw` draws.

This function is optional.

#### `Scene::describe`

```rust,ignore
fn describe(&self) -> String
```

Returns text about the scene for the log of slow frames.

Give what helps to repeat the situation, such as the position of the hero and the number of enemies. Porpoise calls it only after a frame that came too late. See [`log_slow_frames`](performance.md#log_slow_frames).

This function is optional.

#### `Scene::reset`

```rust,ignore
fn reset(&mut self)
```

Decides what the Reset button does. Without this function, Reset ends the program with [`quit`](#quit).

Porpoise calls it once for each press, on the scene on top, before `update`. In a program that a launcher started with [`start_program_with_back_buttons`](programs.md#start_program_with_back_buttons), holding START and Z for 0.75 seconds does the same. During a fade, the call waits for the new scene. If this function changes the scene, `update` does not run on the old one again.

If the game does not come to its next frame within two seconds, Porpoise does not call this function and ends the program. After a crash, Reset always ends the program.

This function is optional.

**Example**

```rust
struct Title;
impl Scene for Title {}

struct Play;
impl Scene for Play {
    fn reset(&mut self) {
        go(Title);
    }
}
```

#### `Scene::is_overlay`

```rust,ignore
fn is_overlay(&self) -> bool
```

Returns `true` to keep the scene below visible, as for a pause menu. The default is `false`.

This function is optional.

### `scenes!`

Lists the scenes of the game, first the one that it starts with: `scenes!(Title, Play);`.

Write it once, in `lib.rs`. Each scene in the list needs `Default`. Leave out a scene that needs a value to start: open it with [`go`](#go) or [`open`](#open). During `porpoise dev`, only scenes in the list keep their state when the code changes.

## Go to another scene

### `go`

```rust,ignore
fn go(scene: impl Scene)
```

Closes every open scene and opens this one.

The change happens after the current `update`, so the code after the call still runs. To come back later, use [`open`](#open).

### `fade_to`

```rust,ignore
fn fade_to(scene: impl Scene)
```

Closes every open scene and opens this one, with a fade to black and back.

Each half takes 15 updates (0.25 seconds). The old scene stops while the screen goes dark. A second call during that time does nothing.

### `open`

```rust,ignore
fn open(scene: impl Scene)
```

Opens a scene on top of the current one, after this `update`.

The scene below keeps its state and is not updated until [`close`](#close). It stays visible if the new scene returns `true` from [`Scene::is_overlay`](#sceneis_overlay).

### `close`

```rust,ignore
fn close()
```

Closes the scene on top, after this `update`. The scene below goes on.

Porpoise then calls [`Scene::resume`](#sceneresume) of the scene below. If only one scene is open, `close` does nothing.

### `quit`

```rust,ignore
use porpoise::scene::quit;

fn quit()
```

Ends the program, after everything that was saved is on the memory card.

A program that a launcher made with Porpoise started goes back to that launcher. The Reset button does the same, unless the scene has its own [`Scene::reset`](#scenereset). In a test, `quit` fails the test.

## Measure time

### `every`

```rust,ignore
fn every(updates: u32) -> bool
```

Returns `true` in one of every `updates` updates: `every(60)` is once a second.

0 counts as 1, which is every update. All calls with the same number are `true` in the same update.

### `update_count`

```rust,ignore
fn update_count() -> u32
```

Returns the number of updates since the game started, 60 for each second.

The count goes on when the scene changes.

## Write to the terminal

### `log!`

Writes a line to the log on your computer. Takes a format and values, as `println!` does.

Made from [`crates/porpoise/src/scene/mod.rs`](../../crates/porpoise/src/scene/mod.rs).
