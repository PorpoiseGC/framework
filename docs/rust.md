# Rust on the GameCube

Read the Rust in these docs, split your code into files, use packages, and know what is different on a console. To learn the language, read [the Rust book](https://doc.rust-lang.org/book/).

## Rust for PHP and JavaScript developers

These signs appear in almost every example:

| Rust | What it means |
|---|---|
| `struct Play { score: i32 }` | A class with only its fields. `i32` is a whole number, `f32` a decimal, and `String` a text |
| `impl Play { … }` | The methods of `Play` |
| `impl Scene for Play { … }` | `Play` implements the interface `Scene`. Rust calls an interface a trait |
| `fn default() -> Self` | A function that returns `Self`, the type of the block that it is in. So `Play::default()` returns a new `Play` |
| `#[derive(Default)]` | Writes `default` for you: numbers are 0, `bool` is `false` and lists are empty |
| `&self`, `&mut self` | `$this` or `this`. With `&mut`, the function may change the fields. With `&` alone, it only reads them |
| `for star in &mut self.stars` | Goes through a list, and may change each item |
| `\|star\| star.y > 480.0` | A function without a name, as `star => star.y > 480` in JavaScript |
| `let`, `let mut` | A variable that keeps its value, and one that can change |
| `Some(value)`, `None` | A value or nothing, in place of `null`. `if let Some(file) = found { … }` runs only when there is a value |
| `center!(…)`, `vec![1, 2]` | A name with `!` is a macro: it can take any number of values. `vec!` makes a list |

The last line of a function without `;` is what it returns.

## Split the game into files

A line `mod enemies;` in `src/lib.rs` adds the file `src/enemies.rs`. Start that file with one line:

```rust,ignore
use crate::*;
```

The line brings the names from `lib.rs`, your assets, and Porpoise. Do not add `use porpoise::prelude::*;` there. With both lines, a name that you and Porpoise both use is ambiguous, and the build stops.

If you use only `use crate::*;`, your own name wins. For example, if you name something `START`, write `Button::START` for the button.

## Replace the standard library

The GameCube has no operating system, so the standard library `std` is missing there. Porpoise includes `Vec`, `String`, `Box`, `BTreeMap`, `VecDeque`, `format!` and `vec!`. For the rest, use these:

| Instead of | Write |
|---|---|
| `std::mem`, `std::fmt` and others | `core::mem`, `core::fmt` |
| `HashMap` | `BTreeMap` |
| `println!` | `log!`, which prints in the terminal during `porpoise dev` |
| `std::fs` | [`save` and `load`](saving.md), or [`read_file`](files-and-network.md) |
| `std::time` | [`update_count()` and `every(60)`](scenes.md#do-something-every-second) |
| `x.sin()`, `x.cos()` | `x.sin_degrees()`, `x.cos_degrees()`, with the angle in degrees |
| `rand` | [`random(1, 6)`](movement.md) |
| `std::thread` | Nothing. A game has one thread, and Porpoise loads files in the background |

`porpoise test` does not find a use of `std`, because tests run on your computer. `porpoise dev` and `porpoise build` do.

## Use a package from crates.io

The package must work without the standard library. Its page then says `no_std`. Often you must turn off its default features in `Cargo.toml`:

```toml
[dependencies]
fastrand = { version = "2", default-features = false }
```

Look at the size that `porpoise release` prints before and after. A large package can make a game several times larger. [Storm Harbour](samples.md) uses a physics package, and is about 2.5 MB.

## Mind the memory

The console has 24 MB of main memory for your program, its assets and everything it creates. `memory_left()` returns how many bytes are free:

```rust
log!("{} KB are free", memory_left() / 1024);
```

Reference: [`log!`](api/scenes.md#log)

Create long lists and images in `enter`, not in every `update`. Large music and other files can stay on an [SD card](files-and-network.md), where you read them in parts.

A debug build also keeps up to 4 MB free for new code while the game runs. If your game needs that memory, write `new_code_kb = 1024` at the top of `gcdev.toml`. With 0, `porpoise dev` cannot change the running game any more. A release has no such room.

## Know what stops the game

A list index that is too large and `unwrap()` on `None` stop the game. Use `list.get(3)` and `if let Some(value) = …`, which let you decide what happens.

A number that gets too small or too large for its type stops only a debug build. In a release, it wraps around: a `u32` that is 0 becomes 4294967295 when you subtract 1. Write `lives.saturating_sub(1)` to stop at 0.

## Read bytes from other computers

The GameCube stores the highest byte of a number first (big-endian). Your computer stores the lowest byte first. When you read a binary file, say which order it has:

```rust
let bytes = [0x39, 0x30];
let number = u16::from_le_bytes(bytes); // 12345 on every computer
```

Most file formats from computers, such as WAV, use the lowest byte first: `from_le_bytes`.
