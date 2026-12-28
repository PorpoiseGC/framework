# Sample programs

Small programs, all playable, all with their code. Take one apart, or change it while it runs. Their art and sounds are our own.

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

![Star Catcher](../games/star-catcher/picture.png)

Catch stars, avoid rocks. This is the game that you make in [your first game](first-game.md), with tests.

**Read it for:** scenes, sounds, a saved score, and what a test looks like. About 120 lines. **[More about Star Catcher](../games/star-catcher/README.md)** · [Source code](../games/star-catcher/src)

### Spinning Cube

![Spinning Cube](../games/spinning-cube/picture.png)

Turn a cube with the stick. Nothing else.

**Read it for:** the least that a 3D program needs. About 40 lines. **[More about Spinning Cube](../games/spinning-cube/README.md)** · [Source code](../games/spinning-cube/src)

### Web Panel

![Web Panel](../games/web-panel/picture.png)

The console has a page. Open it on your phone, switch a lamp on the TV and send a message.

**Read it for:** a page with a form, and how to test one. About 160 lines. **[More about Web Panel](../games/web-panel/README.md)** · [Source code](../games/web-panel/src)

### Controller Tester

![Controller Tester](../games/controller-tester/picture.png)

Every button, stick and trigger of four controllers. A count turns green when all parts of a controller have worked.

**Read it for:** four players, shapes, and a program that works with no controller. About 290 lines. **[More about Controller Tester](../games/controller-tester/README.md)** · [Source code](../games/controller-tester/src)

## Games

### Coin Run

![Coin Run](../games/platformer/picture.png)

Run, jump, take coins and reach the golden flag. The level is a text file.

**Read it for:** [levels from text](levels.md), walls, a moving view, animation. About 580 lines. **[More about Coin Run](../games/platformer/README.md)** · [Source code](../games/platformer/src)

### Comet Courier

![Comet Courier](../games/comet-courier/picture.png)

Collect ten crystals in time, and mind the rocks.

**Read it for:** models, sparks, a camera that follows, options. About 610 lines. **[More about Comet Courier](../games/comet-courier/README.md)** · [Source code](../games/comet-courier/src)

### Number puzzles

![Number puzzles](../games/number-puzzles/picture.png)

Six picture puzzles. Every board is kept while you are away.

**Read it for:** a cursor on a grid, small text, saving a list. About 680 lines. **[More about the number puzzles](../games/number-puzzles/README.md)** · [Source code](../games/number-puzzles/src)

### Maze Shooter

![Maze Shooter](../games/maze-shooter/picture.png)

Find the key in a dark cellar full of slimes, and get out.

**Read it for:** [worlds with depth](worlds.md): walls from text, fog, pictures that stand in the world. About 730 lines. **[More about Maze Shooter](../games/maze-shooter/README.md)** · [Source code](../games/maze-shooter/src)

### Block World

![Block World](../games/block-world/picture.png)

Walk through a world of blocks, dig and build. Your changes are saved.

**Read it for:** meshes that the game makes, and a large world in little memory. About 870 lines. **[More about Block World](../games/block-world/README.md)** · [Source code](../games/block-world/src)

### Storm Harbour

![Storm Harbour](../games/pinball/picture.png)

A pinball table where six ships want to come home.

**Read it for:** a physics package from crates.io, and rules with many parts. About 1400 lines. **[More about Storm Harbour](../games/pinball/README.md)** · [Source code](../games/pinball/src)

## Tools

### Cubeaway

![Cubeaway](../games/console-explorer/flows/approved/look_open/open.png)

Turn a GameCube, open its lid, look through its case and take it apart.

**Read it for:** a large model with more than 80 parts, only as much detail as the TV can show, and menus of your own. About 2900 lines. **[More about Cubeaway](../games/console-explorer/README.md)** · [Source code](../games/console-explorer/src)

### Card Manager

![Card Manager](../games/card-manager/picture.png)

Look at both memory cards, and copy or delete saves. It asks first.

**Read it for:** long lists, questions before something is lost, and cards that fail in a test. About 450 lines. **[More about Card Manager](../games/card-manager/README.md)** · [Source code](../games/card-manager/src)

### Elements

![Elements](../games/elements/picture.png)

Everything that a screen made of tags can have: buttons, values, boxes and lists.

**Read it for:** [views](views.md), and as a place to copy from. About 100 lines, and two view files. **[More about Elements](../games/elements/README.md)** · [Source code](../games/elements/src)

### CHIP-8

![CHIP-8](../games/chip-8/picture.png)

Runs programs for a small imaginary computer from the 1970s.

**Read it for:** a picture that the program paints, a file picker, a small emulator. About 600 lines. **[More about CHIP-8](../games/chip-8/README.md)** · [Source code](../games/chip-8/src)

### Music Player

![Music Player](../games/music-player/picture.png)

Plays WAV files from the folders of an SD card.

**Read it for:** large files, folders, and [sound that you make](sound.md#sound-that-you-make). About 630 lines. **[More about Music Player](../games/music-player/README.md)** · [Source code](../games/music-player/src)

## Why these

Each was chosen because it leans on a different part of the framework, and what was awkward in one was then made easier for all. [What each one tests](programs.md) has the list. The `NOTES.md` in a sample's folder says what was pleasant, what was not, and what nobody has checked.
