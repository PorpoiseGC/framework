# How the code is organized

Find the place for a change to Porpoise, and the rules that the code there depends on. To make a game, you do not need this page.

## What happens in a build

`porpoise build` runs these steps:

1. `porpoise-build` turns the folder `assets` into data that the graphics and sound chips read directly.
2. Cargo compiles the game and the package `porpoise` on the Mac, to one library for the console's processor.
3. A script in a Docker container compiles the C engine with [libogc2](../glossary.md#libogc2), and links both to a [`.dol`](../glossary.md#dol) file.

The console has no operating system, so step 2 adds `no_std`. Tests on the Mac are compiled without it and can use the whole standard library.

## Where things are

The repository has these folders. The list below the tree names files that are hard to find.

```text
framework/
├── porpoise                  # The command
├── tool/                     # The scripts behind the command
│   └── container/            # Compiles the C engine, in Docker
├── crates/
│   ├── porpoise/             # The package that a game uses
│   │   ├── src/              # The Rust code
│   │   │   ├── graphics/     # Images, text, shapes, models
│   │   │   ├── math/         # Vectors, matrices, numbers
│   │   │   ├── net/          # The web server, and fetching a page
│   │   │   ├── scene/        # Scenes, and the main loop in run.rs
│   │   │   ├── sound/        # Sounds, music and streams
│   │   │   ├── storage/      # Saves, SD cards, memory cards
│   │   │   ├── sys/          # The border with C
│   │   │   │   ├── console/  # Calls the engine
│   │   │   │   └── pretend/  # A simulated console for tests
│   │   │   ├── testing/      # press, see, expect and more
│   │   │   └── view/         # Views: layout, focus, drawing
│   │   ├── engine/           # The C code
│   │   │   ├── engine.h      # Everything that Rust can call
│   │   │   └── loader/       # Starts other programs
│   │   └── fonts/            # The built-in font
│   ├── porpoise-build/       # Converts the assets of a game
│   └── porpoise-macros/      # it!, view! and view_file!
├── checks/                   # Programs that test the engine
├── template/                 # The game that porpoise new copies
└── docs/                     # These pages
    ├── api/                  # Made from the code comments
    └── contributing/         # Pages for contributors
```

- `sys/console` and `sys/pretend` have the same functions.
- `scene/reload.rs` puts new code into a running game.
- `engine/fast.c` has loops with the processor's own instructions. Their last digits differ from those on the Mac, so only drawing may use them.
- `engine/reset.c` watches the Reset button, and ends the program.
- `graphics/gx` is `porpoise::gx`. `sys/gx.rs` declares the functions of libogc2 that it calls, and does nothing in a test on the Mac.
- `performance.rs` counts frames and zones. `engine/video.c` measures the times.
- `graphics/queue.rs` joins flat drawings that follow each other and share a texture.
- In `porpoise-macros`, `tags.rs` and `blade.rs` each read one way to write a view. `code.rs` and `element.rs` write the Rust code for both.
- `engine/chip/mixer.dsp.s` is the program that mixes all sounds on the sound chip, and `chip.c` tells it which sounds to mix. [The program on the sound chip](sound-chip.md) explains how to change it.
- `engine/loader` is a program of about 2 KB. It stays in memory, and draws while the next program loads.

`porpoise`, `porpoise-build` and `porpoise-macros` are packages on crates.io. A game names the first two. The command, the docs and `checks` are only in this repository. The samples are in [porpoise-samples](https://github.com/PorpoiseGC/porpoise-samples).

`gcdev.c`, `gcdev.h` and `gcdev.mk` in `engine` are copies from [gcdev](https://github.com/PorpoiseGC/gcdev). `gcdev.c` also has additions for new code in a running game. Do not reformat or tidy these files, because the next update from gcdev is merged into them.

## Rules for the public API

- **Start with the game's code.** Write the line that a game should contain, and then make it work.
- **Add only what a real program needs.** Two programs with the same helper are a good reason.
- **Use the name that people search for,** such as `sqrt` or `raycast`. [Write docs, comments and messages](../writing.md) has the rules for wording.
- **Chain optional settings.** If a type has settings with defaults, give it a method for each setting that returns the changed value: `Tone::new().pitch(1.5).echo(0.4)`, or `SHIP.scale(2.0).tint(RED)`. Mark the type `#[non_exhaustive]`, so that a new setting breaks no game. Use a struct with public fields for plain data, such as `Vec3`, and for results, such as `ChipLoad`. The module `gx` keeps the shape of the graphics chip's own settings.
- **Make a feature free for games that do not use it.** For example, `net.c` gives `job_start` the function to run. The linker then leaves the network out of a game that never uses it.
- **Write errors that help.** Say what is wrong, where, and what to do: "hero.png is 1300×200. The graphics chip takes at most 1024×1024".

## Rules for the code

- **One file has one subject,** and its first line says which. Consider splitting a file of more than 300 lines.
- **Give numbers a name.** Put the unit in the name or in a comment beside it.
- **Take only your own work, or work whose license allows it.** Use nothing from Nintendo's tools, manuals or games.

## Rules between Rust and C

- **Never return a struct by value from C to Rust.** The two compilers do that differently on this chip, and the values come out wrong. Let C fill in what a pointer points at.
- **Keep shared numbers in the same order.** `engine.h` and the enums in `sys/mod.rs` have the same names, and no compiler compares them. A difference could delete a file in place of copying it.
- **Change `sys/console` and `sys/pretend` together.** Otherwise tests on the Mac check something that the console does not do.

## Rules for the console

- **Never wait in a frame.** Memory cards, SD cards, discs and networks can take seconds. Start a job in `jobs.c`, and ask for the result in a later update.
- **Count time in updates, not in frames.** A slow game runs several updates for one [frame](../glossary.md#frame).
- **Only `gfx.c` changes the graphics chip's settings.** It remembers them, and sends only differences. `gx::draw` calls `eng_gx_end`, which sets back everything that a game may have changed. If you add a function to `Gx` that changes another setting, set it back there too.
- **Write the [cache](../glossary.md#cache) to memory before a chip reads new data.** Call `eng_flush` for the graphics chip.
- **Let `reset.c` end the program.** It waits for everything that is being written. A job that writes must say so in `job_start`.
- **Do little in an interrupt.** It cannot wait for a network, a card or a lock. In development, gcdev wraps some functions of libogc2 and sends their results to the Mac.
- **Turn off what you turn on.** An interrupt that arrives after the next program has started can hang that program.

## Keep programs small

A small memory card has 59 [blocks](../glossary.md#block) of 8 KB, and a player may want to store the program there. `porpoise release` prints the size. Two choices in the code are only about size:

- Fonts of 40 pixels or more have no accented characters. With them, each program was 17 blocks larger.
- The `printf` of C cannot write decimal numbers in a release, which saves 21 KB. Rust formats its own.
