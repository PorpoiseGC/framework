<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Other programs

Starting other programs from the disc, for a launcher. `porpoise disc` makes one.

From [`crates/porpoise/src/storage/programs.rs`](../../crates/porpoise/src/storage/programs.rs).

## `start_program`

Ends this program and starts another one, such as "programs/pinball/program.dol". That one comes back here when it ends, or when START and Z are held in it. It only returns when there is no such program.

```rust,ignore
fn start_program(path: &str)
```

## `last_program`

The program that ran before this one, or nothing.

```rust,ignore
fn last_program() -> String
```
