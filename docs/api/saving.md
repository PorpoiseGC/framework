<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Saving

Keep values on the memory card in slot A. Each value has a name: `save("best", 12)`, and later `load("best", 0)`.

Porpoise reads the save before the first scene opens, and writes it in the background. Numbers, `bool`, `String`, lists and maps can be saved.

Included in `porpoise::prelude`, except for the entries that show a `use` line. New to this? Read [Save progress](../saving.md) first.

| Save and load a value |  |
| --- | --- |
| [`save`](#save) | Saves a value under a name: `save("best", 12)`. |
| [`load`](#load) | Returns the value with this name, or `otherwise` if nothing was saved under it. |
| [`Saved`](#saved) | A saved value with its name and its first value. |
| [`Saved::new`](#savednew) | Creates it from the name on the card and the value to use until something is saved. |
| [`Saved::load`](#savedload) | Returns the value that was saved last, or the first value. |
| [`Saved::save`](#savedsave) | Saves a new value. |

| Show problems with the memory card yourself |  |
| --- | --- |
| [`card_status`](#card_status) | Returns the state of the save on the memory card. |
| [`CardStatus`](#cardstatus) | The state of the save on the memory card in slot A. |
| [`CardStatus::message`](#cardstatusmessage) | Returns a text for the player, or an empty text when nothing is wrong. |
| [`card_is_busy`](#card_is_busy) | Returns `true` while Porpoise still has to write or read the save. |
| [`hide_card_messages`](#hide_card_messages) | Hides Porpoise's messages about the memory card, and its question about a save that the game has not read. |
| [`save_again`](#save_again) | Writes all values in memory to the card again, for example after the player made room on it. |
| [`read_again`](#read_again) | Reads the save on the card again, and replaces all values in memory. |
| [`replace_save`](#replace_save) | Replaces the save on the card with the values in memory. |

| Save a type of your own |  |
| --- | --- |
| [`Saveable`](#saveable) | A type that [`save`](#save) accepts: numbers, `bool`, `String`, and lists, arrays and maps of them. |
| [`TypeName`](#typename) | The name of a type on the memory card, for `Saveable::TYPE`. |
| [`TypeName::new`](#typenamenew) | Creates a name for a type of your own: `TypeName::new("Ship")`. |

## Save and load a value

### `save`

```rust,ignore
fn save<T: Saveable>(name: &str, value: T)
```

Saves a value under a name: `save("best", 12)`.

After that, [`load`](#load) returns the new value. Porpoise writes it to the memory card in the background, after this frame. If the value is the same as before, nothing is written.

Call it when something happens, such as at the end of a level. If the card cannot be written, the value stays in memory until the console is switched off.

**Example**

```rust
save("best", 12);
save("names", vec!["Ann".to_string(), "Bo".to_string()]);
```

### `load`

```rust,ignore
fn load<T: Saveable>(name: &str, otherwise: T) -> T
```

Returns the value with this name, or `otherwise` if nothing was saved under it.

It also returns `otherwise` when the saved value has another type. A debug build then writes a message to the log. The length of an array is part of its type: `[i32; 3]` and `[i32; 4]` are two types. A value that Porpoise 0.1.0 saved has no type, so it is not checked.

**Example**

```rust
let best = load("best", 0);
let names: Vec<String> = load("names", vec![]);
```

### `Saved`

```rust,ignore
struct Saved<T>
```

A saved value with its name and its first value.

Use it when several places of your code need the same value. A row of a menu can change it directly.

**Example**

```rust
const BEST: Saved<i32> = Saved::new("best", 0);

if score > BEST.load() {
    BEST.save(score);
}
```

#### `Saved::new`

```rust,ignore
const fn new(name: &'static str, otherwise: T) -> Saved<T>
```

Creates it from the name on the card and the value to use until something is saved.

#### `Saved::load`

```rust,ignore
fn load(&self) -> T
```

Returns the value that was saved last, or the first value. It works like [`load`](#load).

#### `Saved::save`

```rust,ignore
fn save(&self, value: T)
```

Saves a new value. It works like [`save`](#save).

## Show problems with the memory card yourself

### `card_status`

```rust,ignore
use porpoise::save::card_status;

fn card_status() -> CardStatus
```

Returns the state of the save on the memory card.

It changes when Porpoise reads or writes the save, and not when the player pulls the card out. Porpoise already shows problems to the player. Use this function with [`hide_card_messages`](#hide_card_messages) to show them yourself.

### `CardStatus`

```rust,ignore
use porpoise::save::CardStatus;

enum CardStatus
```

The state of the save on the memory card in slot A. Get it from [`card_status`](#card_status).

| Value | Meaning |
| --- | --- |
| `Ready` | The save was read or written. |
| `NoSave` | The card has no save of this game yet. |
| `Missing` | Slot A is empty. |
| `Full` | The card has no room for the save, or for one more file. |
| `Damaged` | The save cannot be read: it is damaged, or a newer version of Porpoise wrote it. It stays on the card until `replace_save()`. |
| `WrongDevice` | Slot A has something other than a memory card. |
| `Failed` | The card reported another error. |
| `Busy` | Porpoise is writing the save. |
| `Unread` | The card has a save that the game has not read, because the player changed the card. It stays on the card until `read_again()` or `replace_save()`. |

#### `CardStatus::message`

```rust,ignore
fn message(self) -> &'static str
```

Returns a text for the player, or an empty text when nothing is wrong.

For example, `Full` gives "The memory card is full. Nothing is kept".

### `card_is_busy`

```rust,ignore
use porpoise::save::card_is_busy;

fn card_is_busy() -> bool
```

Returns `true` while Porpoise still has to write or read the save.

Use it to show "Do not switch off". While Porpoise asks the player about another save, it is `false`.

### `hide_card_messages`

```rust,ignore
use porpoise::save::hide_card_messages;

fn hide_card_messages()
```

Hides Porpoise's messages about the memory card, and its question about a save that the game has not read.

Call it once, in `enter` of your first scene. Then show [`CardStatus::message`](#cardstatusmessage) yourself. When [`card_status`](#card_status) is `CardStatus::Unread`, ask the player, and call [`read_again`](#read_again) or [`replace_save`](#replace_save).

**Example**

```rust
use porpoise::save::{card_status, hide_card_messages};

hide_card_messages();
let problem = card_status().message();
```

### `save_again`

```rust,ignore
use porpoise::save::save_again;

fn save_again()
```

Writes all values in memory to the card again, for example after the player made room on it.

It does not replace a damaged save. If the card has a save that the game has not read, Porpoise asks the player.

### `read_again`

```rust,ignore
use porpoise::save::read_again;

fn read_again()
```

Reads the save on the card again, and replaces all values in memory.

Values that were not written yet are lost. If the card has no save or cannot be read, [`load`](#load) then returns its defaults. A scene that copied a value earlier still has the old one, and may save it. So go to your first scene as soon as [`card_is_busy`](#card_is_busy) is `false`.

### `replace_save`

```rust,ignore
use porpoise::save::replace_save;

fn replace_save()
```

Replaces the save on the card with the values in memory.

It also replaces a save that is damaged or that the game has not read. The old save is lost, so ask the player first.

## Save a type of your own

### `Saveable`

```rust,ignore
use porpoise::save::Saveable;

trait Saveable: Sized
```

A type that [`save`](#save) accepts: numbers, `bool`, `String`, and lists, arrays and maps of them.

Write it for a type of your own to save that type as one value. `write` adds the bytes to a list, and `read` takes the same bytes from the front.

**Example**

```rust
use porpoise::save::{Saveable, TypeName};

struct Ship {
    fuel: i32,
    has_shield: bool,
}

impl Saveable for Ship {
    const TYPE: TypeName = TypeName::new("Ship");

    fn write(&self, to: &mut Vec<u8>) {
        self.fuel.write(to);
        self.has_shield.write(to);
    }

    fn read(from: &mut &[u8]) -> Option<Self> {
        Some(Ship { fuel: i32::read(from)?, has_shield: bool::read(from)? })
    }
}
```

### `TypeName`

```rust,ignore
use porpoise::save::TypeName;

struct TypeName(Name)
```

The name of a type on the memory card, for `Saveable::TYPE`.

The name does not come from the compiler, so it is the same in every build.

#### `TypeName::new`

```rust,ignore
const fn new(name: &'static str) -> TypeName
```

Creates a name for a type of your own: `TypeName::new("Ship")`.

Use another name when `write` changes, such as `"Ship 2"`. `load` then returns its default for an old value, and does not read wrong numbers.

Made from [`crates/porpoise/src/storage/save.rs`](../../crates/porpoise/src/storage/save.rs), [`crates/porpoise/src/storage/saveable.rs`](../../crates/porpoise/src/storage/saveable.rs).
