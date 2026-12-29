# Scripts in Dolphin

For most things a [test in Dolphin](dolphin-tests.md) is easier: it is written like every other test, and can begin in the middle of the game. A script is for the program from its very start, with nothing changed: the loading, the first scene, and real controllers that are plugged in. Budgets and `perf` use scripts too.

A script plays the real program in Dolphin, without a window, and takes pictures. It is a Python file in the program's `flows` folder.

```python
"""From the title to the first coin."""

def flow(gc):
    gc.see('Press A')               # waits until these words are on the screen
    gc.press('A')
    gc.wait_scene('Play')           # waits for the scene with this name
    gc.push_stick(1, 0, 40)         # the stick, for so many pictures; down is positive
    gc.wait_seconds(1)              # a second
    gc.step('A coin')               # a line in the report
    gc.shot('coin')                 # a picture
```

```bash
porpoise flow star-catcher
```

It runs all scripts of the program and saves the pictures. Look at them: a script does not see a wrong color.

The script waits for words and scenes, and not for a time, so it also passes on a slow Mac. Everything it can do is in the [list of script functions](api/scripts.md).

## Settings for a script

Put them at the top of the file.

```python
LIMIT = 60                          # seconds for the whole script, when the usual 150 are not right
ARGS = {'seed': '1'}                # the same chance every time
DOLPHIN = {'SIDevice1': '6'}        # a second controller
```

A program whose files come from an SD card has a `card.py` with a function `files()`, and its card is made by itself. [music-player](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/music-player) is an example.

## Pictures that must stay the same

A game that runs on never shows the same picture twice. With `pause_after`, it holds after every press, and the same presses always lead to the same picture. This is a whole script, `flows/looks.py`:

```python
ARGS = {'pause_after': '90', 'seed': '1'}  # how many updates run before it holds, and the dice

def flow(gc):
    gc.match_screenshot('title')        # compared with the approved picture
    gc.tap('A'); gc.match_screenshot('play')
    gc.tilt_stick(1, 0); gc.match_screenshot('later')  # the stick to the right, for 90 updates
    gc.pull_trigger('R')                # a trigger
```

`gc.wait_paused()` waits until the game holds, after something that takes a while. The first run has nothing to compare with, and fails. Look at its pictures, and then keep them as the right ones:

```bash
porpoise approve star-catcher
```

Do the same after a change that you meant.

## Mistakes that Dolphin forgives

```bash
porpoise check star-catcher
```

This plays the scripts with approved pictures once more, in a Dolphin that behaves more like a console. It takes a little longer than usual, and it shows two kinds of mistakes:

- The processor writes to its own fast memory first, and the graphics chip does not look there. A picture or mesh that was made while the game runs must be written out before the chip reads it. Porpoise does that for you. Your own code with `unsafe`, or a C library, may forget it.
- Memory that nobody has used yet is full of zeros in Dolphin, and full of anything on a console.

Both make the picture differ from the approved one, or stop the game. It does not find everything: how fast a real console is, and how real cards and discs behave, only a real console shows.

## What a picture costs

```bash
porpoise perf star-catcher
```

It measures a scene against the budget in the game's `gcdev.toml`, and fails when a picture costs more:

```toml
[budget.default]
draws = 30          # how often the graphics chip is asked
all_vertices = 10000  # of everything that is drawn
overdraw = 3.0      # screens' worth of dots
```

A scene can have a budget of its own, such as `[budget.Play]`, and `porpoise perf star-catcher --budget Play` uses it.

`--flow play` measures while a script plays, for 2700 pictures or as many as `--frames` says. The script must be shorter than that.

The usual reasons for a slow game are too many large see-through pictures over each other, which is *overdraw*, and work in `draw` or `update` that could be done once. Counts are exact in Dolphin, but its times are not those of a console.
