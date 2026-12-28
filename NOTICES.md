# Notices

Porpoise is under the [MIT licence](LICENSE). It stands on work by others, which keeps its own terms.

## In this repository

| What | Where | Terms |
|---|---|---|
| Roboto, the letters on the TV, by the Roboto Project Authors | `crates/porpoise/fonts/Roboto-Regular.ttf` | [SIL Open Font License 1.1](crates/porpoise/fonts/OFL.txt) |
| The runtime of [gcdev](https://github.com/PorpoiseGC/gcdev), with additions | `crates/porpoise/engine/gcdev.c`, `gcdev.h` and `gcdev.mk` | MIT, by the same author |

All other code, pictures, models and sounds were made for Porpoise. [Where the art comes from](docs/art.md) has the list.

## In every program that you make

These become a part of the finished program, so their terms go along when you give it to somebody.

| What | Terms |
|---|---|
| [libogc2](https://github.com/extremscorner/libogc2), which speaks to the console | [its own licence](licences/libogc2.txt), and [a second one](licences/libogc2-rtems.txt) for the parts from RTEMS. The second asks for its text in the documents of a program |
| lwIP, in libogc2, only in programs that use the network | [BSD, with three clauses](licences/lwip.txt). It asks for its text too |
| libdvm with its FAT driver, only in programs that read an SD card | [Zope Public License 2.1](licences/libdvm.txt) |
| The C library and the start-up code of devkitPPC | [newlib's collection](licences/newlib.txt), mostly BSD-like, and for the compiler's own part GPL with an exception that leaves your program free. *We have not checked which lines of that collection apply* |
| The Rust core library, and `libm` in it | MIT or Apache-2.0, and MIT |
| Roboto, as pictures of its letters | SIL Open Font License 1.1 |

The simple way: put a copy of this file and of the folder `licences` beside your program.

## Only while a program is built

`porpoise-build` uses `fontdue` and `png` with what they need. All of it is under MIT, Apache-2.0, Zlib or 0BSD, and none of it is in the finished program. A package that you add yourself has its own terms: Storm Harbour, for example, contains rapier2d, which is under Apache-2.0.
