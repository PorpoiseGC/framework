<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Models

Models: things with depth. Their commands were made on the Mac, so the console only says where they go and leaves out what nobody can see.

From [`crates/porpoise/src/graphics/model.rs`](../../crates/porpoise/src/graphics/model.rs), [`crates/porpoise/src/graphics/hit.rs`](../../crates/porpoise/src/graphics/hit.rs), [`crates/porpoise/src/graphics/bend.rs`](../../crates/porpoise/src/graphics/bend.rs).

## `Room`

What shines on things: a room seen from its middle, once sharp and once out of focus, for surfaces that are dull. Each is a round picture of all directions, with straight ahead in its middle.

```rust,ignore
struct Room {
    sharp: &'static Texture,
    dull: &'static Texture,
}
```

## `Model`

A model from the `assets` folder, and how it looks this time: `SHIP.turn(90.0).tint(RED)`.

### `new`

```rust,ignore
const fn new(shape: &'static Shape) -> Model
```

### `scale`

Larger or smaller: 2.0 is twice as large.

```rust,ignore
fn scale(mut self, by: f32) -> Model
```

### `stretch`

Longer in one direction than in another.

```rust,ignore
fn stretch(mut self, x: f32, y: f32, z: f32) -> Model
```

### `turn`

Turned about its upright axis, in degrees.

```rust,ignore
fn turn(mut self, degrees: f32) -> Model
```

### `tilt`

Nose down.

```rust,ignore
fn tilt(mut self, degrees: f32) -> Model
```

### `roll`

Tipped over to its side.

```rust,ignore
fn roll(mut self, degrees: f32) -> Model
```

### `tint`

Its colours times this one, so only darker or more of one colour.

```rust,ignore
fn tint(mut self, colour: Colour) -> Model
```

### `highlight`

Mixes a colour in, also a lighter one: `.highlight(WHITE.fade(0.5))` for something that was hit.

```rust,ignore
fn highlight(mut self, colour: Colour) -> Model
```

### `shine`

How much a room shows on it: 0.1 for plastic, 0.5 for metal, 1 for a mirror.

```rust,ignore
fn shine(mut self, amount: f32) -> Model
```

### `room`

Another room to shine on it.

```rust,ignore
fn room(mut self, room: &'static Room) -> Model
```

### `glossy`

Each colour has its own gloss: in `colours`, the fourth number says how much, and not how solid it is. Plastic is about 40 of 255, and metal 215.

```rust,ignore
fn glossy(mut self) -> Model
```

### `colours`

Its own colours, exchanged for others.

```rust,ignore
fn colours(mut self, colours: Colours) -> Model
```

### `fade`

Less than 1 lets you see through it. Draw those last.

```rust,ignore
fn fade(mut self, amount: f32) -> Model
```

### `see_through`

For a model whose own colours or picture let you see through it. Draw those last.

```rust,ignore
fn see_through(mut self) -> Model
```

### `dissolve`

Less than 1 lets you see through it, but not to its own inside: for something that goes away as a whole.

```rust,ignore
fn dissolve(mut self, amount: f32) -> Model
```

### `glow`

Adds its light to what is behind it. Draw those last.

```rust,ignore
fn glow(mut self) -> Model
```

### `where_hidden`

Only drawn where something else hides it, to show where it is. Draw it after what is in front.

```rust,ignore
fn where_hidden(mut self) -> Model
```

### `draw_on`

Where it stands when it is part of something else: `WHEEL.draw_on(&car)`, where `car` turns and moves the car.

```rust,ignore
fn draw_on(self, whole: &Matrix)
```

### `hit`

How far along a ray this model is hit, when it is drawn at this place. `None` for a miss.

```rust,ignore
fn hit(self, at: impl Into<Place>, ray: Ray) -> Option<f32>
```

## `Bend`

One thing in a pose of its own. Two that differ need two of these.

### `new`

In the first pose: `Bend::new(&FLAG)`.

```rust,ignore
fn new(poses: &'static Poses) -> Bend
```

### `pose`

0 is the first pose, 1 the second, and 0.5 is halfway between them. Call it in `update`.

```rust,ignore
fn pose(&mut self, pose: f32)
```

### `model`

The shape as it is now, to draw it: `draw(self.flag.model(), place(0, 1, 0))`.

```rust,ignore
fn model(&self) -> Model
```
