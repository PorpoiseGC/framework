<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Files on an SD card

Read and write files on an SD card.

The work happens in the background. Each function returns a [`Pending`](#pending) at once, and you take the result from it in a later update.

Included in `porpoise::prelude`, except for the entries that show a `use` line. New to this? Read [Files and network](../files-and-network.md) first.

| Read and write files |  |
| --- | --- |
| [`read_file`](#read_file) | Starts to read a whole file from the SD card. |
| [`read_part`](#read_part) | Starts to read a part of a file, for a file that is too large for the memory. |
| [`read_folder`](#read_folder) | Starts to read the names in a folder of the SD card, or of the disc. |
| [`write_file`](#write_file) | Starts to write a file on the SD card, and replaces a file with the same name. |

| Wait for the result |  |
| --- | --- |
| [`Pending`](#pending) | The result of work in the background, such as the bytes of a file that is still loading. |
| [`Pending::take`](#pendingtake) | Returns the result once: `None` while the work goes on, and again after you took the result. |
| [`Pending::is_busy`](#pendingis_busy) | Returns `true` until you take the result, also when the result is ready. |
| [`FileError`](#fileerror) | The reason why work with a file, a memory card or the network failed. |
| [`FileError::message`](#fileerrormessage) | Returns a sentence for the player, such as "The card is full". |

## Read and write files

### `read_file`

```rust,ignore
fn read_file(path: &str) -> Pending
```

Starts to read a whole file from the SD card.

`path` starts at the game's own folder. It has the name of the game from `Cargo.toml`, and is next to the `.dol` or `.iso` file. For `games/moon-lander.dol`, `"levels/one.txt"` is `games/moon-lander/levels/one.txt`.

If that file does not exist, Porpoise tries the same path in other places: first in the disc image that the game was started from, then next to the `.dol` or `.iso` file. The root of the SD card comes after these. If the game was started from a disc in the drive, that disc is last.

For a file that is too large for the memory, use `porpoise::files::read_part`.

**Errors**

The result is `NoCard`, `NotFound`, or `Failed` if the card cannot be read or the memory is full.

### `read_part`

```rust,ignore
use porpoise::files::read_part;

fn read_part(path: &str, from: u32, bytes: u32) -> Pending
```

Starts to read a part of a file, for a file that is too large for the memory.

`from` is the first byte, counted from 0. `bytes` is how many to read. The result is shorter where the file ends, and empty after its end.

**Errors**

The errors are those of [`read_file`](#read_file).

### `read_folder`

```rust,ignore
fn read_folder(path: &str) -> Pending<Vec<String>>
```

Starts to read the names in a folder of the SD card, or of the disc.

Porpoise looks in the same places as [`read_file`](#read_file), and lists only the first folder that it finds. `""` is the game's own folder.

The name of a folder inside ends with `/`. Names that start with a dot are left out on the SD card.

**Errors**

The result is `NoCard`, or `NotFound` if there is no such folder.

### `write_file`

```rust,ignore
fn write_file(path: &str, data: &[u8]) -> Pending<()>
```

Starts to write a file on the SD card, and replaces a file with the same name.

`path` starts at the game's own folder, as in [`read_file`](#read_file). Porpoise creates the folders that are missing. It cannot write to a disc.

The old file stays until the new one is complete.

**Errors**

The result is `NoCard`, `StorageFull`, or `Failed` if the card cannot be written.

## Wait for the result

### `Pending`

```rust,ignore
struct Pending<T = Vec<u8>>
```

The result of work in the background, such as the bytes of a file that is still loading.

Keep it in a field of your scene, and call [`take`](#pendingtake) in every update. `Pending::default()` waits for nothing, so the scene can use `#[derive(Default)]`. If you drop it, the work goes on and its result is lost.

**Example**

```rust
let mut file = read_file("levels/one.txt");
match file.take() {
    Some(Ok(bytes)) => log!("{} bytes", bytes.len()),
    Some(Err(error)) => log!("{error}"),
    None => {} // not ready yet
}
```

#### `Pending::take`

```rust,ignore
fn take(&mut self) -> Option<Result<T, FileError>>
```

Returns the result once: `None` while the work goes on, and again after you took the result.

**Errors**

Returns the [`FileError`](#fileerror) with the reason if the work failed.

#### `Pending::is_busy`

```rust,ignore
fn is_busy(&self) -> bool
```

Returns `true` until you take the result, also when the result is ready.

### `FileError`

```rust,ignore
enum FileError
```

The reason why work with a file, a memory card or the network failed.

| Value | Meaning |
| --- | --- |
| `NoCard` | There is no card. |
| `NoNetwork` | There is no network. Only [`fetch`](network.md#fetch) returns it. |
| `NotFound` | The file, the folder or the page does not exist. For `fetch`: also if the other computer does not answer. |
| `Failed` | The card cannot be read or written, or the other computer sent an error. |
| `StorageFull` | The card has no room for the file. |
| `AlreadyExists` | The other memory card already has a file with this name. |

#### `FileError::message`

```rust,ignore
fn message(self) -> &'static str
```

Returns a sentence for the player, such as "The card is full".

`NotFound` and `Failed` do not say whether a card or the network was the reason. For more detail, write your own sentences.

Made from [`crates/porpoise/src/storage/files.rs`](../../crates/porpoise/src/storage/files.rs).
