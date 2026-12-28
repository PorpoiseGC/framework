# Commands

A command works on the project around the current folder: one program alone, or a folder with several. Inside a program's own folder you can leave the name out.

| Command | What it does |
|---|---|
| `porpoise doctor` | says whether everything is there, and what to do about what is not |
| `porpoise new NAME` | makes a small game that works, with a test and a script |
| `porpoise dev NAME` | plays it in a window, and [changes it while it runs](live.md) |
| `porpoise test NAME` | runs its [tests](testing.md) on the Mac, in about a second. Without a name, all of them |
| `porpoise test NAME --dolphin` | also runs those that [play the real program](dolphin-tests.md) |
| `porpoise film NAME "best score"` | [films a test](dolphin-tests.md#films), with sound |
| `porpoise flow NAME` | plays its [scripts](scripts.md) in Dolphin and takes pictures |
| `porpoise approve NAME` | keeps the pictures of the last script as the right ones |
| `porpoise check NAME` | looks for [mistakes that Dolphin forgives](scripts.md#mistakes-that-dolphin-forgives) |
| `porpoise perf NAME` | counts [what each picture costs](scripts.md#what-a-picture-costs), against a budget |
| `porpoise build NAME` | makes the program with the tools for development in it, and says how large it is |
| `porpoise release NAME` | makes it for the console: small and fast |
| `porpoise play NAME` | plays that release in a window |
| `porpoise run art.py` | runs a Python script of a program, such as the one that draws its pictures |
| `porpoise samples` | plays all [sample programs](samples.md) from one disc, with a launcher. It works in the folder of the samples |

## More to say

| | |
|---|---|
| `dev --keyboard`, `play --keyboard` | the keyboard is controller 1 |
| `test --only "a rock"` | only tests with these words in their name |
| `flow NAME title pause` | only these scripts |
| `new NAME --path` | the game uses the copy of Porpoise on your disk |
| `film --clean`, `--before COMMIT`, `--to FOLDER` | [without words, beside older code](dolphin-tests.md#films), and where it goes |
| `flow --video` | also makes a film, with sound |
| `perf --flow play` | measures while a script plays. `--frames 600` says for how many pictures |
| `perf --budget NAME` | another budget from `gcdev.toml` |
| `perf --save` | keeps the numbers, and compares the next ones with them |
| `samples --only-disc` | makes the disc and does not play it |

## A new program

```bash
porpoise new moon-lander
```

```text
moon-lander
├── Cargo.toml       packages from crates.io go here, and it says where Porpoise is
├── assets           pictures, sounds, models and text
├── flows/play.py    a script that plays it in Dolphin
├── gcdev.toml       the budget
└── src
    ├── lib.rs       the game
    └── tests.rs     its tests
```

This is a project of its own, and it can lie anywhere. In a folder with several programs, whose `Cargo.toml` names Porpoise under `[workspace.dependencies]`, `new` adds one more beside the others.

Its `Cargo.toml` names the version of Porpoise that you have, so the game builds on every computer:

```toml
[dependencies]
porpoise = "0.1.0"

[build-dependencies]
porpoise-build = "0.1.0"
```

When your copy of Porpoise is newer than the last version on [crates.io](https://crates.io/crates/porpoise), the game names its exact commit on GitHub instead: `{ git = "https://github.com/PorpoiseGC/framework", rev = "…" }`.

If you change Porpoise itself, `porpoise new NAME --path` names the copy on your disk, and only you can build that game.

Screens in files of their own go into a folder `views` beside `src`: see [views](views.md).

## A newer Porpoise

The command and the package belong together, so update both. In the folder where you cloned Porpoise, get the newer command:

```bash
git pull
```

Then change the two lines in your game's `Cargo.toml`. `porpoise new trial` in another folder shows what they should say now. Until you change them, your game keeps the Porpoise that it has.

## For the console

```bash
porpoise release
```

This makes `out/moon-lander-release.dol` in the program's folder, which Swiss or another loader can start. It also says how many blocks the program would take on a memory card.

No program made with Porpoise has run on a real console yet.

## What it needs

The [README](../README.md#start) has the list, and `porpoise doctor` says what is missing. gcdev is looked for beside Porpoise, then through the command `gcdev`. If it lies elsewhere, set `GCDEV` to its folder.
