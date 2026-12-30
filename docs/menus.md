# Menus

Write one line for each row. Porpoise draws them, moves between them, repeats while the stick is held, and calls you back by returning `true`. There are no rows to create, no events to connect and no positions to work out.

```rust,scene,show=options
const MUSIC: Saved<bool> = Saved::new("music", true); // its name on the memory card, and its first value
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

![A menu with the rows Music On, Level Normal, Speed 0, a gray Continue and Back. The first row is chosen](pictures/options.png)

This is the whole screen. It needs no list of rows somewhere else, because `menu` runs in every update: a row that depends on something is an `if`.

For a screen with boxes, pictures or buttons side by side, use a [view](views.md).

## The rows

| Row | What it gives |
|---|---|
| `button("Play")` | true when A is pressed on it |
| `button_with("song.wav", "320 KB")` | the same, with a value at the right |
| `button_if(can_go_on, "Continue")` | the same, but gray and skipped while it is not possible |
| `toggle("Music", …)` | on or off; true when it was changed just now |
| `select("Level", …, &["Easy", "Hard"])` | one from a list, with left, right or A |
| `slider("Speed", …, 0, 10)` | a number between two others |
| `text("Player 1")` | words that cannot be chosen |

Label and value can be anything that can be written: `menu.button(format_args!("Slot {number}"))`.

## Options that remember themselves

`toggle`, `select` and `slider` change either a value of the scene, `&mut self.speed`, or one that is kept, `MUSIC`. A `Saved` value goes to the memory card by itself and is there after the console was off. Nothing else is needed for an options screen.

## A long list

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
        menu.column(40, 560); // from the left, and how wide
        menu.visible_rows(8); // rows at once; the others scroll into view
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

![Nine songs with their sizes at the right. Eight are shown, and a small arrow says that there is more below](pictures/list.png)

Small arrows say that there is more above or below. From the last row the menu goes round to the first.

## Fine adjustments

| | |
|---|---|
| `menu.top(170)` | how far down the first row is |
| `menu.column(40, 560)` | a column with the labels at its left side; without it, rows stand in the middle |
| `menu.visible_rows(8)` | how many rows at once |
| `menu.sounds(STEP, CHOOSE)` | what moving and choosing sound like |
| `menu.start_at(3)` | which row is chosen when it opens |
| `menu.chosen()` | which row it is on now, to show more about it |

## On top of the game

A menu can belong to any scene, also to one that draws other things. For a pause menu see [scenes](scenes.md#a-pause-menu-over-the-game).

## Try it in a test

A menu needs no special test. The player presses buttons and reads the screen, and so does the test:

```rust,tests
const MUSIC: Saved<bool> = Saved::new("music", true);

#[derive(Default)]
struct Options;

impl Scene for Options {
    fn menu(&mut self, menu: &mut Menu) {
        menu.toggle("Music", MUSIC);
    }
    fn draw(&self) {}
}

it!("remembers that the music is off", {
    start(Options);
    see("On");

    press(A);
    see("Off");

    restart(Options::default); // the console is switched off and on
    see("Off");
});
```

Look it up: [Menus](api/menus.md).
