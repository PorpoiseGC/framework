# Menus

Make a title menu, an options screen or a long list. Porpoise draws the rows and moves between them with the stick or the D-pad. The [menu reference](api/menus.md) lists every function.

Add a function `menu` to your scene, with one call for each row. The scene below is a whole options screen:

```rust,scene,show=options
const MUSIC: Saved<bool> = Saved::new("music", true);
const LEVEL: Saved<usize> = Saved::new("level", 1);

#[derive(Default)]
struct Options {
    speed: i32,
}

impl Scene for Options {
    fn menu(&mut self, menu: &mut Menu) {
        menu.top(170);
        menu.column(120, 400);
        if menu.toggle("Music", MUSIC) {
            music_volume(if MUSIC.load() { 1.0 } else { 0.0 });
        }
        menu.select("Level", LEVEL, &["Easy", "Normal", "Hard"]);
        menu.slider("Speed", &mut self.speed, 0, 10);
        menu.button_if(false, "Continue");
        if menu.button("Back") {
            close();
        }
    }

    fn draw(&self) {
        title!(80, "Options");
    }
}
```

Reference: [`Saved::new`](api/saving.md#savednew), [`Menu::top`](api/menus.md#menutop), [`Menu::column`](api/menus.md#menucolumn), [`Menu::toggle`](api/menus.md#menutoggle), [`music_volume`](api/sound.md#music_volume), [`Saved::load`](api/saving.md#savedload), [`Menu::select`](api/menus.md#menuselect), [`Menu::slider`](api/menus.md#menuslider), [`Menu::button_if`](api/menus.md#menubutton_if), [`Menu::button`](api/menus.md#menubutton), [`close`](api/scenes.md#close), [`title!`](api/words.md#title)

![The title Options above five rows: Music On, which is chosen, Level Normal, Speed 0, Continue in gray, and Back](pictures/options.png)

Open this scene from another one with `open(Options::default())`, and `close()` goes back. See [Scenes](scenes.md).

Porpoise calls `menu` in every [update](glossary.md#update). To show a row only sometimes, put it in an `if`.

For boxes, images or buttons side by side, use a [view](views.md).

## Rows

| Row | What it does |
|---|---|
| `button("Play")` | returns `true` once when the player presses A on it |
| `button_with("song.wav", "320 KB")` | a button with a second text at the right |
| `button_if(has_save, "Continue")` | a button that is gray and skipped while the first value is `false` |
| `toggle("Music", …)` | switches a `bool` with left, right or A |
| `select("Level", …, &["Easy", "Hard"])` | chooses one of a list with left, right or A. The value is a `usize`, and the first choice is 0 |
| `slider("Speed", …, 0, 10)` | changes an `i32` by 1 with left and right, between two limits |
| `text("Player 1")` | shows text that cannot be chosen |

`toggle`, `select` and `slider` return `true` in the update in which the value changes.

To build a label from values, write `menu.button(format_args!("Slot {number}"))`.

<a id="options-that-remember-themselves"></a>

## Save what the player chooses

`toggle`, `select` and `slider` change one of two things:

- A field of your scene, such as `&mut self.speed`. It starts again when the scene opens.
- A [`Saved`](saving.md) value, such as `MUSIC`. Porpoise writes it to the memory card, so the game still has it after the console was off.

Porpoise saves the value, but does not apply it. So also set the music volume from `MUSIC` in `enter` of your first scene. [Set the volume](sound.md#set-the-volume) has a complete example.

## Show a long list

`visible_rows` limits how many rows are on the screen. The list scrolls when the player reaches the end:

```rust,scene,show=list
struct Songs {
    names: Vec<(String, u32)>,
}

impl Default for Songs {
    fn default() -> Self {
        let names = ["Morning Walk", "Rainy Window", "Slow Climb", "Harbour", "Paper Kites", "Night Ferry", "Lanterns", "Low Tide", "Snow"];
        Songs { names: names.iter().zip(1..).map(|(name, number)| (name.to_string(), number * 320)).collect() }
    }
}

impl Scene for Songs {
    fn menu(&mut self, menu: &mut Menu) {
        menu.top(110);
        menu.column(40, 560);
        menu.visible_rows(8);
        for (name, size) in &self.names {
            if menu.button_with(truncate(name, 400), format_args!("{size} KB")) {
                log!("play {name}");
            }
        }
    }

    fn draw(&self) {
        text!(60, 50, "{} songs", self.names.len());
    }
}
```

Reference: [`Menu::top`](api/menus.md#menutop), [`Menu::column`](api/menus.md#menucolumn), [`Menu::visible_rows`](api/menus.md#menuvisible_rows), [`Menu::button_with`](api/menus.md#menubutton_with), [`truncate`](api/words.md#truncate), [`log!`](api/scenes.md#log), [`text!`](api/words.md#text-1)

![Eight songs with their sizes at the right, and a small arrow below the last one](pictures/list.png)

A small arrow shows that there are more rows above or below. Down on the last row goes to the first one.

## Place the rows and add sounds

Call these in `menu`:

| Call | What it does |
|---|---|
| `menu.top(170)` | puts the first row 170 pixels from the top. Without it, 220. Each row is 34 pixels high |
| `menu.column(40, 560)` | starts the rows 40 pixels from the left and makes them 560 wide, with the labels at the left. Without it, buttons are in the middle of the screen |
| `menu.visible_rows(8)` | shows at most 8 rows at once |
| `menu.sounds(STEP, CHOOSE)` | plays the first sound when the player moves, or changes a slider or a select. Plays the second for a button and a toggle |
| `menu.start_at(3)` | starts on the fourth row. The first row is 0 |

`menu.chosen()` returns the number of the chosen row, for example to show a preview of it.
