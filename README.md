<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/porpoise-dark.svg">
  <img src="docs/pictures/porpoise-light.svg" height="72" alt="Porpoise">
</picture>

# Make your own GameCube game

Porpoise makes GameCube games and programs in Rust. It aims to be friendly on the first day, and to stay out of the way after that.

![Star Catcher: a blue ship among falling stars and rocks](docs/pictures/star-catcher.png)

This is a whole program. The ship follows the stick:

```rust
use porpoise::prelude::*;

assets!();
scenes!(Play);

#[derive(Default)]
struct Play {
    ship: Vec2,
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

`SHIP` is the picture `assets/ship.png`. [Your first game](docs/first-game.md) goes on from here to the game in the picture.

**An early preview.** Everything here was tried in Dolphin, the emulator, and nothing on a real console yet. Names may still change. The code, the docs and the art were made with AI, and a person directed the work and played the results.

## Start

You need a Mac, and these on it:

| | |
|---|---|
| [Rust](https://rustup.rs) 1.100 | with its own source: `rustup component add rust-src`. Rust from Homebrew has it already |
| [Docker](https://www.docker.com/products/docker-desktop/) | it must be running. The C compiler for the GameCube lives in it, and the first build gets that |
| [Dolphin](https://dolphin-emu.org) | in Applications, to play in a window |
| Python 3.12 or later, ImageMagick, ffmpeg | `brew install python imagemagick ffmpeg` |
| [gcdev](https://github.com/PorpoiseGC/gcdev) | plays your game from a script. Get it into the same folder as Porpoise, and run its `gcdev setup-dolphin` as its page says |

1. Get Porpoise:

   ```bash
   git clone https://github.com/PorpoiseGC/framework
   ```
2. Make its command work everywhere:

   ```bash
   ln -s "$PWD/framework/porpoise" /opt/homebrew/bin/porpoise
   ```
3. Ask whether anything is missing. It says what to do about it:

   ```bash
   porpoise doctor
   ```
4. Make a game, anywhere you like:

   ```bash
   porpoise new moon-lander
   ```
   ```bash
   cd moon-lander
   ```
   ```bash
   porpoise dev
   ```

A window opens with the game in it. Change `src/lib.rs`, save, and about a second later the running game has the change.

What you cloned is the command and the docs. The library that your game uses is a package, [`porpoise`](https://crates.io/crates/porpoise), and Cargo gets it for each game. [Commands](docs/commands.md#a-newer-porpoise) says how to update both.

| Command | What it does |
|---|---|
| `porpoise doctor` | says what is missing on your computer |
| `porpoise new NAME` | makes a small game that works |
| `porpoise dev` | plays it in a window, and changes it while it runs |
| `porpoise test` | runs its tests on the Mac, in about a second |
| `porpoise flow` | plays a script in Dolphin and takes pictures |
| `porpoise check` | looks for mistakes that Dolphin forgives and a console does not |
| `porpoise release` | makes the program for the console |

[All commands](docs/commands.md) are on a page of their own.

## Read on

The same pages are [on gamecube.guide](https://gamecube.guide/porpoise/docs/), with a search.

- [What is in the box](docs/features.md): everything Porpoise does, on one page.
- [Your first game](docs/first-game.md): from an empty scene to a game with a score, sound and a save.
- [Sample programs](docs/samples.md): games and tools to play, read and change. They live in [porpoise-samples](https://github.com/PorpoiseGC/porpoise-samples).
- [How do I…?](docs/how-do-i.md): short answers with code.
- [Views](docs/views.md): screens from tags and classes, as in Blade and Tailwind, in the Rust file or in a file of their own.
- [Menus](docs/menus.md) and [tests](docs/testing.md) are good places to see what it feels like.
- [API reference](docs/api/README.md): every function, made from the code.
- [Upgrade a game from 0.1.0](docs/upgrading.md): every name that changed.
- [How it is made](docs/how-it-is-made.md): the parts, and the rules for changing them.
- [What we learned](docs/lessons.md): ideas that turned out wrong, so that nobody has to find out twice.

## Help, and the licence

[Helping with Porpoise](CONTRIBUTING.md) says how. It is under the [MIT licence](LICENSE), and your game is yours. A finished program also contains work by others: [the notices](NOTICES.md) say what to put beside it.

Porpoise is a project by fans. It has nothing to do with Nintendo, and nothing here comes from Nintendo.
