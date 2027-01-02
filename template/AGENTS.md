# TITLE

A GameCube game in Rust, made with [Porpoise](https://gamecube.guide/porpoise/). The game is in `src/lib.rs`, and its tests are in `src/tests.rs`.

## Read the docs first

Porpoise is newer than most of what you know, so do not guess its names. `porpoise docs` prints the folder of the docs for the installed version. The same pages are [on the web](https://gamecube.guide/porpoise/docs/).

| To | Read |
|---|---|
| learn how a game is made, step by step | `first-game.md` |
| look up a function | `api/README.md` |
| write a test | `testing.md` |
| play the game with a script, and take screenshots | `scripts.md` |
| draw, move, save, play sound, make menus | `drawing.md`, `movement.md`, `saving.md`, `sound.md`, `menus.md` |
| see finished games | `samples.md` |
| understand an error | `troubleshooting.md` |

## Commands

| Command | What it does |
|---|---|
| `porpoise dev` | plays the game in a window. Each saved change appears in about a second |
| `porpoise test` | runs the tests in a few seconds, without an emulator |
| `porpoise flow` | plays `flows/play.py` in Dolphin. The screenshots are in `.gcdev/runs` |
| `porpoise perf` | measures a frame against the budget in `gcdev.toml` |
| `porpoise release` | makes the disc image and the `.dol` file for a GameCube |
| `porpoise doctor` | says what is missing on this computer |

## Work in small steps

1. Write a test in `src/tests.rs` that says what the player does and what happens. Run `porpoise test`, and see it fail.
2. Change the game until the test passes. Do not change a test only to make it pass.
3. For anything that the player sees, run `porpoise flow` and look at the screenshots. A test does not notice an ugly screen.

A game is finished when its tests pass, a script plays it in Dolphin, you looked at the screenshots, and `porpoise perf` is within the budget.

Put images, sounds and models in `assets`. `assets!()` names each file: `ship.png` is `SHIP`. Use only art and sound that you made, or whose license allows it. Take nothing from Nintendo's games or tools.
