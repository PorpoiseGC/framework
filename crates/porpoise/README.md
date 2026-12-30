# Porpoise

**Make your own GameCube game**, in Rust. Friendly on the first day, and out of the way after that.

```rust,ignore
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
        draw(SHIP, self.ship); // assets/ship.png
        text!(40, 30, "Hello, GameCube");
    }
}
```

![Star Catcher: a blue ship among falling stars and rocks](https://raw.githubusercontent.com/PorpoiseGC/framework/main/docs/pictures/star-catcher.png)

## Start with the command, not with `cargo add`

This package is the library. To build a game for the console and to play it, you also need the `porpoise` command, which is [on GitHub](https://github.com/PorpoiseGC/framework#start) with everything else to install. It works on a Mac. Then:

```bash
porpoise new moon-lander
```

The new game already names this package, and its picture changes while you edit the code.

## Read on

- [Your first game](https://gamecube.guide/porpoise/docs/first-game/)
- [What is in the box](https://gamecube.guide/porpoise/docs/features/)
- [All docs](https://gamecube.guide/porpoise/docs/)
- [Sample programs](https://github.com/PorpoiseGC/porpoise-samples)

**An early preview.** Games made with Porpoise run in Dolphin, the emulator, and one has run on a real GameCube. This version has not been tried on one, and names may still change. The code, the docs and the art were made with AI, and a person directed the work and played the results.

MIT. The letters are Roboto, under the SIL Open Font License. A finished program contains work by others too: [the notices](https://github.com/PorpoiseGC/framework/blob/main/NOTICES.md) say what to put beside it. Porpoise is a project by fans and has nothing to do with Nintendo.
