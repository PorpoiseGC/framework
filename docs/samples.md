# Sample programs

Small programs, all playable, all with their code. Take one apart, or change it while it runs. Their art and sounds are our own.

They have [a repository of their own](https://github.com/PorpoiseGC/porpoise-samples). Get it, and go into its folder:

```bash
git clone https://github.com/PorpoiseGC/porpoise-samples
```

```bash
cd porpoise-samples
```

Play them all from one disc, with a list to choose from. Hold START and Z to come back to the list:

```bash
porpoise samples
```

Or play one, and change it as you play:

```bash
porpoise dev platformer
```

They have run in the Dolphin emulator, and not yet on a real GameCube. The number of lines is without tests.

## Start small

### Star Catcher

![Star Catcher](pictures/samples/star-catcher.png)

Catch stars, avoid rocks. This is the game that you make in [your first game](first-game.md), with tests.

**Read it for:** scenes, sounds, a saved score, and what a test looks like. About 120 lines. **[More about Star Catcher](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/star-catcher)** · [Source code](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/star-catcher/src)

### Spinning Cube

![Spinning Cube](pictures/samples/spinning-cube.png)

Turn a cube with the stick. Nothing else.

**Read it for:** the least that a 3D program needs. About 40 lines. **[More about Spinning Cube](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/spinning-cube)** · [Source code](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/spinning-cube/src)

### Web Panel

![Web Panel](pictures/samples/web-panel.png)

The console has a page. Open it on your phone, switch a lamp on the TV and send a message.

**Read it for:** a page with a form, and how to test one. About 160 lines. **[More about Web Panel](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/web-panel)** · [Source code](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/web-panel/src)

### Controller Tester

![Controller Tester](pictures/samples/controller-tester.png)

Every button, stick and trigger of four controllers. A count turns green when all parts of a controller have worked.

**Read it for:** four players, shapes, and a program that works with no controller. About 290 lines. **[More about Controller Tester](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/controller-tester)** · [Source code](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/controller-tester/src)

## Games

### Coin Run

![Coin Run](pictures/samples/platformer.png)

Run, jump, take coins and reach the golden flag. The level is a text file.

**Read it for:** [levels from text](levels.md), walls, a moving view, animation. About 580 lines. **[More about Coin Run](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/platformer)** · [Source code](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/platformer/src)

### Comet Courier

![Comet Courier](pictures/samples/comet-courier.png)

Collect ten crystals in time, and mind the rocks.

**Read it for:** models, sparks, a camera that follows, options. About 610 lines. **[More about Comet Courier](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/comet-courier)** · [Source code](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/comet-courier/src)

### Number puzzles

![Number puzzles](pictures/samples/number-puzzles.png)

Six picture puzzles. Every board is kept while you are away.

**Read it for:** a cursor on a grid, small text, saving a list. About 680 lines. **[More about the number puzzles](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/number-puzzles)** · [Source code](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/number-puzzles/src)

### Maze Shooter

![Maze Shooter](pictures/samples/maze-shooter.png)

Find the key in a dark cellar full of slimes, and get out.

**Read it for:** [worlds with depth](worlds.md): walls from text, fog, pictures that stand in the world. About 730 lines. **[More about Maze Shooter](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/maze-shooter)** · [Source code](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/maze-shooter/src)

### Block World

![Block World](pictures/samples/block-world.png)

Walk through a world of blocks, dig and build. Your changes are saved.

**Read it for:** meshes that the game makes, and a large world in little memory. About 870 lines. **[More about Block World](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/block-world)** · [Source code](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/block-world/src)

### Storm Harbour

![Storm Harbour](pictures/samples/pinball.png)

A pinball table where six ships want to come home.

**Read it for:** a physics package from crates.io, and rules with many parts. About 1400 lines. **[More about Storm Harbour](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/pinball)** · [Source code](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/pinball/src)

## Tools

### Cubeaway

![Cubeaway](pictures/samples/console-explorer.png)

Turn a GameCube, open its lid, look through its case and take it apart.

**Read it for:** a large model with more than 80 parts, only as much detail as the TV can show, and menus of your own. About 2900 lines. **[More about Cubeaway](https://github.com/PorpoiseGC/cubeaway/tree/main/console-rust)** · [Source code](https://github.com/PorpoiseGC/cubeaway/tree/main/console-rust/src) · [Try it in your browser](https://gamecube.guide/explore/)

Its code is in [the Cubeaway repo](https://github.com/PorpoiseGC/cubeaway), beside the shapes it is built with, so `porpoise samples` does not play it.

### Card Manager

![Card Manager](pictures/samples/card-manager.png)

Look at both memory cards, and copy or delete saves. It asks first.

**Read it for:** long lists, questions before something is lost, and cards that fail in a test. About 450 lines. **[More about Card Manager](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/card-manager)** · [Source code](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/card-manager/src)

### Elements

![Elements](pictures/samples/elements.png)

Everything that a screen made of tags can have: buttons, values, boxes and lists.

**Read it for:** [views](views.md), and as a place to copy from. About 100 lines, and two view files. **[More about Elements](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/elements)** · [Source code](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/elements/src)

### CHIP-8

![CHIP-8](pictures/samples/chip-8.png)

Runs programs for a small imaginary computer from the 1970s.

**Read it for:** a picture that the program paints, a file picker, a small emulator. About 600 lines. **[More about CHIP-8](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/chip-8)** · [Source code](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/chip-8/src)

### Music Player

![Music Player](pictures/samples/music-player.png)

Plays WAV files from the folders of an SD card.

**Read it for:** large files, folders, and [sound that you make](sound.md#sound-that-you-make). About 630 lines. **[More about Music Player](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/music-player)** · [Source code](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/music-player/src)

## Why these

Each was chosen because it leans on a different part of the framework, and what was awkward in one was then made easier for all. [What each one tests](programs.md) has the list. The `NOTES.md` in a sample's folder says what was pleasant, what was not, and what nobody has checked.
