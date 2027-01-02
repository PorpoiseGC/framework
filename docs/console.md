# On the console

Make the file for a GameCube, start it there, and know what can differ from [Dolphin](glossary.md#dolphin).

## What you need

- **A GameCube with a controller.** Porpoise makes GameCube programs only, not Wii programs.
- **A way to start [homebrew](glossary.md#homebrew).** A GameCube starts only official discs by itself.
- **An SD card and an adapter for it.** One kind of adapter goes into a memory card slot. Another, [SD2SP2](https://github.com/Extrems/SD2SP2), goes into Serial Port 2 under the console. A console with the number DOL-101 on its label does not have that port.
- **[Swiss](glossary.md#swiss),** a [free program](https://github.com/emukidid/swiss-gc) that shows the files on the SD card and starts them.

Choose one way to start homebrew:

| Way | What it takes |
|---|---|
| A game save, for example for Super Smash Bros. Melee | You need the disc of the game, a memory card, and usually a Wii to write the save. The console stays closed. You repeat some button presses at each start |
| A chip, such as [PicoBoot](https://github.com/webhdx/PicoBoot) or PicoLoader | You open the console once. It can start Swiss when you switch the console on, and the disc drive still works |
| A replacement for the disc drive, such as GC Loader | You open the console once. It reads an SD card in place of discs |

[Choose a way in](https://gamecube.guide/guide/ways-in/) compares them and links to the instructions of each. [What do you have?](https://gamecube.guide/guide/your-console/) shows how to find out which ports your console has.

## Test the game in Dolphin first

A mistake is faster to find on your computer. Do these steps in order:

| Step | What it needs |
|---|---|
| 1. `gcdev/bin/gcdev setup-dolphin` builds a Dolphin without a window. Do it once | [Some tools from Homebrew](testing.md#test-the-real-program-in-dolphin), and a few minutes |
| 2. `porpoise test --dolphin` runs your tests in the real program | A test with `in_dolphin` |
| 3. `porpoise check` finds [mistakes that Dolphin hides](scripts.md#mistakes-that-dolphin-forgives) | A test with `in_dolphin`, or a script with approved screenshots |
| 4. `porpoise play` plays the version for players in a window | Nothing more |

## Make the file

This command makes the version for players:

```bash
porpoise release
```

It writes two files. The release has no development tools, and is smaller and faster than what `porpoise dev` plays.

| File | What it is |
|---|---|
| `out/moon-lander.iso` | A disc image, with the program and everything from the folder `card`. Use this one for Swiss, a replacement for the disc drive, or [Dolphin](glossary.md#dolphin). Porpoise needs [gcdev](https://github.com/PorpoiseGC/gcdev) to make it |
| `out/moon-lander-release.dol` | Only the program, as a [`.dol`](glossary.md#dol) file |

### Choose what launchers show

Swiss shows a picture, a title and a description of a disc image. All of them are optional:

```toml
[package]
name = "moon-lander"
authors = ["Your name"]
description = "Land softly on the moon."

[package.metadata]
title = "Moon Lander"
id = "ZMLEXY"
```

Without a title, Porpoise makes one from the name. For the picture, put a `banner.png` of 96 × 32 pixels beside `Cargo.toml`. An image of another size is scaled, and cut to this shape. Without it, Porpoise uses the middle of `picture.png`, or writes the title.

The `id` is the [disc ID](disc-ids.md). Swiss keeps the settings of a game under it. Without one, Porpoise makes an ID from the name. Choose your own before you publish the game, and never change it.

There is nothing to trim: the image has only the files of your game, and no empty space for the rest of a disc.

## Start it on a GameCube

1. Copy the `.iso` file to an SD card. You can rename it and put it into any folder.
2. Start Swiss, and open the SD card.
3. Choose the file, and press A.

The SD card must be in Serial Port 2 or in memory card slot B. Swiss [replaces the disc drive only for games made with Nintendo's tools](https://github.com/emukidid/swiss-gc/issues/807), so Porpoise reads the files from the image on the card itself.

To start the `.dol` file instead, copy everything from the folder `card` [into a folder with the name of the game](files-and-network.md#where-to-put-the-files), beside the `.dol` file.

Players can also open the `.iso` file in Dolphin. Tell them to [choose an LLE engine for the sound](sound.md#hear-in-dolphin-what-the-console-plays), or the game is silent.

## What can differ from Dolphin

| On a console | What to do |
|---|---|
| The game can be slower. Dolphin does not measure the time of a console | Keep each [frame](glossary.md#frame) within a [budget](scripts.md#measure-the-cost-of-a-frame), and play the fullest level |
| The graphics chip does not see data that is still in the [cache](glossary.md#cache), and memory that was never set has random values | Run [`porpoise check`](scripts.md#mistakes-that-dolphin-forgives). Safe Rust code does not have these mistakes |
| A TV can hide the edges of the screen | Keep text [30 pixels away from them](text.md) |
| A European TV can show 50 frames a second | Count time in [updates](scenes.md#do-something-every-second). There are always 60 a second |
| Memory cards, SD cards and discs take longer, and players pull them out | Pull them out yourself while the game saves and loads |

## Leave the game

A game ends when the player presses Reset, or when your code calls `porpoise::scene::quit()`. Porpoise first stops the rumble and finishes writing to the memory card. A game made with Porpoise 0.1.0 does not listen to Reset.

To do something else on Reset, such as going to the title, [give the scene a `reset`](scenes.md#go-to-the-title-when-the-player-presses-reset).

- **If a Porpoise launcher started the game,** the launcher opens again. The [samples disc](samples.md) has one. On this disc, holding START and Z for 0.75 seconds does the same as Reset. A launcher has to [ask for that](files-and-network.md#start-another-program).
- **If Swiss started the game,** Swiss can open again. Its [page](https://github.com/emukidid/swiss-gc#main-features) says that it supports this for programs made with [libogc2](glossary.md#libogc2), as yours is.

### When the game is frozen

If your game does not come to its next frame within two seconds after the press, Porpoise ends it. This helps the player out of an endless loop.

- **Long loading counts too.** If `enter` works for ten seconds, a press of Reset during that time ends the game. The scene's own `reset` does not run.
- **Saves are finished first.** Porpoise waits until everything that it is writing is on the memory card or the SD card. A `save` from the update that never ended is lost, because writing starts after the update.
- **Reset does nothing while interrupts are off.** An interrupt is a signal from the hardware that pauses the program for a moment. Only `unsafe` code can turn interrupts off. The player then has to switch the console off.

## What the player sees when something is wrong

| Problem | What Porpoise shows | How to show your own message |
|---|---|---|
| No controller in port 1 | "Plug a controller into port 1" | [Hide the message](controllers.md#hide-the-missing-controller-message) |
| A save did not work, because the memory card is missing, full or damaged | The reason at the bottom of the screen, for four seconds. Before the first save, nothing | [Ask for the state of the card](saving.md#when-the-card-is-missing-or-full) |
| The player put in a card with a save that the game has not read | A question at the next save: keep that save, load it or replace it. The game pauses meanwhile | [Ask the player yourself](saving.md#when-the-player-changes-the-card) |
| The game reads a file from its disc, and the lid is open or the disc is missing | What to do with the disc. The game goes on meanwhile | Not possible |
| Rust stops the game, for example because an index is out of range | "The game stopped", the reason, the file and the line. The player presses Reset or holds START for half a second to leave | Not possible |

A debug build also explains wrong use of memory in `unsafe` code, and a loop that never ends. A release does not notice them.

## Check before you share it

1. Play the game to the end on a console, with sound.
2. Pull out the memory card and the controller while you play.
3. Look at the edges of the screen on a TV.
4. Put [the notices](../NOTICES.md) and the folder [`licences`](https://github.com/PorpoiseGC/framework/tree/main/licences) beside your game. You find them in the folder `framework` that you cloned. Some of the libraries in your game ask for that.
