<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Memory cards

Memory cards as they are: every file of every game. For saves of your own use `save` and `load`.

From [`crates/porpoise/src/storage/cards.rs`](../../crates/porpoise/src/storage/cards.rs).

## `Slot`

The two slots for memory cards.

```rust,ignore
enum Slot {
    A,
    B,
}
```

## `CardFile`

One file on a card.

```rust,ignore
struct CardFile {
    name: String,
    game: String,
    blocks: u32,
    title: String,
    about: String,
}
```

## `CardList`

What is on a card.

```rust,ignore
struct CardList {
    blocks: u32,
    free: u32,
    files: Vec<CardFile>,
}
```

## `read_card`

Starts reading what is on a card.

```rust,ignore
fn read_card(slot: Slot) -> Reading<CardList>
```

## `copy_to_other_slot`

Copies a file to the other slot. It fails if a file with this name is there already.

```rust,ignore
fn copy_to_other_slot(slot: Slot, file: &CardFile) -> Reading<()>
```

## `delete`

Deletes a file for good. Ask the player first.

```rust,ignore
fn delete(slot: Slot, file: &CardFile) -> Reading<()>
```
