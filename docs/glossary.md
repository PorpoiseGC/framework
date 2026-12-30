# Glossary

Look up a word from these docs. The first table has common words of consoles and graphics. The second has the words and names that Porpoise uses in its own way.

## Consoles and graphics

| Term | What it means | Elsewhere called | Read more |
|---|---|---|---|
| <a id="alpha"></a>alpha | How opaque a color or a pixel is, from transparent to opaque. | opacity | [Drawing](drawing.md) |
| <a id="block"></a>block | The unit of space on a memory card, 8 KB. | | [Saving](saving.md#when-the-card-is-missing-or-full) |
| <a id="broadband-adapter"></a>broadband adapter | The network adapter that plugs into a GameCube. | BBA | [Files and network](files-and-network.md#a-page-that-a-browser-can-open) |
| <a id="cache"></a>cache | Fast memory inside the processor. The graphics chip cannot read it, so new data must be written out to main memory first. | | [Scripts](scripts.md#mistakes-that-dolphin-forgives) |
| <a id="dead-zone"></a>dead zone | Small stick movements that count as 0, because a worn stick does not rest exactly in the middle. | | [Controllers](controllers.md#move-with-a-stick) |
| <a id="dol"></a>`.dol` | A GameCube program in one file, as an `.exe` is for Windows. | executable | [On the console](console.md) |
| <a id="dolphin"></a>Dolphin | A program for your computer that runs GameCube programs. | emulator | [Dolphin's website](https://dolphin-emu.org) |
| <a id="frame"></a>frame | One image on the TV. A TV shows 50 or 60 of them a second. | | [Scenes](scenes.md) |
| <a id="homebrew"></a>homebrew | Programs for a console that its maker did not approve, such as yours. | | [On the console](console.md) |
| <a id="libogc2"></a>libogc2 | The C library that Porpoise uses to talk to the console. | SDK | [libogc2 on GitHub](https://github.com/extremscorner/libogc2) |
| <a id="mesh"></a>mesh | The surface of a 3D shape, made of triangles. | geometry | [3D](3d.md) |
| <a id="overdraw"></a>overdraw | Drawing the same pixel several times in one frame. It costs time without showing more. | fill rate problem | [Scripts](scripts.md) |
| <a id="sample"></a>sample | One measured value of a sound wave. A second of sound has thousands. A *sample program* is something else: an example. | | [Sound](sound.md#sound-that-you-make) |
| <a id="sprite-sheet"></a>sprite sheet | One image that holds several smaller ones. Porpoise also puts your small images on sheets by itself, which makes drawing faster. | texture atlas | [Drawing](drawing.md) |
| <a id="swiss"></a>Swiss | A homebrew program that starts `.dol` files on a real console, for example from an SD card. | loader | [Swiss on GitHub](https://github.com/emukidid/swiss-gc) |
| <a id="texture"></a>texture | An image on the surface of a 3D model. | | [3D](3d.md) |
| <a id="vertex"></a>vertex | A corner of a triangle in a model. In `gcdev.toml` the limit for them is called `all_vertices`. | corner | [Scripts](scripts.md) |

## Words and names in Porpoise

| Name | What it means | Elsewhere called | Read more |
|---|---|---|---|
| <a id="accent"></a>accent color | The color of titles and of the chosen menu row. Set it with `accent`. | theme color, primary color | [Drawing](drawing.md) |
| <a id="asset"></a>asset | A file in the folder `assets`. It gets a name in your code: `ship.png` is `SHIP`. | resource | [Assets](assets.md) |
| <a id="budget"></a>budget | The most that one frame may cost. `porpoise perf` fails above it. | performance budget | [Scripts](scripts.md) |
| <a id="flow"></a>flow | A Python script that plays your game in Dolphin and takes screenshots. It is in the folder `flows`. | end-to-end test | [Scripts](scripts.md) |
| <a id="follow"></a>`follow` | Moves a number towards a goal, fast when it is far away and slowly when it is near. | smoothing, damping | [Movement](movement.md#move-towards-a-goal) |
| <a id="gcdev"></a>gcdev | The tool that `porpoise` uses to build and to control Dolphin. | | [gcdev on GitHub](https://github.com/PorpoiseGC/gcdev) |
| <a id="grid"></a>`Grid` | A level or a board made of equal squares, often read from a text file. | tile map | [Tile maps](tile-maps.md) |
| <a id="in-dolphin"></a>`in_dolphin` | Marks a test that plays the real program in Dolphin. Other tests run on your computer with a simulated console. | integration test | [Tests](testing.md) |
| <a id="it"></a>`it!` | Defines a test. Its name is a sentence. | `it` in Pest and Jest | [Tests](testing.md) |
| <a id="reading"></a>`Pending` | The result of work in the background, such as a file that is still loading. Call `take` on it in each update. | promise, future | [Files and network](files-and-network.md) |
| <a id="reference-image"></a>reference image | A screenshot that you approved. A test compares the screen with it. | snapshot | [Tests](testing.md) |
| <a id="scene"></a>scene | One screen of a game, such as a title, a level or a pause menu. | screen, state, page | [Scenes](scenes.md) |
| <a id="see"></a>`see`, `hear` | Fail a test when a text is not on the screen, or a sound was not played. | `assertSee` in Laravel | [Tests](testing.md) |
| <a id="still"></a>`pause_after` | A setting for a flow: the game pauses after each press, so that every run gives the same screenshots. | | [Scripts](scripts.md) |
| <a id="update"></a>update | One step of game time, 1/60 of a second. Porpoise calls `update` of the open scene for each step, even when the TV shows fewer frames. | tick, fixed timestep | [Scenes](scenes.md) |
| <a id="view"></a>view | A screen described with tags and classes. | Blade template with Tailwind classes | [Views](views.md) |
