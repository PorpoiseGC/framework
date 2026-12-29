# Scenes

A program is made of scenes: a title, the game itself, a pause menu. A scene is a `struct` with what it remembers, and functions that say what it does. You write the ones you need.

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

![The number 5 in large gold letters, with the words Get ready below it](pictures/scene.png)

`update` decides and `draw` shows. `draw` cannot change the scene, so what you see is always what is true.

| Function | When it runs |
|---|---|
| `enter` | once, when the scene opens |
| `update` | 60 times for each second of play, on every TV |
| `menu` | names the rows of a [menu](menus.md), if there is one |
| `view` | describes a screen with [tags](views.md), if there is one |
| `draw` | for each picture |
| `resume` | when a scene that was open on top has closed |
| `is_overlay` | says whether the scene below stays in the picture |

## The first scene

`scenes!` names the scenes, and the program starts with the first one.

```rust,ignore
scenes!(Title, Play);
```

Scenes in this list need a `Default`, because Porpoise starts them itself. They also keep going when [new code arrives](live.md). A scene that needs something to begin with, such as the file that a question is about, can stay out of the list:

```rust,scene
struct Question {
    file: String,
}

impl Scene for Question {
    fn draw(&self) {
        center!(200, "Delete {}?", self.file);
    }
}

fn ask(file: &str) {
    open(Question { file: file.to_string() });
}
```

## From one scene to another

| | |
|---|---|
| `go(Play::default())` | in the place of everything that is open |
| `fade_to(Play::default())` | the same, through black |
| `open(Pause)` | on top; the one below waits |
| `close()` | closes the one on top, and the one below goes on |

The change happens after this update, so the rest of the function still runs.

## A pause menu over the game

Only the scene on top is updated. With `is_overlay` the one below stays in the picture, and `dim` makes it darker.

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

![The word Paused above two rows: Resume, which is chosen, and Leave the game](pictures/pause.png)

## Time

```rust
if every(60) {
    log!("once a second");
}
let blink = update_count() / 30 % 2 == 0; // on for half a second, off for half a second
```

`update_count()` counts updates, and 60 of them are a second. A television in Europe may show only 50 pictures a second. Porpoise then runs some updates in pairs, so the game is as fast there as everywhere else.

Look it up: [Scenes](api/scenes.md).
