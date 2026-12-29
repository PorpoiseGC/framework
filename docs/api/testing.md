<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Testing

Tests that read like the game. A test starts a scene, presses buttons, and looks at the screen.

From [`crates/porpoise/src/testing/mod.rs`](../../crates/porpoise/src/testing/mod.rs), [`crates/porpoise/src/testing/on_the_mac.rs`](../../crates/porpoise/src/testing/on_the_mac.rs), [`crates/porpoise/src/testing/world.rs`](../../crates/porpoise/src/testing/world.rs), [`crates/porpoise/src/testing/hands.rs`](../../crates/porpoise/src/testing/hands.rs), [`crates/porpoise/src/testing/look.rs`](../../crates/porpoise/src/testing/look.rs), [`crates/porpoise/src/testing/expect.rs`](../../crates/porpoise/src/testing/expect.rs).

## `it!`

A test whose name is a sentence: `it!("adds a point", { … });` With `in_dolphin` before the test it plays the real program: `it!("adds a point", in_dolphin, { … });`

## `start`

Switches a fresh console on and shows a scene. Files and cards can be put in before this.

```rust,ignore
fn start(first: impl Scene)
```

## `wait`

Lets the game run for so many updates; 60 are a second. A slow game, with more than one `updates_per_frame`, finishes its last frame.

```rust,ignore
fn wait(updates: u32)
```

## `restart`

Switches the console off and on again: `restart(Title::default)`. What was saved is still there. The scene is made after that, so it knows nothing else.

```rust,ignore
fn restart<S: Scene>(first: impl FnOnce() -> S)
```

## `matches_screenshot`

The screen must look like the approved picture with this name. Only a test in Dolphin has a screen, so here it does nothing.

```rust,ignore
fn matches_screenshot(_: &str)
```

## `caption`

What happens next, as a line under a film. Only a test in Dolphin is filmed.

```rust,ignore
fn caption(_: impl Display)
```

## `with_card`

The memory card is not there, or full, or damaged: `with_card(CardStatus::Full)`.

```rust,ignore
fn with_card(card: CardStatus)
```

## `updates_per_frame`

A game that draws too slowly: from now on so many updates go by between two frames, and the controllers are read once for all of them. 1 is a game that is fast enough, and 6 is the most that Porpoise ever does.

```rust,ignore
fn updates_per_frame(updates: u32)
```

## `insert_other_card`

Somebody puts another memory card in while the game runs. It has a save of the game from another day, with this value: `insert_other_card("best", 50)`.

```rust,ignore
fn insert_other_card(name: &str, value: impl Saveable)
```

## `with_file`

Puts a file on the SD card. Without any, there is no card.

```rust,ignore
fn with_file(path: &str, bytes: &[u8])
```

## `with_card_files`

What is on a memory card, for programs that use `porpoise::cards`.

```rust,ignore
fn with_card_files(slot: Slot, blocks: u32, free: u32, files: &[(&str, &str, u32, &str)])
```

## `with_card_work_failing`

From now on copies and deletes on memory cards fail.

```rust,ignore
fn with_card_work_failing(why: FileError)
```

## `card_operations`

What the program asked the cards to do, such as `Copy ADKITHBkites`: the slot, the game and the name.

```rust,ignore
fn card_operations() -> Vec<String>
```

## `visit`

Somebody opens a page of the console's own site. Look at the answer with `page()`.

```rust,ignore
fn visit(path: &str)
```

## `send_form`

Somebody sends a form on a page: `send_form("/message", "words=Hello")`.

```rust,ignore
fn send_form(path: &str, form: &str)
```

## `without_network`

No network is found.

```rust,ignore
fn without_network()
```

## `page`

The last page that was sent.

```rust,ignore
fn page() -> String
```

## `with_page`

What an address on the network answers.

```rust,ignore
fn with_page(address: &str, bytes: &[u8])
```

## `with_last_program`

Another program ran before this one, for launchers.

```rust,ignore
fn with_last_program(path: &str)
```

## `started_program`

The program that was started with `start_program`.

```rust,ignore
fn started_program() -> Option<String>
```

## `Controller`

One of the four controllers. Touching it plugs it in.

### `press`

Presses a button and lets go again.

```rust,ignore
fn press(&self, button: Button)
```

### `hold`

