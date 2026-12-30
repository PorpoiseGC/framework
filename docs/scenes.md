# Scenes

Make the screens of your game, such as a title, a level and a pause menu, and move between them. The [scene reference](api/scenes.md) lists every function.

## Write a scene

A [scene](glossary.md#scene) is a `struct` that holds the state of one screen. `update` changes the state, and `draw` shows it. This scene counts down from 5:

```rust,scene,show=scene
struct Countdown {
    left: u32,
}

impl Default for Countdown {
    fn default() -> Self {
        Countdown { left: 5 * 60 }
    }
}

impl Scene for Countdown {
    fn update(&mut self) {
        self.left = self.left.saturating_sub(1);
        if self.left == 0 {
            log!("go!");
        }
    }

    fn draw(&self) {
        title!(170, "{}", self.left / 60 + 1);
        center!(270, "Get ready");
    }
}
```

Reference: [`log!`](api/scenes.md#log), [`title!`](api/words.md#title), [`center!`](api/words.md#center)

![The number 5 in large gold letters, with the words Get ready below it](pictures/scene.png)

`left` counts [updates](glossary.md#update), and 60 of them are one second.

A scene can have these functions. Write only the ones that you need:

| Function | When Porpoise calls it |
|---|---|
| `enter` | Once, when the scene opens |
| `update` | 60 times a second, while no other scene is on top |
| `view` | After `update`, for a [view](views.md) |
| `menu` | After `update`, for the rows of a [menu](menus.md) |
| `draw` | Once for each [frame](glossary.md#frame). It cannot change the scene |
| `resume` | When the scene on top of this one closes |
| `reset` | When the player presses the Reset button of the console, on the scene on top |
| `is_overlay` | When it draws. Return `true` to keep the scene below visible |

Three of them put something on the screen:

- Use `draw` for a game, where you choose the position of each image and text.
- Use `menu` for a list of buttons and settings.
- Use `view` for a screen with columns, boxes and text, as on a web page.

One scene can use all three. Porpoise draws the view first, then `draw`, and the menu on top.

## Go to another scene

`go` replaces the open scene. `fade_to` does the same through black. This game goes from a title to the game, to a result, and back:

```rust,scene
#[derive(Default)]
struct Title;

impl Scene for Title {
    fn update(&mut self) {
        if just_pressed(A) {
            go(Play::default());
        }
    }

    fn draw(&self) {
        center!(240, "Press A to start");
    }
}

#[derive(Default)]
struct Play {
    score: u32,
}

impl Scene for Play {
    fn update(&mut self) {
        if just_pressed(A) {
            self.score += 1;
        }
        if just_pressed(B) {
            fade_to(GameOver { score: self.score });
        }
    }

    fn draw(&self) {
        center!(240, "Score: {}", self.score);
    }
}

struct GameOver {
    score: u32,
}

impl Scene for GameOver {
    fn update(&mut self) {
        if just_pressed(A) {
            go(Title);
        }
    }

    fn draw(&self) {
        center!(240, "You scored {}", self.score);
    }
}
```

Reference: [`just_pressed`](api/controllers.md#just_pressed), [`go`](api/scenes.md#go), [`center!`](api/words.md#center), [`fade_to`](api/scenes.md#fade_to)

To give a value to the next scene, put it in a field, as `GameOver` does with `score`.

| Call | What happens | Use it for |
|---|---|---|
| `go(Title)` | Closes every open scene and opens this one | A screen that the player does not come back from |
| `fade_to(Title)` | Does the same through black. Each half takes 0.25 seconds | A change that should feel slower |
| `open(Pause)` | Opens a scene on top. The scene below waits | A screen that the player comes back from |
| `close()` | Closes the scene on top. The scene below goes on | The way back |

The change happens after the current `update`, so the lines after the call still run. `close()` does nothing when only one scene is open.

## Choose the first scene

`scenes!` in `src/lib.rs` lists your scenes. The game starts with the first one:

```rust,ignore
scenes!(Title, Play);
```

Reference: [`scenes!`](api/scenes.md#scenes-1)

Each scene in the list needs `Default`, because Porpoise creates it. Leave out a scene that needs a value, such as `GameOver`. When you change code while that scene is open, `porpoise dev` cannot keep it, and starts from the list again.

## A pause menu over the game

Call `open(Pause)` in `update` of your game when the player presses START. The game stops until `Pause` closes. `is_overlay` keeps the game visible, and `dim` darkens it:

```rust,scene,show=pause
#[derive(Default)]
struct Pause;

impl Scene for Pause {
    fn is_overlay(&self) -> bool {
        true
    }

    fn menu(&mut self, menu: &mut Menu) {
        if menu.button("Resume") {
            close();
        }
        if menu.button("Leave the game") {
            porpoise::scene::quit();
        }
    }

    fn draw(&self) {
        dim(0.6);
        title!(120, "Paused");
    }
}
```

Reference: [`Menu::button`](api/menus.md#menubutton), [`close`](api/scenes.md#close), [`quit`](api/scenes.md#quit), [`dim`](api/shapes.md#dim), [`title!`](api/words.md#title)

![The word Paused above two rows: Resume, which is chosen, and Leave the game](pictures/pause.png)

`quit()` waits for the memory card and then ends the program. To go back to the title instead, call `go(Title)`, which closes the pause menu and the game.

This test opens the menu over a scene, and chooses the first row. `press(DOWN)` before `press(A)` chooses the second one:

```rust,tests
#[derive(Default)]
struct Game;

impl Scene for Game {
    fn update(&mut self) {
        if just_pressed(START) {
            open(Pause);
        }
    }
}

#[derive(Default)]
struct Pause;

impl Scene for Pause {
    fn menu(&mut self, menu: &mut Menu) {
        if menu.button("Resume") {
            close();
        }
        if menu.button("Back to the title") {
            go(Title);
        }
    }
}

struct Title;

impl Scene for Title {
    fn draw(&self) {
        title!(150, "Star Fall");
    }
}

it!("goes on after a pause", {
    start(Game);
    press(START);
    see("Resume");

    press(A);
    dont_see("Resume");
    expect(scene_name()).to_be("Game");
});

it!("goes from the pause menu to the title", {
    start(Game);
    press(START);

    press(DOWN);
    press(A);
    see("Star Fall");
});
```

Reference: [`just_pressed`](api/controllers.md#just_pressed), [`open`](api/scenes.md#open), [`go`](api/scenes.md#go), [`it!`](api/testing.md#it), [`start`](api/testing.md#start), [`press`](api/testing.md#press), [`see`](api/testing.md#see), [`dont_see`](api/testing.md#dont_see), [`expect`](api/testing.md#expect), [`scene_name`](api/testing.md#scene_name), [`Expect::to_be`](api/testing.md#expectto_be)

## Go to the title when the player presses Reset

Without a `reset` in the scene, the Reset button ends the game. Write one to do something else. This game goes back to its title:

```rust,tests
#[derive(Default)]
struct Title;

impl Scene for Title {
    fn draw(&self) {
        title!(150, "Star Fall");
    }
}

#[derive(Default)]
struct Play;

impl Scene for Play {
    fn reset(&mut self) {
        go(Title);
    }
}

it!("goes to the title on Reset", {
    start(Play);

    press_reset();
    see("Star Fall");
});
```

Reference: [`title!`](api/words.md#title), [`go`](api/scenes.md#go), [`it!`](api/testing.md#it), [`start`](api/testing.md#start), [`press_reset`](api/testing.md#press_reset), [`see`](api/testing.md#see)

Porpoise calls `reset` once for each press, and only on the scene on top. So a pause menu over the game needs its own `reset`, or Reset ends the game there. `Title` has none, so a second press ends the game.

Two presses never reach your scene: one [while the game is frozen](console.md#when-the-game-is-frozen), and one after a crash. Both end the program.

<a id="time"></a>

## Do something every second

`every(60)` is `true` in one of 60 updates. `update_count()` returns how many updates the game has run:

```rust
if every(60) {
    score += 1;
}
let blink = update_count() / 30 % 2 == 0; // true for half a second, then false for half a second
```

Reference: [`every`](api/scenes.md#every), [`update_count`](api/scenes.md#update_count)

Count time in updates, not in frames. `update` runs 60 times a second on every TV, also on a European one with 50 frames a second. Porpoise then sometimes calls it twice before a frame. Only a game with fewer than 10 frames a second plays in slow motion.
