<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Script functions

What a [script in Dolphin](../scripts.md) can do with `gc`.

From [`tool/game_session.py`](../../tool/game_session.py).

## `press`

Presses a button for so many frames, and lets go.

```python
gc.press(button, hold=5)
```

## `push_stick`

Holds the stick for so many frames. Down is positive, as on the screen.

```python
gc.push_stick(x, y, frames)
```

## `wait_seconds`

Seconds of the game's time. A slow Mac may take six times as long.

```python
gc.wait_seconds(seconds)
```

## `wait_frames`

Lets the game show so many pictures. The underscore is there because gcdev has a `frames` of its own.

```python
gc.wait_frames(count, timeout=30)
```

## `see`

Waits until these words are on the screen.

```python
gc.see(words, timeout=5)
```

## `dont_see`

Waits until these words are gone.

```python
gc.dont_see(words, timeout=5)
```

## `wait_scene`

Waits until this scene is on top: `gc.wait_scene('Won')`.

```python
gc.wait_scene(name, timeout=10)
```

## `wait_paused`

Waits until the game holds still, and has done so more than `after` times.

```python
gc.wait_paused(after=0, timeout=None)
```

## `tap`

Presses and lets go, and the game runs on until it holds again. The same taps always lead to the same picture.

```python
gc.tap(*buttons)
```

## `tilt_stick`

Pushes the stick for one stretch of the game. Down is positive, as on the screen. The C-stick is 'C'.

```python
gc.tilt_stick(x, y, which='MAIN')
```

## `pull_trigger`

Pulls a trigger, 'L' or 'R', for one stretch of the game.

```python
gc.pull_trigger(which)
```

## `match_screenshot`

Waits until the game holds, and compares the screen with its approved picture.

```python
gc.match_screenshot(name)
```

Scripts run on gcdev, so its own functions work too: `step`, `shot`, `hold`, `release`, `stick`, `trigger`, `match`, `expect`, `value`, `wait_value` and `wait_log`. They are in the docs of gcdev.
