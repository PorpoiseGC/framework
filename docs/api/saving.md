<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Saving

What stays when the console is off. Each value has a name: `save("best", 12)`, and later `load("best", 0)`.

From [`crates/porpoise/src/storage/save.rs`](../../crates/porpoise/src/storage/save.rs), [`crates/porpoise/src/storage/keep.rs`](../../crates/porpoise/src/storage/keep.rs).

## `save`

Keeps a value under a name.

```rust,ignore
fn save<T: Keep>(name: &str, value: T)
```

## `load`

The value with this name, or the second one if nothing was saved yet.

```rust,ignore
fn load<T: Keep>(name: &str, otherwise: T) -> T
```

## `Saved`

A value that is kept, with its name and what it is before anybody saved it, in one place. `const BEST: Saved<i32> = Saved::new("best", 0);`

### `new`

Its name on the card, and its value until something is saved.

```rust,ignore
const fn new(name: &'static str, otherwise: T) -> Saved<T>
```

### `load`

What was saved last, or the first value.

```rust,ignore
fn load(&self) -> T
```

### `save`

Keeps this from now on.

```rust,ignore
fn save(&self, value: T)
```

## `Card`

What the memory card said last.

```rust,ignore
enum Card {
    Fine,
    #[default]
    NoSave,
    Missing,
    Full,
    Damaged,
    NotACard,
    Failed,
    Busy,
}
```

### `trouble`

What to tell the player, or nothing when all is well.

```rust,ignore
fn trouble(self) -> &'static str
```

## `card`

What the memory card said last. Porpoise already tells the player about trouble; ask this for a screen of your own.

```rust,ignore
fn card() -> Card
```

## `card_trouble_is_mine`

Leaves telling the player to the game.

```rust,ignore
fn card_trouble_is_mine()
```

## `card_is_busy`

True while the card is being read or written, or is about to be.

```rust,ignore
fn card_is_busy() -> bool
```

## `save_again`

Tries to save again, for example after the player put a card in.

```rust,ignore
fn save_again()
```

## `read_again`

Reads the card again. What was not saved yet is lost.

```rust,ignore
fn read_again()
```

## `save_over_damaged`

Writes over a damaged save. Ask the player first.

```rust,ignore
fn save_over_damaged()
```

## `Keep`

Something that can be kept. The bytes are the same on every machine.

```rust,ignore
trait Keep: Sized
```
