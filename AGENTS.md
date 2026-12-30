# Working on Porpoise

To write a game, read [Your first game](docs/first-game.md) and look at [Star Catcher](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/star-catcher). Start with `porpoise new NAME`. The other samples are in [porpoise-samples](https://github.com/PorpoiseGC/porpoise-samples), and not here.

A game is finished when its tests pass, a script plays it in Dolphin, you looked at the screenshots, and `porpoise perf` is within the budget.

To change Porpoise:

- Read [How the code is organized](docs/contributing/architecture.md) first, and follow its rules.
- The command is the file `porpoise` in this folder. `porpoise doctor` says what is missing. It finds [gcdev](https://github.com/PorpoiseGC/gcdev) in the folder beside this one, on the `PATH`, or in `GCDEV`.
- Before you write a test, read [Write a test for Porpoise](docs/contributing/testing.md). See each new test fail: break what it tests, read the message, and undo it.
- Before you repair a fault, write a test that fails for the reported reason.
- Never change a test to make it pass. Do not weaken an assertion, widen a tolerance or approve an image for that. When a test and the task disagree, stop and say so.
- Before you write docs, comments or messages, read [the rules for them](docs/writing.md). Check each claim in the code, and leave out how you found or fixed something.
- Run `python3 tool/check_all.py` while you work and before each commit, and then the checks in Dolphin that it names. [Check a change](docs/contributing/checks.md) lists them all.
- Before a release, run `python3 tool/check_release.py`. It plays every sample in Dolphin, which takes an hour or more. [Release a new version](docs/contributing/releasing.md) has all the steps.
- For commits and pull requests, follow [CONTRIBUTING.md](CONTRIBUTING.md#commits-and-pull-requests).
- Draw and record your own art and sound, and use only packages whose license allows it. Take nothing from Nintendo's tools, manuals or games.
