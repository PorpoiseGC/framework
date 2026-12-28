# How do I…?

Every example here is compiled by `python3 tool/check_docs.py`. Most are lines for `update` or `draw`.

## Controller

```rust
if pressed(A) {} // just now
if held(B) {} // as long as it is down
ship += stick() * 5; // from -1 to 1 each way, and up is negative
let pull = trigger_right(); // from 0 to 1
rumble(0.8, 15); // how strong, and for how many updates
```

More players, counted from 1:

```rust
for number in 1..=4 {
    let pad = kit::input::player(number);
    if pad.connected() && pad.pressed(START) {
        log!("player {number} joins");
    }
}
```

## Pictures

```rust
draw(SHIP, ship);
draw(SHIP.scale(2.0).turn(45.0), ship);
draw(SHIP.tint(RED).fade(0.5), ship);
draw(WALK.frame(time() / 8 % 4, 4, 1), ship); // the picture has 4 frames beside each other
```

## Words and shapes

```rust
text!(40, 30, "Score {}", score);
right!(600, 30, "Lives {}", 3);
center!(240, "Ready?");
title!(120, "PAUSED");
ink(GOLD); // the colour of the words after this
rectangle(40, 60, 200, 8, GREY);
line(point(0, 0), ship, 2, GOLD);
background(NIGHT);
```

## A menu

Write one line for each row. The kit draws them and moves between them.

```rust,scene
struct Options {
    music: bool,
    level: usize,
}

impl Scene for Options {
    fn menu(&mut self, menu: &mut Menu) {
        if menu.toggle("Music", &mut self.music) {
            save("music", self.music);
        }
        menu.pick("Level", &mut self.level, &["Easy", "Normal", "Hard"]);
        if menu.button("Back") {
            close();
        }
    }

    fn draw(&self) {
        title!(120, "Options");
    }
}
```

## A pause menu over the game

`open` puts a scene on top, and the one below waits. `see_through` keeps the one below in the picture.

```rust,scene
#[derive(Default)]
struct Pause;

impl Scene for Pause {
    fn see_through(&self) -> bool {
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

## Sound

```rust
play(COIN);
music(TUNE); // goes round until stop_music()
music_volume(0.5);
```

Sounds that are made while they play, such as a decoder or an emulator:

```rust
let mut stream = kit::stream::Stream::open(32_000);
let samples = [0i16; 512];
if stream.room() >= samples.len() {
    stream.push(&samples);
}
```

## Saving

```rust
save("best", score);
let best = load("best", 0);
```

## Models and a camera

`assets/rock.obj` is `ROCK`, with its colours and pictures from the `.mtl` file beside it. Places have a third number, and y points up.

```rust
camera(Camera::new(place(0, 6, 10), place(0, 0, 0)).fog(20.0, 40.0, NIGHT));
draw(BOULDER.turn(time() as f32), place(2, 0, -3));
draw(STAR.standing(1.0), place(0, 0, 0)); // a picture that stands in the world and faces the camera
if let Some(at) = on_screen(place(2, 1, -3)) {
    draw(STAR, at); // a mark over something in the world
}
```

## A model made by the game

```rust
let mut mesh = Mesh::new();
mesh.block(place(0, 0, 0), place(1, 1, 1), GREEN);
let block = mesh.build(); // once, not each time
draw(block.model(), place(0, 0, -5));
```

## A level from text

`assets/level.txt` is `LEVEL`. Each letter is a square.

```rust
let level = Grid::from_text(LEVEL);
for (x, y, square) in level.on_screen(point(0, 0), 32) {
    if *square == '#' {
        rectangle(x * 32, y * 32, 32, 32, BROWN);
    }
}
```

## Files on an SD card

Reading goes on beside the game, so the picture never waits. Ask each update whether it is there.

```rust,scene
#[derive(Default)]
struct Reader {
    file: Reading,
    words: String,
}

impl Scene for Reader {
    fn enter(&mut self) {
        self.file = read_file("notes/today.txt");
    }

    fn update(&mut self) {
        match self.file.take() {
            Some(Ok(bytes)) => self.words = String::from_utf8_lossy(&bytes).to_string(),
            Some(Err(NoFile::NoCard)) => self.words = "No SD card".to_string(),
            Some(Err(_)) => self.words = "It cannot be read".to_string(),
            None => {} // not yet
        }
    }

    fn draw(&self) {
        text!(40, 40, "{}", self.words);
    }
}
```

When the program was started from a disc, files that are not on the card come from the disc.

## Start another program

`start_program("programs/pinball/program.dol")` from `kit::programs` ends this program and starts one from the disc. That one comes back when it ends, or when the player holds START and Z. `last_program()` tells which one it was. The whole launcher is in `games/launcher`, and `./kit.sh samples` plays it.

## A page that a browser can open

```rust,scene
struct Server {
    site: kit::net::Site,
    visits: i32,
}

impl Scene for Server {
    fn update(&mut self) {
        if let Some(visit) = self.site.visit() {
            self.visits += 1;
            visit.answer("text/html", format!("<h1>Visit {}</h1>", self.visits).as_bytes());
        }
    }

    fn draw(&self) {
        match self.site.address() {
            Ok(address) => center!(240, "Open http://{address}"),
            Err(why) => center!(240, "{why}"),
        }
    }
}
```

## Use a package from crates.io

Add it to the game's `Cargo.toml`. It must work without the standard library, which its page calls `no_std`, and most have a feature to switch off:

```toml
fastrand = { version = "2", default-features = false }
```

## Find out what is slow

`./kit.sh perf NAME` counts what each picture costs. The usual reasons are too many large see-through pictures over each other (*overdraw*), and work in `draw` or `update` that could be done once. Counts are exact in Dolphin, but its times are not those of a console.
