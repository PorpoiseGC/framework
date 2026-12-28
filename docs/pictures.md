# Pictures

Put `ship.png` in the `assets` folder, and `SHIP` is there to draw. The screen is 640 wide and 480 high, and `point(0, 0)` is the top left.

```rust
draw(SHIP, point(320, 240));
```

## Turn, tint and fade

A picture can look different each time. Put as many of these behind each other as you like.

```rust,draw,show=looks
draw(SHIP, point(90, 150));
draw(SHIP.scale(2.0), point(205, 150));
draw(SHIP.scale(2.0).turn(45.0), point(320, 150));
draw(SHIP.scale(2.0).tint(RED), point(435, 150));
draw(SHIP.scale(2.0).fade(0.3), point(550, 150));

draw(STAR.scale(2.0), point(90, 320));
draw(STAR.size(100.0, 40.0), point(205, 320));
draw(STAR.scale(2.0).mirror(), point(320, 320));
draw(STAR.scale(2.0).tint(SKY), point(435, 320));
draw(STAR.scale(2.0).glow(), point(550, 320));
```

![Ten small pictures of a blue ship and a yellow star: plain, larger, turned, tinted red, faded, stretched, mirrored, tinted blue and glowing](pictures/looks.png)

| | |
|---|---|
| `.scale(2.0)` | twice as large |
| `.turn(45.0)` | clockwise, in degrees |
| `.tint(RED)` | coloured; white changes nothing |
| `.fade(0.3)` | see-through: 0 is gone, 1 is solid |
| `.glow()` | adds its light to what is behind it, for fire and magic |
| `.mirror()` | left for right |
| `.size(100.0, 40.0)` | exactly this large |
| `.corner()` | placed by its top left corner, and not by its middle |

A tint takes colour away, and never adds any: the blue ship with `RED` becomes brown. Draw a picture in white or grey if you want to give it any colour.

What you draw later lies on top.

## A picture that moves

Draw the frames beside each other in one file. `frame` takes one of them: its number, how many are across, and how many down.

```rust
draw(WALK.frame(time() / 8 % 4, 4, 1), ship);
```

## Sparks

One `Sparks` holds all sparks of a scene.

```rust,scene,show=sparks
struct Fireworks {
    sparks: Sparks,
}

impl Default for Fireworks {
    fn default() -> Self {
        Fireworks { sparks: Sparks::new(STAR).pull(0.05) } // how hard they fall
    }
}

impl Scene for Fireworks {
    fn update(&mut self) {
        if every(12) {
            let at = point(random(120, 520), random(100, 320));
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
circle(point(320, 130), 55, SKY);
polygon(&[point(510, 75), point(580, 185), point(440, 185)], GREEN);
line(point(60, 260), point(580, 260), 4, GOLD);
blend([point(60, 310), point(580, 310), point(580, 400), point(60, 400)], [RED, PURPLE, SKY, GREEN]);
```

![An orange box, a blue circle, a green triangle, a gold line, and a band in which four colours flow into each other](pictures/shapes.png)

Many colours have names, such as `GOLD` and `SKY`, and `rgb(255, 128, 0)` makes any other. `GOLD.fade(0.5)` is half see-through, and `GOLD.mix(RED, 0.3)` is a little redder.

Titles and the chosen row of a menu have the **accent colour**, which is gold at first. `accent(PINK)` in `enter` of the first scene gives the whole program its own. Everything flat can use it too: `rectangle(40, 60, 200, 4, ACCENT)`, or `text-accent` in a [view](views.md).

## A picture that the game paints

For an emulator, a map or a scope. Its dots can stay sharp when it is drawn larger.

```rust
let mut screen = Picture::new(64, 32).sharp();
screen.paint(|x, y| if (x + y) % 2 == 0 { WHITE } else { NIGHT });
screen.set(3, 4, RED);
draw(screen.image().scale(8.0), point(320, 240));
```

`fill(NIGHT)` paints all of it in one colour. Keep it in the scene, and paint it only when it changes.

## A world that is larger than the screen

`scroll` says which place comes to the top left corner. Go back to 0 for the words on top.

```rust
scroll(ship - point(320, 240));
draw(STAR, point(900, 200));
scroll((0, 0));
text!(40, 30, "Score {}", score);
```

## For a wide TV

`wide_screen(true)` makes the page 853 wide and not 640, and everything keeps its shape. `page_width()` says which it is, and `center!` finds the middle of both.

Look it up: [Pictures](api/pictures.md), [Shapes](api/shapes.md), [Colours](api/colours.md).
