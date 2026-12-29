# Controllers

```rust
if just_pressed(A) {} // just now
if held(B) {} // as long as it is down
ship += stick() * 5; // from -1 to 1 each way, and up is negative
let look = c_stick(); // the yellow one
let pull = trigger_right() - trigger_left(); // each from 0 to 1
rumble(0.8, 15); // how strong, and for how many updates
```

The buttons are called what is printed on them: `A`, `B`, `X`, `Y`, `Z`, `L`, `R` and `START`. The D-pad is `UP`, `DOWN`, `LEFT` and `RIGHT`.

`stick()` has a round dead zone, so a worn stick that rests off its middle moves nothing, and it still reaches full speed. Up is negative because it is negative on the screen too, so `ship += stick() * 5` goes where you push.

A press is never lost in a slow game, even when the button is up again before the next picture. Then `just_pressed(A)` is true and `held(A)` is not. Rumble and repeats count updates, so they last as long in a slow game as in a fast one.

## For menus and boards

`menu_x()` and `menu_y()` are -1, 0 or 1. They listen to the stick and the D-pad, and repeat while you hold them, first slowly and then faster. A cursor on a board needs no more than this:

```rust
let mut cursor = (3, 3);
cursor.0 = (cursor.0 + menu_x()).clamp(0, 9);
cursor.1 = (cursor.1 + menu_y()).clamp(0, 9);
```

## Four players

Players are counted from 1.

```rust
for number in 1..=4 {
    let pad = porpoise::input::player(number);
    if pad.connected() && pad.just_pressed(START) {
        log!("player {number} joins");
        porpoise::input::rumble_player(number, 0.5, 20);
    }
    ship += pad.stick * 5;
}
```

`pad` also has `held`, `c_stick`, `left` and `right`. In `raw` is exactly what the controller says, for a game with a feel of its own.

## Nobody is there

Porpoise tells the player when port 1 is empty. A program that does not need a controller there says so once:

```rust
porpoise::input::hide_controller_message();
```

## A button that opens a scene

It is still `held` in the new scene, but not `just_pressed` there. So the A that starts the game does not also fire the first shot.

Look it up: [Controllers](api/controllers.md).
