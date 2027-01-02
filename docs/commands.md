# Commands

Look up what each `porpoise` command does, and how to change a game while it runs.

Run a command in the folder of your game. In a folder with several games, add the name of one: `porpoise dev star-catcher`. When you name a script or a test, always write the game's name before it.

## Make and play a game

| Command | What it does |
|---|---|
| `porpoise doctor` | Checks what is installed, and says how to install what is missing |
| `porpoise new moon-lander` | Makes a new game in the folder `moon-lander`, with two tests and a script |
| `porpoise docs` | Prints the folder with these docs, for the version that you have |
| `porpoise dev` | Plays the game in a window, and [updates it when you save](#change-the-game-while-it-runs) |
| `porpoise dev --keyboard` | Makes the keyboard [player 1](controllers.md#play-with-the-keyboard). Works with `play` too |
| `porpoise dev --fast` | Makes Dolphin faster and less exact, for a slow computer. `porpoise play --fast` does the same |
| `porpoise samples` | Plays all [sample programs](samples.md), in the folder of the samples. Add `--only-disc` to make the disc image and not play it |

## Test a game

`test` runs on your computer. The other commands play the game in [Dolphin](glossary.md#dolphin) without a window, and need [gcdev's own Dolphin](testing.md#test-the-real-program-in-dolphin).

| Command | What it does |
|---|---|
| `porpoise test` | Runs the [tests](testing.md). Add `--only "a rock"` for the tests with this text in their sentence. If there is none, the command fails |
| `porpoise test --dolphin` | Also runs the tests that [play the real program](testing.md#test-the-real-program-in-dolphin) |
| `porpoise flow` | Plays the [scripts](scripts.md) and saves screenshots. Add `--video` for a film |
| `porpoise flow moon-lander title pause` | Plays only the scripts `title.py` and `pause.py` |
| `porpoise approve` | Accepts the last screenshots as [reference images](glossary.md#reference-image). Those of tests go into the folder `looks`, and those of scripts into `flows/approved` |
| `porpoise check` | Finds [mistakes that Dolphin hides](scripts.md#mistakes-that-dolphin-forgives) |
| `porpoise perf` | Measures [what a frame costs](scripts.md#measure-the-cost-of-a-frame) against your budget |
| `porpoise film moon-lander "a star"` | [Films a test](contributing/testing.md#film-a-test) |

<a id="for-the-console"></a>

## Build a game

`release` and `build` print the size of the file, also in memory card [blocks](glossary.md#block):

| Command | What it does |
|---|---|
| `porpoise release` | Makes the small, fast build for players: a disc image `out/moon-lander.iso` with all files, and the program alone. See [On the console](console.md) |
| `porpoise play` | Makes the release build and plays it in a window |
| `porpoise build` | Makes the debug build that `dev` plays: `out/moon-lander.dol` |
| `porpoise run art.py` | Does not build. Runs a Python script of your game. The script can import the modules in Porpoise's folder `tool` |

## Change the game while it runs

Start `porpoise dev`, change a file in `src`, `views` or `assets`, and save. About a second later, the running game has the change:

```text
Saved.
  running, 0.7 s after you saved
```

The open scenes keep their values, such as the position of the ship and the score. They start again from their defaults when you change a `struct`, an `enum`, a `type` or a `const`, because the old values may not fit.

**If the code does not compile,** the game goes on with the old code. The terminal shows the whole message, and the game shows the file and the line.

**If the game crashes,** it stops and shows the reason, the file and the line:

```text
              The game crashed

   index out of bounds: the len is 3 but the index is 3
                lib.rs line 57

Fix the code and save, or press START to restart
```

Fix the code and save. The game goes on with the values that it had.

To print a value in the terminal while you play, use `log!`:

```rust
log!("the ship is at {} {}", ship.x, ship.y);
```

Reference: [`log!`](api/scenes.md#log)

To play without your old saves, see [Start again while you develop](saving.md#start-again-while-you-develop).

## Files of a new game

`porpoise new moon-lander` makes these files:

```text
moon-lander/
├── Cargo.toml     # The packages, and the version of Porpoise
├── build.rs       # Turns the files in assets into code
├── gcdev.toml     # The budget for porpoise perf
├── AGENTS.md      # How to work on the game, for you and for AI tools
├── CLAUDE.md      # Sends Claude Code to AGENTS.md
├── assets/        # Images, sounds, models and text
├── flows/play.py  # A script that plays the game in Dolphin
└── src/
    ├── lib.rs     # The game
    └── tests.rs   # Its tests
```

You can move the folder anywhere. [Views](views.md) in files of their own go into a folder `views`, beside `src`.

## A newer Porpoise

Update the command and your game together, because they must fit.

1. In the folder `framework`, get the newer command: `git pull`.
2. In a folder that belongs to no game, run `porpoise new trial`.
3. Copy the lines with `porpoise` and `porpoise-build` from `trial/Cargo.toml` into the `Cargo.toml` of your game. They name a version on [crates.io](https://crates.io/crates/porpoise) or a commit on GitHub.
4. If your game was made with 0.1.0, [change the old names](upgrading.md).

If you change Porpoise itself, make the trial game with `porpoise new trial --path`. Its `Cargo.toml` names the copy on your disk, so the game builds only on your computer.
