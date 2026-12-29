# Building one of the ten programs

For whoever builds a program from [programs.md](programs.md), person or agent.

**Learn Porpoise the way a beginner would.** Start with the README, [first-game.md](first-game.md) and [how-do-i.md](how-do-i.md). Look into `crates/porpoise/src` only when those do not answer, and write down each time that you had to: it is a hole in the docs.

**Do not change Porpoise, the engine, the tools or another game.** When something is missing or wrong, write it in `NOTES.md`, with the line of code you wish you could have written. Then find a way around it in the game. A fault that stops the work goes to whoever gave you the task.

**Write it for a reader.** Someone who is new to Rust should follow it. Small functions, plain names, one subject for each file, no line that needs to be read twice. Put the rules of the game in functions that a test can call. No clever types.

**Make it feel like a finished small program.** A title or a clear first screen, words that say what the buttons do, sound where it helps, and a sensible answer when the card, the file or the controller is missing.

**Your own art and sound.** Make them with a small `art.py` in the program's folder, as [star-catcher/art.py](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/star-catcher/art.py) does. Copy nothing from another project, and nothing that belongs to a company. Only packages with an MIT, Apache, BSD or similar licence.

**Check it.**

1. `porpoise test NAME`: tests for each rule, written with `it!`, and for what happens when something is missing.
2. `porpoise flow NAME`: a script in `flows/` that plays the real program in Dolphin and takes pictures. Look at every picture and say what you see. Fix what looks wrong, crowded, cut off or ugly.
3. `porpoise check NAME`: a script with `gc.match_screenshot`, whose pictures you approved, must give the same ones in a stricter Dolphin. [Testing](testing.md) shows how.
4. `porpoise perf NAME`: put a budget in `gcdev.toml` a little above what a full screen needs. Nothing there is a time on a console.
5. `porpoise release NAME`: write down the size.
6. `cargo fmt -p NAME` and `cargo clippy -p NAME --lib`, without warnings.

**Write `NOTES.md`**, short: what it is, how large (lines without tests, blocks), what was pleasant, what was awkward and with which wished-for line, what the docs did not say, what you did not check. Honest notes are worth more than kind ones.
