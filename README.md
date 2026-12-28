# The kit

Makes GameCube games and programs in Rust. It aims to be friendly on the first day and to stay out of the way after that.

```rust
use kit::prelude::*;

assets!();
scenes!(Play);

#[derive(Default)]
struct Play {
    ship: Point,
}

impl Scene for Play {
    fn update(&mut self) {
        self.ship += stick() * 5;
        self.ship.keep_on_screen();
    }

    fn draw(&self) {
        draw(SHIP, self.ship);
        text!(40, 30, "Hello, GameCube");
    }
}
```

## Start

```bash
./kit.sh new moon-lander
```

```bash
./kit.sh play moon-lander
```

A window opens with the game in it. Change `games/moon-lander/src/lib.rs`, save, and about a second later the running game has the change.

| Command | What it does |
|---|---|
| `./kit.sh new NAME` | makes a small game that works |
| `./kit.sh play NAME` | plays it in a window, and changes it while it runs |
| `./kit.sh samples` | plays all programs from one disc, with a launcher |
| `./kit.sh test NAME` | runs its tests on the Mac, in about a second |
| `./kit.sh flow NAME` | plays a script in Dolphin and takes pictures |
| `./kit.sh approve NAME` | keeps the pictures of the last script as the right ones |
| `./kit.sh check NAME` | looks for mistakes that Dolphin forgives and a console does not |
| `./kit.sh perf NAME` | counts what each picture costs, against a budget |
| `./kit.sh build NAME --release` | makes the program for the console |

It needs Rust, Docker with the image `gcdev:1`, and the `gcdev` folder beside this one.

## Read on

- [What is in the box](docs/features.md): everything the kit does, on one page.
- [Your first game](docs/first-game.md): from an empty scene to a game with a score, sound and a save.
- [Sample programs](docs/samples.md): games and tools to play, read and change.
- [How do I…?](docs/how-do-i.md): short answers with code.
- [Views](docs/views.md): screens from tags and classes, as in Blade and Tailwind, in the Rust file or in a file of their own.
- [Menus](docs/menus.md) and [tests](docs/testing.md) are good places to see what it feels like.
- [API reference](docs/api/README.md): every function, made from the code.
- [How it is made](docs/how-it-is-made.md): the parts, and the rules for changing them.
- [What we learned](docs/lessons.md): ideas that turned out wrong, so that nobody has to find out twice.
