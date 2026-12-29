# What we learned

Ideas that turned out wrong, and traps that cost time. Newest last. Each says what we thought, what is true, and what Porpoise does now.

## The two languages do not agree on returned structs

We let C functions return small structs to Rust. The values came out wrong, because the two compilers place them differently on this chip. Now C fills in what a pointer points at.

## `no_std` does not have to be in each game

We thought every game had to start with `#![no_std]`. The build adds it for the console only, so tests on the Mac have the whole standard library and a game has one line less.

## Letters with dark edges

Letters were stored with colour and how solid they are, and smoothing mixed in the black around them. Now a letter only says how solid each dot is, and the colour comes from the drawing.

## A picture can be cleared wrongly by the last thing drawn

The clear that happens while a finished picture is copied obeys the depth switches. After a flat drawing they are off, and the next picture kept old depths. Porpoise switches them on before each copy.

## Log lines vanish while a card works

In Dolphin the log goes over the same wires as the memory card and the SD card. Lines written meanwhile are lost, and test scripts waited for ever. Porpoise keeps lines until the card is quiet.

## A larger save cannot simply grow

A file on a memory card has a fixed size, and we planned to write a new file and give it the old name. libogc2 has no function to rename one. A save that outgrows its file goes into a second one, and only then is the first deleted.

## The network library is smaller than it looks

libbba has no `net_poll` and no name lookup. Porpoise uses `net_select`, and `fetch` only takes addresses in numbers for now.

## Music took the voice of a stream

`play` could use all voices, also the one that belongs to `Stream`. It now leaves that one alone.

## Same numbers in two languages drift apart

While Porpoise was tidied, Rust began to send 0, 1 and 2 for list, copy and delete while C still waited for 10 and 11, and took anything else for delete. It was found by reading, before it ran on a card. Both sides now have named numbers in the same order.

## Dense code is not short code

The first version of Porpoise had few lines because each held a lot. Formatted the usual way it was half as long again, and only then was it clear which functions did three things. Count lines after formatting, or not at all.

## Dolphin has something at the usual place for a loader

Homebrew returns to a menu by jumping to 0x80001800, where the menu left a small loader, and libogc2 does this by itself when it finds the word STUBHAXX there. Our loader was at that place, and each start of a program closed Dolphin without a message. Dolphin puts that word there itself, and takes a jump to that address as a wish to stop. Our loader now lives at 0x80001900.

## Leaving a program is harder than starting one

Three things went wrong between two programs. An interrupt could call the old program while the new one was written over it. The drive could still be busy with a file. And whoever kept holding START and Z restarted the launcher for ever. The loader now works without interrupts and first waits for the drive, and buttons that are down at the start do not count.

## An open file on a memory card forgets how long it is

The card manager copied only the first 8 KB of larger saves and said that all was well. libogc2 counts `file.len` down while it reads, so a loop that ends at `file.len` ends early. Porpoise keeps the length from before. A test that compares a whole copy found it; a test that looks for the name in the list had passed.

## Meshes with touching edges showed gaps

Corners are stored as whole numbers with a scale for each mesh. Two neighbours with different scales rounded the same edge to different places, and the sky shone through. Scales are now powers of two, so both round alike.

## A test can be wrong about sound

The check of the music player laid a recording over the song and found it 16% different after a jump. The sound was right: a steady tone looks the same one wave later, and the check had settled two waves off. It compares the places next to its first guess now, over the whole stretch.

## Letters are not free

Three sizes of letters with accents made each program 17 blocks larger. Accents are now only in the small sizes, where whole sentences are written, and the large ones show the plain letter.

## A physics package is a large guest

Pinball uses rapier and is 2.2 MB, far more than a memory card usually has free. A table with a ball, two flippers and three bumpers can be done in about 120 lines of our own, for about an eighth of the work. A package is right when many things push each other, and `perf` tells what it costs.

## Wishes come true faster when they are written down

Each of the ten programs has a list of lines its author wished for. More than thirty were the same few things under other names: words beside a row, a list that scrolls, a second controller in tests. Porpoise has most of them now, and several games lost a file by it.

## A game that holds still can be compared

A script presses buttons in the Mac's time and the game moves in its own, so no two runs showed the same picture, and only a person could say whether a picture was right. A game can now hold after each press. Work beside the game, such as a card, takes no time in it either. The pictures are then the same to the last dot in every run.

## A check must be seen to fail

The first try of `porpoise check` passed every program, also with Porpoise broken on purpose: the line that hands new pictures to the graphics chip was taken out, but the two programs we tried make no pictures while they run. The maze and the CHIP-8 machine do, and there it showed at once: 39% and 12% of the picture was wrong, and normal Dolphin had said nothing.

