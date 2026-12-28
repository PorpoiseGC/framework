# Where the art comes from

Every picture, model, song and sound was made for Porpoise by a script, and the script is here. Nothing was taken from another game, from a collection or from a picture service. Running each script again gives the same files, byte for byte; that was checked on 2026-12-28.

| Program | Made by |
|---|---|
| Block World, Card Manager, Comet Courier, Controller Tester, Maze Shooter, Music Player, Number Puzzles, Storm Harbour, Coin Run, Star Catcher, Web Panel | `art.py` in its folder. Run it with `porpoise run art.py` |
| CHIP-8 | `make_programs.py` writes its two programs, and its beep |
| Comet Courier's sky and Music Player's songs | `card.py` in their folders, for the SD card |
| Elements | the star of Star Catcher and a sound of Number Puzzles |
| Launcher | a sound of Number Puzzles, and Porpoise's own mark |
| Spinning Cube | the cube is eight corners, written by hand |
| Card Check, a test | an icon with the same star, drawn with the same tools |
| `template` and `docs/assets` | copies from Star Catcher and Comet Courier |

**Two things are different.** The letters are [Roboto](../crates/porpoise/fonts/OFL.txt). [Cubeaway](https://github.com/PorpoiseGC/cubeaway/tree/main/console-rust) is in a repo of its own, with its shapes, music and letters, and some of the shapes there are under GPL-2.0-only, so a finished Cubeaway is too.

The folder `docs/pictures` and each `picture.png` show the programs themselves, as Dolphin drew them.
