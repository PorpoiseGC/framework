# Movement and math

Move things smoothly, aim at a target, animate with waves, and use random numbers. The [math reference](api/numbers.md) lists every function.

A position on the [screen](drawing.md#draw-an-image) is a `Vec2` with `x` and `y` in pixels. A speed is a `Vec2` too: add it to the position in every [update](glossary.md#update).

## Move towards a goal

Choose the function by how the movement should end. Call it in every update, and store the result:

| Function | Movement | Use it for |
|---|---|---|
| `x.move_towards(goal, 2)` | 2 pixels in each update, and stops at the goal | a lift, a door |
| `x.follow(goal, 5.0)` | fast when far away, slow when near | a camera, a score that counts up |
| `x.lerp(goal, 0.1)` | a tenth of the distance that is left | a point between two values |

With a speed of 3, `follow` takes about a second. With 9, it takes a third of a second.

All three work on `f32`. `Vec2` has `lerp`, and `Vec3` has `lerp` and `move_towards`.

## Animate from 0 to 1

An easing curve makes an animation less stiff. Count from 0 to 1, and pass the number through a curve:

- `smoothstep(part)` starts and stops gently.
- `ease_out_back(part)` goes a little past 1 and comes back.

In this scene, three stars pop up one after the other, and the text fades in:

```rust,scene,show=pop
#[derive(Default)]
struct Won {
    age: f32, // from 0 to 1 in half a second
}

impl Scene for Won {
    fn update(&mut self) {
        self.age = self.age.move_towards(1, 1.0 / 30.0);
    }

    fn draw(&self) {
        for number in 0..3 {
            let part = (self.age * 1.6 - number as f32 * 0.3).clamp(0.0, 1.0);
            draw(STAR.scale(3.0 * ease_out_back(part)), vec2(200 + 120 * number, 200));
        }
        text_color(GOLD.fade(smoothstep(self.age)));
        center!(290, "Three stars!");
    }
}
```

Reference: [`FloatExt::move_towards`](api/numbers.md#floatextmove_towards), [`draw`](api/pictures.md#draw), [`Image::scale`](api/pictures.md#imagescale), [`ease_out_back`](api/numbers.md#ease_out_back), [`vec2`](api/numbers.md#vec2), [`text_color`](api/words.md#text_color), [`Color::fade`](api/colors.md#colorfade), [`smoothstep`](api/numbers.md#smoothstep), [`center!`](api/words.md#center)

![Three large stars in a row above the words Three stars](pictures/pop.png)

## Waves

`sin_degrees` and `cos_degrees` take an angle in degrees. `update_count()` grows by 60 each second, so this star moves up and down by 6 pixels, in 1.5 seconds:

```rust
let offset = (update_count() as f32 * 4.0).sin_degrees() * 6.0;
draw(STAR, ship + vec2(0, offset));
```

Reference: [`update_count`](api/scenes.md#update_count), [`FloatExt::sin_degrees`](api/numbers.md#floatextsin_degrees), [`draw`](api/pictures.md#draw)

## Aim at a target

Subtract two positions to get the way from one to the other. `direction()` gives it the length 1, so you can multiply it by a speed:

```rust
let target = vec2(320, 240);
let direction = (target - ship).direction();
ship += direction * 2;
draw(SHIP.rotate(direction.angle() + 90.0), ship);
```

Reference: [`Vec2::direction`](api/numbers.md#vec2direction), [`draw`](api/pictures.md#draw), [`Image::rotate`](api/pictures.md#imagerotate), [`Vec2::angle`](api/numbers.md#vec2angle)

`angle()` returns degrees, clockwise from the right. The image of the ship points up, so the example adds 90.

| Function | Result |
|---|---|
| `(a - b).length()` | the distance between two positions, in pixels |
| `a.near(b, 40)` | true when the distance is less than 40 pixels |
| `direction.rotated(90)` | the direction, turned clockwise by 90 degrees |
| `a.dot(b)` | the dot product: positive when both point the same way, and negative when they point apart |

In a [3D world](3d.md), `Vec3` has `length`, `near`, `direction` and `dot` too. It also has `cross`, and `heading` for the direction of a model.

## Stay on the screen

`keep_on_screen` stops a position 20 pixels before each edge. `is_off_screen` is true more than 40 pixels outside, and `is_below_screen` more than 20 pixels below the bottom:

```rust
ship.keep_on_screen();
let mut stars = vec![vec2(100, 530), vec2(200, 100)];
let missed = stars.remove_if(|star| star.is_below_screen());
```

Reference: [`Vec2::keep_on_screen`](api/numbers.md#vec2keep_on_screen), [`List::remove_if`](api/numbers.md#listremove_if), [`Vec2::is_below_screen`](api/numbers.md#vec2is_below_screen)

`remove_if` works on every `Vec`. It removes the items for which the condition is true, and returns how many it removed.

The right edge is at 640 pixels, or at 853 after [`wide_screen(true)`](drawing.md#support-wide-tvs).

## Chance

`random` returns a number in a range. `one_in(60)` is true about once in 60 calls, so about once a second in `update`:

```rust
let x = random(0, 640);
let size = random(0.5, 1.5);
if one_in(60) {
    log!("a star appears");
}
```

Reference: [`random`](api/numbers.md#random), [`one_in`](api/numbers.md#one_in), [`log!`](api/scenes.md#log)

With integers, both ends can come up. With decimals, the result is any number between them.

Each start of the game gives other numbers. `set_random_seed(7)` gives the same numbers every time, for example for a daily level. Tests always start with the same seed.
