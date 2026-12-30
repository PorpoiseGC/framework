# Custom graphics

Program the graphics chip yourself, for a look that images, shapes and [models](3d.md) cannot make: several textures on one surface, water that bends what is behind it, your own fog. The reference has [every function](api/graphics-chip.md).

`porpoise::gx` has the functions of [GX](glossary.md#gx), the graphics library of the GameCube, with names that you can search for: `GX_SetTevColorIn` is `tev_color_in`, and `GX_VA_POS` is `Attribute::Position`. Guides for GX in C also apply here: [this table](api/graphics-chip.md#find-a-function-of-gx) has the name in Rust for each function in C.

## Draw a triangle

`gx::draw` lends you the chip. After it, `draw`, `text!` and shapes work as before, on top of what you drew:

```rust,scene
use porpoise::gx::{self, Attribute, ColorSize, Input, Primitive, Size};

const FORMAT: u8 = 2; // one of 8 vertex formats

#[derive(Default)]
struct Triangle;

impl Scene for Triangle {
    fn draw(&self) {
        gx::draw(|gx| {
            gx.orthographic(0.0, 480.0, 0.0, 640.0, 0.0, 10.0);
            gx.position_matrix(0, &[[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, -5.0]]);
            gx.current_matrix(0);
            gx.vertex_inputs(&[(Attribute::Position, Input::Direct), (Attribute::Color0, Input::Direct)]);
            gx.vertex_format(FORMAT, Attribute::Position, 3, Size::F32, 0);
            gx.vertex_color_format(FORMAT, Attribute::Color0, true, ColorSize::Rgba8);
            gx.plain_colors();
            let v = gx.begin(Primitive::Triangles, FORMAT, 3);
            for (x, y, color) in [(320.0, 100.0, GOLD), (480.0, 380.0, RED), (160.0, 380.0, BLUE)] {
                v.xyz(x, y, 0.0);
                v.color(color);
            }
        });
        text!(20, 20, "On top of the triangle");
    }
}
```

Reference: [`gx::draw`](api/graphics-chip.md#draw), [`Gx::orthographic`](api/graphics-chip.md#gxorthographic), [`Gx::position_matrix`](api/graphics-chip.md#gxposition_matrix), [`Gx::current_matrix`](api/graphics-chip.md#gxcurrent_matrix), [`Gx::vertex_inputs`](api/graphics-chip.md#gxvertex_inputs), [`Gx::vertex_format`](api/graphics-chip.md#gxvertex_format), [`Gx::vertex_color_format`](api/graphics-chip.md#gxvertex_color_format), [`Gx::plain_colors`](api/graphics-chip.md#gxplain_colors), [`Gx::begin`](api/graphics-chip.md#gxbegin), [`Vertices::xyz`](api/graphics-chip.md#verticesxyz), [`Vertices::color`](api/graphics-chip.md#verticescolor), [`text!`](api/words.md#text-1)

Each [vertex](glossary.md#vertex) must have exactly the parts that `vertex_inputs` names, and `begin` exactly as many vertices as it says. Otherwise the chip waits for the rest, and the console hangs.

Your code starts with the settings that Porpoise used last. Set everything that your drawing needs: the [matrices](glossary.md#matrix), the vertices, the light, the textures, the stages, the [depth](glossary.md#depth-buffer) and the blending. Afterwards, Porpoise sets the chip up for its own drawing again.

## Make the color of a pixel

A pixel goes through 1 to 16 [stages](glossary.md#tev-stage). Each stage reads up to one texture, and calculates `d + a * (1 - c) + b * c` from four inputs. The two stages below multiply a texture by the vertex color, and then mix in a constant color:

```rust,draw
use porpoise::gx::{self, AlphaIn, ColorIn, Combine, Konst, Raster};

gx::draw(|gx| {
    gx.num_tev_stages(2);
    gx.tev_order(0, Some(0), Some(0), Raster::Color0);
    gx.tev_color_in(0, ColorIn::Zero, ColorIn::Tex, ColorIn::Raster, ColorIn::Zero);
    gx.tev_color_op(0, Combine::default());
    gx.tev_alpha_in(0, AlphaIn::Zero, AlphaIn::Zero, AlphaIn::Zero, AlphaIn::Raster);
    gx.tev_alpha_op(0, Combine::default());
    gx.tev_k_color(0, rgb(40, 60, 120));
    gx.tev_k_color_sel(1, Konst::K0);
    gx.tev_k_alpha_sel(1, Konst::Quarter);
    gx.tev_order(1, None, None, Raster::None);
    gx.tev_color_in(1, ColorIn::Prev, ColorIn::Konst, ColorIn::Half, ColorIn::Zero);
    gx.tev_color_op(1, Combine::default());
    gx.tev_alpha_in(1, AlphaIn::Zero, AlphaIn::Zero, AlphaIn::Zero, AlphaIn::Prev);
    gx.tev_alpha_op(1, Combine::default());
    // … then textures, vertices and begin, as above
});
```

Reference: [`gx::draw`](api/graphics-chip.md#draw), [`Gx::num_tev_stages`](api/graphics-chip.md#gxnum_tev_stages), [`Gx::tev_order`](api/graphics-chip.md#gxtev_order), [`Gx::tev_color_in`](api/graphics-chip.md#gxtev_color_in), [`Gx::tev_color_op`](api/graphics-chip.md#gxtev_color_op), [`Gx::tev_alpha_in`](api/graphics-chip.md#gxtev_alpha_in), [`Gx::tev_alpha_op`](api/graphics-chip.md#gxtev_alpha_op), [`Gx::tev_k_color`](api/graphics-chip.md#gxtev_k_color), [`rgb`](api/colors.md#rgb), [`Gx::tev_k_color_sel`](api/graphics-chip.md#gxtev_k_color_sel), [`Gx::tev_k_alpha_sel`](api/graphics-chip.md#gxtev_k_alpha_sel)

Two stages can share a [texture coordinate](glossary.md#texture-coordinate) only if their textures have the same size. The chip multiplies the coordinate by the size of one of them, and the other texture then appears too large or too small. Give the second texture its own coordinate with `num_tex_gens` and `tex_coord`. If all 8 are in use, set the size with `tex_coord_scale`. A debug build stops with a message when it finds this mistake.

Each stage costs time for every pixel. A stage over the whole screen takes about half a millisecond of the 16.7 that a frame has.

<a id="keep-vertices-in-memory"></a>

## Keep vertices in memory

A `Buffer` is a list that the chip can read. Give it to `vertex_array`, and send only an index for each vertex. After you change a buffer, call `flush`, or the chip reads the old values. Dolphin shows the new values also without `flush`, so [`porpoise check`](scripts.md) finds this mistake and a normal run does not.

`gx.record` records commands once, as a [display list](glossary.md#display-list). The chip then repeats them with `gx.call`, and the processor does almost nothing. Record in `enter`:

```rust,scene
use porpoise::gx::{self, Attribute, Buffer, DisplayList, Input, Primitive, Size};

struct Hill {
    positions: Buffer<[f32; 3]>,
    list: DisplayList,
}

impl Default for Hill {
    fn default() -> Self {
        let positions = Buffer::of(&[[0.0, 5.0, 0.0], [5.0, 0.0, 0.0], [-5.0, 0.0, 0.0]]);
        let list = gx::draw(|gx| {
            gx.vertex_inputs(&[(Attribute::Position, Input::Index16)]);
            gx.vertex_format(2, Attribute::Position, 3, Size::F32, 0);
            gx.record(64, |gx| {
                let v = gx.begin(Primitive::Triangles, 2, 3);
                (0..3).for_each(|i| v.index16(i));
            })
        });
        Hill { positions, list }
    }
}

impl Scene for Hill {
    fn draw(&self) {
        gx::draw(|gx| {
            // … first the matrices and the stages
            gx.vertex_inputs(&[(Attribute::Position, Input::Index16)]);
            gx.vertex_array(Attribute::Position, &self.positions);
            gx.call(&self.list);
        });
    }
}
```

Reference: [`Buffer::of`](api/graphics-chip.md#bufferof), [`gx::draw`](api/graphics-chip.md#draw), [`Gx::vertex_inputs`](api/graphics-chip.md#gxvertex_inputs), [`Gx::vertex_format`](api/graphics-chip.md#gxvertex_format), [`Gx::record`](api/graphics-chip.md#gxrecord), [`Gx::begin`](api/graphics-chip.md#gxbegin), [`Vertices::index16`](api/graphics-chip.md#verticesindex16), [`Gx::vertex_array`](api/graphics-chip.md#gxvertex_array), [`Gx::call`](api/graphics-chip.md#gxcall)

## Change vertices in every frame

`draw` cannot change the fields of your scene, so that drawing never changes the game. Put data that only the drawing needs into a `RefCell`, such as the height of a wave:

```rust,scene
use core::cell::RefCell;
use porpoise::{gx::Buffer, math::sin};

struct Sea {
    heights: RefCell<Buffer<f32>>,
}

impl Default for Sea {
    fn default() -> Self {
        Sea { heights: RefCell::new(Buffer::new(64)) }
    }
}

impl Scene for Sea {
    fn draw(&self) {
        let mut heights = self.heights.borrow_mut();
        for (i, height) in heights.iter_mut().enumerate() {
            *height = sin(i as f32 * 0.5 + update_count() as f32 * 0.05);
        }
        heights.flush();
        // … then draw with it
    }
}
```

Reference: [`Buffer::new`](api/graphics-chip.md#buffernew), [`sin`](api/numbers.md#sin), [`update_count`](api/scenes.md#update_count), [`Buffer::flush`](api/graphics-chip.md#bufferflush)

If the chip draws twice with one buffer in a frame, it may read the second values for the first drawing. Use two buffers for that.

## Use an image, or make a texture

`Texture::from(STAR)` takes an image from `assets`. `Texture::new` makes an empty one, and `pixels_mut` gives you its pixels in the order of the chip: in small tiles. A texture is at most 1024 pixels wide and high.

`copy_screen` copies a part of the screen to a texture of the same size. Draw the world, copy it, and then draw water that reads the copy with a moved coordinate: `ind_tex_order` names an [indirect texture](glossary.md#indirect-texture), and `tev_indirect` moves a coordinate by its color. A copy of the whole screen takes about 0.6 milliseconds.

## Test your drawing

In a test on your computer, every function of `gx` checks its numbers and does nothing else, so your rules and scenes can be tested as usual. To check the look, [compare screenshots](testing.md) in Dolphin.
