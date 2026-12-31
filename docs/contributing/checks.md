# Check a change

Run the checks that find a mistake in your change before you commit it. They run on your Mac. Nothing runs them on GitHub.

There are two suites. `check_all.py` is fast: run it while you work and before each commit. `check_release.py` also plays every sample in [Dolphin](../glossary.md#dolphin), and takes an hour or more: run it before a release.

## Run the fast checks

One command runs all checks that do not need Dolphin, at the same time:

```bash
python3 tool/check_all.py
```

It prints PASS or FAIL for each check, and the whole output of a check that fails. Then it names the checks in Dolphin that your changed files need. The first run is slower, because it compiles everything. The compiled files take about 1 GB in `target`. When the files of one check pass 1 GB, they are deleted, and the next run compiles them again.

Two of the checks use the samples. Get [porpoise-samples](https://github.com/PorpoiseGC/porpoise-samples) first, in a folder beside your copy of Porpoise. If the samples are somewhere else, add `--samples FOLDER`. The checks use a copy of the samples that names your Porpoise, so you do not have to change their `Cargo.toml`.

To run only one check, use its own command:

| Command | What it finds |
|---|---|
| `cargo fmt --all --check` | Rust code that is not formatted. Without `--check`, it formats |
| `cargo clippy --all-targets --workspace -- -D warnings` | common mistakes in Rust |
| `cargo test --lib --workspace` | a broken behavior, see [Write a test](testing.md) |
| `python3 tool/check_sample_tests.py` | a sample whose tests fail with your copy of Porpoise |
| `python3 tool/check_tests.py` | a test that breaks [the rules](testing.md#rules-that-a-script-checks). Add `--samples FOLDER` to check the samples too |
| `python3 tool/check_docs.py` | an example in the docs that does not compile, a first game that does not work, and missing links below an example |
| `python3 tool/api_docs.py --check` | an [API reference](../api/README.md) that is older than the comments. Without `--check`, it writes the pages |
| `python3 tool/check_mixer.py` | wrong sound from `mixer.c` and `stream.c`, when the processor mixes |
| `python3 tool/check_views.py` | a mistake in a view that gets the wrong line or message |
| `python3 tool/check_test_command.py` | `porpoise test --only` that runs the wrong tests, or passes when it finds none |
| `python3 tool/check_prose.py` | wording in the docs that breaks [the rules](../writing.md) |
| `python3 tool/check_comments.py` | comments in Rust and C that break the rules |
| `python3 tool/check_links.py` | a link to a page or heading that does not exist |

## Run the checks in Dolphin

The checks in Dolphin need [gcdev](https://github.com/PorpoiseGC/gcdev) and Docker. They open no window:

| After a change in | Run | What it finds |
|---|---|---|
| `save.c`, `card_slot.c`, `cards.c` or `src/storage` | `python3 tool/check_card.py` | lost or damaged saves, a save of an older version that does not load, and a save that is replaced without asking |
| `engine`, `sys`, `input.rs` or the main loop | `python3 tool/check_console.py` | wrong timing in a slow game, a lost button press, a hole in a large model, a wrong drawing with `gx`, wrong sound from both mixers, and problems with Reset, the disc lid or `quit()` |
| `reload.rs`, `development.c`, `tool/live.py` or `template` | `python3 tool/check_live.py` | live changes that lose values or crash the game |

`check_console.py` runs one check when you name it, such as `python3 tool/check_console.py rumble`. It starts 6 Dolphins at once. On a busy Mac, use fewer with `--jobs 2`. Other commands start 3, or the number in the environment variable `PORPOISE_DOLPHINS`.

After a change in how something looks, look at the screenshots. A script does not know which color is right. For what happens while a program loads, watch the window of `porpoise samples`. Dolphin takes no screenshots at that time.

## Try the samples with your change

The samples use the published version of Porpoise. To run them with yours:

1. Put the samples in a folder beside your copy of Porpoise. The commands expect that your copy is called `framework`.
2. Name your copy in the samples' `Cargo.toml`. Do not commit this change:

   ```toml
   porpoise = { path = "../framework/crates/porpoise" }
   porpoise-build = { path = "../framework/crates/porpoise-build" }
   ```

3. In the folder of the samples, run the commands that fit your change:

| Command | What it does |
|---|---|
| `porpoise test` | runs the tests of every sample |
| `porpoise flow platformer` | plays the scripts of one sample, and compares the screenshots |
| `porpoise check platformer` | compares them again, and finds [mistakes that Dolphin usually forgives](../scripts.md#mistakes-that-dolphin-forgives) |
| `python3 ../framework/tool/random_play.py platformer` | plays one sample with random buttons, and finds crashes, a game that stops, and a screen that stays empty |
| `python3 ../framework/tool/old_saves.py platformer` | starts one sample with its saves from earlier versions, and compares the text on the screen |
| `python3 ../framework/tool/check_samples.py` | starts every sample from one disc, and returns to the launcher |
| `python3 ../framework/tool/check_visitors.py` | calls the web panel during a change of program, which must not stop the next one |

## Format C code

Run `clang-format -i` on the files that you changed. The settings are in `.clang-format`. Leave out `gcdev.c` and `gcdev.h`, which are copies.

## Before a release

`python3 tool/check_release.py` runs the fast checks, the checks in Dolphin, and all of the commands above for every sample. It also makes, tests and plays a new game. It compiles the samples from nothing, with the packages as crates.io would get them.

To try part of it, name some samples: `python3 tool/check_release.py --only platformer --keep`. With `--keep`, it does not compile everything again. [Release a new version](releasing.md) has all the steps.
