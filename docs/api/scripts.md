<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Script functions

Play a game from a Python script in Dolphin: each function belongs to `gc`.

New to this? Read [Scripts in Dolphin](../scripts.md) first.

| Use the controller |  |
| --- | --- |
| [`press`](#press) | Presses a button for `hold` frames, and releases it. |
| [`push_stick`](#push_stick) | Holds the control stick for a number of frames, and lets it go. |

| Wait |  |
| --- | --- |
| [`wait_seconds`](#wait_seconds) | Waits for this many seconds of the game, which can take longer on a slow Mac. |
| [`wait_frames`](#wait_frames) | Waits until the game has shown `count` more frames. |
| [`wait_scene`](#wait_scene) | Waits until the scene with this name is on top: `gc.wait_scene('Won')`. |

| Check the screen |  |
| --- | --- |
| [`see`](#see) | Waits until a text on the screen contains `words`. |
| [`dont_see`](#dont_see) | Waits until no text on the screen contains `words`. |

| Compare with approved pictures |  |
| --- | --- |
| [`match_screenshot`](#match_screenshot) | Waits until the game pauses, and compares the screen with the approved screenshot of this name. |
| [`tap`](#tap) | Presses and releases one or more buttons, one after the other. |
| [`tilt_stick`](#tilt_stick) | Holds a stick until the game pauses, and lets it go. |
| [`pull_trigger`](#pull_trigger) | Holds the trigger `'L'` or `'R'` until the game pauses, and lets it go. |
| [`wait_paused`](#wait_paused) | Waits until the game has paused more than `after` times. |

## Use the controller

### `press`

```python
gc.press(button, hold=5)
```

Presses a button for `hold` frames, and releases it.

The buttons are `A`, `B`, `X`, `Y`, `Z`, `L`, `R`, `START`, `D_UP`, `D_DOWN`, `D_LEFT` and `D_RIGHT`.

### `push_stick`

```python
gc.push_stick(x, y, frames)
```

Holds the control stick for a number of frames, and lets it go.

`x` and `y` go from -1 to 1. Right and down are positive, as on the screen.

## Wait

### `wait_seconds`

```python
gc.wait_seconds(seconds)
```

Waits for this many seconds of the game, which can take longer on a slow Mac. To wait for something on the screen, use `see` or `wait_scene`.

### `wait_frames`

```python
gc.wait_frames(count, timeout=30)
```

Waits until the game has shown `count` more frames. Fails after `timeout` seconds of the Mac.

### `wait_scene`

```python
gc.wait_scene(name, timeout=10)
```

Waits until the scene with this name is on top: `gc.wait_scene('Won')`. Fails after `timeout` seconds.

## Check the screen

### `see`

```python
gc.see(words, timeout=5)
```

Waits until a text on the screen contains `words`. Fails after `timeout` seconds.

### `dont_see`

```python
gc.dont_see(words, timeout=5)
```

Waits until no text on the screen contains `words`. Fails after `timeout` seconds.

## Compare with approved pictures

### `match_screenshot`

```python
gc.match_screenshot(name)
```

Waits until the game pauses, and compares the screen with the approved screenshot of this name.

Fails if there is none yet. Accept the new one with `porpoise approve`. Needs `pause_after` in `ARGS`.

### `tap`

```python
gc.tap(*buttons)
```

Presses and releases one or more buttons, one after the other. After each, it waits until the game pauses again.

Needs `pause_after` in `ARGS`. The same taps then lead to the same screenshot in every run.

### `tilt_stick`

```python
gc.tilt_stick(x, y, which='MAIN')
```

Holds a stick until the game pauses, and lets it go.

`x` and `y` go from -1 to 1. Right and down are positive. For the C-stick, write `which='C'`. Needs `pause_after` in `ARGS`.

### `pull_trigger`

```python
gc.pull_trigger(which)
```

Holds the trigger `'L'` or `'R'` until the game pauses, and lets it go. Needs `pause_after` in `ARGS`.

### `wait_paused`

```python
gc.wait_paused(after=0, timeout=None)
```

Waits until the game has paused more than `after` times. Needs `pause_after` in `ARGS`.

Scripts run on gcdev, so its own functions work too: `step`, `shot`, `hold`, `release`, `stick`, `trigger`, `match`, `expect`, `value`, `wait_value` and `wait_log`. They are in the docs of gcdev.

Made from [`tool/game_session.py`](../../tool/game_session.py).
