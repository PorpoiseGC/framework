<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Saving

What stays when the console is off. Each value has a name: `save("best", 12)`, and later `load("best", 0)`.

From [`crates/porpoise/src/storage/save.rs`](../../crates/porpoise/src/storage/save.rs), [`crates/porpoise/src/storage/saveable.rs`](../../crates/porpoise/src/storage/saveable.rs).

## `save`

Keeps a value under a name.

```rust,ignore
fn save<T: Saveable>(name: &str, value: T)
```

## `load`

The value with this name, or the second one if nothing was saved yet. The same when a value of another type was saved, and then a development build says so in its log.

```rust,ignore
fn load<T: Saveable>(name: &str, otherwise: T) -> T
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

## `CardStatus`

What the memory card said last.

```rust,ignore
enum CardStatus {
    Ready,
    #[default]
    NoSave,
    Missing,
    Full,
    Damaged,
    WrongDevice,
    Failed,
    Busy,
    /// The card has a save of this game that was not read, because the card came in later. It is left as it is until `read_again()` or `replace_save()`.
    Unread,
}
```

### `message`

What to tell the player, or nothing when all is well.

```rust,ignore
fn message(self) -> &'static str
```

## `card_status`

What the memory card said last. Porpoise already tells the player about trouble; ask this for a screen of your own.

```rust,ignore
fn card_status() -> CardStatus
```

## `hide_card_messages`

Leaves telling the player to the game, and also the question what to do with a save that was not read. A game that wants to save then looks for `CardStatus::Unread` and asks.

```rust,ignore
fn hide_card_messages()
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

Reads the card again, which also loads a save that was not read yet. What was not saved is lost. A scene that copied a value when it opened still has the old one and may save it, so go to your first scene once `card_is_busy()` is false.

```rust,ignore
fn read_again()
```

## `replace_save`

Writes over a save that is damaged, or that was not read. Ask the player first.

```rust,ignore
fn replace_save()
```

## `Saveable`

Something that can be kept. The bytes are the same on every machine.

```rust,ignore
trait Saveable: Sized
```

## `TypeName`

The name of a type on the memory card. It is written here and does not come from the compiler, so it is the same in every build.

### `new`

A name for a type of your own. Change it when the bytes get another meaning.

```rust,ignore
const fn new(name: &'static str) -> TypeName
```
