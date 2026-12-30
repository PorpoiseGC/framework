# C code in a game

Use a C library, or C code of your own, in a game in Rust. Most games need none: [custom graphics](graphics-chip.md), sound that you make and work in the background are possible in Rust.

C code is worth it for these reasons:

- **The code exists already in C,** such as a decoder or a physics library that you do not want to write again.
- **The function exists only in a C header.** Rust cannot call a macro or a `static inline` function of libogc2.
- **The code must run in an interrupt,** or in a thread of its own at the border of the hardware.
- **You need the two-at-a-time decimal numbers of the processor** (paired singles). Rust has no names for them, and C has.

C is not faster than Rust for ordinary calculations.

## Call a function of libogc2

Every program is linked with [libogc2](glossary.md#libogc2) and the C library. Say what the function looks like, and call it:

```rust,ignore
unsafe extern "C" {
    fn SYS_GetFontEncoding() -> u32;
}
```

## Add C files of your own

Put the files in a folder `c`, beside `src`. `porpoise build` compiles every `.c` file in it, and links it with your game:

```c
/* c/wave.c */
#include <gccore.h>

float wave_height(float x, float time)
{
	return x * 0.5f + time;
}
```

```rust,ignore
unsafe extern "C" {
    fn wave_height(x: f32, time: f32) -> f32;
}

fn height(x: f32, time: f32) -> f32 {
    unsafe { wave_height(x, time) }
}
```

C can also call Rust: give it an `extern "C" fn` as a pointer. After you change a C file, build again. `porpoise dev` puts only new Rust code into a running game.

Follow these rules:

- **Never return a struct from C, and never pass one by value.** The two compilers do it differently. Give C a pointer to fill in.
- **Do not draw from C outside of `gx::draw`.** Porpoise remembers the settings of the chip, and sends only what differs.
- **Do not wait in C.** A wait for a card or a disc stops the whole game.
- **Begin each name with the name of your game or library.** All C code shares one list of names, also with Porpoise's engine. Those names start with `eng_`.

## Test a game with C code

Tests on your computer do not have the C files. Give those tests a Rust version of each function:

```rust,ignore
#[cfg(target_os = "none")]
fn height(x: f32, time: f32) -> f32 {
    unsafe { wave_height(x, time) }
}

#[cfg(not(target_os = "none"))]
fn height(x: f32, time: f32) -> f32 {
    x * 0.5 + time
}
```

A test with [`in_dolphin`](testing.md#test-the-real-program-in-dolphin) runs the real C code.
