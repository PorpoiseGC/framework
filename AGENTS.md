# Working on Porpoise

- Read [docs/how-it-is-made.md](docs/how-it-is-made.md) before you change Porpoise, and follow its rules.
- Run `python3 tool/check_all.py` while you work and before each commit. It takes less than a minute, and runs every check that needs no Dolphin, also the tests of the sample programs.
- Run `python3 tool/check_release.py` before a release. It plays every sample program in Dolphin and writes a report, which takes an hour or more.
- See each new test fail: break what it tests, read the message, and undo it.
- Repair a fault with a test that fails first, for the reason that was reported.
- Never change a test to make it pass. Do not weaken an assertion, widen a tolerance or approve an image for that. When a test and the task disagree, stop and say so.
- To write a game, read [docs/how-do-i.md](docs/how-do-i.md) and look at [Star Catcher](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/star-catcher). Start with `porpoise new NAME`.
- A game is finished when its tests pass on the Mac, a script plays it in Dolphin, somebody looked at the pictures, and `porpoise perf` is inside the budget.
- `porpoise` is a file at the top of this repository. It needs [gcdev](https://github.com/PorpoiseGC/gcdev) in a folder beside this one, on the `PATH`, or `GCDEV` set to where it is. `porpoise doctor` says what is missing.
- The sample programs are in [porpoise-samples](https://github.com/PorpoiseGC/porpoise-samples), and not here.
- When an idea turns out wrong, add it to [docs/lessons.md](docs/lessons.md).
- Only draw and record your own art and sound, and only use packages whose licence allows it. Nothing from Nintendo's tools, manuals or games.
