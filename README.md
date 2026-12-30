<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/porpoise-dark.svg">
  <img src="docs/pictures/porpoise-light.svg" height="72" alt="Porpoise">
</picture>

# Make your own GameCube game

Porpoise is a framework for making GameCube games and tools in Rust. It is for people who can program a little. You need no experience with consoles, and no GameCube: your game runs in [Dolphin](docs/glossary.md#dolphin), an emulator for your computer. Porpoise makes no programs for the Wii.

![Star Catcher: a blue ship among falling stars and rocks](docs/pictures/star-catcher.png)

The code of a whole game is short. The player moves the ship from `assets/ship.png` with the stick:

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

**An early preview.** Games made with Porpoise run in Dolphin, and one has run on a real GameCube. This version of Porpoise has not been tried on one, and names can still change. If you try a console, [report what happened](https://github.com/PorpoiseGC/framework/issues). The code, the docs and the art were made with AI. A person directed the work and played the results.

## Start

You need a Mac with [Homebrew](https://brew.sh). Porpoise does not work on Windows or Linux: its commands look for Dolphin where a Mac keeps it.

1. Install [Docker Desktop](https://www.docker.com/products/docker-desktop/) and [Dolphin](https://dolphin-emu.org). Put both in Applications, and start Docker Desktop. Porpoise runs the C compiler for the GameCube in Docker.
2. Install [Rust](https://rustup.rs), and then version 1.100 with its source code:

   ```bash
   rustup toolchain install 1.100 --component rust-src
   rustup default 1.100
   ```
3. Install the other tools:

   ```bash
   brew install python imagemagick ffmpeg
   ```
4. Get Porpoise and [gcdev](docs/glossary.md#gcdev), the tool that it uses to build and play games. Keep the two folders beside each other:

   ```bash
   git clone https://github.com/PorpoiseGC/framework
   git clone https://github.com/PorpoiseGC/gcdev
   ```
5. In the same folder, make the command `porpoise` work everywhere:

   ```bash
   ln -s "$PWD/framework/porpoise" "$(brew --prefix)/bin/porpoise"
   ```
6. Check the installation. Each line should start with ✓. The C compiler shows – until your first build downloads it. A line with ✗ says what to do:

   ```bash
   porpoise doctor
   ```
7. Make a game and play it:

   ```bash
   porpoise new moon-lander
   cd moon-lander
   porpoise dev
   ```

The first start takes some minutes. Then a window opens with a ship and a star. Move the ship with the arrow keys. Change `src/lib.rs` and save, and the running game changes about a second later.

Next, [make your first game](docs/first-game.md). If a step fails, see [Fix problems](docs/troubleshooting.md).

## Read on

These pages are also [on gamecube.guide](https://gamecube.guide/porpoise/docs/), with a search.

| To do | Pages |
|---|---|
| Start | [First game](docs/first-game.md), [commands](docs/commands.md), [sample programs](docs/samples.md), [Rust on the GameCube](docs/rust.md) |
| Make screens | [Scenes](docs/scenes.md), [drawing](docs/drawing.md), [text](docs/text.md), [menus](docs/menus.md), [views](docs/views.md) with tags and classes as in HTML and Tailwind |
| Play and remember | [Controllers](docs/controllers.md), [sound](docs/sound.md), [saving](docs/saving.md) |
| Build a world | [Movement and math](docs/movement.md), [tile maps](docs/tile-maps.md), [3D](docs/3d.md), [assets](docs/assets.md), [assets made by code](docs/making-assets.md) |
| Connect | [SD cards, memory cards and the network](docs/files-and-network.md) |
| Finish | [Tests](docs/testing.md), [scripts and performance](docs/scripts.md), [on the console](docs/console.md) |
| Look up | [API reference](docs/api/README.md), [glossary](docs/glossary.md), [problems](docs/troubleshooting.md), [new names since 0.1.0](docs/upgrading.md) |

To change Porpoise itself, read [Helping with Porpoise](CONTRIBUTING.md) and [how it is made](docs/how-it-is-made.md).

## License

Porpoise is under the [MIT license](LICENSE), and your game is yours. A finished game also contains work by others: put [the notices](NOTICES.md) beside it when you share it.

Porpoise is a project by fans. It is not connected to Nintendo, and contains nothing from Nintendo.
