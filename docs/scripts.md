# Scripts and performance

Play your whole game from a script, measure what a frame costs, and find mistakes that only a console shows. The [list of script functions](api/scripts.md) has every call.

To check the rules of a game or one screen, write a [test](testing.md) instead. A script starts the program from the beginning, with loading, the first scene and real controllers.

Everything on this page needs [gcdev's own Dolphin](testing.md#test-the-real-program-in-dolphin).

## Write a script

A script, also called a [flow](glossary.md#flow), is a Python file in the folder `flows`. This one plays from the title to the first coin. Save it as `flows/coin.py`:

```python
def flow(gc):
    gc.see('Press A')           # waits for this text, at most 5 seconds
    gc.press('A')
    gc.wait_scene('Play')       # waits for this scene, at most 10 seconds
    gc.push_stick(1, 0, 40)     # holds the stick to the right for 40 frames
    gc.wait_seconds(1)
    gc.shot('coin')             # saves a screenshot
```

Run all scripts of your game:

```bash
porpoise flow
```

The screenshots are in `.gcdev/runs/coin`. Look at them: a script does not notice a wrong color.

If the text or the scene does not come in time, the script fails. To wait longer, write `gc.see('Press A', timeout=20)`.

Wait for a text or a scene, not for a time. Then the script also works on a slow computer.

## Settings for a script

Put the settings that you need at the top of the script:

```python
LIMIT = 300                     # seconds until the script fails. The default is 150
ARGS = {'seed': '1'}            # random returns the same numbers in every run
DOLPHIN = {'SIDevice1': '6'}    # plugs in controller 2. SIDevice2 is controller 3
```

`gc.player(2).press('A')` presses a button of the second controller.

To give the game an SD card, add the line `sd = "out/sd.img"` to `gcdev.toml`, below the line that starts with `build`. The card then has everything from the folder [`card`](files-and-network.md#where-to-put-the-files).

For other content, make a file `card.py` beside `Cargo.toml`. Porpoise then uses it in place of the folder, also for the disc image. Its function `files` returns the content of the card. A dictionary inside it is a folder, which can have folders of its own:

```python
from pathlib import Path

def files():
    song = Path(__file__).with_name('song.wav').read_bytes()
    return {'readme.txt': b'Hello', 'music': {'song.wav': song}}
```

`flow`, `check`, `perf`, `film` and `test --dolphin` use this card.

<a id="pictures-that-must-stay-the-same"></a>

## Compare screenshots in every run

A script takes its screenshots at a slightly different moment in each run, so moving things are in other positions. With `pause_after`, the game pauses after each press, and every run gives the same screenshots. Save this script as `flows/looks.py`:

```python
ARGS = {'pause_after': '90', 'seed': '1'}   # runs 90 updates after each press, then pauses

def flow(gc):
    gc.match_screenshot('title')
    gc.tap('A')
    gc.match_screenshot('play')
    gc.tilt_stick(1, 0)                     # to the right for 90 updates, then back
    gc.match_screenshot('later')
```

`match_screenshot` compares the screen with a [reference image](glossary.md#reference-image). The first run fails, because there is none. Look at the new screenshots, and accept them if they are right:

```bash
porpoise approve
```

Commit [the folder](commands.md#test-a-game) where they go. Do the same after a change that you want.

In such a script, use `tap`, `tilt_stick` and `pull_trigger`. After something that takes longer, `gc.wait_paused()` waits until the game pauses again.

<a id="mistakes-that-dolphin-forgives"></a>

## Find mistakes that Dolphin hides

Run this before each release:

```bash
porpoise check
```

The command plays your tests in Dolphin and the scripts with approved screenshots again, in a Dolphin that is stricter than usual. A mistake of these two kinds changes a screenshot or stops the game:

- **Data that stays in the [cache](glossary.md#cache).** The graphics chip reads main memory, not the cache of the processor. Porpoise writes images and meshes to main memory for you. Your own `unsafe` code or a C library can forget to.
- **Memory that was never set.** It is full of zeros in Dolphin, and has random values on a console. Safe Rust cannot read it.

`check` does not show how fast a console is, or how real memory cards and discs behave.

<a id="what-a-picture-costs"></a>

## Measure the cost of a frame

`porpoise perf` measures the first 240 frames of your game. It fails when one costs more than the [budget](glossary.md#budget) in `gcdev.toml`:

```toml
[budget.default]
draws = 30            # draw calls
all_vertices = 10000  # vertices of everything that is drawn
overdraw = 3.0        # how many times the average pixel is drawn
```

`all_vertices` counts images, text, shapes, models and the meshes that your game builds. A rectangle, an image or a character has 4 vertices, and a box from `MeshBuilder::block` has 36. A limit for `triangles` counts only what is in the 3D world.

To measure a later part of the game, play a script. The command below plays `flows/level.py`, which must end within 2700 frames (45 seconds):

```bash
porpoise perf --flow level
```

| Option | What it does |
|---|---|
| `--frames 600` | Measures 600 frames |
| `--skip 700` | Starts to measure after 700 frames, for a game that loads for a while |
| `--budget Boss` | Uses the limits under `[budget.Boss]` |
| `--save` | Keeps the numbers. Later runs show what changed by 2% or more |

These counts are exact in Dolphin. The times are not those of a console, so Porpoise does not judge them.

If a frame costs too much, see [The game is slow](troubleshooting.md#the-game-is-slow). To measure time on a console, see [Performance](performance.md).
