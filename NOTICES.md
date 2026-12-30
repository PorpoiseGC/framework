# Notices

Porpoise is under the [MIT license](LICENSE). It contains work by others, which keeps its own terms.

## When you share your program

Put a copy of this file and of the folder `licences` beside your program. These parts are inside every finished program, or in the programs that the table names:

| What | Terms |
|---|---|
| [libogc2](https://github.com/extremscorner/libogc2), the library that talks to the console | [its own license](licences/libogc2.txt), and [a second one](licences/libogc2-rtems.txt) for the parts from RTEMS. The second asks for its text in the documents of a program |
| lwIP, in libogc2, only in programs that use the network | [BSD, with three clauses](licences/lwip.txt). It asks for its text too |
| libdvm with its FAT driver, only in programs that read an SD card | [Zope Public License 2.1](licences/libdvm.txt) |
| The C library and the start-up code of devkitPPC | [newlib's collection](licences/newlib.txt), mostly BSD-like. The compiler's own part is under the GPL, with an exception that leaves your program free. *Nobody has checked which lines of that collection apply* |
| The Rust core library, and `libm` in it | MIT or Apache-2.0, and MIT |
| Roboto, as images of its characters | [SIL Open Font License 1.1](crates/porpoise/fonts/OFL.txt) |

A package that you add yourself has its own terms.

## In this repository

| What | Where | Terms |
|---|---|---|
| Roboto, the font on the TV, by the Roboto Project Authors | `crates/porpoise/fonts/Roboto-Regular.ttf` | [SIL Open Font License 1.1](crates/porpoise/fonts/OFL.txt) |
| The runtime of [gcdev](https://github.com/PorpoiseGC/gcdev), with additions | `crates/porpoise/engine/gcdev.c`, `gcdev.h` and `gcdev.mk` | MIT, by the same author |

All other code was written for Porpoise.

## Art and sounds

Every image, model, song and sound was made for Porpoise. Nothing comes from another game, a collection or an image service.

| Where | Made by |
|---|---|
| Most programs in [porpoise-samples](https://github.com/PorpoiseGC/porpoise-samples) | `art.py` in the folder of the program. `porpoise run art.py` makes the files again |
| CHIP-8 | `make_programs.py`, which writes its two programs and its beep |
| The sky of Comet Courier and the songs of Music Player | `card.py` in their folders, for the SD card |
| Elements and Launcher | files from Star Catcher and Number Puzzles, and Porpoise's own logo |
| Spinning Cube | eight corners, written by hand |
| `checks` | an icon with the star of Star Catcher |
| `template` and `docs/assets` | files from Star Catcher and Comet Courier |
| `docs/pictures`, and `picture.png` of each sample | screenshots from Dolphin |

Two samples contain work with other terms:

- [Cubeaway](https://github.com/PorpoiseGC/cubeaway/tree/main/console-rust) is in a repository of its own. Some of its shapes are under GPL-2.0-only, so a finished Cubeaway is too.
- Storm Harbour contains the package rapier2d, which is under Apache-2.0.

## Only while a program is built

`porpoise-build` uses `fontdue` and `png`, with the packages that they need. All of them are under MIT, Apache-2.0, Zlib or 0BSD. None is in the finished program.
