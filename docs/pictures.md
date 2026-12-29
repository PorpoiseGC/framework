# Pictures

Put `ship.png` in the `assets` folder, and `SHIP` is there to draw. The screen is 640 wide and 480 high, and `vec2(0, 0)` is the top left.

```rust
draw(SHIP, vec2(320, 240));
```

## Turn, tint and fade

A picture can look different each time. Put as many of these behind each other as you like.

```rust,draw,show=looks
draw(SHIP, vec2(90, 150));
draw(SHIP.scale(2.0), vec2(205, 150));
draw(SHIP.scale(2.0).rotate(45.0), vec2(320, 150));
draw(SHIP.scale(2.0).tint(RED), vec2(435, 150));
draw(SHIP.scale(2.0).fade(0.3), vec2(550, 150));

draw(STAR.scale(2.0), vec2(90, 320));
draw(STAR.size(100.0, 40.0), vec2(205, 320));
draw(STAR.scale(2.0).mirror(), vec2(320, 320));
draw(STAR.scale(2.0).tint(SKY), vec2(435, 320));
draw(STAR.scale(2.0).glow(), vec2(550, 320));
```

![Ten small pictures of a blue ship and a yellow star: plain, larger, turned, tinted red, faded, stretched, mirrored, tinted blue and glowing](pictures/looks.png)

| | |
|---|---|
| `.scale(2.0)` | twice as large |
| `.rotate(45.0)` | clockwise, in degrees |
| `.tint(RED)` | colored; white changes nothing |
| `.fade(0.3)` | see-through: 0 is gone, 1 is solid |
| `.glow()` | adds its light to what is behind it, for fire and magic |
| `.mirror()` | left for right |
| `.size(100.0, 40.0)` | exactly this large |
| `.anchor_top_left()` | placed by its top left corner, and not by its middle |

A tint takes color away, and never adds any: the blue ship with `RED` becomes brown. Draw a picture in white or gray if you want to give it any color.

What you draw later lies on top.

## A picture that moves

Draw the frames beside each other in one file. `frame` takes one of them: its number, how many are across, and how many down.

```rust
draw(WALK.frame(update_count() / 8 % 4, 4, 1), ship);
```

## Sparks

One `Particles` holds all sparks of a scene.

```rust,scene,show=sparks
struct Fireworks {
    sparks: Particles,
}

impl Default for Fireworks {
    fn default() -> Self {
        Fireworks { sparks: Particles::new(STAR).gravity(0.05) } // how hard they fall
    }
}

impl Scene for Fireworks {
    fn update(&mut self) {
        if every(12) {
            let at = vec2(random(120, 520), random(100, 320));
            self.sparks.burst(30, at, GOLD);
        }
        self.sparks.update();
    }

    fn draw(&self) {
        self.sparks.draw();
    }
}
```

![Bursts of gold stars on a dark sky](pictures/sparks.png)

## Shapes

```rust,draw,show=shapes
gradient(0, 0, 640, 480, NIGHT, BLUE);
rectangle(60, 80, 140, 100, ORANGE);
circle(vec2(320, 130), 55, SKY);
polygon(&[vec2(510, 75), vec2(580, 185), vec2(440, 185)], GREEN);
line(vec2(60, 260), vec2(580, 260), 4, GOLD);
quad_gradient([vec2(60, 310), vec2(580, 310), vec2(580, 400), vec2(60, 400)], [RED, PURPLE, SKY, GREEN]);
```

![An orange box, a blue circle, a green triangle, a gold line, and a band in which four colors flow into each other](pictures/shapes.png)

Many colors have names, such as `GOLD` and `SKY`, and `rgb(255, 128, 0)` makes any other. `GOLD.fade(0.5)` is half see-through, and `GOLD.mix(RED, 0.3)` is a little redder.

Titles and the chosen row of a menu have the **accent color**, which is gold at first. `accent(PINK)` in `enter` of the first scene gives the whole program its own. Everything flat can use it too: `rectangle(40, 60, 200, 4, ACCENT)`, or `text-accent` in a [view](views.md).

## A picture that the game paints

For an emulator, a map or a scope. Its dots can stay sharp when it is drawn larger.

```rust
let mut screen = Canvas::new(64, 32).sharp();
screen.paint(|x, y| if (x + y) % 2 == 0 { OFF_WHITE } else { NIGHT });
screen.set(3, 4, RED);
draw(screen.image().scale(8.0), vec2(320, 240));
```

`fill(NIGHT)` paints all of it in one color. Keep it in the scene, and paint it only when it changes.

## A world that is larger than the screen

`scroll` says which place comes to the top left corner. Go back to 0 for the words on top.

```rust
scroll(ship - vec2(320, 240));
draw(STAR, vec2(900, 200));
scroll((0, 0));
text!(40, 30, "Score {}", score);
```

## For a wide TV

`wide_screen(true)` makes the page 853 wide and not 640, and everything keeps its shape. `page_width()` says which it is, and `center!` finds the middle of both.

Look it up: [Pictures](api/pictures.md), [Shapes](api/shapes.md), [Colors](api/colors.md).
