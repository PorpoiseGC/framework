<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# Models

Draw 3D models, and rotate, scale and tint them. The build turns a model into a list of commands, so the console only sets its position and leaves out the parts that are out of view.

Included in `porpoise::prelude`, except for the entries that show a `use` line. New to this? Read [3D](../3d.md) first.

| Draw a model |  |
| --- | --- |
| [`Model`](#model) | A model from the `assets` folder, and how to draw it: `SHIP.rotate(90.0).tint(RED)`. |
| [`Model::new`](#modelnew) | Returns a model that shows this data. |
| [`Model::scale`](#modelscale) | Multiplies the size: 2.0 is twice as large. |
| [`Model::stretch`](#modelstretch) | Multiplies the size in each direction of the model separately. |
| [`Model::rotate`](#modelrotate) | Rotates the model about its vertical axis, in degrees. |
| [`Model::tilt`](#modeltilt) | Rotates the model about its x axis, in degrees. |
| [`Model::roll`](#modelroll) | Rotates the model about its z axis, in degrees. |
| [`Model::tint`](#modeltint) | Multiplies the colors by this color, so the model only gets darker. |
| [`Model::highlight`](#modelhighlight) | Mixes in a color, which can be lighter. |
| [`Model::reflection`](#modelreflection) | Reflects a room on the model: 0.1 looks like plastic, 0.5 like metal, and 1 like a mirror. |
| [`Model::environment`](#modelenvironment) | Sets the surroundings that the model reflects. |
| [`Model::reflection_from_alpha`](#modelreflection_from_alpha) | Uses the fourth number of each color as its reflection, and not as its opacity. |
| [`Model::colors`](#modelcolors) | Draws the model with another set of colors, such as `WINTER` from `assets.colors`. |
| [`Model::fade`](#modelfade) | Multiplies the opacity: 0 is invisible, and 1 changes nothing. |
| [`Model::transparent`](#modeltransparent) | Uses the opacity of the model's own colors and textures. |
| [`Model::fade_whole`](#modelfade_whole) | Multiplies the opacity of the model as a whole, so that its own inside stays hidden. |
| [`Model::glow`](#modelglow) | Adds the colors to what is behind the model. |
| [`Model::only_where_hidden`](#modelonly_where_hidden) | Draws the model only where something else hides it, to show where it is. |
| [`Model::draw_on`](#modeldraw_on) | Draws the model as a part of something else: `WHEEL.draw_on(&car)`, where `car` holds the rotation and position of the car. |
| [`Model::raycast`](#modelraycast) | Returns the distance along a ray to this model at a position, or `None` if the ray misses. |

| Reflect the surroundings |  |
| --- | --- |
| [`EnvironmentMap`](#environmentmap) | The surroundings that a model reflects: a sharp image, and a blurred one for dull surfaces. |

| Animate a model |  |
| --- | --- |
| [`Morph`](#morph) | A model between two poses. |
| [`Morph::new`](#morphnew) | Returns the first pose, such as `Morph::new(&FLAG)`. |
| [`Morph::pose`](#morphpose) | Blends to a pose: 0 is the first, 1 the second, and 0.5 is halfway between them. |
| [`Morph::model`](#morphmodel) | Returns the model in its current pose: `draw(self.flag.model(), vec3(0, 1, 0))`. |

## Draw a model

### `Model`

```rust,ignore
struct Model
```

A model from the `assets` folder, and how to draw it: `SHIP.rotate(90.0).tint(RED)`.

#### `Model::new`

```rust,ignore
const fn new(shape: &'static Shape) -> Model
```

Returns a model that shows this data. `assets!` calls it for your files.

#### `Model::scale`

```rust,ignore
fn scale(mut self, by: f32) -> Model
```

Multiplies the size: 2.0 is twice as large.

#### `Model::stretch`

```rust,ignore
fn stretch(mut self, x: f32, y: f32, z: f32) -> Model
```

Multiplies the size in each direction of the model separately.

#### `Model::rotate`

```rust,ignore
fn rotate(mut self, degrees: f32) -> Model
```

Rotates the model about its vertical axis, in degrees. A positive number turns it to its left.

#### `Model::tilt`

```rust,ignore
fn tilt(mut self, degrees: f32) -> Model
```

Rotates the model about its x axis, in degrees. A positive number lifts the front.

#### `Model::roll`

```rust,ignore
fn roll(mut self, degrees: f32) -> Model
```

Rotates the model about its z axis, in degrees. A positive number leans it to its left.

#### `Model::tint`

```rust,ignore
fn tint(mut self, color: Color) -> Model
```

Multiplies the colors by this color, so the model only gets darker. Replaces an earlier `tint`, and keeps a `fade`.

#### `Model::highlight`

```rust,ignore
fn highlight(mut self, color: Color) -> Model
```

Mixes in a color, which can be lighter. The opacity of the color says how much: `.highlight(OFF_WHITE.fade(0.5))` for something that was hit.

#### `Model::reflection`

```rust,ignore
fn reflection(mut self, amount: f32) -> Model
```

Reflects a room on the model: 0.1 looks like plastic, 0.5 like metal, and 1 like a mirror. The default is 0.

#### `Model::environment`

```rust,ignore
fn environment(mut self, environment: &'static EnvironmentMap) -> Model
```

Sets the surroundings that the model reflects. The default is a room.

#### `Model::reflection_from_alpha`

```rust,ignore
fn reflection_from_alpha(mut self) -> Model
```

Uses the fourth number of each color as its reflection, and not as its opacity. About 40 looks like plastic, and 215 like metal.

#### `Model::colors`

```rust,ignore
fn colors(mut self, colors: Colors) -> Model
```

Draws the model with another set of colors, such as `WINTER` from `assets.colors`.

#### `Model::fade`

```rust,ignore
fn fade(mut self, amount: f32) -> Model
```

Multiplies the opacity: 0 is invisible, and 1 changes nothing. You also see the other side of the model through it. Draw transparent models last.

#### `Model::transparent`

```rust,ignore
fn transparent(self) -> Model
```

Uses the opacity of the model's own colors and textures. Draw transparent models last.

#### `Model::fade_whole`

```rust,ignore
fn fade_whole(mut self, amount: f32) -> Model
```

Multiplies the opacity of the model as a whole, so that its own inside stays hidden. For something that disappears. Draw it last.

#### `Model::glow`

```rust,ignore
fn glow(mut self) -> Model
```

Adds the colors to what is behind the model. Draw it last.

#### `Model::only_where_hidden`

```rust,ignore
fn only_where_hidden(mut self) -> Model
```

Draws the model only where something else hides it, to show where it is. Draw it after what is in front.

#### `Model::draw_on`

```rust,ignore
fn draw_on(self, whole: &Matrix)
```

Draws the model as a part of something else: `WHEEL.draw_on(&car)`, where `car` holds the rotation and position of the car.

**Panics**

Panics if `camera` was not called before.

#### `Model::raycast`

```rust,ignore
fn raycast(self, at: impl Into<Vec3>, ray: Ray) -> Option<f32>
```

Returns the distance along a ray to this model at a position, or `None` if the ray misses. Give it the position, rotation and scale that you draw with.

## Reflect the surroundings

### `EnvironmentMap`

```rust,ignore
use porpoise::model::EnvironmentMap;

struct EnvironmentMap
```

The surroundings that a model reflects: a sharp image, and a blurred one for dull surfaces. Each is a round image of all directions, with straight ahead in its middle.

| Field | Type | Meaning |
| --- | --- | --- |
| `sharp` | `&'static Texture` | For strong reflections. |
| `dull` | `&'static Texture` | For weak reflections. |

## Animate a model

### `Morph`

```rust,ignore
use porpoise::morph::Morph;

struct Morph
```

A model between two poses. Two things in different poses need one each.

#### `Morph::new`

```rust,ignore
fn new(poses: &'static Poses) -> Morph
```

Returns the first pose, such as `Morph::new(&FLAG)`.

#### `Morph::pose`

```rust,ignore
fn pose(&mut self, pose: f32)
```

Blends to a pose: 0 is the first, 1 the second, and 0.5 is halfway between them. Values outside the poses use the first or the last. Call it in `update`.

#### `Morph::model`

```rust,ignore
fn model(&self) -> Model
```

Returns the model in its current pose: `draw(self.flag.model(), vec3(0, 1, 0))`.

Made from [`crates/porpoise/src/graphics/model.rs`](../../crates/porpoise/src/graphics/model.rs), [`crates/porpoise/src/graphics/hit.rs`](../../crates/porpoise/src/graphics/hit.rs), [`crates/porpoise/src/graphics/morph.rs`](../../crates/porpoise/src/graphics/morph.rs).
