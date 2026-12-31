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

`path` starts at the folder of the game's `.dol` file, such as `"levels/one.txt"`. If the file is not there, `path` starts at the root of the card. If the card does not have the file and the game started from a disc, it is read from the disc. For a file that is too large for the memory, use `porpoise::files::read_part`.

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

It is looked for as in [`read_file`](#read_file). The path `""` is the folder of the game.

The name of a folder inside ends with `/`. Names that start with a dot are left out on the SD card.

**Errors**

The result is `NoCard`, or `NotFound` if there is no such folder.

### `write_file`

```rust,ignore
fn write_file(path: &str, data: &[u8]) -> Pending<()>
```

Starts to write a file on the SD card, and replaces a file with the same name.

`path` starts at the folder of the game's `.dol` file, or at the root of the card if the folder in `path` is only there. Porpoise writes the new file completely before it removes the old one. The folder must exist. A disc cannot be written.

**Errors**

The result is `NoCard`, `StorageFull`, or `Failed` if the folder does not exist or the card cannot be written.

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
