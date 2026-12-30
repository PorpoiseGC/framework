<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Memory cards

List, copy and delete the files on a memory card, of every game. For the progress of your own game, use `save` and `load`.

Not included in `porpoise::prelude`: each entry shows the `use` line that it needs. New to this? Read [Files and network](../files-and-network.md) first.

| Manage the files of a memory card |  |
| --- | --- |
| [`read_card`](#read_card) | Starts to list the files on a memory card. |
| [`copy_to_other_slot`](#copy_to_other_slot) | Starts to copy a file to the card in the other slot. |
| [`delete`](#delete) | Starts to delete a file. |
| [`Slot`](#slot) | One of the two slots for memory cards. |
| [`CardList`](#cardlist) | The size and the files of a memory card. |
| [`CardFile`](#cardfile) | A file on a memory card. |

## Manage the files of a memory card

### `read_card`

```rust,ignore
use porpoise::cards::read_card;

fn read_card(slot: Slot) -> Pending<CardList>
```

Starts to list the files on a memory card. Take the result from the [`Pending`](files.md#pending) in later updates.

**Errors**

The result is `NoCard` if the slot has no memory card, and `Failed` if the card cannot be read.

### `copy_to_other_slot`

```rust,ignore
use porpoise::cards::copy_to_other_slot;

fn copy_to_other_slot(slot: Slot, file: &CardFile) -> Pending<()>
```

Starts to copy a file to the card in the other slot.

`slot` is the slot that the file is in. Two cards with blocks of different sizes cannot be used together.

**Errors**

The result is `AlreadyExists` if the other card has this file, `StorageFull` if it has no room, and `NoCard` if a card is missing. After an error, the other card keeps no part of the file.

### `delete`

```rust,ignore
use porpoise::cards::delete;

fn delete(slot: Slot, file: &CardFile) -> Pending<()>
```

Starts to delete a file. The player cannot get it back, so ask first.

**Errors**

The result is `NotFound` if the file is not on the card, and `NoCard` if the slot has no memory card.

### `Slot`

```rust,ignore
use porpoise::cards::Slot;

enum Slot
```

One of the two slots for memory cards.

| Value | Meaning |
| --- | --- |
| `A` | The left slot. `save` uses this one. |
| `B` | The right slot. |

### `CardList`

```rust,ignore
use porpoise::cards::CardList;

struct CardList
```

The size and the files of a memory card.

| Field | Type | Meaning |
| --- | --- | --- |
| `blocks` | `u32` | The size of the card in blocks. |
| `free` | `u32` | The number of free blocks. |
| `files` | `Vec<CardFile>` | Every file on the card. |

### `CardFile`

```rust,ignore
use porpoise::cards::CardFile;

struct CardFile
```

A file on a memory card.

| Field | Type | Meaning |
| --- | --- | --- |
| `name` | `String` | The name of the file. The player does not see it in the console's own menu. |
| `game` | `String` | The code of the game: four characters for the game and two for its publisher. |
| `blocks` | `u32` | The size in blocks. A block is usually 8 KB. |
| `title` | `String` | The first line of text that the console's own menu shows. |
| `about` | `String` | The second line of text that the console's own menu shows. |

Made from [`crates/porpoise/src/storage/cards.rs`](../../crates/porpoise/src/storage/cards.rs).
