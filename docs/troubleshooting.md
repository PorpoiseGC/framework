# Fix problems

Find your problem in the headings: they are the messages that Porpoise shows, or what you see.

## Set up

### `porpoise: command not found`

**Cause:** the link to the command is missing, or in a folder where your terminal does not look.

**Fix:** run `echo $PATH`. Then make the link in one of the folders that it shows, as in step 5 of [Start](../README.md#start).

### `gcdev is not installed, so only some commands work`

**Cause:** `porpoise` needs [gcdev](glossary.md#gcdev) to play a game. Without it, `porpoise dev` ends with "invalid choice: 'dev'".

**Fix:** clone [gcdev](https://github.com/PorpoiseGC/gcdev) into the folder that also has the folder `framework`. If gcdev is somewhere else, set the environment variable `GCDEV` to its folder.

**Check:** `porpoise doctor` shows ✓ before gcdev.

### `Docker does not answer. Is it running?`

**Cause:** Porpoise runs the C compiler for the GameCube in Docker, and Docker is not started.

**Fix:** start Docker Desktop, wait until it is ready, and run the command again.

### `There is no game here`

**Cause:** the command works on the game in the current folder, and this folder has none.

**Fix:** run `cd` to the folder with the `Cargo.toml` of your game.

## Build

### ``cannot find value `SHIP` in this scope``

**Cause:** no file in `assets` has this name.

**Fix:** put `ship.png` in the folder `assets`, beside `src`. The name in the code is the file name without its ending, in capitals. Characters other than letters and digits become `_`, so `big-coin.wav` is `BIG_COIN`.

### `` `&[u8]` cannot be drawn ``, or ``expected `Sound`, found `&[u8]` ``

**Cause:** Porpoise does not know the format of the file, so your code gets its bytes. Images must be PNG, and sounds must be WAV.

**Fix:** convert the file, and delete the old one from `assets`:

```bash
magick assets/ship.jpg assets/ship.png
ffmpeg -i assets/coin.mp3 assets/coin.wav
```

### `` `START` is ambiguous ``

**Cause:** two things have this name: one of yours, or a file in `assets`, and one of Porpoise.

**Fix:** rename the file in `assets`. For a name in your code, see [Split the game into files](rust.md#split-the-game-into-files).

### `` `Play` cannot be saved ``

**Cause:** `save` accepts numbers, `bool`, `String`, lists and maps, but no struct of your own.

**Fix:** save each field under a name of its own, such as `save("score", self.score)`.

### ``can't find crate for `std` ``, or ``cannot find module or crate `std` ``

**Cause:** a package in your `Cargo.toml` or your own code needs the standard library, and the GameCube has none.

**Fix:** if the message names a package, [turn off its default features](rust.md#use-a-package-from-cratesio) or use another one. If it names your file, [replace that part of `std`](rust.md#replace-the-standard-library).

## Play

### The arrow keys do nothing

**Fix:** close the window and run `porpoise dev --keyboard`. [Play with the keyboard](controllers.md#play-with-the-keyboard) has the cause and the keys.

### `Does not compile: lib.rs line 42. See the terminal.`

**Cause:** the code that you saved has a mistake. The game goes on with the old code.

**Fix:** read the message in the terminal where `porpoise dev` runs. Correct the line and save.

### `The game crashed`

**Cause:** your game crashed. The screen shows the reason. Common reasons are:

| Reason on the screen | What to do |
|---|---|
| `index out of bounds: the len is 3 but the index is 3` | Read past the end of a list. Lists count from 0. Use `get`, which returns `None` there. |
| ``No camera is set. Call `camera` before you draw in 3D`` | Call [`camera`](api/camera.md#camera) in `draw`, before the first model, mesh or billboard. |
| `One frame took over two seconds: a loop that never ends?` | Find the `loop` or `while` in `update` or `draw` that does not end. |
| `The code used memory that is not its own` | Look at your `unsafe` code first. |

**Fix:** correct the code and save. The game goes on. To restart it without a change, press START.

### `The game did not connect to porpoise dev in 60 seconds`

**Cause:** Dolphin started, but the game did not reach `porpoise dev`. A busy computer can be too slow.

**Fix:** close the window and run the command again.

### `The memory for live changes is full`

**Cause:** each change that you save during `porpoise dev` takes some memory.

**Fix:** close the window and run `porpoise dev` again.

### A file from the SD card is missing: `There is no card`

**Cause:** `porpoise dev` and `porpoise play` have no SD card.

**Fix:** play the part with a [script](scripts.md#settings-for-a-script), or put small files in `assets`.

### The best score is wrong, or should start again

**Cause:** Dolphin keeps the saves of `porpoise dev`. If you changed the type of a value, `load` returns its default, because [the old value has another type](saving.md#change-what-you-save). The length of an array is part of its type.

**Fix:** [delete the saves](saving.md#start-again-while-you-develop). If players already have saves, [give the value a new name](saving.md#change-what-you-save) to keep what they have.

### `This memory card already has a save of this game`

**Cause:** the memory card was changed or put in while the game ran, and it has a save that the game has not read.

**Fix:** choose whether to keep that save, load it or replace it. [When the player changes the card](saving.md#when-the-player-changes-the-card) says what each choice does. If you keep it, the game shows "This card has another save. Nothing is kept" each time that it cannot save.

### `The save is damaged. It is left as it is`

**Cause:** Porpoise cannot read the save. Both copies on the card are damaged, or a newer version of Porpoise wrote them. A game with Porpoise 0.1.0 shows this for [every save from a later version](upgrading.md#saves-from-010).

**Fix:** if a newer version wrote the save, build the game with that version. Otherwise ask the player, and then call [`replace_save`](saving.md#when-the-card-is-missing-or-full). During development, [delete the saves](saving.md#start-again-while-you-develop).

### The game is slow

**Cause:** a [frame](glossary.md#frame) costs too much. Below 10 frames a second, the game also plays in slow motion.

**Fix:** look for these causes first. Then run `porpoise perf`, which [measures each frame](scripts.md#measure-the-cost-of-a-frame):

- Large transparent images lie on top of each other ([overdraw](glossary.md#overdraw)). Draw fewer or smaller ones.
- `update` or `draw` does work that you could do once in `enter`.
- Images and text take turns. [Draw all images first](drawing.md#draw-faster).

If the game is slow only on a console, [show the times there](performance.md).

### A sound does not play

**Cause:** one of these:

- [Sound memory](glossary.md#sound-memory) is full. Then the log says so. Drop `Samples` and tracks that you do not need.
- [Too many sounds](sound.md#when-there-are-too-many-sounds) play, and the others are louder or important.
- Four louder copies of the same sound play.
- The volume is 0.

**Fix:** drop each `LoopingSound` that you do not need. Call `play` once when something happens, and not in every update. If the player must hear the sound, play it with `Tone::new().important()`.

### The player falls out of the level, or walks through a wall

**Cause:** the grid has no walls at its edges, or the function that you give to `move_and_slide` does not return `true` for this character.

**Fix:** put solid squares around the level, and check the function. [Stop at walls, jump and collect](tile-maps.md#walk-jump-and-collect) has an example.

## Test

### `"Score: 1" is not on the screen`

**Cause:** the text is different, or the game has not run long enough. The message lists the text that is on the screen.

**Fix:** compare the two texts. After you change a scene in a test, call `wait(1)`, so that the game updates once.

### `The scene on top is Title, not Play`

**Cause:** `current_scene::<Play>()` works only while `Play` is the open scene.

**Fix:** start with `start(Play::default())`, or press the button that opens `Play` first.

### `quit()` was called, which ends the game

**Cause:** the code called `quit()`, or `press_reset()` reached a scene without its own `reset`. Both end the game. A test cannot go on after that.

**Fix:** end the test before the press that calls `quit()`, or give the scene a [`reset`](scenes.md#go-to-the-title-when-the-player-presses-reset).

### `A test did not end within 120 seconds`

**Cause:** a loop in the game or in a test never ends. The test is the one that is missing from the list.

**Fix:** run it alone with `porpoise test --only "part of its sentence"`, and check its loops.

## If your problem is not here

Run `porpoise doctor`. If it finds nothing, [open an issue](https://github.com/PorpoiseGC/framework/issues) with the command, the message and what you expected.
