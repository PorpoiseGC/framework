# Movement that feels right

Good movement is rarely a straight line. These are one word each, and work on numbers. `Vec2` and `Vec3` have some of them too.

| | |
|---|---|
| `x.move_towards(goal, 2)` | by at most 2 each update, and stops exactly there. A lift, a door |
| `x.follow(goal, 5.0)` | fast when it is far and slow when it is near. A camera, a score that counts up |
| `x.lerp(goal, 0.1)` | a tenth of what is left |
| `smoothstep(part)` | for a part from 0 to 1: starts and stops gently |
| `ease_out_back(part)` | grows a little too far and comes back. Words and pictures that appear |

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
            let late = (self.age * 1.6 - number as f32 * 0.3).clamp(0.0, 1.0);
            draw(STAR.scale(3.0 * ease_out_back(late)), vec2(200 + 120 * number, 200));
        }
        text_color(GOLD.fade(smoothstep(self.age)));
        center!(290, "Three stars!");
    }
}
```

![Three large stars in a row above the words Three stars](pictures/pop.png)

## Waves

`sin_degrees` and `cos_degrees` take degrees. `update_count()` makes them move:

```rust
let bob = (update_count() as f32 * 4.0).sin_degrees() * 6.0;
draw(STAR, ship + vec2(0, bob));
```

## Directions

```rust
let way = (vec2(320, 240) - ship).direction(); // one long, towards the middle
ship += way * 2;
draw(SHIP.rotate(way.angle() + 90.0), ship); // this picture points up, and 0 degrees is to the right
if ship.near(vec2(320, 240), 40) {
    log!("close enough");
}
```

| | |
|---|---|
| `way.length()` | how far that is, or how fast |
| `way.rotated(90)` | the same, turned clockwise |
| `a.dot(b)` | how far one goes along the other. Below 0 it points the other way |
| `ship.lerp(goal, 0.5)` | the place halfway |
| `ship.move_by(3, 0)`, `ship.keep_on_screen()`, `ship.is_off_screen()` | what their names say |

`Vec3` has the same in the world, and `cross` and `heading` too. Numbers have `sqrt()`, `floor()` and `round()`, because Rust leaves those out where there is no operating system.

## Lists of things that come and go

`remove_if` takes out what you do not need any more, and says how many that were:

```rust
let mut stars = vec![vec2(100, 500), vec2(200, 100)];
let missed = stars.remove_if(|star| star.is_below_screen());
```

## Chance

```rust
let place = random(0, 640); // from 0 to 640, and both can happen
let size = random(0.5, 1.5); // decimals give a decimal
if one_in(60) {
    log!("about once a second");
}
set_random_seed(7); // the same game every time
```

In a test, chance always starts the same way, so a test that passed once passes again.

Look it up: [Numbers, places and chance](api/numbers.md).
