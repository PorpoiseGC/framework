# Drawing

Draw images, shapes, particles and scrolling worlds in 2D. The reference lists every function for [images](api/pictures.md), [shapes](api/shapes.md) and [colors](api/colors.md).

Call these functions in `draw`, unless a section says otherwise. Porpoise clears the screen and calls `draw` for each [frame](glossary.md#frame).

## Draw an image

Save an image as `assets/ship.png`, and your code can use it as `SHIP`. `draw` puts the middle of the image at a position in pixels:

```rust
draw(SHIP, vec2(320, 240));
```

Reference: [`draw`](api/pictures.md#draw), [`vec2`](api/numbers.md#vec2)

The screen is 640 pixels wide and 480 high. `vec2(0, 0)` is the top left, and `y` grows downwards. What you draw later covers what you drew before.

## Turn, tint and fade

Chain these methods to change how an image looks. The image itself stays as it is:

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

Reference: [`draw`](api/pictures.md#draw), [`Image::scale`](api/pictures.md#imagescale), [`Image::rotate`](api/pictures.md#imagerotate), [`Image::tint`](api/pictures.md#imagetint), [`Image::fade`](api/pictures.md#imagefade), [`Image::size`](api/pictures.md#imagesize), [`Image::mirror`](api/pictures.md#imagemirror), [`Image::glow`](api/pictures.md#imageglow)

![Two rows of images in the order of the code. A blue ship: plain, larger, rotated, tinted brown and faded. A yellow star: larger, stretched, mirrored, tinted green and glowing](pictures/looks.png)

| Method | What it does |
|---|---|
| `.scale(2.0)` | makes the image twice as large |
| `.size(100.0, 40.0)` | makes it exactly 100 pixels wide and 40 high |
| `.rotate(45.0)` | rotates it clockwise, in degrees |
| `.mirror()` | swaps left and right |
| `.tint(RED)` | multiplies its colors by a color, so a tint can only darken. `WHITE` changes nothing |
| `.fade(0.3)` | sets the opacity: 0 is invisible, 1 is opaque |
| `.glow()` | adds its colors to what is behind it, for fire and light |
| `.anchor_top_left()` | puts its top left corner at the position |

To draw one image in many colors, paint the file in white and gray, and tint it. The order of these methods does not matter, except that `size` replaces an earlier `scale` or `mirror`.

<a id="a-picture-that-moves"></a>

## Animate with a sprite sheet

A [sprite sheet](glossary.md#sprite-sheet) is one PNG with several drawings of equal size. `frame` takes the number of a drawing, how many are in a row, and how many rows there are. The first drawing is number 0. This walk has four drawings in one row, and shows each for 8 [updates](glossary.md#update):

```rust
draw(WALK.frame(update_count() / 8 % 4, 4, 1), ship);
```

Reference: [`draw`](api/pictures.md#draw), [`Image::frame`](api/pictures.md#imageframe), [`update_count`](api/scenes.md#update_count)

<a id="sparks"></a>

## Particles

`Particles` draws many small copies of an image that fly apart and fade, for explosions and magic. Keep one in your scene, and call its `update` and `draw`. This scene lets off fireworks:

```rust,scene,show=sparks
struct Fireworks {
    sparks: Particles,
}

impl Default for Fireworks {
    fn default() -> Self {
        Fireworks { sparks: Particles::new(STAR).gravity(0.05) }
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

Reference: [`Particles::new`](api/pictures.md#particlesnew), [`Particles::gravity`](api/pictures.md#particlesgravity), [`Particles::update`](api/pictures.md#particlesupdate), [`every`](api/scenes.md#every), [`random`](api/numbers.md#random), [`Particles::burst`](api/pictures.md#particlesburst), [`Particles::draw`](api/pictures.md#particlesdraw)

![Two bursts of gold stars on a dark sky](pictures/sparks.png)

A particle lives for 20 to 45 updates. One `Particles` holds up to 512, and `burst` leaves out the rest. With a gravity of 0, they do not fall.

## Shapes

The position of a rectangle is its top left corner. Circles have their position in the middle:

```rust,draw,show=shapes
gradient(0, 0, 640, 480, NIGHT, BLUE); // x, y, width, height, top color, bottom color
rectangle(60, 80, 140, 100, ORANGE); // x, y, width, height
circle(vec2(320, 130), 55, SKY); // middle, radius
polygon(&[vec2(510, 75), vec2(580, 185), vec2(440, 185)], GREEN);
line(vec2(60, 260), vec2(580, 260), 4, GOLD); // from, to, thickness
quad_gradient([vec2(60, 310), vec2(580, 310), vec2(580, 400), vec2(60, 400)], [RED, PURPLE, SKY, GREEN]);
```

Reference: [`gradient`](api/shapes.md#gradient), [`rectangle`](api/shapes.md#rectangle), [`circle`](api/shapes.md#circle), [`polygon`](api/shapes.md#polygon), [`line`](api/shapes.md#line), [`quad_gradient`](api/shapes.md#quad_gradient)

![An orange rectangle, a blue circle, a green triangle, a gold line, and a band with a different color in each corner](pictures/shapes.png)

A `polygon` must be convex: no corner may point inwards. Build other shapes from several polygons.

## Colors

Use a [named color](api/colors.md#use-a-named-color) such as `GOLD`, or make one with red, green and blue from 0 to 255:

```rust
rectangle(40, 60, 200, 8, rgb(255, 128, 0));
rectangle(40, 80, 200, 8, GOLD.fade(0.5)); // half transparent
rectangle(40, 100, 200, 8, GOLD.mix(RED, 0.3)); // 30% of the way to red
```

Reference: [`rectangle`](api/shapes.md#rectangle), [`rgb`](api/colors.md#rgb), [`Color::fade`](api/colors.md#colorfade), [`Color::mix`](api/colors.md#colormix)

Two colors belong to the whole game. Set them in `enter` of your first scene:

```rust
background(BLACK); // behind everything, NIGHT if you do not set it
accent(PINK); // titles and the chosen row of a menu, GOLD if you do not set it
```

Reference: [`background`](api/shapes.md#background), [`accent`](api/shapes.md#accent)

To use the [accent color](glossary.md#accent) in your own drawing, write `ACCENT`. It works for images, shapes and text, but not in a 3D model, a [mesh](glossary.md#mesh) or a `Canvas`.

<a id="a-picture-that-the-game-paints"></a>

## Paint an image pixel by pixel

A `Canvas` is an image that your code paints, for a map, a chart or an emulator. The canvas below is 64 by 32 pixels, and is drawn 8 times as large:

```rust
let mut screen = Canvas::new(64, 32).sharp();
screen.paint(|x, y| if (x + y) % 2 == 0 { OFF_WHITE } else { NIGHT });
screen.set(3, 4, RED);
draw(screen.image().scale(8.0), vec2(320, 240));
```

Reference: [`Canvas::new`](api/pictures.md#canvasnew), [`Canvas::sharp`](api/pictures.md#canvassharp), [`Canvas::paint`](api/pictures.md#canvaspaint), [`Canvas::set`](api/pictures.md#canvasset), [`draw`](api/pictures.md#draw), [`Canvas::image`](api/pictures.md#canvasimage), [`Image::scale`](api/pictures.md#imagescale)

`sharp` keeps hard edges between the pixels when you scale the canvas.

Keep the canvas in your scene, and paint it only when something changes. After each change, the next `draw` waits until the graphics chip has finished its work.

## Scroll a large world

Give `scroll` the position in your world that belongs at the top left of the screen. It moves everything in 2D that you draw after it. This camera follows the ship:

```rust
scroll(ship - vec2(320, 240));
draw(STAR, vec2(900, 200));
scroll((0, 0)); // back to the screen, for the score
text!(40, 30, "Score {}", score);
```

Reference: [`scroll`](api/shapes.md#scroll), [`draw`](api/pictures.md#draw), [`text!`](api/words.md#text-1)

For a level made of squares, see [tile maps](tile-maps.md).

## Support wide TVs

Call `wide_screen(true)` when the player has a 16:9 TV, for example from an option in a menu. The screen is then 853 pixels wide, and nothing looks stretched on such a TV. `page_width()` returns the width that is in use. Write it in place of 640 in your own code, such as `rectangle(0, 0, page_width(), 480, NIGHT)`.

## Draw faster

Porpoise sends images to the graphics chip together when they follow each other and are on the same [sprite sheet](assets.md#how-the-build-stores-your-files). Text and shapes share another sheet. So draw all images first, and then all text and shapes.

For other causes, see [The game is slow](troubleshooting.md#the-game-is-slow).
