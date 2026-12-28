# Commands

Every command works on one program in the `games` folder. Inside that program's folder you can leave the name out.

| Command | What it does |
|---|---|
| `porpoise new NAME` | makes a small game that works, with a test and a script |
| `porpoise dev NAME` | plays it in a window, and [changes it while it runs](live.md) |
| `porpoise test NAME` | runs its [tests](testing.md) on the Mac, in about a second. Without a name, all of them |
| `porpoise test NAME --dolphin` | also runs those that [play the real program](dolphin-tests.md) |
| `porpoise film NAME "best score"` | [films a test](dolphin-tests.md#films), with sound |
| `porpoise flow NAME` | plays its [scripts](scripts.md) in Dolphin and takes pictures |
| `porpoise approve NAME` | keeps the pictures of the last script as the right ones |
| `porpoise check NAME` | looks for [mistakes that Dolphin forgives](scripts.md#mistakes-that-dolphin-forgives) |
| `porpoise perf NAME` | counts [what each picture costs](scripts.md#what-a-picture-costs), against a budget |
| `porpoise build NAME` | makes the program, and says how large it is |
| `porpoise samples` | plays all programs from one disc, with a launcher |

## More to say

| | |
|---|---|
| `play --keyboard` | the keyboard is controller 1 |
| `test --only "a rock"` | only tests with these words in their name |
| `flow NAME title pause` | only these scripts |
| `flow --video` | also makes a film, with sound |
| `perf --flow play` | measures while a script plays |
| `perf --save` | keeps the numbers, and compares the next ones with them |
| `build --release` | smaller and faster, without the tools for development |
| `samples --only-disc` | makes the disc and does not play it |

## A new program

```bash
porpoise new moon-lander
```

```text
games/moon-lander
├── Cargo.toml       packages from crates.io go here
├── assets           pictures, sounds, models and text
├── flows/play.py    a script that plays it in Dolphin
├── gcdev.toml       the budget
└── src
    ├── lib.rs       the game
    └── tests.rs     its tests
```

Screens in files of their own go into a folder `views` beside `src`: see [views](views.md).

## For the console

```bash
porpoise release moon-lander
```

This makes `out/moon-lander/moon-lander-release.dol`, which Swiss or another loader can start. It also says how many blocks the program would take on a memory card.

No program made with Porpoise has run on a real console yet.

## What it needs

A Mac with Rust, Docker with the image `gcdev:1`, Dolphin, and the `gcdev` folder beside this one.
