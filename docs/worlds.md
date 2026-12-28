# Worlds with depth

`assets/rock.obj` is `ROCK`, with its colours and pictures from the `.mtl` file beside it. Places have a third number, and y points up.

```rust,draw,show=world
camera(Camera::new(place(0, 6, 10), place(0, 0, 0)).fog(20.0, 40.0, NIGHT));
draw(BOULDER.turn(time() as f32), place(2, 0, -3));
draw(STAR.standing(1.0), place(0, 0, 0)); // a picture that stands in the world and faces the camera
if let Some(at) = on_screen(place(2, 1, -3)) {
    draw(STAR, at); // a mark over something in the world
}
```

![A grey rock and a star that stand in a dark world, and a second star over the rock](pictures/world.png)

Models hide each other by how far away they are, in any order. What you can see through comes last. What nobody can see is left out by Porpoise.

## The look of a model

```rust
let at = place(0, 0, -4);
draw(BOULDER.scale(2.0).tint(RED), at); // only darker, or more of one colour
draw(BOULDER.highlight(WHITE.fade(0.5)), at); // lighter too, for something that was hit
draw(BOULDER.shine(0.5), at); // metal
draw(BOULDER.fade(0.4), at); // see-through
draw(BOULDER.where_hidden().tint(SKY), at); // only where something else hides it
```

## Light

```rust
let eye = Camera::new(place(0, 6, 10), place(0, 0, 0)).angle(50.0).range(0.1, 200.0);
camera(eye.light(place(1, 2, 1), WHITE, rgb(60, 60, 80))); // from where, the sun, and the shade
camera(eye.dark(NIGHT).lamp(place(0, 3, 0), GOLD).headlight(GREY)); // up to three, one after the other
```

## A shape made by the game

Mazes, hills and worlds of blocks. Build it once, and draw it like a model.

```rust,draw,show=mesh
camera(Camera::new(place(2, 3, 3), place(1, 0, -4)));
let mut mesh = Mesh::new(); // or Mesh::with(BRICKS), to show a picture on every face
mesh.block(place(0, 0, 0), place(1, 1, 1), GREEN);
mesh.face([place(0, 0, 2), place(1, 0, 2), place(1, 1, 2), place(0, 1, 2)], RED); // bottom left first, and counter-clockwise
let block = mesh.build(); // once, not each time
draw(&block, place(0, 0, -5));
draw(block.model().turn(30.0), place(2, 0, -5));
```

![Two green blocks, one of them turned, each with a red wall in front](pictures/mesh.png)

In a game, build the mesh in `enter` or when the world changes, and keep it in the scene.

`face_shaded` takes a colour for each corner, for soft shadows where walls meet. In a mesh with a picture use `PLAIN` for a face without shade: `WHITE` is a little darker. `face_with` gives a face another part of the same sheet.

## What the player points at

```rust
let ray = ray_through(point(320, 240)); // from the eye through the middle of the screen
if let Some(far) = BOULDER.hit(place(0, 0, -4), ray) {
    log!("it is {far} away");
}
```

## For a wide TV

`wide_screen(true)` makes the page 853 wide and not 640, and everything keeps its shape. `page_width()` says which it is.
