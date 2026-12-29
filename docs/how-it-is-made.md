# How Porpoise is made

A game only sees the package `porpoise`. Everything below is for people who change Porpoise itself.

## The parts

| Folder | What is in it |
|---|---|
| `crates/porpoise/src/graphics` | pictures, words, shapes, models, the camera. All drawing goes through `queue.rs`, which joins neighbours that share a texture |
| `crates/porpoise/src/scene` | scenes and the loop that runs them, and taking over new code while the game runs |
| `crates/porpoise/src/view` | screens from tags: what the classes mean, where everything goes, the focus, drawing |
| `crates/porpoise/src/storage` | saves, SD card files, whole memory cards |
| `crates/porpoise/src/sound` | voices, music, streams |
| `crates/porpoise/src/math` | points, places, numbers, matrices |
| `crates/porpoise/src/testing` | what tests use: `press`, `see`, `expect`. `on_the_mac.rs` has a pretend console, and in `in_dolphin.rs` the program plays itself |
| `crates/porpoise/src/sys` | the border with C. `console/` calls the engine; `pretend/` is a console on the Mac, for tests. Both have the same functions |
| `crates/porpoise/engine` | the C code. Everything that needs a libogc2 header is here, and `engine.h` is all that Rust knows of it |
| `crates/porpoise/engine/loader` | a program of its own, about 2 KB, that stays in memory, starts other programs from the disc, and draws while they load |
| `crates/porpoise-build` | turns the `assets` folder into data the chips read directly, while the game is built |
| `crates/porpoise-macros` | `it!`, and `view!` and `view_file!`, which turn tags into Rust code. `view/tags.rs` and `view/blade.rs` each read one way to write a view, and `view/code.rs` and `view/element.rs` write the code for both |
| `porpoise`, `tool` | the command, and what it does |
| `checks` | programs that only test Porpoise |
| `template` | what `porpoise new` copies |

`crates/porpoise/engine/gcdev.c`, `gcdev.h` and `gcdev.mk` come from [gcdev](https://github.com/PorpoiseGC/gcdev), and `gcdev.c` has additions for new code in a running game. Do not tidy them here: put what is new in gcdev into them.

## The packages

Three of these are [on crates.io](https://crates.io/crates/porpoise): `porpoise` with the engine in it, `porpoise-build` and `porpoise-macros`. A game names the first two, and the third comes along. The command, the docs and `checks` are only in this repository, and the samples are in [their own](https://github.com/PorpoiseGC/porpoise-samples).

## Rules

**The game's code comes first.** Write the line you wish you could write in a game, and then make it work. If a game needs a comment to explain a function, the function has the wrong name.

**Simple as possible, no simpler.** Add something when a real program needed it, not before. Two programs that write the same helper are a reason to add it.

**Plain words.** `Reading`, not `AsyncFileHandle`. Say what it is for the person who makes a game.

**A file is one subject**, and starts with a line that says which. When it grows past about 300 lines it is usually two. A function does one thing and fits on a screen.

**Name the numbers.** No bare `16` or `kind == 2`. Rust and C name shared numbers in the same order; `engine.h` and `sys/mod.rs` must agree.

**Comments say why.** What a line does should be clear from the line. One paragraph is one line; never wrap prose by hand.

**Never hand a struct from C to Rust as a result.** The two compilers disagree about how that works on this chip. Use a pointer to fill in.

**Nothing slow in a picture.** Cards and networks work on their own threads, in `jobs.c`. A scene asks and looks later.

**One owner for the graphics chip.** Only `gfx.c` sets it up. It remembers what it told the chip, and code that draws around it must call `gfx_forget`.

**What a game does not use costs nothing.** A caller names the worker function it needs, so the linker can leave out the rest.

**Errors talk to a person.** Say what is wrong, where, and what to do: "hero.png is 1300×200. The graphics chip takes at most 1024×1024".

## Before a commit

```bash
cargo fmt --all && cargo clippy --lib --workspace -- -D warnings
```

```bash
porpoise test
```

```bash
python3 tool/check_docs.py && python3 tool/api_docs.py --check
```

If the second one says that `docs/api` is out of date, run it without `--check`. After a change in `mixer.c`, also run `python3 tool/check_mixer.py`.

After a change in `porpoise-macros` or `tool/messages.py`:

```bash
python3 tool/check_views.py
```

After a change in `engine`, `sys` or `storage`, also run the parts that need Dolphin: `python3 tool/check_card.py`, `python3 tool/check_console.py` and `python3 tool/check_live.py`.

Then try the samples with your change. In the folder of [porpoise-samples](https://github.com/PorpoiseGC/porpoise-samples), let the two lines in `Cargo.toml` name your copy, `porpoise = { path = "…/framework/crates/porpoise" }` and the same for `porpoise-build`. Do not commit that. There, run `python3 …/framework/tool/check_samples.py`, `python3 …/framework/tool/check_visitors.py`, and for each game `porpoise flow` and `porpoise check`. The last one finds what Dolphin otherwise forgives. Look at the pictures. A passing script does not see a wrong colour.

C is formatted with `clang-format -i` and the `.clang-format` here, except for the gcdev files.

## A new version

1. Raise `version` in the main `Cargo.toml`, there and in the three lines under `[workspace.dependencies]`. Run all checks, commit and push.
2. `cargo publish --workspace --dry-run`, and then the same without `--dry-run`.
3. Mark that commit and push the mark: `git tag v0.1.0`, `git push origin v0.1.0`. `porpoise new` looks for it, and names the version on crates.io only when the packages are still as they were at that mark.
4. Let porpoise-samples name the new version, and run its checks.
