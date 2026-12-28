# What the samples test

The [sample programs](samples.md) are shown on a page of their own. This one is about why they exist.

Play all of them, and the first four, from one disc: `porpoise samples` in the folder of [porpoise-samples](https://github.com/PorpoiseGC/porpoise-samples). Hold START and Z to come back to the list.

Porpoise grows out of real programs. These ten are the kinds of thing people make for the GameCube, each chosen because it leans on a different part. The code and the art are our own.

| Program | What it is | What it tests in Porpoise |
|---|---|---|
| `controller-tester` | shows every button, stick and trigger of four controllers | input for four players, shapes, rumble, a program that handles a missing controller itself |
| `card-manager` | looks at both memory cards, copies and deletes saves | whole cards, long lists, asking before something is lost |
| `music-player` | plays WAV files from an SD card | folders, reading parts of large files, streams, seeking |
| `web-panel` | a page from the console that a phone can open and press buttons on | network, forms, text both ways |
| `chip-8` | an emulator for CHIP-8 | a picture that changes 60 times a second, made sounds, picking a file |
| `platformer` | run and jump through a level drawn as text | tile maps, touching walls, a moving view, animation |
| `number-puzzles` | number puzzles | grids, a cursor, much small text, saving how far you are |
| `pinball` | Storm Harbour: tasks, a bridge, three balls at once, and a table that is a text file | a physics package from crates.io, speed of decimal numbers |
| `maze-shooter` | walk a maze in first person | camera, walls, standing pictures, fog |
| `block-world` | dig and build in a world of blocks | meshes made by the game, memory, much geometry |

`elements` came later. It shows every tag that a [view](views.md) can have, and is a place to copy from.

How to build one: [building-a-program.md](building-a-program.md). It is finished when its tests pass on the Mac, a script plays it in Dolphin, somebody looked at the pictures, it is inside its budget, and its `NOTES.md` says honestly what was awkward.
