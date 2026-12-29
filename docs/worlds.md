# Worlds with depth

`assets/rock.obj` is `ROCK`, with its colors and pictures from the `.mtl` file beside it. Places have a third number, and y points up.

```rust,draw,show=world
camera(Camera::new(vec3(0, 6, 10), vec3(0, 0, 0)).fog(20.0, 40.0, NIGHT));
draw(BOULDER.rotate(update_count() as f32), vec3(2, 0, -3));
draw(STAR.billboard(1.0), vec3(0, 0, 0)); // a picture that stands in the world and faces the camera
if let Some(at) = world_to_screen(vec3(2, 1, -3)) {
    draw(STAR, at); // a mark over something in the world
}
```

![A gray rock and a star that stand in a dark world, and a second star over the rock](pictures/world.png)

Models hide each other by how far away they are, in any order. What you can see through comes last. What nobody can see is left out by Porpoise.

## The look of a model

```rust
let at = vec3(0, 0, -4);
draw(BOULDER.scale(2.0).tint(RED), at); // only darker, or more of one color
draw(BOULDER.highlight(OFF_WHITE.fade(0.5)), at); // lighter too, for something that was hit
draw(BOULDER.reflection(0.5), at); // metal
draw(BOULDER.fade(0.4), at); // see-through
draw(BOULDER.only_where_hidden().tint(SKY), at); // only where something else hides it
draw(BOULDER.glow(), at); // adds its light to what is behind it
draw(BOULDER.fade_whole(0.4), at); // see-through as a whole, without its own inside
```

`transparent()` is for a model whose own colors or picture let you see through it.

## Turn it any way

```rust
let at = vec3(0, 0, -4);
draw(BOULDER.rotate(90.0), at); // about its upright axis
draw(BOULDER.tilt(20.0), at); // nose down
draw(BOULDER.roll(20.0), at); // to its side
draw(BOULDER.stretch(1.0, 2.0, 1.0), at); // twice as high

let goal = vec3(3, 0, -9);
draw(BOULDER.rotate((goal - at).heading()), at); // looks at the goal
```

## Things made of parts

A car has wheels, and they go where it goes. A `Matrix` is a turn and a move in one, and `draw_on` puts a part on it:

```rust
let car = Matrix::rotated(0.0, 30.0, 0.0, vec3(0, 0, -6)); // about x, y and z, and then where to
draw(BOULDER, vec3(0, 0, -6));
let wheel = car.after(&Matrix::rotated(update_count() as f32 * 4.0, 0.0, 0.0, vec3(1, 0, 1))); // turns on its own, at a place on the car
BOULDER.scale(0.3).draw_on(&wheel);
let lamp = car.transform_point(vec3(0, 1, -2)); // where a place on the car is in the world
```

## Shapes that bend

A flag that waves or somebody who walks is a few poses, and a `Morph` mixes them. The build makes the poses: see [assets from your own code](making-assets.md#shapes-that-bend).

## Light

```rust
let eye = Camera::new(vec3(0, 6, 10), vec3(0, 0, 0)).fov(50.0).range(0.1, 200.0);
camera(eye.light(vec3(1, 2, 1), OFF_WHITE, rgb(60, 60, 80))); // from where, the sun, and the shade
camera(eye.ambient(NIGHT).lamp(vec3(0, 3, 0), GOLD).headlight(GRAY)); // up to three, one after the other
```

`fov` is how much the eye sees, so less is a zoom. `range` is how near and how far things are drawn. `screen_center(vec2(420, 240))` moves the middle of the view aside, when words need the room.

## Smooth edges

`antialias` mixes each picture with those before it, so that edges have no steps. It suits things that are looked at calmly, such as a model on a table. You tell it what moves and what else can change, or it would show an old picture:

```rust
let (turn, chosen) = (update_count() as f32, 2);
let eye = Camera::new(vec3(0, 2, 6), vec3(0, 0, 0));
antialias(eye, &[turn], &[chosen], || {
    draw(BOULDER.rotate(turn), vec3(0, 0, 0));
});
```

Once nothing moves, it shows the finished picture again and draws nothing. Words come after it, as usual.

## A shape made by the game

Mazes, hills and worlds of blocks. Build it once, and draw it like a model.

```rust,draw,show=mesh
camera(Camera::new(vec3(2, 3, 3), vec3(1, 0, -4)));
let mut mesh = MeshBuilder::new(); // or MeshBuilder::with(BRICKS), to show a picture on every face
mesh.block(vec3(0, 0, 0), vec3(1, 1, 1), GREEN);
mesh.face([vec3(0, 0, 2), vec3(1, 0, 2), vec3(1, 1, 2), vec3(0, 1, 2)], RED); // bottom left first, and counter-clockwise
let block = mesh.build(); // once, not each time
draw(&block, vec3(0, 0, -5));
draw(block.model().rotate(30.0), vec3(2, 0, -5));
```

![Two green blocks, one of them turned, each with a red wall in front](pictures/mesh.png)

In a game, build the mesh in `enter` or when the world changes, and keep it in the scene.

`face_with_colors` takes a color for each corner, for soft shadows where walls meet. In a mesh with a picture use `WHITE` for a face without shade: `OFF_WHITE` is a little darker. `face_with_image` gives a face another part of the same sheet. `face_with_uvs` takes a color and a spot on the picture for each corner, so a picture can repeat. `MeshBuilder::new().unlit()` shows colors as they are, without light and shade.

## What the player points at

```rust
let ray = ray_through(vec2(320, 240)); // from the eye through the middle of the screen
if let Some(far) = BOULDER.raycast(vec3(0, 0, -4), ray) {
    log!("it is {far} away");
}
if ray.enters(vec3(0, 1, -6), vec3(1, 1, 1)).is_some() {
    log!("a box, given by its middle and half its size");
}
```

## For a wide TV

`wide_screen(true)` makes the page 853 wide and not 640, and everything keeps its shape. `page_width()` says which it is.

Look it up: [Models](api/models.md), [Meshes](api/meshes.md), [Camera and light](api/camera.md).
