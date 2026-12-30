# What is in the box

Everything here works after `use porpoise::prelude::*;`. There is nothing to set up, nothing to wire together and no engine to learn first.

## For every program

| | |
|---|---|
| [Changes while it runs](live.md) | Save the file, and the running game has the change about a second later. You stay where you were in the game |
| [Scenes](scenes.md) | A title, the game, a pause menu on top. `go`, `open`, `close` and `fade_to` move between them |
| [Views](views.md) | Whole screens from tags and classes, as in Blade and Tailwind. The controller finds its way between the buttons by itself |
| [Menus](menus.md) | One line of code is one row: buttons, switches, choices, sliders. They scroll, repeat and remember |
| [Words](words.md) | Three sizes of letters, with accents. Centred, cut to fit, or as a paragraph |
| [Saving](saving.md) | `save("best", 12)` and `load("best", 0)`. The memory card, its errors and what to tell the player are taken care of |
| [Controllers](controllers.md) | Four of them, with a dead zone that suits worn sticks, and rumble that always stops |
| [Sound](sound.md) | Effects, music that repeats, layers in step with each other, and sound that you make while it plays |
| [Assets](assets.md) | Put `ship.png` in a folder, and `SHIP` is there to draw. The same for sounds, models and text |

## For games

| | |
|---|---|
| [Pictures](pictures.md) | Turn, tint, fade, mirror and glow. Sheets with frames, sparks, and pictures that the game paints |
| [Levels from text](levels.md) | Each letter of a text file is a square. A box slides along the walls, and you hear which side it touched |
| [Movement that feels right](motion.md) | `follow`, `lerp`, `smoothstep` and `ease_out_back`. All are one word |
| [Worlds with depth](worlds.md) | Models, lamps, fog, metal, see-through parts, things made of parts, smooth edges, and shapes that the game builds |
| [Assets from your own code](making-assets.md) | Shapes, flags that wave, letters and sounds that the build calculates |

## For tools

| | |
|---|---|
| [Files on an SD card](apps.md#files-on-an-sd-card) | Read and write beside the program, so the picture never waits |
| [Whole memory cards](apps.md#the-files-on-a-memory-card) | List, copy and delete the saves of every game |
| [A page for your phone](apps.md#a-page-that-a-browser-can-open) | The console is a small web server, with forms |
| [Other programs](apps.md#start-another-program) | Start one from the disc, and come back when it ends |

## To know that it works

| | |
|---|---|
| [Tests](testing.md) | `press(A); see("Paused");` in about a second, without an emulator. The card, network and controllers can be missing or broken on purpose |
| [Tests in the real program](dolphin-tests.md) | The same tests in Dolphin, with pictures that must stay the same, and films with sound |
| [Scripts](scripts.md) | Play the real program in Dolphin, and compare its pictures with those you approved |
| [Mistakes that Dolphin forgives](scripts.md#mistakes-that-dolphin-forgives) | One command looks for two kinds of them |
| [Budgets](scripts.md#what-a-picture-costs) | What each picture costs, and an error when it is too much |

## What it does without being asked

Some of the work is only noticed when it is missing.

- The game runs at the same speed on a TV with 50 pictures a second as on one with 60.
- Pictures that lie beside each other on a sheet go to the graphics chip in one piece. So do words and boxes.
- Parts of a model that face away or lie outside the picture are left out.
- Sounds are packed to about a quarter of their size.
- A save is written beside the old one when it grows, so the old one is whole until the new one is.
- When the memory card is missing or full, the player reads it in a line at the bottom.
- When a file is read from the disc and its lid is open, the player reads what to do, and the game goes on meanwhile.
- The Reset button ends the program properly: rumble stops, a save is finished first, and a program from the launcher goes back there.
- When the controller is pulled out, the player reads that too.
- A stick that rests a little off its middle does not move anything.
- START and Z together go back to where the program was started from.
- When your code breaks during `porpoise dev`, the TV shows the file and the line, and waits for the repair.

All of this can be looked up, function by function, in the [API reference](api/README.md). To see it all at work, play the [sample programs](samples.md).
