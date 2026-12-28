# Changes while it runs

```bash
porpoise dev star-catcher
```

A window opens with the game in it. Change the code, save, and about a second later the running game has the change. The ship stays where it was, and so does the score.

```text
Saved.
  running, 0.7 s after you saved
```

It works for code, for [views](views.md) and for everything in `assets`: draw a better ship while you fly it.

## What stays, and what starts again

Porpoise keeps the scenes that are named in `scenes!`, with everything in them. When you add a field to a `struct` or change its type, the old values no longer fit, and the scene starts again. Everything else, such as numbers, rules and drawing, changes under the player's hands.

## When you make a mistake

**It does not compile.** The game goes on with the old code. The TV shows one line, and the terminal has the whole message:

```text
Does not compile: lib.rs line 42. The Mac has the details.
```

**It breaks while it runs.** A list that is too short, or a loop that never ends. The game stops with the reason, the file and the line on the TV. Repair it and save, and it goes on. Nothing has to be started again.

```text
              The code broke

   index out of bounds: the len is 3 but the index is 3
                lib.rs line 57

  Save a repair, or press START to begin again
```

A finished program for the console has none of these tools in it. There a mistake shows the reason and the line, and START leaves.

## With your own controller

Dolphin uses the controller that you set up there, and the keyboard is player 2. If you set up none, or start with `--keyboard`, the keyboard is player 1: the arrow keys, X for A, Z for B, Return for START.

## Say something to yourself

`log!("speed {}", self.speed)` writes a line in the terminal.

## How it works

Only your game's own code is compiled again. It goes to the running program over the network, to a free place in memory, and the next update runs it. The old code stays, because something may still use it. When that space is full, after very many changes, Porpoise asks you to start the game once more.

This works in Dolphin. It has not been tried on a real console.