## One word can bring 21 KB

C's `snprintf` can write decimal numbers, so every program carried that code, although no C here uses it and Rust writes its own. A release now takes the version without decimals. It made each program 21 KB smaller, and brought Comet Courier under 150 blocks.

## The TV shows memory, also when that is overwritten

The picture on the TV is read from memory all the time. When one program is written over another, it is also written over the old program's pictures, and the TV showed that as coloured noise for the eight seconds that the console explorer takes to load. Now the last picture is copied near the end of the memory, where no program reaches, and the loader draws in it.

No recording of Dolphin showed this, because it saves no pictures while a program only writes to memory. Photographs of its window did. So when somebody sees something that the scripts do not, look at the window.

## Let a simple player loose on a level

Storm Harbour looked finished, and then a player of twenty lines played it for twenty minutes in a second. It crossed the bridge once, came to rest on a buoy, and lost nearly every ball on the right. A test keeps all three from coming back.

## What one program leaves behind can stop the next

The first player went from the web panel to the console explorer and back, and the TV stayed black. The explorer had nothing to do with it. A phone still had the page open and went on calling, and the network adapter asked the console for attention. The launcher does not know what a network adapter is, so it never answered, and the adapter never stopped asking.

Dozens of runs without a network had all been fine. It showed at once when a pretend phone called during the whole run. So before one program starts another, it now tells every chip to be quiet, and the network adapter most of all.

## Test with the settings that people have

Our scripts start Dolphin with settings that keep each picture in the console's memory. Dolphin's own settings do not: they write a loud purple there and keep the picture on the graphics card. The loading screen draws over the last picture, so the first player saw purple and our scripts never did. `porpoise dev` and `porpoise samples` now set this too, and Porpoise takes that purple for black.

## Code from a macro needs lines of its own

The first view files worked, and every mistake in one was shown at `view_file!` in the Rust file, with no word about the line. Rust gives code from a macro no other place. So the macro now writes the code of a view into a file, and each line of it ends with the line of the view it came from. The compiler shows that file, and `tool/messages.py` turns the message back into the view and the line that the person wrote.

Sixteen wrong views are built by `tool/check_views.py`, because a message that helps is a feature and can break like any other.

## Know a button by its name, not by its number

The focus was first kept as a number: the third button. When a door before it was unlocked, or a row came in above it, the third button was another one, and A pressed the wrong thing. Now each button is known by the place in the program that names it. The sample `elements` found this in a minute, and no test had thought of it.

## Let the program play itself

Scripts in Python play a game from outside: they press a button of a pretend controller and wait until the screen says something. They cannot start in the middle, or look at the score. The question was how a test on the Mac could reach into a game in Dolphin. The answer was to put the test there too. A test is only a function, and its `wait(60)` shows sixty pictures. So `start(Play { score: 12, .. })` is the same line as on the Mac, and nothing is translated.

As a trial, the 116 ordinary tests of nine programs ran in Dolphin without another change to them, and all passed. So the pretend console on the Mac is a good one, and most tests can stay there, where they take a second.

## Saving pictures is what takes the time

Dolphin wrote each picture of a test into a file, and that took 87% of the time: 13.8 seconds with it and 1.8 without. Now the tests run without it, and only those that compare a picture, or that failed, run once more.

## Play it slowly too

Rumble and the repeat of a held stick were documented in updates, and counted in pictures. Both are the same in a game that is fast enough, and all of ours are. In a game with thirty pictures a second, rumble lasted twice as long and menus crawled. The tests could not see it, because they show a picture for every update. `tool/check_console.py` now plays a program that is slow on purpose.

The first repair had a fault of its own: at half strength the motor is on in every second step, and with two steps in a picture it was always on or never. So the time counts in updates, and the motor changes once in a picture.

## A console has a lid and a Reset button

Nobody presses Reset in Dolphin, so nobody noticed that it did nothing. And whoever opened the lid while a file was read stopped the memory card as well, because the disc drive and the cards shared one lock. Each now has its own. Dolphin can do both: it presses Reset when B, X and START are held for three seconds, and it opens the lid when the program tells the drive to let the disc go.

## Save, and then leave

`save` followed by `quit()` lost the save, because writing starts when the update is over. Everything that ends a program now waits for the card first.

## An interrupt is no place for a function that somebody may have replaced

Presses are now collected in the interrupt after each picture of the TV. The library's function is safe there. But in development gcdev puts its own around it, and that one tells the Mac about the first controller, over the network. An interrupt cannot wait for a network, so the game stood still before its first picture. Only `tool/check_live.py` could see it, because only that one uses the network.
