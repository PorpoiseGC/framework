# How do I…?

Every example here is compiled by `python3 tool/check_docs.py`. Most are lines for `update` or `draw`. More is in [worlds with depth](worlds.md), [apps and tools](apps.md) and [tests](testing.md).

## Controller

```rust
if just_pressed(A) {} // just now
if held(B) {} // as long as it is down
ship += stick() * 5; // from -1 to 1 each way, and up is negative
let pull = trigger_right(); // from 0 to 1
rumble(0.8, 15); // how strong, and for how many updates
let (across, down) = (menu_x(), menu_y()); // -1, 0 or 1 from the stick or the D-pad, and again while it is held
```

More players, counted from 1:

```rust
for number in 1..=4 {
    let pad = porpoise::input::player(number);
    if pad.connected() && pad.just_pressed(START) {
        log!("player {number} joins");
        porpoise::input::rumble_player(number, 0.5, 20);
    }
}
```

`pad` also has `stick`, `c_stick`, `left` and `right`, and in `raw` exactly what the controller says. Porpoise tells the player when port 1 is empty. A program that does not need a controller there says `porpoise::input::hide_controller_message()` once.

A button that opens a scene is still `held` in that scene. It is not `just_pressed` there.

## Pictures

```rust
draw(SHIP, ship);
draw(SHIP.scale(2.0).rotate(45.0), ship);
draw(SHIP.tint(RED).fade(0.5), ship);
draw(WALK.frame(update_count() / 8 % 4, 4, 1), ship); // the picture has 4 frames beside each other
draw(SHIP.mirror(), ship); // left for right
draw(SHIP.anchor_top_left(), vec2(0, 0)); // placed by its top left corner, and not by its middle
draw(SHIP.size(64.0, 48.0), ship); // exactly this large
draw(STAR.glow(), ship); // adds its light to what is behind it
```

Everything lies in the order in which you draw it. Porpoise sends neighbours from the same sheet to the chip in one piece, so first all pictures and then all words is quicker than turn by turn.

## Sparks

```rust
let mut sparks = Particles::new(STAR).gravity(0.1); // how hard they fall
sparks.burst(20, ship, GOLD);
sparks.update();
sparks.draw();
```

## A picture that the game paints

```rust
let mut screen = Canvas::new(64, 32).sharp(); // sharp: no blur when it is drawn larger
screen.paint(|x, y| if (x + y) % 2 == 0 { OFF_WHITE } else { NIGHT });
screen.set(3, 4, RED);
draw(screen.image().scale(8.0), vec2(320, 240));
```

## A world that is larger than the screen

```rust
scroll(ship - vec2(320, 240)); // this place comes to the top left corner
draw(STAR, vec2(900, 200));
scroll((0, 0)); // back, for the words on top
```

## Words and shapes

```rust
text!(40, 30, "Score {}", score);
right!(600, 30, "Lives {}", 3);
center!(240, "Ready?");
title!(120, "PAUSED");
text_color(GOLD); // the color of the words after this
rectangle(40, 60, 200, 8, GRAY);
line(vec2(0, 0), ship, 2, GOLD);
circle(ship, 20, SKY);
polygon(&[vec2(40, 90), vec2(90, 60), vec2(140, 90), vec2(90, 140)], RED); // without dents
gradient(0, 0, 640, 480, NIGHT, BLUE);
background(NIGHT);
accent(PINK); // titles and chosen rows, gold at first
```

There are three sizes of letters: `TINY`, `SMALL`, which is the usual one, and `BIG`.

```rust
font(&TINY); // for the words after this
center_at!(300, 200, "OK"); // with its middle at 300
text!(40, 100, "{}", truncate("A name that may be far too long", 200)); // its end becomes dots
let below = paragraph(40, 130, 300, "As many lines as it needs, none wider than 300.");
let width = BIG.width(format_args!("{score}"));
```

Letters with marks, such as é and ñ, are in `TINY` and `SMALL`. `BIG` shows them without the mark.

## A menu

Write one line for each row. Porpoise draws them and moves between them.

```rust,scene
const MUSIC_ON: Saved<bool> = Saved::new("music", true); // its name on the card, and what it is at first
const LEVEL: Saved<usize> = Saved::new("level", 1);

struct Options;

impl Scene for Options {
    fn menu(&mut self, menu: &mut Menu) {
        if menu.toggle("Music", MUSIC_ON) {
            music_volume(if MUSIC_ON.load() { 1.0 } else { 0.0 });
        }
        menu.select("Level", LEVEL, &["Easy", "Normal", "Hard"]);
        if menu.button("Back") {
            close();
        }
    }

    fn draw(&self) {
        title!(120, "Options");
    }
}
```

