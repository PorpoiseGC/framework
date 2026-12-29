<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Models

Models: things with depth. Their commands were made on the Mac, so the console only says where they go and leaves out what nobody can see.

From [`crates/porpoise/src/graphics/model.rs`](../../crates/porpoise/src/graphics/model.rs), [`crates/porpoise/src/graphics/hit.rs`](../../crates/porpoise/src/graphics/hit.rs), [`crates/porpoise/src/graphics/morph.rs`](../../crates/porpoise/src/graphics/morph.rs).

## `EnvironmentMap`

What shines on things: a room seen from its middle, once sharp and once out of focus, for surfaces that are dull. Each is a round picture of all directions, with straight ahead in its middle.

```rust,ignore
struct EnvironmentMap {
    sharp: &'static Texture,
    dull: &'static Texture,
}
```

## `Model`

A model from the `assets` folder, and how it looks this time: `SHIP.rotate(90.0).tint(RED)`.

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

### `rotate`

Turned about its upright axis, in degrees.

```rust,ignore
fn rotate(mut self, degrees: f32) -> Model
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

Its colors times this one, so only darker or more of one color.

```rust,ignore
fn tint(mut self, color: Color) -> Model
```

### `highlight`

Mixes a color in, also a lighter one: `.highlight(OFF_WHITE.fade(0.5))` for something that was hit.

```rust,ignore
fn highlight(mut self, color: Color) -> Model
```

### `reflection`

How much a room shows on it: 0.1 for plastic, 0.5 for metal, 1 for a mirror.

```rust,ignore
fn reflection(mut self, amount: f32) -> Model
```

### `environment`

Other surroundings to reflect.

```rust,ignore
fn environment(mut self, environment: &'static EnvironmentMap) -> Model
```

### `reflection_from_alpha`

Each color has its own gloss: in `colors`, the fourth number says how much, and not how solid it is. Plastic is about 40 of 255, and metal 215.

```rust,ignore
fn reflection_from_alpha(mut self) -> Model
```

### `colors`

Its own colors, exchanged for others.

```rust,ignore
fn colors(mut self, colors: Colors) -> Model
```

### `fade`

Less than 1 lets you see through it. Draw those last.

```rust,ignore
fn fade(mut self, amount: f32) -> Model
```

### `transparent`

For a model whose own colors or picture let you see through it. Draw those last.

```rust,ignore
fn transparent(mut self) -> Model
```

### `fade_whole`

Less than 1 lets you see through it, but not to its own inside: for something that goes away as a whole.

```rust,ignore
fn fade_whole(mut self, amount: f32) -> Model
```

### `glow`

Adds its light to what is behind it. Draw those last.

```rust,ignore
fn glow(mut self) -> Model
```

### `only_where_hidden`

Only drawn where something else hides it, to show where it is. Draw it after what is in front.

```rust,ignore
fn only_where_hidden(mut self) -> Model
```

### `draw_on`

Where it stands when it is part of something else: `WHEEL.draw_on(&car)`, where `car` turns and moves the car.

```rust,ignore
fn draw_on(self, whole: &Matrix)
```

### `raycast`

How far along a ray this model is hit, when it is drawn at this place. `None` for a miss.

```rust,ignore
fn raycast(self, at: impl Into<Vec3>, ray: Ray) -> Option<f32>
```

## `Morph`

One thing in a pose of its own. Two that differ need two of these.

### `new`

In the first pose: `Morph::new(&FLAG)`.

```rust,ignore
fn new(poses: &'static Poses) -> Morph
```

### `pose`

0 is the first pose, 1 the second, and 0.5 is halfway between them. Call it in `update`.

```rust,ignore
fn pose(&mut self, pose: f32)
```

### `model`

The shape as it is now, to draw it: `draw(self.flag.model(), vec3(0, 1, 0))`.

```rust,ignore
fn model(&self) -> Model
```
