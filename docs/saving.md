# Saving

```rust
save("best", score);
let best = load("best", 0); // 0 when nothing was saved yet
```

That is all. Porpoise makes the file, reads it at the start and writes it beside the game, so the picture never waits for the card.

## What can be kept

Numbers, `bool`, words, lists, arrays, and maps of those. A `struct` of your own cannot be kept as a whole: save its parts under names of their own.

```rust
save("names", vec!["Ann".to_string(), "Bo".to_string()]);
save("times", [31.5, 40.2, 38.0]);

let mut stars: BTreeMap<String, i32> = BTreeMap::new();
stars.insert("cave".to_string(), 3);
save("stars", stars);
```

## When a value changes its type

The card remembers the type of each value. When a new version of your game loads `"best"` as an `f32` and an older one saved it as an `i32`, the game gets the value for the first start, and `porpoise dev` says so in the log. The old value stays on the card until the game saves another one.

To keep what the player has, give the new value a new name and start it from the old one:

```rust
let best_time = load("best time", load("best", 0) as f32);
```

The types in a list count too, and so does the length of an array: `[i32; 3]` and `[i32; 4]` are two types. Use a list when the number may change.

## A name in one place

When a value is used in more than one place, write its name and its first value once.

```rust,scene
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
```

A row of a [menu](menus.md#options-that-remember-themselves) can take such a value directly, and then it saves itself.

## When something is wrong with the card

A missing card, a full card, a damaged save: Porpoise tells the player in a line at the bottom. The game goes on, and what it saves is remembered until the console is switched off.

For a screen of your own, take that over and ask what is wrong:

```rust
porpoise::save::hide_card_messages();
let trouble = porpoise::save::card_status().message(); // "The memory card is full. Nothing is kept"
if !trouble.is_empty() {
    center!(400, "{trouble}");
}
if just_pressed(X) {
    porpoise::save::save_again(); // the player put a card in
}
let still_writing = porpoise::save::card_is_busy(); // now is a bad moment to switch off
```

A damaged save is left as it is. Ask the player before you call `replace_save()`. `read_again()` reads the card once more, and forgets what was not saved yet.

## When the player changes the card

A player may put a card in while the game runs, and it may have a save of your game. Porpoise never writes over a save that the game has not read. At the next `save` the game stands still, and Porpoise asks the player: keep that save and play without saving, load it and start again from the first scene, or replace it. Nothing is written before the answer.

After `hide_card_messages()` your game asks this itself. It then gets `CardStatus::Unread`:

```rust
if porpoise::save::card_status() == porpoise::save::CardStatus::Unread {
    if just_pressed(X) {
        porpoise::save::read_again(); // loads the save on the card
    }
    if just_pressed(Y) {
        porpoise::save::replace_save(); // writes this game over it
    }
}
```

A scene that copied a value when it opened still has the old one after `read_again()`, and may save it. So go to your first scene once `card_is_busy()` is false.

## The picture in the console's own menu

`assets/icon.png`, 32 by 32, is what the GameCube shows beside the save.

## In a test

`restart(Title::default)` switches the console off and on, and what was saved is still there. `with_card(CardStatus::Full)` makes the card full, and `with_card(CardStatus::Missing)` takes it out. `insert_other_card("best", 50)` puts in one with a save from another day. See [tests](testing.md#break-something-on-purpose).

Look it up: [Saving](api/saving.md).