The memory card remembers both. For something that should not be kept, give a value of the scene instead: `menu.toggle("Map", &mut self.map)`.

Every scene can have a menu, also below other things that it draws. For long lists and values at the right see [apps](apps.md).

## A screen from tags and classes

```rust,scene
struct Welcome;

impl Scene for Welcome {
    fn view(&mut self, ui: &mut Ui) {
        view!(ui, <column class="items-center justify-center gap-4">
            <title>"Welcome"</title>
            <button @press={close()}>"Go on"</button>
        </column>);
    }
}
```

The tags can also stand in a file of their own. [Views](views.md) has all of them.

## A pause menu over the game

`open` puts a scene on top, and the one below waits. `is_overlay` keeps the one below in the picture.

```rust,scene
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
    }

    fn draw(&self) {
        dim(0.6);
        title!(120, "Paused");
    }
}
```

`go(Play::default())` puts one scene in the place of all others, and `fade_to` does it through black. When a scene closes, the one below is told with `fn resume(&mut self)`. Only the first scene and those that should survive new code need to be in `scenes!`, and only they need `Default`: a question about a file can be opened with `open(Question { file })` and be in no list.

## Sound

```rust
play(COIN);
play_music(TUNE); // goes round until stop_music()
music_volume(0.5);
play_with(COIN, 0.8, 1.5); // how loud, and how high
let engine = LoopingSound::start(TUNE, 1.0); // one that you keep: it ends when it is dropped
engine.volume(0.3);
engine.stereo_volume(1.0, 0.2); // left and right
```

Sounds that are made while they play, such as a decoder or an emulator:

```rust
let mut stream = porpoise::stream::Stream::open(32_000);
let samples = [0i16; 512];
if stream.free_samples() >= samples.len() {
    stream.push(&samples); // or push_stereo, with left and right in pairs
}
let seconds = stream.samples_played() / stream.rate();
stream.finish(); // nothing more comes, so play it to the last sample
if stream.is_finished() {
    log!("the end");
}
```

## Saving

```rust
save("best", score);
let best = load("best", 0);
save("names", vec!["Ann".to_string()]); // lists, maps, words and arrays too
let left = porpoise::save::card_is_busy(); // true until it is on the card
```

Used in more than one place? Then write the name and the first value once: `const BEST: Saved<i32> = Saved::new("best", 0);`, and `BEST.load()` and `BEST.save(score)` everywhere.

Porpoise tells the player when there is no card or no room. For a screen of your own there is `porpoise::save::hide_card_messages()`, and `porpoise::save::card_status()` says what is wrong.

## A level from text

`assets/level.txt` is `LEVEL`. Each letter is a square.

```rust
let level = Grid::from_text(LEVEL);
for (x, y, square) in level.cells_on_screen(vec2(0, 0), 32) {
    if *square == '#' {
        rectangle(x * 32, y * 32, 32, 32, BROWN);
    }
}
```

A box that moves through the level and stops at walls:

```rust
let level = Grid::from_text(LEVEL);
let mut speed = vec2(2, 4);
let half = vec2(12, 14); // half as wide and as high as the hero
let touch = level.move_and_slide(&mut ship, &mut speed, half, 32, |square| *square == '#');
if touch.ground {
    log!("on the ground");
}
let coins = level.touching(ship, half, 32).filter(|(_, _, square)| **square == 'o').count();
```

## Use a package from crates.io

Add it to the game's `Cargo.toml`. It must work without the standard library, which its page calls `no_std`, and most have a feature to switch off:

```toml
fastrand = { version = "2", default-features = false }
```

## Chance

```rust
let place = random(0, 640); // from 0 to 640, and both can happen
if one_in(60) {
    log!("about once a second");
}
set_random_seed(7); // the same game every time, for a test
```

## Find out what is slow

`porpoise perf NAME` counts what each picture costs. The usual reasons are too many large see-through pictures over each other (*overdraw*), and work in `draw` or `update` that could be done once. Counts are exact in Dolphin, but its times are not those of a console.

## More than one file

`mod enemies;` in `lib.rs` takes in `src/enemies.rs`. Start that file with one line, which brings your own names, your pictures and Porpoise:

```rust,ignore
use crate::*;
```

When you give something a name that Porpoise also has, such as `START`, yours wins. Porpoise's button is then `Button::START`. Do not add `use porpoise::prelude::*;` in such a file: with both lines neither name wins, and the compiler says that it is ambiguous.
