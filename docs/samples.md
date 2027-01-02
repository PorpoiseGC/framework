# Sample programs

Play these games and tools, read their code, and change them while they run. If you made [your first game](first-game.md), read Star Catcher first.

## Get the samples

You need [Porpoise](../README.md#start). Then get the samples and play one:

```bash
git clone https://github.com/PorpoiseGC/porpoise-samples
cd porpoise-samples
porpoise dev platformer
```

The name of a sample is the name of its folder in `games`.

To play all of them, start the disc with a list to choose from. Building it takes some minutes the first time. Hold START and Z to come back to the list:

```bash
porpoise samples
```

To play one sample on a GameCube, make a disc image and [start it](console.md#start-it-on-a-gamecube) with [Swiss](glossary.md#swiss). This command writes `games/platformer/out/platformer.iso`:

```bash
porpoise release platformer
```

Lines are lines of Rust code without tests.

## Showcases

These three show what a GameCube can do. Each has a repository of its own, so `porpoise samples` does not play them. You can also [try Cubeaway in your browser](https://gamecube.guide/explore/).

| | What it is | Read it to learn | Lines |
|---|---|---|---|
| [![A manta over an island world that is rolled up into a tube](pictures/samples/sunfold.png)](https://github.com/PorpoiseGC/demo-sunfold) | <a id="sunfold"></a>**[Sunfold](https://github.com/PorpoiseGC/demo-sunfold)**<br>Fly as a manta over three planets that roll up around you, find gems in their caves, and share the screen with a second player | [Custom graphics](graphics-chip.md), a large world, split screen, sounds with a position. Its page has a small sample for each technique | 21000 |
| [![A GameCube with an open lid](pictures/samples/console-explorer.png)](https://github.com/PorpoiseGC/cubeaway/tree/main/console-rust) | <a id="cubeaway"></a>**[Cubeaway](https://github.com/PorpoiseGC/cubeaway/tree/main/console-rust)**<br>Turn a GameCube, open its lid and take it apart | A model with more than 80 parts, showing less detail at a distance, menus of its own | 3100 |
| [![A ruined garden at night, and a round glass that shows it in the sun of 1902](pictures/samples/keepers-glass.png)](https://github.com/PorpoiseGC/demo-keepers-glass) | <a id="keepers-glass"></a>**[The Keeper's Glass](https://github.com/PorpoiseGC/demo-keepers-glass)**<br>Solve puzzles in two times, and go back to help yourself | Two worlds in one frame, going back in time, baked light. Its page has a small sample for each technique | 10600 |

## Small programs

| | What it is | Read it to learn | Lines |
|---|---|---|---|
| [![A blue ship among falling stars and rocks](pictures/samples/star-catcher.png)](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/star-catcher) | **[Star Catcher](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/star-catcher)**<br>Catch stars and avoid rocks | Scenes, sounds, a saved score, [tests](testing.md) | 120 |
| [![A cube](pictures/samples/spinning-cube.png)](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/spinning-cube) | **[Spinning Cube](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/spinning-cube)**<br>Turn a cube with the stick | The least that a [3D](3d.md) program needs | 40 |
| [![A screen with buttons and boxes](pictures/samples/elements.png)](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/elements) | **[Elements](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/elements)**<br>Every tag that a view can have | [Views](views.md), and lines to copy | 100 |
| [![A lamp and the address of a web page](pictures/samples/web-panel.png)](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/web-panel) | **[Web Panel](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/web-panel)**<br>Open a page of the console on your phone, and switch a lamp on the TV | A [web page](files-and-network.md) with a form, and how to test it | 160 |
| [![Four controllers with their buttons and sticks](pictures/samples/controller-tester.png)](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/controller-tester) | **[Controller Tester](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/controller-tester)**<br>See every button, stick and trigger of four controllers | [Four players](controllers.md#support-more-players), shapes, a program that needs no controller | 290 |

## Games

| | What it is | Read it to learn | Lines |
|---|---|---|---|
| [![A hero on a platform with coins](pictures/samples/platformer.png)](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/platformer) | **[Coin Run](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/platformer)**<br>Run, jump, take coins and reach the flag | [Tile maps](tile-maps.md), walls, scrolling, animation | 580 |
| [![A ship among rocks and crystals in space](pictures/samples/comet-courier.png)](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/comet-courier) | **[Comet Courier](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/comet-courier)**<br>Collect ten crystals in time, and avoid the rocks | 3D models, particles, a camera that follows, an options menu | 610 |
| [![A grid with numbers at its edges](pictures/samples/number-puzzles.png)](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/number-puzzles) | **[Number Puzzles](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/number-puzzles)**<br>Find six images with the help of numbers | A cursor on a grid, small text, saving a list | 680 |
| [![A dark cellar seen from the eyes of the player](pictures/samples/maze-shooter.png)](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/maze-shooter) | **[Maze Shooter](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/maze-shooter)**<br>Find the key in a cellar full of slimes, and get out | [3D](3d.md) walls from a text file, fog, flat images in a 3D world | 730 |
| [![Hills made of blocks](pictures/samples/block-world.png)](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/block-world) | **[Block World](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/block-world)**<br>Walk through a world of blocks, dig and build | Meshes that the game makes, a large world in little memory | 870 |
| [![A pinball table with a harbor](pictures/samples/pinball.png)](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/pinball) | **[Storm Harbour](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/pinball)**<br>Bring six ships home on a pinball table | A [package](rust.md#use-a-package-from-cratesio) for physics, and rules with many parts | 1400 |

## Tools

| | What it is | Read it to learn | Lines |
|---|---|---|---|
| [![A list of saves on two memory cards](pictures/samples/card-manager.png)](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/card-manager) | **[Card Manager](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/card-manager)**<br>Copy and delete the saves on both memory cards | Long lists, asking before a delete, tests with a broken card | 350 |
| [![A green pattern of large pixels](pictures/samples/chip-8.png)](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/chip-8) | **[CHIP-8](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/chip-8)**<br>Run programs for a small imaginary computer from the 1970s | An image that the game paints, choosing a file, an emulator | 600 |
| [![A song that plays, with its loudness](pictures/samples/music-player.png)](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/music-player) | **[Music Player](https://github.com/PorpoiseGC/porpoise-samples/tree/main/games/music-player)**<br>Play WAV files from an SD card | Large files, folders, [sound that you make](sound.md#sound-that-you-make) | 640 |

Each folder has a `README.md` with the controls and things to try. Most also have a `NOTES.md`, which says what was hard to build and what is untested.
