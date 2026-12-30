# Save progress

Keep a best score, options and progress on the memory card. The [saving reference](api/saving.md) lists every function.

`save` stores a value under a name. `load` returns it, or the second argument when nothing was saved yet:

```rust
save("best", score);
let best = load("best", 0);
```

Reference: [`save`](api/saving.md#save), [`load`](api/saving.md#load)

Porpoise makes the file, reads it when the game starts, and writes it in the background. Save when something happens, such as at the end of a level. If the value is the same as before, `save` writes nothing.

## Save a value from several places

A `Saved` holds the name and the first value, so you write them once:

```rust,tests
const BEST: Saved<i32> = Saved::new("best", 0);

struct GameOver {
    score: i32,
}

impl Scene for GameOver {
    fn enter(&mut self) {
        if self.score > BEST.load() {
            BEST.save(self.score);
        }
    }

    fn draw(&self) {
        center!(200, "Best score {}", BEST.load());
    }
}

it!("keeps the best score", {
    start(GameOver { score: 12 });
    wait(1);

    restart(|| GameOver { score: 3 });
    see("Best score 12");
});
```

Reference: [`Saved::new`](api/saving.md#savednew), [`Saved::load`](api/saving.md#savedload), [`Saved::save`](api/saving.md#savedsave), [`center!`](api/words.md#center), [`it!`](api/testing.md#it), [`start`](api/testing.md#start), [`wait`](api/testing.md#wait), [`restart`](api/testing.md#restart), [`see`](api/testing.md#see)

The last part is a [test](testing.md) and belongs in `src/tests.rs`. `restart` acts as if the player switched the console off and on again.

A [menu row](menus.md#options-that-remember-themselves) can use a `Saved` directly, and saves it when the player changes it.

## What you can save

You can save integers, `f32`, `bool` and `String`. You can also save a `Vec` or a `BTreeMap` of them, and an array of numbers or `bool`. For a list of texts, use `Vec<String>`:

```rust
save("times", [31.5, 40.2, 38.0]);

let mut stars: BTreeMap<String, i32> = load("stars", BTreeMap::new());
stars.insert("cave".to_string(), 3);
save("stars", stars);
```

Reference: [`save`](api/saving.md#save), [`load`](api/saving.md#load)

`save` does not accept a struct or an enum of your own. Save each field under its own name, and an enum as a number. Or write the trait [`Saveable`](api/saving.md#saveable) for your type. For a list of structs, save one list for each field, as this top ten does:

```rust
let mut points: Vec<i32> = load("top points", vec![]);
let mut names: Vec<String> = load("top names", vec![]);

let row = points.iter().take_while(|other| **other >= score).count();
points.insert(row, score);
names.insert(row, "Ann".to_string());
points.truncate(10);
names.truncate(10);

save("top points", points);
save("top names", names);
```

## Change what you save

- **Another type:** `load` returns the default when the value was saved with another type. After `save("best", 7)`, `load("best", 0.0)` returns 0.0, and a debug build writes a message to the log. The old value stays on the card until you save a new one under that name.
- **Another length of an array:** `[i32; 3]` and `[i32; 4]` are two types. Use a `Vec` when the length may change.
- **Another package name:** the file on the card has the name from your `Cargo.toml`. If you change the name, players lose their progress.

To keep a value when its type changes, give it a new name and use the old value as the default:

```rust
let best_time = load("best time", load("best", 0) as f32);
```

Reference: [`load`](api/saving.md#load)

A save from Porpoise 0.1.0 has no types. Porpoise loads such a value without a check, until your game saves it again. [Upgrade a game from 0.1.0](upgrading.md#saves-from-010) has more about old saves.

## Start again while you develop

`porpoise dev` keeps the memory card in the folder `out/card` of your game. Close the game and delete the folder to start without a save.

## When the card is missing or full

If Porpoise cannot write the save, it shows the reason at the bottom of the screen for four seconds. The game goes on, and the values stay in memory until the console is switched off.

To show the problem yourself, call `hide_card_messages` once, in `enter` of your first scene. Then ask for the reason:

```rust,scene
use porpoise::save::{card_status, hide_card_messages, save_again};

struct Title;

impl Scene for Title {
    fn enter(&mut self) {
        hide_card_messages();
    }

    fn update(&mut self) {
        if just_pressed(X) {
            save_again();
        }
    }

    fn draw(&self) {
        let problem = card_status().message();
        if !problem.is_empty() {
            center!(400, "{problem}");
            center!(430, "Press X to try again");
        }
    }
}
```

Reference: [`hide_card_messages`](api/saving.md#hide_card_messages), [`just_pressed`](api/controllers.md#just_pressed), [`save_again`](api/saving.md#save_again), [`card_status`](api/saving.md#card_status), [`CardStatus::message`](api/saving.md#cardstatusmessage), [`center!`](api/words.md#center)

These functions are in `porpoise::save` too:

| Function | Use it when |
|---|---|
| `save_again()` | the player makes room on the card, or puts one in. It writes the values in memory. |
| `read_again()` | the player wants the save on the card. It loads that save, and drops what was not written yet. Without a save on the card, `load` returns its defaults. |
| `replace_save()` | the save on the card is damaged or [was not read](#when-the-player-changes-the-card), and the player agrees to lose it. |
| `card_is_busy()` | you want to show "Do not switch off". It is true until everything is written. |

Porpoise never overwrites a damaged save unless you call `replace_save()`.

## When the player changes the card

A player can put in another memory card while the game runs, and that card may have a save of your game. Porpoise does not overwrite a save that the game has not read. At the next `save`, the game pauses and Porpoise asks the player what to do:

| Choice | What happens |
|---|---|
| Keep it and play without saving | The save on the card stays. The new values are only in memory, and Porpoise does not ask again while this card is in. |
| Load it and start again | Porpoise loads the save on the card, and the game starts again with its first scene. What was not written is lost. |
| Replace it with this game | Porpoise writes the values in memory over the save on the card. |

Porpoise writes nothing before the player answers.

After `hide_card_messages`, Porpoise does not ask. The save on the card stays, and `card_status()` returns `CardStatus::Unread` until your game decides. Ask the player, and then call one of these functions in `update`:

```rust
use porpoise::save::{CardStatus, card_status, read_again, replace_save};

if card_status() == CardStatus::Unread {
    if just_pressed(X) {
        read_again(); // loads the save on the card
    }
    if just_pressed(Y) {
        replace_save(); // writes the values in memory over it
    }
}
```

Reference: [`card_status`](api/saving.md#card_status), [`just_pressed`](api/controllers.md#just_pressed), [`read_again`](api/saving.md#read_again), [`replace_save`](api/saving.md#replace_save)

A scene that copied a value before `read_again` still has the old value, and may save it. So go to your first scene as soon as `card_is_busy()` is false.

## When the power fails

The card holds two copies of the save, and Porpoise overwrites the older one. If the power fails while it writes, the other copy is still good. A small save takes 3 [blocks](glossary.md#block).

## Add an icon

`assets/icon.png` is the image beside your save in the console's own menu. It must be 32 by 32 pixels.

## Test the save

A test starts with an empty memory card. To [start with a save](testing.md#start-with-a-save), or [without a card](testing.md#break-something-on-purpose), see the page about tests.
