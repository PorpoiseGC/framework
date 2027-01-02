# Add a sample program

Make a small, finished program for [porpoise-samples](https://github.com/PorpoiseGC/porpoise-samples) that shows others how to use Porpoise. Say in the pull request what the program shows, and add a [film](testing.md#film-a-test).

## Learn from the docs first

Start with [Your first game](../first-game.md) and the guides, as a new user does. If you have to read `crates/porpoise/src` to find an answer, the docs have a gap. Report it.

Do not change Porpoise for your sample. If something is missing, find a way around it in the game. Then [open an issue](https://github.com/PorpoiseGC/framework/issues) with the line that you wanted to write.

## Write it for a reader

- Someone who is new to Rust should be able to follow the code. Use small functions, plain names and one subject for each file.
- Put each rule of the game in a function that a test can call.
- Begin with a title or a clear first screen, and show what the buttons do.
- Tell the player what to do when the memory card, a file or the controller is missing.
- Make your own art and sounds. A script `art.py` in the folder of the program can draw them, as in [Star Catcher](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/star-catcher/art.py).
- Use only packages with an MIT, Apache, BSD or similar license.

## Check it

1. Test each rule, and what happens when something is missing: `porpoise test NAME`. For a level, add a test in which a few lines of code play it for thousands of updates. It finds places where a player gets stuck.
2. Write a script that plays the real program, and look at every screenshot: `porpoise flow NAME`. Look for text that is cut off, crowded or hard to read.
3. Approve the screenshots of a script with `gc.match_screenshot`, and compare them in a stricter [Dolphin](../glossary.md#dolphin): `porpoise check NAME`. [Scripts](../scripts.md) shows how.
4. Set a budget in `gcdev.toml`, a little above what the fullest screen needs: `porpoise perf NAME`.
5. Format and check the code: `cargo fmt -p NAME` and `cargo clippy -p NAME --lib`.

## Describe it

1. Write a `README.md` with the controls, how the program works, and things to try.
2. Put a title, a description of one sentence and a [disc ID](../disc-ids.md) into the `Cargo.toml` of the program. The samples have IDs from `Z00EPP` up. Take the next number that is free, and add it to the [list of games](../disc-ids.md#games):

   ```toml
   [package]
   name = "moon-lander"
   description = "Land softly on the moon."

   [package.metadata]
   title = "Moon Lander"
   id = "Z15EPP"
   ```

3. Put two images beside the `Cargo.toml`. `picture.png` is a screenshot, for the list of the launcher. `banner.png` is [the picture of the disc image](../console.md#choose-what-launchers-show) in [Swiss](../glossary.md#swiss): 96 × 32 pixels, with the title in letters that are readable at this size.
4. Run `porpoise release NAME`. It makes the disc image, and stops if the ID has a wrong form.

## Put your programs on one disc

`porpoise samples` builds a disc image from several programs and plays it in Dolphin. It works for the samples, and for programs of your own that are members of one Cargo workspace. You need:

1. A program with the name `launcher`. Start with a copy of the [sample launcher](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/launcher).
2. A `picture.png` beside the `Cargo.toml` of each other program. A program without this image is left out.
3. A `title` and a `description` in each `Cargo.toml`, [as in a sample](#describe-it). The launcher shows both. Without a title, it uses the package name.