Presses a button and keeps it down.

```rust,ignore
fn hold(&self, button: Button)
```

### `release`

Lets go of a button.

```rust,ignore
fn release(&self, button: Button)
```

### `push_stick`

Holds the stick: `push_stick(1, 0)` is all the way to the right, and up is negative.

```rust,ignore
fn push_stick(&self, x: impl Number, y: impl Number)
```

### `push_c_stick`

Holds the C-stick, in the same way.

```rust,ignore
fn push_c_stick(&self, x: impl Number, y: impl Number)
```

### `pull_triggers`

Squeezes the shoulder buttons, each from 0 to 1.

```rust,ignore
fn pull_triggers(&self, left: impl Number, right: impl Number)
```

### `is_rumbling`

Whether its motor runs now.

```rust,ignore
fn is_rumbling(&self) -> bool
```

### `plug_in`

Puts it in, with nothing pressed.

```rust,ignore
fn plug_in(&self)
```

### `unplug`

Pulls it out.

```rust,ignore
fn unplug(&self)
```

## `controller`

1 to 4: `controller(2).press(A)`.

```rust,ignore
fn controller(number: usize) -> Controller
```

## `press`

Presses a button and lets go again.

```rust,ignore
fn press(button: Button)
```

## `hold`

Presses a button and keeps it down.

```rust,ignore
fn hold(button: Button)
```

## `release`

Lets go of a button.

```rust,ignore
fn release(button: Button)
```

## `push_stick`

Holds the stick: `push_stick(1, 0)` is all the way to the right, and up is negative.

```rust,ignore
fn push_stick(x: impl Number, y: impl Number)
```

## `push_c_stick`

Holds the C-stick, in the same way.

```rust,ignore
fn push_c_stick(x: impl Number, y: impl Number)
```

## `pull_triggers`

Squeezes the shoulder buttons, each from 0 to 1.

```rust,ignore
fn pull_triggers(left: impl Number, right: impl Number)
```

## `without_controller`

Pulls controller 1 out.

```rust,ignore
fn without_controller()
```

## `screen`

All words on the screen, one line each.

```rust,ignore
fn screen() -> String
```

## `see`

These words are on the screen.

```rust,ignore
fn see(words: impl Display)
```

## `dont_see`

These words are not on the screen.

```rust,ignore
fn dont_see(words: impl Display)
```

## `count`

How many of this picture are on the screen.

```rust,ignore
fn count(image: Image) -> usize
```

## `hear`

This sound was played.

```rust,ignore
fn hear(sound: Sound)
```

## `times_heard`

How often a sound was played, loud or not.

```rust,ignore
fn times_heard(sound: Sound) -> usize
```

## `hear_music`

This tune is playing now.

```rust,ignore
fn hear_music(tune: Sound)
```

## `streamed`

Every sample that ever went into a stream.

```rust,ignore
fn streamed() -> Vec<i16>
```

## `scene_name`

The name of the scene on top.

```rust,ignore
fn scene_name() -> &'static str
```

## `current_scene`

The scene on top, to look inside: `current_scene::<Play>().lives`.

```rust,ignore
fn current_scene<S: Scene>() -> &'static S
```

## `current_scene_mut`

The scene on top, to change something in the middle of a test: `current_scene_mut::<Play>().lives = 1`.

```rust,ignore
fn current_scene_mut<S: Scene>() -> &'static mut S
```

## `expect`

Says what a value should be: `expect(score).to_be(3)`.

```rust,ignore
fn expect<T>(value: T) -> Expect<T>
```

## `Expect`

What `expect` gives you. Each check says what was wrong when it fails.

### `not`

The opposite of what follows.

```rust,ignore
fn not(mut self) -> Self
```

### `to_be`

They are the same.

```rust,ignore
fn to_be<U: Debug>(self, wanted: U) -> Self
where
    T: PartialEq<U>,
```

### `to_be_greater_than`

It is more than this.

```rust,ignore
fn to_be_greater_than(self, low: impl Number) -> Self
```

### `to_be_less_than`

It is less than this.

```rust,ignore
fn to_be_less_than(self, high: impl Number) -> Self
```

### `to_be_close_to`

It is about this, for decimals.

```rust,ignore
fn to_be_close_to(self, wanted: impl Number) -> Self
```
