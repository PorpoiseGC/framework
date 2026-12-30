# Controllers

Read buttons, sticks and triggers, make a controller rumble, and support up to four players. The [controller reference](api/controllers.md) lists every function.

Call these functions in `update`. They read the controller in port 1. For another port, call the same functions on `player(2)`, as in [Support more players](#support-more-players).

## React to a button

`just_pressed` is true once for each press. `held` is true for as long as the player holds the button:

```rust
if just_pressed(A) {
    play(COIN);
}
if held(B) {
    ship.x += 8.0;
}
```

Reference: [`just_pressed`](api/controllers.md#just_pressed), [`play`](api/sound.md#play), [`held`](api/controllers.md#held)

The buttons are `A`, `B`, `X`, `Y`, `Z`, `L`, `R` and `START`. The D-pad is `UP`, `DOWN`, `LEFT` and `RIGHT`.

`just_pressed` also reports a press that was shorter than a [frame](glossary.md#frame), so a slow game loses no press.

## Move with a stick

`stick()` returns a point with `x` and `y` from -1 to 1. Multiply it by the speed, in pixels for each [update](glossary.md#update):

```rust
ship += stick() * 5;
ship.keep_on_screen();
```

Reference: [`stick`](api/controllers.md#stick), [`Vec2::keep_on_screen`](api/numbers.md#vec2keep_on_screen)

| The player pushes | `stick()` returns |
|---|---|
| nothing, or almost nothing | `x` 0, `y` 0 |
| right, left | `x` 1, `x` -1 |
| down, up | `y` 1, `y` -1 |

Up is negative because `y` grows downwards on the screen. `c_stick()` does the same for the yellow C-stick.

## Read a trigger

A trigger has two parts. `trigger_left()` and `trigger_right()` return how far it is pressed, from 0 to 1. `L` and `R` are the clicks at the end:

```rust
ship.x += (trigger_right() - trigger_left()) * 6.0;
if just_pressed(R) {
    log!("the right trigger is all the way in");
}
```

Reference: [`trigger_right`](api/controllers.md#trigger_right), [`trigger_left`](api/controllers.md#trigger_left), [`just_pressed`](api/controllers.md#just_pressed), [`log!`](api/scenes.md#log)

## Move a cursor

`menu_x()` and `menu_y()` read the stick and the D-pad, and return -1, 0 or 1. Add them to the position in a grid:

```rust
let mut cursor = (3, 3);
cursor.0 = (cursor.0 + menu_x()).clamp(0, 9);
cursor.1 = (cursor.1 + menu_y()).clamp(0, 9);
```

Reference: [`menu_x`](api/controllers.md#menu_x), [`menu_y`](api/controllers.md#menu_y)

The cursor moves one step at once. While the player holds the direction, it moves again after 0.38 seconds, and then every 0.12 seconds. A [menu](menus.md) does this for you.

## Make the controller rumble

Give `rumble` a strength from 0 to 1, and a time in updates. 60 updates are one second, also when your game draws only 30 [frames](glossary.md#frame) a second:

```rust
rumble(1.0, 20);
```

Reference: [`rumble`](api/controllers.md#rumble)

The rumble stops by itself. A new call replaces the one before.

A motor needs time to start, so a player does not feel a very short rumble. Start with these values:

| For | Call |
|---|---|
| A tap, such as a button or a small step | `rumble(1.0, 12)` |
| A hit or a landing | `rumble(1.0, 20)` |
| An explosion | `rumble(1.0, 40)` |

- **Use at least 12 updates.** A player hardly feels 6 updates, and does not feel 3.
- **Use full strength for a short rumble.** A motor is only on or off. With a strength of 0.5 it is on in half of the updates, so give a weak rumble at least 30.

## Support more players

`player` returns the controller in port 1, 2, 3 or 4. This scene moves one ship with each of two controllers:

```rust,tests
use porpoise::input::{player, rumble_player};

struct Race {
    ships: [Vec2; 2],
}

impl Default for Race {
    fn default() -> Self {
        Race { ships: [vec2(200, 240), vec2(440, 240)] }
    }
}

impl Scene for Race {
    fn update(&mut self) {
        for port in 1..=2 {
            let pad = player(port);
            self.ships[port - 1] += pad.stick * 5;
            if pad.just_pressed(A) {
                rumble_player(port, 0.5, 20);
            }
        }
    }

    fn draw(&self) {
        for ship in self.ships {
            draw(SHIP, ship);
        }
    }
}

it!("moves the second ship with the second controller", {
    start(Race::default());

    controller(2).push_stick(1, 0);
    wait(10);
    expect(current_scene::<Race>().ships[0].x).to_be(200.0);
    expect(current_scene::<Race>().ships[1].x).to_be_greater_than(440);
});
```

Reference: [`vec2`](api/numbers.md#vec2), [`player`](api/controllers.md#player), [`Port::just_pressed`](api/controllers.md#portjust_pressed), [`rumble_player`](api/controllers.md#rumble_player), [`draw`](api/pictures.md#draw), [`it!`](api/testing.md#it), [`start`](api/testing.md#start), [`controller`](api/testing.md#controller), [`Controller::push_stick`](api/testing.md#controllerpush_stick), [`wait`](api/testing.md#wait), [`expect`](api/testing.md#expect), [`current_scene`](api/testing.md#current_scene), [`Expect::to_be`](api/testing.md#expectto_be), [`Expect::to_be_greater_than`](api/testing.md#expectto_be_greater_than)

- `stick`, `c_stick`, `left` and `right` are fields of a controller, so write them without `()`. `left` and `right` are the triggers.
- `just_pressed`, `held` and `connected` are functions. `connected()` is false when no controller is plugged into the port.
- Ports count from 1. Lists count from 0, so the example uses `port - 1`.
- The test belongs in `src/tests.rs`. In a [test](testing.md), `controller(2)` plugs in the second controller and presses its buttons. Controller 1 is plugged in from the start.

To try two players in `porpoise dev`, connect a controller to your computer. Open [Dolphin](glossary.md#dolphin), choose Controllers, and configure port 1. That controller is then player 1, and the keyboard is player 2.

## Hide the missing controller message

When port 1 has no controller for half a second (30 updates), Porpoise shows "Plug a controller into port 1". Turn the message off if your game shows its own, or needs no controller. Call `hide_controller_message` once, in `enter` of your first scene. Porpoise calls `enter` when a scene opens:

```rust,scene
struct Title;

impl Scene for Title {
    fn enter(&mut self) {
        porpoise::input::hide_controller_message();
    }

    fn draw(&self) {
        if !connected() {
            center!(240, "Please plug in a controller");
        }
    }
}
```

Reference: [`hide_controller_message`](api/controllers.md#hide_controller_message), [`connected`](api/controllers.md#connected), [`center!`](api/words.md#center)

## Play with the keyboard

In `porpoise dev` and `porpoise play`, these keys work as a controller:

| Controller | Keyboard |
|---|---|
| control stick | arrow keys |
| A, B, X, Y | X, Z, C, V |
| Z, L, R | S, Q, W |
| START | Return |

If Dolphin has a controller set up for port 1, the keyboard is player 2. Add `--keyboard` to make the keyboard player 1.

The keyboard has no keys for the D-pad and the C-stick.

## If a button acts twice

A player who presses A to open a scene still holds A when the new scene starts. `held(A)` is true there, and `just_pressed(A)` is false. Use `just_pressed` for actions, so that one press does one thing.
