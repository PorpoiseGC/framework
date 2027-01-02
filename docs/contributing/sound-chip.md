# The program on the sound chip

Change how Porpoise mixes sound, or run a program of your own on the sound chip beside it. To play sounds in a game, read [Sound and music](../sound.md).

The sound chip (DSP) is a second processor with 8 KB of memory for a program and 8 KB for data. It reads samples from [sound memory](../glossary.md#sound-memory) and unpacks ADPCM by itself. Porpoise's program mixes all sounds there, so the main processor stays free for the game.

| File in `crates/porpoise/engine` | What it does |
|---|---|
| `chip/mixer.dsp.s` | The program, in the assembly language of the chip |
| `chip_program.h` | The assembled program, which `tool/chip_program.py` makes |
| `chip.c` | Tells the program what to mix, and measures its time |
| `sound.c` | Has a thread that asks for each block, and plays the finished ones |
| `sound_memory.c`, `tracks.c`, `stream.c` | Hold samples in sound memory, read long music, and take samples from the game |

`engine.h` lists the C functions that the Rust code calls, such as `eng_play`. They are not a public API, and can change in any version.

## How a block is mixed

A block is 256 samples for each side, or 5.3 ms at 48,000 samples a second. Up to four finished blocks wait to be played.

1. `chip_mix` writes a `Record` for each channel and one `Head`, and sends the chip two mails: `0xFACE0001` and the address of the `Head`.
2. The program copies the `Head` and one `Record` at a time into its data memory.
3. For each channel, it reads the samples, changes the pitch and applies the low-pass. It adds the result to the left side, the right side and the echo.
4. It adds the echo, and applies the volume and the low-pass of `all_sounds`. Then it adds the music and the [stream](../sound.md#sound-that-you-make).
5. The limiter lowers the volume before a peak. For this, each block waits in main memory until the next block is mixed, which delays all sound by 5.3 ms.
6. It writes the finished block to main memory. It also writes the changed half of each `Record` and of the `Head` back, such as the position in a sound.
7. It sends the mail `0xDCD10002`. The library [libogc2](../glossary.md#libogc2) then calls `is_done`, and answers whether another program needs the chip.

The program keeps nothing in the chip between two blocks. So another program can use the chip in between, for example the one that unlocks a memory card.

## If a block stops

The mixer gives the chip a quarter of a second to take the two words. If a reply stays unread, the mixer calls the library's interrupt handler. If the chip stays silent for two checks, the mixer can reload its program only when it owns the chip alone and no transfer is running. The library waits for boot messages on the mixer thread, below the priority of the game.

The chip marks each channel as it writes it back, then marks the head. After a reload, the mixer discards the interrupted block. It drops an unfinished one-shot sound, starts a loop again or moves both sides of a music track to the next saved header after the interrupted samples. The headers take 4 KB per track, 16 KB in all. A replacement sound in the same slot keeps playing.

Run `python3 tool/check_console.py once mailbox music stall recovery` to hear the next sound in Dolphin's recordings.

## Change the program

1. Edit `chip/mixer.dsp.s`. If you change the layout of a voice or of the head, change `Record` or `Head` in `chip.c` in the same way.
2. Assemble the program with Docker:

   ```bash
   python3 tool/chip_program.py
   ```

3. If a voice takes more or less time, count the steps again. Update the function `cost` in `src/sound/mod.rs`, and `STEPS_AT_LEAST` and `STEPS_ECHO` in `chip.c`. Porpoise [limits the sounds](../sound.md#when-there-are-too-many-sounds) with these numbers.
4. Measure what the chip plays:

   ```bash
   python3 tool/check_console.py sound
   ```

5. Commit `mixer.dsp.s` and `chip_program.h` together.

Test only with [Dolphin](../glossary.md#dolphin)'s LLE engine, which `porpoise` chooses for you. Dolphin's default engine does not run the program.

## Run a program of your own

A game can run its own program on the chip while Porpoise plays sound. The chip is good at repeating the same multiplications over many 16-bit numbers. For example, a program can:

- unpack a sound format that Porpoise does not know.
- calculate sound, such as an instrument or an effect.
- analyze sound, for example for a display that follows the music.

Most games do not need this. The chip has little memory, has no decimal numbers, and must copy all data in and out. Measure first whether the main processor is too slow.

Porpoise has no function for it. Use `DSP_AddTask` from libogc2, which shares the chip between programs:

1. Write the program so that it follows the mails of libogc2: `0xDCD10000` when it starts, and `0xDCD10003` when it ends. Then it must answer the mail that hands the chip to the next program, as `hand_over` in `mixer.dsp.s` does.
2. Do not call `DSP_Init` or `DSP_Reset`. Porpoise has started the chip already.
3. Fill a `dsptask_t` in C, and call `DSP_AddTask` after the first scene has started.
4. Compile the C file with the compiler in the `ghcr.io/extremscorner/libogc2` image, and make a library `libmine.a`. Porpoise compiles only its own C files.
5. Link the library in the `build.rs` of the game. Tests run on your computer, so link it only for the console:

   ```rust,ignore
   if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "none" {
       println!("cargo::rustc-link-search=native={}/c", std::env::var("CARGO_MANIFEST_DIR").unwrap());
       println!("cargo::rustc-link-lib=static=mine");
   }
   ```

6. Declare your C functions in Rust with `unsafe extern "C"`, and call them.

**Keep each run short.** Your program gets the chip between two blocks, and Porpoise cannot mix until it ends. Four blocks last 21 ms, so stay well below that. `chip_load().late` counts the blocks that came too late.
