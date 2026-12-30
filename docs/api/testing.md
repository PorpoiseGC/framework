<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Testing

Start a scene in a test, press buttons, and check the screen and the sound.

Start your test file with `use porpoise::testing::*;`. New to this? Read [Tests](../testing.md) first.

| Write a test |  |
| --- | --- |
| [`it!`](#it) | Defines a test with a sentence as its name: `it!("adds a point", { … });`. |
| [`start`](#start) | Starts the test: opens a scene, and draws it. |
| [`wait`](#wait) | Runs the game for a number of updates, and then draws a frame. |
| [`restart`](#restart) | Switches the console off and on again, and opens a scene: `restart(Title::default)`. |
| [`updates_per_frame`](#updates_per_frame) | Makes the game slow: from now on, it runs this many updates for each frame. |

| Use the first controller |  |
| --- | --- |
| [`press`](#press) | Presses a button of controller 1 and releases it. |
| [`hold`](#hold) | Holds a button of controller 1 down until [`release`](#release). |
| [`release`](#release) | Releases a button of controller 1 that [`hold`](#hold) holds down. |
| [`push_stick`](#push_stick) | Holds the control stick of controller 1 at a position: `push_stick(1, 0)` is fully to the right. |
| [`push_c_stick`](#push_c_stick) | Holds the yellow C-stick of controller 1 at a position: `push_c_stick(0, -1)` is fully up. |
| [`pull_triggers`](#pull_triggers) | Holds the triggers of controller 1, each from 0 (not pressed) to 1 (fully pressed). |
| [`without_controller`](#without_controller) | Unplugs controller 1. |

| Use any controller |  |
| --- | --- |
| [`controller`](#controller) | Returns controller 1, 2, 3 or 4: `controller(2).press(A)`. |
| [`Controller`](#controller-1) | One of the four controllers in a test. |
| [`Controller::press`](#controllerpress) | Presses a button and releases it. |
| [`Controller::hold`](#controllerhold) | Holds a button down until [`Controller::release`](#controllerrelease). |
| [`Controller::release`](#controllerrelease) | Releases a button that `hold` holds down. |
| [`Controller::push_stick`](#controllerpush_stick) | Holds the control stick at a position, from -1 to 1 on each axis. |
| [`Controller::push_c_stick`](#controllerpush_c_stick) | Holds the yellow C-stick at a position, from -1 to 1 on each axis. |
| [`Controller::pull_triggers`](#controllerpull_triggers) | Holds the left and the right trigger, each from 0 (not pressed) to 1 (fully pressed). |
| [`Controller::is_rumbling`](#controlleris_rumbling) | Returns `true` if the motor of this controller is on in this frame. |
| [`Controller::plug_in`](#controllerplug_in) | Plugs the controller in. |
| [`Controller::unplug`](#controllerunplug) | Unplugs the controller, and releases everything on it. |

| Press the Reset button |  |
| --- | --- |
| [`press_reset`](#press_reset) | Presses the Reset button of the console, which calls [`Scene::reset`](scenes.md#scenereset) of the scene on top. |

| Check the screen |  |
| --- | --- |
| [`see`](#see) | Fails the test if no text on the screen contains `words`. |
| [`dont_see`](#dont_see) | Fails the test if a text on the screen contains `words`. |
| [`screen`](#screen) | Returns all text on the screen, with one line for each piece. |
| [`count`](#count) | Returns how many times an image was drawn in this frame: `count(HEART)`. |
| [`matches_screenshot`](#matches_screenshot) | Fails the test if the screen differs from the approved screenshot with this name. |
| [`caption`](#caption) | Sets the text below the film that `porpoise film` makes, from this moment on. |

| Check the sound |  |
| --- | --- |
| [`hear`](#hear) | Fails the test if a sound was not played since `start`, or only with volume 0. |
| [`times_heard`](#times_heard) | Returns how many times a sound was played since `start`, also with volume 0. |
| [`hear_music`](#hear_music) | Fails the test if this music is not playing. |
| [`streamed`](#streamed) | Returns every sample that the program pushed into a stream, only the left side. |

| Check values and scenes |  |
| --- | --- |
| [`expect`](#expect) | Starts a check of a value: `expect(score).to_be(3)`. |
| [`Expect`](#expect-1) | A value to check. |
| [`Expect::not`](#expectnot) | Turns all checks after it around: `expect(score).not().to_be(3)`. |
| [`Expect::to_be`](#expectto_be) | Passes if the value equals `wanted`. |
| [`Expect::to_be_greater_than`](#expectto_be_greater_than) | Passes if the value is greater than `low`. |
| [`Expect::to_be_less_than`](#expectto_be_less_than) | Passes if the value is less than `high`. |
| [`Expect::to_be_close_to`](#expectto_be_close_to) | Passes if the value differs from `wanted` by at most 0.01 plus 0.1% of `wanted`. |
| [`current_scene`](#current_scene) | Returns the scene on top, to read its fields: `current_scene::<Play>().lives`. |
| [`current_scene_mut`](#current_scene_mut) | Returns the scene on top, to change its fields: `current_scene_mut::<Play>().lives = 1`. |
| [`scene_name`](#scene_name) | Returns the name of the scene on top, such as `"Play"`. |

| Set up cards and files |  |
| --- | --- |
| [`with_card`](#with_card) | Sets the state of the memory card in slot A: `with_card(CardStatus::Full)`. |
| [`insert_other_card`](#insert_other_card) | Puts another memory card into slot A while the game runs: `insert_other_card("best", 50)`. |
| [`with_file`](#with_file) | Puts a file on the SD card: `with_file("music/song.wav", b"RIFF")`. |
| [`with_card_files`](#with_card_files) | Puts a memory card with files into a slot, for programs that use `porpoise::cards`. |
| [`with_card_work_failing`](#with_card_work_failing) | Makes every later copy and delete on a memory card fail with this error. |
| [`card_operations`](#card_operations) | Returns the copies and deletes that the program asked for, in their order. |

| Set up the network |  |
| --- | --- |
| [`with_page`](#with_page) | Sets what `fetch` gets from an address. |
| [`without_network`](#without_network) | Removes the network, so `fetch` answers `FileError::NoNetwork`. |
| [`visit`](#visit) | Opens a page of the program's `WebServer`, as a browser does: `visit("/")`. |
| [`send_form`](#send_form) | Sends a form to the program's `WebServer`: `send_form("/message", "text=Hello")`. |
| [`page`](#page) | Returns the last answer of the program's `WebServer`, or an empty text if there was none. |

| Test a launcher |  |
| --- | --- |
| [`with_last_program`](#with_last_program) | Sets what `last_program` returns, as if this program had run before. |
| [`started_program`](#started_program) | Returns the program that the code started with `start_program` or `start_program_with_back_buttons`, or `None` if it started none. |

## Write a test

### `it!`

Defines a test with a sentence as its name: `it!("adds a point", { … });`.

Run it with `porpoise test`. To play the real program in Dolphin, write `in_dolphin` after the name: `it!("adds a point", in_dolphin, { … });`. Then run `porpoise test --dolphin`.

### `start`

```rust,ignore
fn start(first: impl Scene)
```

Starts the test: opens a scene, and draws it. The memory card has only what the test saved before this call.

Set up cards, files and the network before this call. In a test that calls `start` again, the console and its card are new. Give the scene the state that the test needs.

**Example**

```rust
#[derive(Default)]
struct Play {
    lives: i32,
}

impl Scene for Play {
    fn draw(&self) {
        text!(40, 30, "Lives: {}", self.lives);
    }
}

fn shows_the_lives() {
    use porpoise::testing::*;

    start(Play { lives: 3 });
    see("Lives: 3");
}
```

### `wait`

```rust,ignore
fn wait(updates: u32)
```

Runs the game for a number of updates, and then draws a frame. One second of the game is 60 updates.

After `updates_per_frame`, the game finishes its last frame, so up to 5 more updates can run.

### `restart`

```rust,ignore
fn restart<S: Scene>(first: impl FnOnce() -> S)
```

Switches the console off and on again, and opens a scene: `restart(Title::default)`.

Only saved values are left. `first` creates the scene after the save was read.

### `updates_per_frame`

```rust,ignore
fn updates_per_frame(updates: u32)
```

Makes the game slow: from now on, it runs this many updates for each frame.

`updates` is from 1, a game that is fast enough, to 6, the most that Porpoise runs for one frame. The controllers are read once for each frame. Call it after `start`. `restart` sets the number back to 1.

**Panics**

Panics if `updates` is not from 1 to 6.

## Use the first controller

### `press`

```rust,ignore
fn press(button: Button)
```

Presses a button of controller 1 and releases it. Takes 4 updates.

### `hold`

```rust,ignore
fn hold(button: Button)
```

Holds a button of controller 1 down until [`release`](#release).

### `release`

```rust,ignore
fn release(button: Button)
```

Releases a button of controller 1 that [`hold`](#hold) holds down.

### `push_stick`

```rust,ignore
fn push_stick(x: impl Number, y: impl Number)
```

Holds the control stick of controller 1 at a position: `push_stick(1, 0)` is fully to the right.

Both numbers go from -1 to 1. `x` is negative to the left, and `y` is negative upwards. The stick stays there until the next call: `(0, 0)` lets it go.

### `push_c_stick`

```rust,ignore
fn push_c_stick(x: impl Number, y: impl Number)
```

Holds the yellow C-stick of controller 1 at a position: `push_c_stick(0, -1)` is fully up.

Both numbers go from -1 to 1. `x` is negative to the left, and `y` is negative upwards. The stick stays there until the next call: `(0, 0)` lets it go.

### `pull_triggers`

```rust,ignore
fn pull_triggers(left: impl Number, right: impl Number)
```

Holds the triggers of controller 1, each from 0 (not pressed) to 1 (fully pressed).

For the click at the end of a trigger, press `L` or `R`.

### `without_controller`

```rust,ignore
fn without_controller()
```

Unplugs controller 1.

## Use any controller

### `controller`

```rust,ignore
fn controller(number: usize) -> Controller
```

Returns controller 1, 2, 3 or 4: `controller(2).press(A)`.

**Panics**

Panics if `number` is not from 1 to 4.

### `Controller`

```rust,ignore
struct Controller(usize)
```

One of the four controllers in a test. Get it from [`controller`](#controller).

Controller 1 is plugged in from the start. Every use of another one plugs it in.

#### `Controller::press`

```rust,ignore
fn press(&self, button: Button)
```

Presses a button and releases it. Takes 4 updates.

#### `Controller::hold`

```rust,ignore
fn hold(&self, button: Button)
```

Holds a button down until [`Controller::release`](#controllerrelease).

#### `Controller::release`

```rust,ignore
fn release(&self, button: Button)
```

Releases a button that `hold` holds down.

#### `Controller::push_stick`

```rust,ignore
fn push_stick(&self, x: impl Number, y: impl Number)
```

Holds the control stick at a position, from -1 to 1 on each axis.

`x` is negative to the left, and `y` is negative upwards. The stick stays there until the next call: `(0, 0)` lets it go.

#### `Controller::push_c_stick`

```rust,ignore
fn push_c_stick(&self, x: impl Number, y: impl Number)
```

Holds the yellow C-stick at a position, from -1 to 1 on each axis.

`x` is negative to the left, and `y` is negative upwards. The stick stays there until the next call: `(0, 0)` lets it go.

#### `Controller::pull_triggers`

```rust,ignore
fn pull_triggers(&self, left: impl Number, right: impl Number)
```

Holds the left and the right trigger, each from 0 (not pressed) to 1 (fully pressed).

For the click at the end of a trigger, press `L` or `R`.

#### `Controller::is_rumbling`

```rust,ignore
fn is_rumbling(&self) -> bool
```

Returns `true` if the motor of this controller is on in this frame.

At less than full strength, the motor is on in only some of the frames.

#### `Controller::plug_in`

```rust,ignore
fn plug_in(&self)
```

Plugs the controller in. Nothing is pressed.

#### `Controller::unplug`

```rust,ignore
fn unplug(&self)
```

Unplugs the controller, and releases everything on it.

## Press the Reset button

### `press_reset`

```rust,ignore
fn press_reset()
```

Presses the Reset button of the console, which calls [`Scene::reset`](scenes.md#scenereset) of the scene on top. Takes 1 update.

A scene without its own `reset` then calls `quit`, which fails the test. During a fade, `reset` runs when the new scene is open, so call [`wait`](#wait) after it.

**Example**

```rust
struct Title;
impl Scene for Title {}

struct Play;
impl Scene for Play {
    fn reset(&mut self) {
        go(Title);
    }
}

fn goes_to_the_title() {
    use porpoise::testing::*;

    start(Play);
    press_reset();
    expect(scene_name()).to_be("Title");
}
```

## Check the screen

### `see`

```rust,ignore
fn see(words: impl Display)
```

Fails the test if no text on the screen contains `words`.

It checks that the text was drawn. It does not notice when the text is hidden, outside the screen or in the color of the background.

### `dont_see`

```rust,ignore
fn dont_see(words: impl Display)
```

Fails the test if a text on the screen contains `words`.

First check with [`see`](#see) that the text can appear. Otherwise a spelling mistake passes too.

### `screen`

```rust,ignore
fn screen() -> String
```

Returns all text on the screen, with one line for each piece.

### `count`

```rust,ignore
fn count(image: Image) -> usize
```

Returns how many times an image was drawn in this frame: `count(HEART)`.

### `matches_screenshot`

```rust,ignore
fn matches_screenshot(_: &str)
```

Fails the test if the screen differs from the approved screenshot with this name.

Use it in a test with `in_dolphin`. In other tests, it does nothing. Accept new screenshots with `porpoise approve`.

### `caption`

```rust,ignore
fn caption(_: impl Display)
```

Sets the text below the film that `porpoise film` makes, from this moment on. Does nothing in other runs.

## Check the sound

### `hear`

```rust,ignore
fn hear(sound: Sound)
```

Fails the test if a sound was not played since `start`, or only with volume 0.

### `times_heard`

```rust,ignore
fn times_heard(sound: Sound) -> usize
```

Returns how many times a sound was played since `start`, also with volume 0.

### `hear_music`

```rust,ignore
fn hear_music(tune: Sound)
```

Fails the test if this music is not playing.

### `streamed`

```rust,ignore
fn streamed() -> Vec<i16>
```

Returns every sample that the program pushed into a stream, only the left side. Does not work in Dolphin.

## Check values and scenes

### `expect`

```rust,ignore
fn expect<T>(value: T) -> Expect<T>
```

Starts a check of a value: `expect(score).to_be(3)`.

Checks can follow each other. A check that fails ends the test.

**Example**

```rust
use porpoise::testing::expect;

expect(score).to_be_greater_than(-1).to_be_less_than(10);
expect(score).not().to_be(3);
```

### `Expect`

```rust,ignore
struct Expect<T>
```

A value to check. Get it from [`expect`](#expect).

#### `Expect::not`

```rust,ignore
fn not(mut self) -> Self
```

Turns all checks after it around: `expect(score).not().to_be(3)`.

#### `Expect::to_be`

```rust,ignore
fn to_be<U: Debug>(self, wanted: U) -> Self
where
    T: PartialEq<U>,
```

Passes if the value equals `wanted`. For decimals, [`Expect::to_be_close_to`](#expectto_be_close_to) is safer.

#### `Expect::to_be_greater_than`

```rust,ignore
fn to_be_greater_than(self, low: impl Number) -> Self
```

Passes if the value is greater than `low`.

#### `Expect::to_be_less_than`

```rust,ignore
fn to_be_less_than(self, high: impl Number) -> Self
```

Passes if the value is less than `high`.

#### `Expect::to_be_close_to`

```rust,ignore
fn to_be_close_to(self, wanted: impl Number) -> Self
```

Passes if the value differs from `wanted` by at most 0.01 plus 0.1% of `wanted`. Use it for decimals.

### `current_scene`

```rust,ignore
fn current_scene<S: Scene>() -> &'static S
```

Returns the scene on top, to read its fields: `current_scene::<Play>().lives`.

**Panics**

Panics if the scene on top has another type.

### `current_scene_mut`

```rust,ignore
fn current_scene_mut<S: Scene>() -> &'static mut S
```

Returns the scene on top, to change its fields: `current_scene_mut::<Play>().lives = 1`.

**Panics**

Panics if the scene on top has another type.

### `scene_name`

```rust,ignore
fn scene_name() -> &'static str
```

Returns the name of the scene on top, such as `"Play"`.

## Set up cards and files

### `with_card`

```rust,ignore
fn with_card(card: CardStatus)
```

Sets the state of the memory card in slot A: `with_card(CardStatus::Full)`.

Use `Missing`, `Full`, `Damaged` or `WrongDevice`. Without this call, the card works and has no save. Works in Dolphin too.

### `insert_other_card`

```rust,ignore
fn insert_other_card(name: &str, value: impl Saveable)
```

Puts another memory card into slot A while the game runs: `insert_other_card("best", 50)`.

The card has a save of this game with only this value, and the game has not read that save. Call it after `start`. Does not work in Dolphin.

### `with_file`

```rust,ignore
fn with_file(path: &str, bytes: &[u8])
```

Puts a file on the SD card: `with_file("music/song.wav", b"RIFF")`.

Call it once for each file. A test without files has no SD card. Does not work in Dolphin.

### `with_card_files`

```rust,ignore
fn with_card_files(slot: Slot, blocks: u32, free: u32, files: &[(&str, &str, u32, &str)])
```

Puts a memory card with files into a slot, for programs that use `porpoise::cards`.

`blocks` is the size of the card, and `free` is what is left, in blocks of 8 KB. Each file has the code of its game, its name, its size in blocks and its title. Does not work in Dolphin.

**Example**

```rust
use porpoise::{cards::Slot, testing::with_card_files};

with_card_files(Slot::A, 59, 55, &[("DKITHB", "kites", 4, "Paper Kites")]);
```

### `with_card_work_failing`

```rust,ignore
fn with_card_work_failing(why: FileError)
```

Makes every later copy and delete on a memory card fail with this error. Does not work in Dolphin.

### `card_operations`

```rust,ignore
fn card_operations() -> Vec<String>
```

Returns the copies and deletes that the program asked for, in their order.

Each is a text such as `Copy ADKITHBkites`: the slot, the code of the game and the name of the file. Does not work in Dolphin.

## Set up the network

### `with_page`

```rust,ignore
fn with_page(address: &str, bytes: &[u8])
```

Sets what `fetch` gets from an address. Every other address answers `FileError::NotFound`. Does not work in Dolphin.

### `without_network`

```rust,ignore
fn without_network()
```

Removes the network, so `fetch` answers `FileError::NoNetwork`. Does not work in Dolphin.

### `visit`

```rust,ignore
fn visit(path: &str)
```

Opens a page of the program's `WebServer`, as a browser does: `visit("/")`.

Let the program answer with `wait(2)`, and then read the answer with [`page`](#page). Does not work in Dolphin.

### `send_form`

```rust,ignore
fn send_form(path: &str, form: &str)
```

Sends a form to the program's `WebServer`: `send_form("/message", "text=Hello")`.

`form` has the fields as a browser sends them: `name=Ann&age=7`. Read the answer with [`page`](#page). Does not work in Dolphin.

### `page`

```rust,ignore
fn page() -> String
```

Returns the last answer of the program's `WebServer`, or an empty text if there was none. Does not work in Dolphin.

## Test a launcher

### `with_last_program`

```rust,ignore
fn with_last_program(path: &str)
```

Sets what `last_program` returns, as if this program had run before. For launchers. Does not work in Dolphin.

### `started_program`

```rust,ignore
fn started_program() -> Option<String>
```

Returns the program that the code started with `start_program` or `start_program_with_back_buttons`, or `None` if it started none. Does not work in Dolphin.

Made from [`crates/porpoise/src/testing/mod.rs`](../../crates/porpoise/src/testing/mod.rs), [`crates/porpoise/src/testing/on_the_mac.rs`](../../crates/porpoise/src/testing/on_the_mac.rs), [`crates/porpoise/src/testing/world.rs`](../../crates/porpoise/src/testing/world.rs), [`crates/porpoise/src/testing/hands.rs`](../../crates/porpoise/src/testing/hands.rs), [`crates/porpoise/src/testing/look.rs`](../../crates/porpoise/src/testing/look.rs), [`crates/porpoise/src/testing/expect.rs`](../../crates/porpoise/src/testing/expect.rs).
