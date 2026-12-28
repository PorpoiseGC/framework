# What we learned

Ideas that turned out wrong, and traps that cost time. Newest last. Each says what we thought, what is true, and what the kit does now.

## The two languages do not agree on returned structs

We let C functions return small structs to Rust. The values came out wrong, because the two compilers place them differently on this chip. Now C fills in what a pointer points at.

## `no_std` does not have to be in each game

We thought every game had to start with `#![no_std]`. The build adds it for the console only, so tests on the Mac have the whole standard library and a game has one line less.

## Letters with dark edges

Letters were stored with colour and how solid they are, and smoothing mixed in the black around them. Now a letter only says how solid each dot is, and the colour comes from the drawing.

## A picture can be cleared wrongly by the last thing drawn

The clear that happens while a finished picture is copied obeys the depth switches. After a flat drawing they are off, and the next picture kept old depths. The kit switches them on before each copy.

## Log lines vanish while a card works

In Dolphin the log goes over the same wires as the memory card and the SD card. Lines written meanwhile are lost, and test scripts waited for ever. The kit keeps lines until the card is quiet.

## A larger save cannot simply grow

A file on a memory card has a fixed size, and we planned to write a new file and give it the old name. libogc2 has no function to rename one. A save that outgrows its file goes into a second one, and only then is the first deleted.

## The network library is smaller than it looks

libbba has no `net_poll` and no name lookup. The kit uses `net_select`, and `fetch` only takes addresses in numbers for now.

## Music took the voice of a stream

`play` could use all voices, also the one that belongs to `Stream`. It now leaves that one alone.

## Same numbers in two languages drift apart

While the kit was tidied, Rust began to send 0, 1 and 2 for list, copy and delete while C still waited for 10 and 11, and took anything else for delete. It was found by reading, before it ran on a card. Both sides now have named numbers in the same order.

## Dense code is not short code

The first version of the kit had few lines because each held a lot. Formatted the usual way it was half as long again, and only then was it clear which functions did three things. Count lines after formatting, or not at all.

## Dolphin has something at the usual place for a loader

Homebrew returns to a menu by jumping to 0x80001800, where the menu left a small loader, and libogc2 does this by itself when it finds the word STUBHAXX there. Our loader was at that place, and each start of a program closed Dolphin without a message. Dolphin puts that word there itself, and takes a jump to that address as a wish to stop. Our loader now lives at 0x80001900.

## Leaving a program is harder than starting one

Three things went wrong between two programs. An interrupt could call the old program while the new one was written over it. The drive could still be busy with a file. And whoever kept holding START and Z restarted the launcher for ever. The loader now works without interrupts and first waits for the drive, and buttons that are down at the start do not count.
