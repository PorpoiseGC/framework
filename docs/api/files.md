<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Files on an SD card

Files on an SD card. Reading goes on beside the game: ask for a file, and look for the answer in later updates.

From [`crates/porpoise/src/storage/files.rs`](../../crates/porpoise/src/storage/files.rs).

## `FileError`

Why there is no file, or why it could not be written.

```rust,ignore
enum FileError {
    NoCard,
    NotFound,
    Failed,
    /// Nothing more fits on the card.
    StorageFull,
    /// Only for copies between memory cards.
    AlreadyExists,
}
```

### `message`

A sentence for the player. Write your own where you can say more.

```rust,ignore
fn message(self) -> &'static str
```

## `Pending`

An answer on its way: bytes for a file, names for a folder. Dropping it is fine at any time.

### `take`

The answer, once: `None` while it is still busy, and after it was taken.

```rust,ignore
fn take(&mut self) -> Option<Result<T, FileError>>
```

### `is_busy`

Whether the answer is still on its way.

```rust,ignore
fn is_busy(&self) -> bool
```

## `read_file`

Starts reading: `self.level = read_file("levels/one.txt");`

```rust,ignore
fn read_file(path: &str) -> Pending
```

## `read_part`

Starts reading only a part of a file, for one that is too large for memory.

```rust,ignore
fn read_part(path: &str, from: u32, bytes: u32) -> Pending
```

## `read_folder`

Starts reading the names in a folder. Folders end in `/`.

```rust,ignore
fn read_folder(path: &str) -> Pending<Vec<String>>
```

## `write_file`

Starts writing. The old file stays whole until the new one is.

```rust,ignore
fn write_file(path: &str, data: &[u8]) -> Pending<()>
```
