<!-- Made by tool/api_docs.py from the comments in the code. Change those, and not this file. -->

# The graphics chip

Draw with the graphics chip's own settings: several textures at once, your own lights, water that bends what is behind it, copies of the screen.

Porpoise's `draw`, `text!` and shapes are enough for most games. Use `gx` for a look that they cannot make. The names are close to those of GX, the library that most guides for the GameCube describe: `GX_SetTevColorIn` is [`Gx::tev_color_in`](#gxtev_color_in). Each function here says what it is in C.

**Example**

```rust
use porpoise::gx::{self, Attribute, ColorSize, Input, Primitive, Size};

gx::draw(|gx| {
    gx.perspective(60.0, 4.0 / 3.0, 1.0, 1000.0);
    gx.position_matrix(0, &[[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, -10.0]]);
    gx.vertex_inputs(&[(Attribute::Position, Input::Direct), (Attribute::Color0, Input::Direct)]);
    gx.vertex_format(2, Attribute::Position, 3, Size::F32, 0);
    gx.vertex_color_format(2, Attribute::Color0, true, ColorSize::Rgba8);
    gx.plain_colors();
    let v = gx.begin(Primitive::Triangles, 2, 3);
    for (x, y) in [(0.0, 2.0), (2.0, -2.0), (-2.0, -2.0)] {
        v.xyz(x, y, 0.0);
        v.color(GOLD);
    }
});
text!(20, 20, "Text and shapes work as usual, on top");
```

Not included in `porpoise::prelude`: each entry shows the `use` line that it needs. New to this? Read [Custom graphics](../graphics-chip.md) first.

| Draw with your own settings |  |
| --- | --- |
| [`draw`](#draw) | Runs your drawing code with full access to the graphics chip. |
| [`Gx`](#gx) | The graphics chip. [`draw`](#draw) lends it to you. |
| [`Gx::viewport`](#gxviewport) | Sets the part of the screen that is drawn to, and the range of depths from 0.0 to 1.0. |
| [`Gx::scissor`](#gxscissor) | Draws only inside this rectangle, in pixels. |
| [`Gx::perspective`](#gxperspective) | Loads a projection for a camera. |
| [`Gx::orthographic`](#gxorthographic) | Loads a projection without perspective. |
| [`Gx::projection`](#gxprojection) | Loads a projection matrix that you made. |
| [`Gx::position_matrix`](#gxposition_matrix) | Loads position matrix 0 to 9, from your units to the camera's. |
| [`Gx::normal_matrix`](#gxnormal_matrix) | Loads the matrix that turns normals, for the position matrix with the same number. |
| [`Gx::texture_matrix`](#gxtexture_matrix) | Loads texture matrix 0 to 9 with three rows, for a coordinate that is divided by its third part. |
| [`Gx::texture_matrix_2x4`](#gxtexture_matrix_2x4) | Loads texture matrix 0 to 9 with two rows. |
| [`Gx::matrix_rows`](#gxmatrix_rows) | Writes rows to the matrix memory of the chip, starting at row `row`. |
| [`Gx::transform_memory`](#gxtransform_memory) | Writes numbers to the memory of the transform unit. |
| [`Gx::current_matrix`](#gxcurrent_matrix) | Chooses the position matrix for vertices that name none. |
| [`Gx::vertex_inputs`](#gxvertex_inputs) | Sets what each vertex has, and turns everything else off. |
| [`Gx::vertex_format`](#gxvertex_format) | Sets how format 0 to 7 stores positions, normals or texture coordinates. |
| [`Gx::vertex_color_format`](#gxvertex_color_format) | Sets how format 0 to 7 stores vertex colors, for `Color0` or `Color1`. |
| [`Gx::vertex_array`](#gxvertex_array) | Sets the array that indices of this attribute point into. |
| [`Gx::vertex_array_raw`](#gxvertex_array_raw) | Sets an array that starts anywhere in memory, with `stride` bytes from one entry to the next. |
| [`Gx::begin`](#gxbegin) | Starts `count` vertices. |
| [`Gx::begin_inline`](#gxbegin_inline) | Writes the command for `count` vertices without sending settings first. |
| [`Gx::count`](#gxcount) | Adds to the numbers of `porpoise perf` and the performance overlay. |
| [`Gx::record`](#gxrecord) | Records everything that `work` sends, and draws nothing. |
| [`Gx::call`](#gxcall) | Draws a display list. |
| [`Gx::num_chans`](#gxnum_chans) | Sets how many colors the vertices give to the stages, 0 to 2. |
| [`Gx::unlit`](#gxunlit) | Uses the first vertex color as it is, or the material color with `From::Register`. |
| [`Gx::channel`](#gxchannel) | Sets how a channel is lit. |
| [`Gx::ambient`](#gxambient) | Sets the light that a channel gets from everywhere, for `From::Register`. |
| [`Gx::material`](#gxmaterial) | Sets the color that a channel multiplies the light by, for `From::Register`. |
| [`Gx::light`](#gxlight) | Loads light 0 to 7. |
| [`Gx::texture`](#gxtexture) | Puts a texture on map 0 to 7. |
| [`Gx::forget_textures`](#gxforget_textures) | Makes the chip read all textures from memory again. |
| [`Gx::num_tex_gens`](#gxnum_tex_gens) | Sets how many texture coordinates each vertex gets, 0 to 8. |
| [`Gx::tex_coord`](#gxtex_coord) | Makes coordinate 0 to 7 from a part of the vertex, times a matrix with two rows. |
| [`Gx::tex_coord_3x4`](#gxtex_coord_3x4) | Makes coordinate 0 to 7 with a matrix of three rows. |
| [`Gx::tex_coord_scale`](#gxtex_coord_scale) | Sets the size in pixels that coordinate 0 to 7 is multiplied by, whatever its textures have. |
| [`Gx::tex_coord_bias`](#gxtex_coord_bias) | Sets in which directions coordinate 0 to 7 repeats, after [`tex_coord_scale`](#gxtex_coord_scale), which turns both off. |
| [`Gx::after_matrix`](#gxafter_matrix) | Loads matrix 0 to 19 for `after` in [`tex_coord_3x4`](#gxtex_coord_3x4). |
| [`Gx::num_tev_stages`](#gxnum_tev_stages) | Sets how many stages each pixel goes through, 1 to 16. |
| [`Gx::plain_colors`](#gxplain_colors) | Shows the vertex colors and nothing else. |
| [`Gx::tev_mode`](#gxtev_mode) | Sets a stage to one of the ready-made ways to join a texture and a color. |
| [`Gx::tev_order`](#gxtev_order) | Sets the coordinate, the texture and the vertex color that a stage reads. |
| [`Gx::tev_color_in`](#gxtev_color_in) | Sets the four colors that go into a stage. [`ColorIn`](#colorin) has the formula. |
| [`Gx::tev_alpha_in`](#gxtev_alpha_in) | Sets the four alphas that go into a stage. |
| [`Gx::tev_color_op`](#gxtev_color_op) | Sets how a stage joins its four colors, and where the result goes. |
| [`Gx::tev_alpha_op`](#gxtev_alpha_op) | Sets how a stage joins its four alphas, and where the result goes. |
| [`Gx::tev_register`](#gxtev_register) | Sets a register that stages read as `C0` to `C2` and `A0` to `A2`. |
| [`Gx::tev_register_wide`](#gxtev_register_wide) | Sets a register to values from -1024 to 1023, where 255 is full. |
| [`Gx::tev_k_color`](#gxtev_k_color) | Sets constant 0 to 3, which a stage reads as `Konst`. |
| [`Gx::tev_k_color_sel`](#gxtev_k_color_sel) | Chooses the constant that `ColorIn::Konst` is in this stage. |
| [`Gx::tev_k_alpha_sel`](#gxtev_k_alpha_sel) | Chooses the constant that `AlphaIn::Konst` is in this stage. |
| [`Gx::tev_swap`](#gxtev_swap) | Chooses the swap tables of a stage, for the vertex color and for the texture. |
| [`Gx::swap_table`](#gxswap_table) | Sets which parts of a color swap table 0 to 3 gives. |
| [`Gx::num_ind_stages`](#gxnum_ind_stages) | Sets how many indirect stages there are, 0 to 4. |
| [`Gx::ind_tex_order`](#gxind_tex_order) | Sets the coordinate and the texture that indirect stage 0 to 3 reads. |
| [`Gx::ind_tex_coord_scale`](#gxind_tex_coord_scale) | Makes the coordinate of indirect stage 0 to 3 smaller. |
| [`Gx::ind_tex_matrix`](#gxind_tex_matrix) | Sets `M0`, `M1` or `M2`, which turns the color of an indirect texture into a distance. |
| [`Gx::tev_indirect`](#gxtev_indirect) | Moves the texture coordinate of a stage by the color of another texture. |
| [`Gx::tev_direct`](#gxtev_direct) | Lets a stage read its texture without an indirect one. |
| [`Gx::alpha_test`](#gxalpha_test) | Draws only pixels whose alpha passes both tests, or one of them. |
| [`Gx::no_alpha_test`](#gxno_alpha_test) | Draws every pixel, whatever its alpha. |
| [`Gx::depth`](#gxdepth) | Sets which pixels are hidden by what is already there, and whether new pixels write their depth. |
| [`Gx::early_depth`](#gxearly_depth) | Tests the depth before the texture is read, which is faster. |
| [`Gx::blend`](#gxblend) | Mixes a pixel with the screen: `source * source_factor + screen * screen_factor`. |
| [`Gx::no_blend`](#gxno_blend) | Replaces what is on the screen. |
| [`Gx::cull`](#gxcull) | Skips the triangles that show this side. |
| [`Gx::write_color`](#gxwrite_color) | Turns the color of new pixels on or off. |
| [`Gx::point_size`](#gxpoint_size) | Sets the size of points, in sixths of a pixel. |
| [`Gx::fog`](#gxfog) | Sets the fog of a perspective view. |
| [`Gx::no_fog`](#gxno_fog) | Turns the fog off. |
| [`Gx::raw_register`](#gxraw_register) | Writes a register of the pixel pipeline as the chip has it, for what GX has no function for. |
| [`Gx::copy_screen`](#gxcopy_screen) | Copies a rectangle of the screen to a texture, and keeps drawing on the screen. |
| [`Gx::clear_values`](#gxclear_values) | Sets the color and the depth that a copy with `clear` leaves. |
| [`Gx::count_pixels`](#gxcount_pixels) | Starts to count pixels from 0. |
| [`wait`](#wait) | Waits until the graphics chip has drawn everything. |

| Send vertices |  |
| --- | --- |
| [`Vertices`](#vertices) | Sends the vertices that [`Gx::begin`](#gxbegin) announced. |
| [`Vertices::matrix`](#verticesmatrix) | Chooses the matrix for this vertex. |
| [`Vertices::position`](#verticesposition) | Sends a position of three `F32` numbers. |
| [`Vertices::xyz`](#verticesxyz) | Sends three `F32` numbers, for a position or a normal. |
| [`Vertices::color`](#verticescolor) | Sends a color as `ColorSize::Rgba8`. |
| [`Vertices::uv`](#verticesuv) | Sends a texture coordinate of two `F32` numbers. |
| [`Vertices::index8`](#verticesindex8) | Names an entry of an array, for an attribute with `Input::Index8`. |
| [`Vertices::index16`](#verticesindex16) | Names an entry of an array, for an attribute with `Input::Index16`. |
| [`Vertices::u8`](#verticesu8) | Sends one number of 8 bits. |
| [`Vertices::i16`](#verticesi16) | Sends one signed number of 16 bits. |
| [`Vertices::u32`](#verticesu32) | Sends one number of 32 bits. |
| [`Vertices::f32`](#verticesf32) | Sends one `F32` number. |
| [`Primitive`](#primitive) | How vertices become points, lines or triangles. |
| [`Attribute`](#attribute) | A part of a vertex. |
| [`Input`](#input) | Where the chip finds an attribute of a vertex. |
| [`Size`](#size) | The numbers that a position, normal or texture coordinate is made of. |
| [`ColorSize`](#colorsize) | How a vertex color is stored. |
| [`Slot`](#slot) | A place for a matrix in the memory of the graphics chip. |
| [`Slot::position`](#slotposition) | Returns the slot of position matrix 0 to 9. |
| [`Slot::texture`](#slottexture) | Returns the slot of texture matrix 0 to 9. |

| Keep data for the chip |  |
| --- | --- |
| [`Buffer`](#buffer) | A list of numbers for the graphics chip, such as positions, colors or the pixels of a texture. |
| [`Buffer::new`](#buffernew) | Returns a buffer with `length` zeros. |
| [`Buffer::of`](#bufferof) | Returns a buffer with a copy of these values. |
| [`Buffer::flush`](#bufferflush) | Writes the values from the processor's cache to memory, and waits until they are there. |
| [`Buffer::flush_range`](#bufferflush_range) | Writes only a part of the values to memory. |
| [`Buffer::reload`](#bufferreload) | Forgets what the processor's cache has. |
| [`Plain`](#plain) | Numbers that the graphics chip can read as they are. |
| [`Texture`](#texture) | A texture that your game made, or that the graphics chip copied from the screen. |
| [`Texture::new`](#texturenew) | Returns a black texture of this size, with memory of its own. |
| [`Texture::from_raw`](#texturefrom_raw) | Returns a texture that shows pixels which something else owns. |
| [`Texture::filter`](#texturefilter) | Sets how the texture is read when it is smaller and larger on the screen. |
| [`Texture::lod`](#texturelod) | Sets the filters, the last mipmap that is used, and the bias of the mipmap. |
| [`Texture::size`](#texturesize) | Returns the width and height in pixels. |
| [`Texture::pixels_mut`](#texturepixels_mut) | Returns the pixels, in the order that the chip reads them: in small tiles. |
| [`Texture::flush`](#textureflush) | Writes the pixels to memory, and tells the chip to forget the old ones. |
| [`texture_bytes`](#texture_bytes) | Returns how many bytes a texture with its mipmaps needs. |
| [`TextureFormat`](#textureformat) | How a texture is stored. |
| [`Wrap`](#wrap) | What a texture shows outside of its edges. |
| [`Filter`](#filter) | How a texture is read when it is smaller or larger on the screen. |
| [`DisplayList`](#displaylist) | Commands that were recorded once, and that the chip repeats by itself. |
| [`DisplayList::bytes`](#displaylistbytes) | Returns the size in bytes, a multiple of 32. |

| Set the light |  |
| --- | --- |
| [`Light`](#light) | A light. |
| [`Channel`](#channel) | A light channel. |
| [`From`](#from) | Where a channel gets its material or ambient color. |
| [`Diffuse`](#diffuse) | How the angle to a light counts. |
| [`Attenuation`](#attenuation) | How the distance or the direction of a light counts. |

| Make the color of a pixel |  |
| --- | --- |
| [`Raster`](#raster) | What a stage reads as its color from the vertices. |
| [`ColorIn`](#colorin) | A color that goes into a stage. |
| [`AlphaIn`](#alphain) | An alpha that goes into a stage. |
| [`Combine`](#combine) | How a stage works on its four inputs. |
| [`Op`](#op) | How a stage joins its four inputs. |
| [`Bias`](#bias) | What a stage adds to its result. |
| [`Scale`](#scale) | What a stage multiplies its result by. |
| [`Register`](#register) | Where a stage writes its result. |
| [`Mode`](#mode) | A ready-made stage. |
| [`Konst`](#konst) | The constant that `ColorIn::Konst` or `AlphaIn::Konst` stands for in a stage. |
| [`Part`](#part) | A part of a color, for a swap table. |

| Move a texture with another |  |
| --- | --- |
| [`Indirect`](#indirect) | How the color of one texture moves the coordinate of a stage, for [`Gx::tev_indirect`](#gxtev_indirect). |
| [`IndirectFormat`](#indirectformat) | How many bits of a color move a coordinate, for [`Indirect`](#indirect). |
| [`IndirectBias`](#indirectbias) | Which parts of the color can move a coordinate both ways. |
| [`IndirectMatrix`](#indirectmatrix) | The matrix that turns a color into a distance. |
| [`IndirectWrap`](#indirectwrap) | After how many pixels a moved coordinate starts again. |
| [`Source`](#source) | What a texture coordinate is made from. |

| Finish a pixel |  |
| --- | --- |
| [`Test`](#test) | A comparison with what is already there. |
| [`Join`](#join) | How two alpha tests join. |
| [`Factor`](#factor) | What a color is multiplied by before the two are added. |
| [`Cull`](#cull) | The side of a triangle that is not drawn. |
| [`Fog`](#fog) | How fog grows with the distance. |
| [`PointTexture`](#pointtexture) | How large a point or a line is on its texture. |

| Count pixels |  |
| --- | --- |
| [`pixels`](#pixels) | Returns the number of pixels that passed the depth test since [`Gx::count_pixels`](#gxcount_pixels). |

## Draw with your own settings

### `draw`

```rust,ignore
use porpoise::gx::draw;

fn draw<R>(work: impl FnOnce(&mut Gx) -> R) -> R
```

Runs your drawing code with full access to the graphics chip.

Everything that was drawn before is below. Set every setting that your drawing needs: it starts with those that Porpoise used last, and they differ from frame to frame.

Draw images, models and text before or after it, and not inside: Porpoise does not know what you set.

Afterwards Porpoise sets the chip up for its own drawing again. These keep your values until the next `draw`: the registers and constants of the stages, position matrices 1 to 9, texture matrices, lights, and [`Gx::clear_values`](#gxclear_values) until the end of the frame.

In `enter` or `update`, use it only to make display lists and textures. What you draw there can end up in the frame before.

### `Gx`

```rust,ignore
use porpoise::gx::Gx;

struct Gx
```

The graphics chip. [`draw`](#draw) lends it to you.

#### `Gx::viewport`

```rust,ignore
fn viewport(&mut self, x: f32, y: f32, width: f32, height: f32, near: f32, far: f32)
```

Sets the part of the screen that is drawn to, and the range of depths from 0.0 to 1.0.

0.0 is near and 1.0 is far. Two worlds in two halves of the range never cut each other. Set the fog again after this.

In C: `GX_SetViewport`.

#### `Gx::scissor`

```rust,ignore
fn scissor(&mut self, x: u32, y: u32, width: u32, height: u32)
```

Draws only inside this rectangle, in pixels.

In C: `GX_SetScissor`.

#### `Gx::perspective`

```rust,ignore
fn perspective(&mut self, fov: f32, aspect: f32, near: f32, far: f32) -> [[f32; 4]; 4]
```

Loads a projection for a camera. `fov` is the height of the view in degrees. Returns the matrix.

In C: `guPerspective`, `GX_LoadProjectionMtx`.

#### `Gx::orthographic`

```rust,ignore
fn orthographic(&mut self, top: f32, bottom: f32, left: f32, right: f32, near: f32, far: f32)
```

Loads a projection without perspective. The edges are in your own units, and depth goes from `near` to `far`.

In C: `guOrtho`, `GX_LoadProjectionMtx`.

#### `Gx::projection`

```rust,ignore
fn projection(&mut self, matrix: &[[f32; 4]; 4], is_perspective: bool)
```

Loads a projection matrix that you made.

In C: `GX_LoadProjectionMtx`.

#### `Gx::position_matrix`

```rust,ignore
fn position_matrix(&mut self, number: u8, matrix: &Rows)
```

Loads position matrix 0 to 9, from your units to the camera's.

In C: `GX_LoadPosMtxImm`.

#### `Gx::normal_matrix`

```rust,ignore
fn normal_matrix(&mut self, number: u8, matrix: &Rows)
```

Loads the matrix that turns normals, for the position matrix with the same number.

In C: `GX_LoadNrmMtxImm`.

#### `Gx::texture_matrix`

```rust,ignore
fn texture_matrix(&mut self, number: u8, matrix: &Rows)
```

Loads texture matrix 0 to 9 with three rows, for a coordinate that is divided by its third part.

In C: `GX_LoadTexMtxImm`.

#### `Gx::texture_matrix_2x4`

```rust,ignore
fn texture_matrix_2x4(&mut self, number: u8, matrix: &[[f32; 4]; 2])
```

Loads texture matrix 0 to 9 with two rows.

In C: `GX_LoadTexMtxImm`.

#### `Gx::matrix_rows`

```rust,ignore
fn matrix_rows(&mut self, row: u16, rows: &[[f32; 4]])
```

Writes rows to the matrix memory of the chip, starting at row `row`. This is the fastest way to load several matrices, and works in a display list.

#### `Gx::transform_memory`

```rust,ignore
fn transform_memory(&mut self, address: u16, values: &[f32])
```

Writes numbers to the memory of the transform unit.

The rows of position matrices start at 0, and the rows of normal matrices, with three numbers each, at 0x400.

#### `Gx::current_matrix`

```rust,ignore
fn current_matrix(&mut self, number: u8)
```

Chooses the position matrix for vertices that name none.

In C: `GX_SetCurrentMtx`.

#### `Gx::vertex_inputs`

```rust,ignore
fn vertex_inputs(&mut self, inputs: &[(Attribute, Input)])
```

Sets what each vertex has, and turns everything else off.

In C: `GX_ClearVtxDesc`, `GX_SetVtxDesc`.

#### `Gx::vertex_format`

```rust,ignore
fn vertex_format(&mut self, format: u8, attribute: Attribute, numbers: u8, size: Size, fraction: u8)
```

Sets how format 0 to 7 stores positions, normals or texture coordinates. A position has 2 or 3 numbers, a normal 3, and a coordinate 1 or 2. `fraction` is how many bits of a whole number are behind the point.

In C: `GX_SetVtxAttrFmt`.

#### `Gx::vertex_color_format`

```rust,ignore
fn vertex_color_format(&mut self, format: u8, attribute: Attribute, has_alpha: bool, size: ColorSize)
```

Sets how format 0 to 7 stores vertex colors, for `Color0` or `Color1`.

In C: `GX_SetVtxAttrFmt`.

#### `Gx::vertex_array`

```rust,ignore
fn vertex_array<T: Plain>(&mut self, attribute: Attribute, values: &Buffer<T>)
```

Sets the array that indices of this attribute point into. The chip reads it while it draws, so keep the buffer and [`flush`](#bufferflush) it after a change.

In C: `GX_SetArray`.

#### `Gx::vertex_array_raw`

```rust,ignore
unsafe fn vertex_array_raw(&mut self, attribute: Attribute, start: *const u8, stride: u8)
```

Sets an array that starts anywhere in memory, with `stride` bytes from one entry to the next.

In C: `GX_SetArray`.

**Safety**

The memory must stay for as long as the chip may draw with it.

#### `Gx::begin`

```rust,ignore
fn begin(&mut self, primitive: Primitive, format: u8, count: usize) -> Vertices<'_>
```

Starts `count` vertices. Write exactly that many, with everything that [`vertex_inputs`](#gxvertex_inputs) named. Otherwise the chip hangs.

In C: `GX_Begin`.

**Panics**

Panics if `format` is above 7 or `count` above 65,535. In a debug build, also if two stages share a coordinate for textures of different sizes, see [`tev_order`](#gxtev_order).

#### `Gx::begin_inline`

```rust,ignore
fn begin_inline(&mut self, primitive: Primitive, format: u8, count: usize) -> Vertices<'_>
```

Writes the command for `count` vertices without sending settings first. Use it for the second and later strips in [`record`](#gxrecord), and where every byte counts.

**Panics**

Panics if `format` is above 7 or `count` above 65,535.

#### `Gx::count`

```rust,ignore
fn count(&mut self, vertices: u32, triangles: u32)
```

Adds to the numbers of `porpoise perf` and the performance overlay. `begin` counts by itself, and [`call`](#gxcall) cannot know what is in a list.

#### `Gx::record`

```rust,ignore
fn record(&mut self, most_bytes: usize, work: impl FnOnce(&mut Gx)) -> DisplayList
```

Records everything that `work` sends, and draws nothing. `most_bytes` is the room for it: a strip takes 3 bytes, and each vertex what its inputs take.

In C: `GX_BeginDispList`, `GX_EndDispList`.

**Panics**

Panics if the commands do not fit in `most_bytes`.

#### `Gx::call`

```rust,ignore
fn call(&mut self, list: &DisplayList)
```

Draws a display list.

In C: `GX_CallDispList`.

#### `Gx::num_chans`

```rust,ignore
fn num_chans(&mut self, count: u8)
```

Sets how many colors the vertices give to the stages, 0 to 2.

In C: `GX_SetNumChans`.

#### `Gx::unlit`

```rust,ignore
fn unlit(&mut self, channel: Channel, from: From)
```

Uses the first vertex color as it is, or the material color with `From::Register`.

In C: `GX_SetChanCtrl`.

#### `Gx::channel`

```rust,ignore
fn channel(
    &mut self, channel: Channel, lights: Option<u8>, ambient: From, material: From, diffuse: Diffuse,
    attenuation: Attenuation,
)
```

Sets how a channel is lit. `lights` has one bit for each light, and `None` turns the light off.

In C: `GX_SetChanCtrl`.

#### `Gx::ambient`

```rust,ignore
fn ambient(&mut self, channel: Channel, color: Color)
```

Sets the light that a channel gets from everywhere, for `From::Register`.

In C: `GX_SetChanAmbColor`.

#### `Gx::material`

```rust,ignore
fn material(&mut self, channel: Channel, color: Color)
```

Sets the color that a channel multiplies the light by, for `From::Register`.

In C: `GX_SetChanMatColor`.

#### `Gx::light`

```rust,ignore
fn light(&mut self, number: u8, light: &Light)
```

Loads light 0 to 7.

In C: `GX_InitLightPos`, `GX_InitLightDir`, `GX_InitLightColor`, `GX_InitLightAttn`, `GX_LoadLightObj`.

#### `Gx::texture`

```rust,ignore
fn texture(&mut self, map: u8, texture: &Texture)
```

Puts a texture on map 0 to 7.

In C: `GX_LoadTexObj`.

#### `Gx::forget_textures`

```rust,ignore
fn forget_textures(&mut self)
```

Makes the chip read all textures from memory again. Call it after it copied to one, or after you changed one.

In C: `GX_InvalidateTexAll`.

#### `Gx::num_tex_gens`

```rust,ignore
fn num_tex_gens(&mut self, count: u8)
```

Sets how many texture coordinates each vertex gets, 0 to 8.

In C: `GX_SetNumTexGens`.

#### `Gx::tex_coord`

```rust,ignore
fn tex_coord(&mut self, coordinate: u8, source: Source, matrix: Slot)
```

Makes coordinate 0 to 7 from a part of the vertex, times a matrix with two rows.

In C: `GX_SetTexCoordGen2`.

#### `Gx::tex_coord_3x4`

```rust,ignore
fn tex_coord_3x4(&mut self, coordinate: u8, source: Source, matrix: Slot, normalize: bool, after: Option<u8>)
```

Makes coordinate 0 to 7 with a matrix of three rows. With `normalize`, the result gets length 1 before the matrix `after`, 0 to 19.

In C: `GX_SetTexCoordGen2`.

#### `Gx::tex_coord_scale`

```rust,ignore
fn tex_coord_scale(&mut self, coordinate: u8, size: Option<(u16, u16)>)
```

Sets the size in pixels that coordinate 0 to 7 is multiplied by, whatever its textures have. Without it, the chip takes the size of a texture that the coordinate reads.

Use it when stages must share a coordinate for textures of different sizes, because all 8 are in use. Each side has 1 to 1024 pixels. `None` takes the size from the texture again, from the next [`tev_order`](#gxtev_order) on. Each [`draw`](#draw) starts with `None`.

In C: `GX_SetTexCoordScaleManually`, `GX_SetTexCoordBias`.

**Panics**

Panics if a side is 0 or above 1024.

#### `Gx::tex_coord_bias`

```rust,ignore
fn tex_coord_bias(&mut self, coordinate: u8, across: bool, down: bool)
```

Sets in which directions coordinate 0 to 7 repeats, after [`tex_coord_scale`](#gxtex_coord_scale), which turns both off.

The chip then moves the coordinates of a triangle by whole repeats, close to 0, where they are exact. Turn a direction on if all textures of the coordinate repeat or are uniform in it. A texture with `Wrap::Clamp` would show another part. Without `tex_coord_scale`, the chip takes this from the texture.

In C: `GX_SetTexCoordBias`.

#### `Gx::after_matrix`

```rust,ignore
fn after_matrix(&mut self, number: u8, matrix: &Rows)
```

Loads matrix 0 to 19 for `after` in [`tex_coord_3x4`](#gxtex_coord_3x4).

In C: `GX_LoadTexMtxImm`.

#### `Gx::num_tev_stages`

```rust,ignore
fn num_tev_stages(&mut self, count: u8)
```

Sets how many stages each pixel goes through, 1 to 16. Each one costs time for every pixel.

In C: `GX_SetNumTevStages`.

#### `Gx::plain_colors`

```rust,ignore
fn plain_colors(&mut self)
```

Shows the vertex colors and nothing else.

#### `Gx::tev_mode`

```rust,ignore
fn tev_mode(&mut self, stage: u8, mode: Mode)
```

Sets a stage to one of the ready-made ways to join a texture and a color.

In C: `GX_SetTevOp`.

#### `Gx::tev_order`

```rust,ignore
fn tev_order(&mut self, stage: u8, coordinate: Option<u8>, map: Option<u8>, color: Raster)
```

Sets the coordinate, the texture and the vertex color that a stage reads.

Two stages can share a coordinate only if their textures have the same size, because the chip multiplies the coordinate by the size of one of them. Give each size a coordinate of its own, or set the size with [`tex_coord_scale`](#gxtex_coord_scale). A debug build stops with a message in [`begin`](#gxbegin) or [`call`](#gxcall), if this drawing set both stages and both textures.

In C: `GX_SetTevOrder`.

#### `Gx::tev_color_in`

```rust,ignore
fn tev_color_in(&mut self, stage: u8, a: ColorIn, b: ColorIn, c: ColorIn, d: ColorIn)
```

Sets the four colors that go into a stage. [`ColorIn`](#colorin) has the formula.

In C: `GX_SetTevColorIn`.

#### `Gx::tev_alpha_in`

```rust,ignore
fn tev_alpha_in(&mut self, stage: u8, a: AlphaIn, b: AlphaIn, c: AlphaIn, d: AlphaIn)
```

Sets the four alphas that go into a stage. The formula is the one of [`ColorIn`](#colorin).

In C: `GX_SetTevAlphaIn`.

#### `Gx::tev_color_op`

```rust,ignore
fn tev_color_op(&mut self, stage: u8, how: Combine)
```

Sets how a stage joins its four colors, and where the result goes.

In C: `GX_SetTevColorOp`.

#### `Gx::tev_alpha_op`

```rust,ignore
fn tev_alpha_op(&mut self, stage: u8, how: Combine)
```

Sets how a stage joins its four alphas, and where the result goes.

In C: `GX_SetTevAlphaOp`.

#### `Gx::tev_register`

```rust,ignore
fn tev_register(&mut self, register: Register, color: Color)
```

Sets a register that stages read as `C0` to `C2` and `A0` to `A2`.

In C: `GX_SetTevColor`.

#### `Gx::tev_register_wide`

```rust,ignore
fn tev_register_wide(&mut self, register: Register, color: [i16; 4])
```

Sets a register to values from -1024 to 1023, where 255 is full.

In C: `GX_SetTevColorS10`.

#### `Gx::tev_k_color`

```rust,ignore
fn tev_k_color(&mut self, number: u8, color: Color)
```

Sets constant 0 to 3, which a stage reads as `Konst`.

In C: `GX_SetTevKColor`.

#### `Gx::tev_k_color_sel`

```rust,ignore
fn tev_k_color_sel(&mut self, stage: u8, from: Konst)
```

Chooses the constant that `ColorIn::Konst` is in this stage.

In C: `GX_SetTevKColorSel`.

#### `Gx::tev_k_alpha_sel`

```rust,ignore
fn tev_k_alpha_sel(&mut self, stage: u8, from: Konst)
```

Chooses the constant that `AlphaIn::Konst` is in this stage.

In C: `GX_SetTevKAlphaSel`.

**Panics**

Panics for `K0` to `K3`, which are colors. Use `K0Alpha` to `K3Alpha`.

#### `Gx::tev_swap`

```rust,ignore
fn tev_swap(&mut self, stage: u8, color: u8, texture: u8)
```

Chooses the swap tables of a stage, for the vertex color and for the texture.

In C: `GX_SetTevSwapMode`.

#### `Gx::swap_table`

```rust,ignore
fn swap_table(&mut self, table: u8, [r, g, b, a]: [Part; 4])
```

Sets which parts of a color swap table 0 to 3 gives. Porpoise sets all four back after `draw`.

In C: `GX_SetTevSwapModeTable`.

#### `Gx::num_ind_stages`

```rust,ignore
fn num_ind_stages(&mut self, count: u8)
```

Sets how many indirect stages there are, 0 to 4. Each one reads a texture that moves the coordinates of others.

In C: `GX_SetNumIndStages`.

#### `Gx::ind_tex_order`

```rust,ignore
fn ind_tex_order(&mut self, indirect: u8, coordinate: u8, map: u8)
```

Sets the coordinate and the texture that indirect stage 0 to 3 reads.

In C: `GX_SetIndTexOrder`.

#### `Gx::ind_tex_coord_scale`

```rust,ignore
fn ind_tex_coord_scale(&mut self, indirect: u8, s: u8, t: u8)
```

Makes the coordinate of indirect stage 0 to 3 smaller. It is divided by 2 to the power of `s` and `t`, 0 to 8. Use it when the stage shares its coordinate with a larger texture. Each [`draw`](#draw) starts with 0.

In C: `GX_SetIndTexCoordScale`.

#### `Gx::ind_tex_matrix`

```rust,ignore
fn ind_tex_matrix(&mut self, matrix: IndirectMatrix, values: &[[f32; 3]; 2], exponent: i8)
```

Sets `M0`, `M1` or `M2`, which turns the color of an indirect texture into a distance. Every number is from -1.0 to below 1.0, and all are multiplied by 2 to the power of `exponent`.

In C: `GX_SetIndTexMatrix`.

#### `Gx::tev_indirect`

```rust,ignore
fn tev_indirect(&mut self, stage: u8, how: Indirect)
```

Moves the texture coordinate of a stage by the color of another texture.

In C: `GX_SetTevIndirect`.

#### `Gx::tev_direct`

```rust,ignore
fn tev_direct(&mut self, stage: u8)
```

Lets a stage read its texture without an indirect one.

In C: `GX_SetTevDirect`.

#### `Gx::alpha_test`

```rust,ignore
fn alpha_test(&mut self, test: Test, value: u8, join: Join, test2: Test, value2: u8)
```

Draws only pixels whose alpha passes both tests, or one of them. An alpha is 0 to 255.

In C: `GX_SetAlphaCompare`.

#### `Gx::no_alpha_test`

```rust,ignore
fn no_alpha_test(&mut self)
```

Draws every pixel, whatever its alpha.

In C: `GX_SetAlphaCompare`.

#### `Gx::depth`

```rust,ignore
fn depth(&mut self, on: bool, test: Test, write: bool)
```

Sets which pixels are hidden by what is already there, and whether new pixels write their depth.

In C: `GX_SetZMode`.

#### `Gx::early_depth`

```rust,ignore
fn early_depth(&mut self, on: bool)
```

Tests the depth before the texture is read, which is faster. It must be off for a texture with holes that writes its depth.

In C: `GX_SetZCompLoc`.

#### `Gx::blend`

```rust,ignore
fn blend(&mut self, source: Factor, screen: Factor)
```

Mixes a pixel with the screen: `source * source_factor + screen * screen_factor`.

In C: `GX_SetBlendMode`.

#### `Gx::no_blend`

```rust,ignore
fn no_blend(&mut self)
```

Replaces what is on the screen.

In C: `GX_SetBlendMode`.

#### `Gx::cull`

```rust,ignore
fn cull(&mut self, side: Cull)
```

Skips the triangles that show this side.

In C: `GX_SetCullMode`.

#### `Gx::write_color`

```rust,ignore
fn write_color(&mut self, on: bool)
```

Turns the color of new pixels on or off. Their depth is still written.

In C: `GX_SetColorUpdate`.

#### `Gx::point_size`

```rust,ignore
fn point_size(&mut self, sixths: u8, texture: PointTexture)
```

Sets the size of points, in sixths of a pixel.

In C: `GX_SetPointSize`.

#### `Gx::fog`

```rust,ignore
fn fog(&mut self, kind: Fog, start: f32, end: f32, near: f32, far: f32, color: Color)
```

Sets the fog of a perspective view. `near` and `far` are those of [`perspective`](#gxperspective). It is also right when the [`viewport`](#gxviewport) has only a part of the depth range.

In C: `GX_SetFog`.

#### `Gx::no_fog`

```rust,ignore
fn no_fog(&mut self)
```

Turns the fog off.

#### `Gx::raw_register`

```rust,ignore
unsafe fn raw_register(&mut self, value: u32)
```

Writes a register of the pixel pipeline as the chip has it, for what GX has no function for. The top 8 bits are its number.

**Safety**

Some registers start a copy to memory. The value must not make the chip write to memory that something else uses.

#### `Gx::copy_screen`

```rust,ignore
fn copy_screen(&mut self, to: &Texture, [x, y, width, height]: [u16; 4], half: bool, clear: bool)
```

Copies a rectangle of the screen to a texture, and keeps drawing on the screen. With `half`, the copy has half the width and height, softened. The texture must have the size of the copy, because the chip writes all of it.

The next use of the texture waits for the copy. Vertices that read an array which the chip wrote need [`wait`](#wait) instead.

In C: `GX_SetTexCopySrc`, `GX_SetTexCopyDst`, `GX_CopyTex`, `GX_PixModeSync`, `GX_InvalidateTexAll`.

**Panics**

Panics if the texture has another size than the copy, or the format `Cmpr`, which the chip cannot write.

#### `Gx::clear_values`

```rust,ignore
fn clear_values(&mut self, color: Color, depth: u32)
```

Sets the color and the depth that a copy with `clear` leaves. The greatest depth is `0xFFFFFF`.

In C: `GX_SetCopyClear`.

#### `Gx::count_pixels`

```rust,ignore
fn count_pixels(&mut self)
```

Starts to count pixels from 0. Read the count with [`pixels`](#pixels). A [`zone`](performance.md#zone) inside also starts from 0, if it counts pixels.

In C: `GX_ClearPixMetric`.

### `wait`

```rust,ignore
use porpoise::gx::wait;

fn wait()
```

Waits until the graphics chip has drawn everything. Call it before you read or free what the chip may still use.

In C: `GX_DrawDone`.

## Send vertices

### `Vertices`

```rust,ignore
use porpoise::gx::Vertices;

struct Vertices<'a>(PhantomData<&'a mut Gx>)
```

Sends the vertices that [`Gx::begin`](#gxbegin) announced. No other call is possible until you are done with it.

Send the parts of each vertex in this order: matrices, position, normal, colors, texture coordinates. Porpoise does not check them: the chip takes every number as the next part of the format.

#### `Vertices::matrix`

```rust,ignore
fn matrix(self, slot: Slot)
```

Chooses the matrix for this vertex.

In C: `GX_MatrixIndex1x8`.

#### `Vertices::position`

```rust,ignore
fn position(self, at: Vec3)
```

Sends a position of three `F32` numbers.

#### `Vertices::xyz`

```rust,ignore
fn xyz(self, x: f32, y: f32, z: f32)
```

Sends three `F32` numbers, for a position or a normal.

In C: `GX_Position3f32`, `GX_Normal3f32`.

#### `Vertices::color`

```rust,ignore
fn color(self, color: Color)
```

Sends a color as `ColorSize::Rgba8`.

In C: `GX_Color1u32`.

#### `Vertices::uv`

```rust,ignore
fn uv(self, u: f32, v: f32)
```

Sends a texture coordinate of two `F32` numbers.

In C: `GX_TexCoord2f32`.

#### `Vertices::index8`

```rust,ignore
fn index8(self, index: u8)
```

Names an entry of an array, for an attribute with `Input::Index8`.

In C: `GX_Position1x8`, `GX_Normal1x8`, `GX_Color1x8`, `GX_TexCoord1x8`.

#### `Vertices::index16`

```rust,ignore
fn index16(self, index: u16)
```

Names an entry of an array, for an attribute with `Input::Index16`.

In C: `GX_Position1x16`, `GX_Normal1x16`, `GX_Color1x16`, `GX_TexCoord1x16`.

#### `Vertices::u8`

```rust,ignore
fn u8(self, value: u8)
```

Sends one number of 8 bits.

#### `Vertices::i16`

```rust,ignore
fn i16(self, value: i16)
```

Sends one signed number of 16 bits.

#### `Vertices::u32`

```rust,ignore
fn u32(self, value: u32)
```

Sends one number of 32 bits.

#### `Vertices::f32`

```rust,ignore
fn f32(self, value: f32)
```

Sends one `F32` number.

### `Primitive`

```rust,ignore
use porpoise::gx::Primitive;

names!
```

How vertices become points, lines or triangles.

| Value | Meaning |
| --- | --- |
| `Quads` | `GX_QUADS` |
| `Triangles` | `GX_TRIANGLES` |
| `TriangleStrip` | `GX_TRIANGLESTRIP` |
| `TriangleFan` | `GX_TRIANGLEFAN` |
| `Lines` | `GX_LINES` |
| `LineStrip` | `GX_LINESTRIP` |
| `Points` | `GX_POINTS` |

### `Attribute`

```rust,ignore
use porpoise::gx::Attribute;

names!
```

A part of a vertex. `PositionMatrix` and `TexMatrix0` to `TexMatrix7` choose a matrix for each vertex, and are always direct.

| Value | Meaning |
| --- | --- |
| `PositionMatrix` | `GX_VA_PTNMTXIDX` |
| `TexMatrix0` | `GX_VA_TEX0MTXIDX` |
| `TexMatrix1` | `GX_VA_TEX1MTXIDX` |
| `TexMatrix2` | `GX_VA_TEX2MTXIDX` |
| `TexMatrix3` | `GX_VA_TEX3MTXIDX` |
| `TexMatrix4` | `GX_VA_TEX4MTXIDX` |
| `TexMatrix5` | `GX_VA_TEX5MTXIDX` |
| `TexMatrix6` | `GX_VA_TEX6MTXIDX` |
| `TexMatrix7` | `GX_VA_TEX7MTXIDX` |
| `Position` | `GX_VA_POS` |
| `Normal` | `GX_VA_NRM` |
| `Color0` | `GX_VA_CLR0` |
| `Color1` | `GX_VA_CLR1` |
| `Tex0` | `GX_VA_TEX0` |
| `Tex1` | `GX_VA_TEX1` |
| `Tex2` | `GX_VA_TEX2` |
| `Tex3` | `GX_VA_TEX3` |
| `Tex4` | `GX_VA_TEX4` |
| `Tex5` | `GX_VA_TEX5` |
| `Tex6` | `GX_VA_TEX6` |
| `Tex7` | `GX_VA_TEX7` |

### `Input`

```rust,ignore
use porpoise::gx::Input;

names!
```

Where the chip finds an attribute of a vertex.

`Direct` is in the command itself. The others give the number of an entry in an array.

| Value | Meaning |
| --- | --- |
| `None` | `GX_NONE` |
| `Direct` | `GX_DIRECT` |
| `Index8` | `GX_INDEX8` |
| `Index16` | `GX_INDEX16` |

### `Size`

```rust,ignore
use porpoise::gx::Size;

names!
```

The numbers that a position, normal or texture coordinate is made of.

| Value | Meaning |
| --- | --- |
| `U8` | `GX_U8` |
| `I8` | `GX_S8` |
| `U16` | `GX_U16` |
| `I16` | `GX_S16` |
| `F32` | `GX_F32` |

### `ColorSize`

```rust,ignore
use porpoise::gx::ColorSize;

names!
```

How a vertex color is stored.

| Value | Meaning |
| --- | --- |
| `Rgb565` | `GX_RGB565` |
| `Rgb8` | `GX_RGB8` |
| `Rgbx8` | `GX_RGBX8` |
| `Rgba4` | `GX_RGBA4` |
| `Rgba6` | `GX_RGBA6` |
| `Rgba8` | `GX_RGBA8` |

### `Slot`

```rust,ignore
use porpoise::gx::Slot;

struct Slot
```

A place for a matrix in the memory of the graphics chip. A vertex names it with [`Vertices::matrix`](#verticesmatrix).

#### `Slot::position`

```rust,ignore
const fn position(number: u8) -> Slot
```

Returns the slot of position matrix 0 to 9. Its normal matrix has the same number.

#### `Slot::texture`

```rust,ignore
const fn texture(number: u8) -> Slot
```

Returns the slot of texture matrix 0 to 9.

## Keep data for the chip

### `Buffer`

```rust,ignore
use porpoise::gx::Buffer;

struct Buffer<T: Plain>
```

A list of numbers for the graphics chip, such as positions, colors or the pixels of a texture. It starts with zeros.

Use it like a slice. After a change, call [`flush`](#bufferflush), or the chip reads old values. Work in the background cannot have a buffer: let it return a `Vec`, and copy that.

#### `Buffer::new`

```rust,ignore
fn new(length: usize) -> Buffer<T>
```

Returns a buffer with `length` zeros.

**Panics**

Panics if there is not enough memory.

#### `Buffer::of`

```rust,ignore
fn of(values: &[T]) -> Buffer<T>
```

Returns a buffer with a copy of these values.

#### `Buffer::flush`

```rust,ignore
fn flush(&self)
```

Writes the values from the processor's cache to memory, and waits until they are there. Then tells the chip to forget the old ones.

#### `Buffer::flush_range`

```rust,ignore
fn flush_range(&self, range: core::ops::Range<usize>)
```

Writes only a part of the values to memory.

**Panics**

Panics if the range is not inside the buffer.

#### `Buffer::reload`

```rust,ignore
fn reload(&mut self)
```

Forgets what the processor's cache has. Call it before reading what the graphics chip wrote here, after [`wait`](#wait).

### `Plain`

```rust,ignore
use porpoise::gx::Plain;

unsafe trait Plain: Copy + 'static
```

Numbers that the graphics chip can read as they are.

**Safety**

Any bytes must be a valid value of the type.

### `Texture`

```rust,ignore
use porpoise::gx::Texture;

struct Texture
```

A texture that your game made, or that the graphics chip copied from the screen.

`Texture::from` takes an [`Image`](pictures.md#image) from the assets.

#### `Texture::new`

```rust,ignore
fn new(width: u16, height: u16, format: TextureFormat, wrap: Wrap, mip_levels: u8) -> Texture
```

Returns a black texture of this size, with memory of its own. With `mip_levels` above 1, the memory also holds the smaller copies, one after the other.

#### `Texture::from_raw`

```rust,ignore
unsafe fn from_raw(
    pixels: *const u8, width: u16, height: u16, format: TextureFormat, wrap: Wrap, mip_levels: u8,
) -> Texture
```

Returns a texture that shows pixels which something else owns.

**Safety**

`pixels` must start at a multiple of 32, hold all pixels of the texture, and stay there for as long as the chip may draw with it.

#### `Texture::filter`

```rust,ignore
fn filter(&mut self, smaller: Filter, larger: Filter, bias: f32, anisotropy: u8)
```

Sets how the texture is read when it is smaller and larger on the screen. A lower `bias` keeps the sharper mipmaps for longer. `anisotropy` is 0, 1 or 2, and costs time.

#### `Texture::lod`

```rust,ignore
fn lod(&mut self, smaller: Filter, larger: Filter, last: u8, bias: f32, anisotropy: u8, edge: bool)
```

Sets the filters, the last mipmap that is used, and the bias of the mipmap.

With `edge`, a pixel finds its mipmap by its edges, and not by its middle.

#### `Texture::size`

```rust,ignore
fn size(&self) -> (u16, u16)
```

Returns the width and height in pixels.

#### `Texture::pixels_mut`

```rust,ignore
fn pixels_mut(&mut self) -> &mut [u8]
```

Returns the pixels, in the order that the chip reads them: in small tiles. Call [`flush`](#textureflush) after a change. Returns an empty slice when something else owns the pixels.

#### `Texture::flush`

```rust,ignore
fn flush(&self)
```

Writes the pixels to memory, and tells the chip to forget the old ones.

### `texture_bytes`

```rust,ignore
use porpoise::gx::texture_bytes;

fn texture_bytes(width: u16, height: u16, format: TextureFormat, mip_levels: u8) -> usize
```

Returns how many bytes a texture with its mipmaps needs.

### `TextureFormat`

```rust,ignore
use porpoise::gx::TextureFormat;

names!
```

How a texture is stored. `Cmpr` has 4 bits for each pixel.

| Value | Meaning |
| --- | --- |
| `I4` | `GX_TF_I4` |
| `I8` | `GX_TF_I8` |
| `Ia4` | `GX_TF_IA4` |
| `Ia8` | `GX_TF_IA8` |
| `Rgb565` | `GX_TF_RGB565` |
| `Rgb5a3` | `GX_TF_RGB5A3` |
| `Rgba8` | `GX_TF_RGBA8` |
| `Cmpr` | `GX_TF_CMPR` |

### `Wrap`

```rust,ignore
use porpoise::gx::Wrap;

names!
```

What a texture shows outside of its edges.

| Value | Meaning |
| --- | --- |
| `Clamp` | `GX_CLAMP` |
| `Repeat` | `GX_REPEAT` |
| `Mirror` | `GX_MIRROR` |

### `Filter`

```rust,ignore
use porpoise::gx::Filter;

names!
```

How a texture is read when it is smaller or larger on the screen. The names with `Mip` need mipmaps.

| Value | Meaning |
| --- | --- |
| `Near` | `GX_NEAR` |
| `Linear` | `GX_LINEAR` |
| `NearMipNear` | `GX_NEAR_MIP_NEAR` |
| `LinearMipNear` | `GX_LIN_MIP_NEAR` |
| `NearMipLinear` | `GX_NEAR_MIP_LIN` |
| `LinearMipLinear` | `GX_LIN_MIP_LIN` |

### `DisplayList`

```rust,ignore
use porpoise::gx::DisplayList;

struct DisplayList
```

Commands that were recorded once, and that the chip repeats by itself. Make one with [`Gx::record`](#gxrecord).

#### `DisplayList::bytes`

```rust,ignore
fn bytes(&self) -> usize
```

Returns the size in bytes, a multiple of 32.

## Set the light

### `Light`

```rust,ignore
use porpoise::gx::Light;

struct Light
```

A light. Its position and direction are in camera space. Without a direction it shines everywhere.

| Field | Type | Meaning |
| --- | --- | --- |
| `position` | `Vec3` | In camera space. |
| `direction` | `Vec3` | Where it shines to, for a spot light. Zero shines everywhere. |
| `color` | `Color` | White by default. |
| `angle` | `[f32; 3]` | How the angle counts: `a0 + a1 * cos + a2 * cos²`. |
| `distance` | `[f32; 3]` | How the distance counts: the light is divided by `k0 + k1 * distance + k2 * distance²`. |

### `Channel`

```rust,ignore
use porpoise::gx::Channel;

names!
```

A light channel. `Color0` and `Alpha0` are separate, and `Both0` sets the two together.

| Value | Meaning |
| --- | --- |
| `Color0` | `GX_COLOR0` |
| `Color1` | `GX_COLOR1` |
| `Alpha0` | `GX_ALPHA0` |
| `Alpha1` | `GX_ALPHA1` |
| `Both0` | `GX_COLOR0A0` |
| `Both1` | `GX_COLOR1A1` |

### `From`

```rust,ignore
use porpoise::gx::From;

names!
```

Where a channel gets its material or ambient color.

| Value | Meaning |
| --- | --- |
| `Register` | `GX_SRC_REG` |
| `Vertex` | `GX_SRC_VTX` |

### `Diffuse`

```rust,ignore
use porpoise::gx::Diffuse;

names!
```

How the angle to a light counts.

| Value | Meaning |
| --- | --- |
| `None` | `GX_DF_NONE` |
| `Signed` | `GX_DF_SIGNED` |
| `Clamp` | `GX_DF_CLAMP` |

### `Attenuation`

```rust,ignore
use porpoise::gx::Attenuation;

names!
```

How the distance or the direction of a light counts.

| Value | Meaning |
| --- | --- |
| `Specular` | `GX_AF_SPEC` |
| `Spot` | `GX_AF_SPOT` |
| `None` | `GX_AF_NONE` |

## Make the color of a pixel

### `Raster`

```rust,ignore
use porpoise::gx::Raster;

names!
```

What a stage reads as its color from the vertices.

| Value | Meaning |
| --- | --- |
| `Color0` | `GX_COLOR0A0` |
| `Color1` | `GX_COLOR1A1` |
| `Zero` | `GX_COLORZERO` |
| `BumpAlpha` | `GX_ALPHA_BUMP` |
| `None` | `GX_COLORNULL` |

### `ColorIn`

```rust,ignore
use porpoise::gx::ColorIn;

names!
```

A color that goes into a stage. The result is `d + a * (1 - c) + b * c`.

| Value | Meaning |
| --- | --- |
| `Prev` | `GX_CC_CPREV` |
| `PrevAlpha` | `GX_CC_APREV` |
| `C0` | `GX_CC_C0` |
| `A0` | `GX_CC_A0` |
| `C1` | `GX_CC_C1` |
| `A1` | `GX_CC_A1` |
| `C2` | `GX_CC_C2` |
| `A2` | `GX_CC_A2` |
| `Tex` | `GX_CC_TEXC` |
| `TexAlpha` | `GX_CC_TEXA` |
| `Raster` | `GX_CC_RASC` |
| `RasterAlpha` | `GX_CC_RASA` |
| `One` | `GX_CC_ONE` |
| `Half` | `GX_CC_HALF` |
| `Konst` | `GX_CC_KONST` |
| `Zero` | `GX_CC_ZERO` |

### `AlphaIn`

```rust,ignore
use porpoise::gx::AlphaIn;

names!
```

An alpha that goes into a stage.

| Value | Meaning |
| --- | --- |
| `Prev` | `GX_CA_APREV` |
| `A0` | `GX_CA_A0` |
| `A1` | `GX_CA_A1` |
| `A2` | `GX_CA_A2` |
| `Tex` | `GX_CA_TEXA` |
| `Raster` | `GX_CA_RASA` |
| `Konst` | `GX_CA_KONST` |
| `Zero` | `GX_CA_ZERO` |

### `Combine`

```rust,ignore
use porpoise::gx::Combine;

struct Combine
```

How a stage works on its four inputs.

| Field | Type | Meaning |
| --- | --- | --- |
| `op` | `Op` | `Op::Add` by default. |
| `bias` | `Bias` | `Bias::Zero` by default. |
| `scale` | `Scale` | `Scale::One` by default. |
| `clamp` | `bool` | Keeps the result from 0 to 255. On by default. |
| `to` | `Register` | `Register::Prev` by default. |

### `Op`

```rust,ignore
use porpoise::gx::Op;

names!
```

How a stage joins its four inputs. The names with `Greater` and `Equal` compare `a` and `b`, and add `c` where that is true.

| Value | Meaning |
| --- | --- |
| `Add` | `GX_TEV_ADD` |
| `Sub` | `GX_TEV_SUB` |
| `R8Greater` | `GX_TEV_COMP_R8_GT` |
| `R8Equal` | `GX_TEV_COMP_R8_EQ` |
| `Gr16Greater` | `GX_TEV_COMP_GR16_GT` |
| `Gr16Equal` | `GX_TEV_COMP_GR16_EQ` |
| `Bgr24Greater` | `GX_TEV_COMP_BGR24_GT` |
| `Bgr24Equal` | `GX_TEV_COMP_BGR24_EQ` |
| `Rgb8Greater` | `GX_TEV_COMP_RGB8_GT` |
| `Rgb8Equal` | `GX_TEV_COMP_RGB8_EQ` |

### `Bias`

```rust,ignore
use porpoise::gx::Bias;

names!
```

What a stage adds to its result.

| Value | Meaning |
| --- | --- |
| `Zero` | `GX_TB_ZERO` |
| `AddHalf` | `GX_TB_ADDHALF` |
| `SubHalf` | `GX_TB_SUBHALF` |

### `Scale`

```rust,ignore
use porpoise::gx::Scale;

names!
```

What a stage multiplies its result by.

| Value | Meaning |
| --- | --- |
| `One` | `GX_CS_SCALE_1` |
| `Two` | `GX_CS_SCALE_2` |
| `Four` | `GX_CS_SCALE_4` |
| `Half` | `GX_CS_DIVIDE_2` |

### `Register`

```rust,ignore
use porpoise::gx::Register;

names!
```

Where a stage writes its result. The last stage must write to `Prev`.

| Value | Meaning |
| --- | --- |
| `Prev` | `GX_TEVPREV` |
| `R0` | `GX_TEVREG0` |
| `R1` | `GX_TEVREG1` |
| `R2` | `GX_TEVREG2` |

### `Mode`

```rust,ignore
use porpoise::gx::Mode;

names!
```

A ready-made stage.

| Value | Meaning |
| --- | --- |
| `Modulate` | `GX_MODULATE` |
| `Decal` | `GX_DECAL` |
| `Blend` | `GX_BLEND` |
| `Replace` | `GX_REPLACE` |
| `PassColor` | `GX_PASSCLR` |

### `Konst`

```rust,ignore
use porpoise::gx::Konst;

names!
```

The constant that `ColorIn::Konst` or `AlphaIn::Konst` stands for in a stage. `K0` to `K3` are for colors only.

| Value | Meaning |
| --- | --- |
| `One` | `GX_TEV_KCSEL_1` |
| `SevenEighths` | `GX_TEV_KCSEL_7_8` |
| `ThreeQuarters` | `GX_TEV_KCSEL_3_4` |
| `FiveEighths` | `GX_TEV_KCSEL_5_8` |
| `Half` | `GX_TEV_KCSEL_1_2` |
| `ThreeEighths` | `GX_TEV_KCSEL_3_8` |
| `Quarter` | `GX_TEV_KCSEL_1_4` |
| `Eighth` | `GX_TEV_KCSEL_1_8` |
| `K0` | `GX_TEV_KCSEL_K0` |
| `K1` | `GX_TEV_KCSEL_K1` |
| `K2` | `GX_TEV_KCSEL_K2` |
| `K3` | `GX_TEV_KCSEL_K3` |
| `K0Red` | `GX_TEV_KCSEL_K0_R` |
| `K1Red` | `GX_TEV_KCSEL_K1_R` |
| `K2Red` | `GX_TEV_KCSEL_K2_R` |
| `K3Red` | `GX_TEV_KCSEL_K3_R` |
| `K0Green` | `GX_TEV_KCSEL_K0_G` |
| `K1Green` | `GX_TEV_KCSEL_K1_G` |
| `K2Green` | `GX_TEV_KCSEL_K2_G` |
| `K3Green` | `GX_TEV_KCSEL_K3_G` |
| `K0Blue` | `GX_TEV_KCSEL_K0_B` |
| `K1Blue` | `GX_TEV_KCSEL_K1_B` |
| `K2Blue` | `GX_TEV_KCSEL_K2_B` |
| `K3Blue` | `GX_TEV_KCSEL_K3_B` |
| `K0Alpha` | `GX_TEV_KCSEL_K0_A` |
| `K1Alpha` | `GX_TEV_KCSEL_K1_A` |
| `K2Alpha` | `GX_TEV_KCSEL_K2_A` |
| `K3Alpha` | `GX_TEV_KCSEL_K3_A` |

### `Part`

```rust,ignore
use porpoise::gx::Part;

names!
```

A part of a color, for a swap table.

| Value | Meaning |
| --- | --- |
| `Red` | `GX_CH_RED` |
| `Green` | `GX_CH_GREEN` |
| `Blue` | `GX_CH_BLUE` |
| `Alpha` | `GX_CH_ALPHA` |

## Move a texture with another

### `Indirect`

```rust,ignore
use porpoise::gx::Indirect;

struct Indirect
```

How the color of one texture moves the coordinate of a stage, for [`Gx::tev_indirect`](#gxtev_indirect).

| Field | Type | Meaning |
| --- | --- | --- |
| `from` | `u8` | The indirect stage that reads the texture, 0 to 3. Set it with [`Gx::ind_tex_order`](#gxind_tex_order). |
| `format` | `IndirectFormat` | How many bits of the texture count. |
| `bias` | `IndirectBias` | Which parts of the color can move the coordinate both ways. |
| `matrix` | `IndirectMatrix` | Set it with [`Gx::ind_tex_matrix`](#gxind_tex_matrix). |
| `wrap` | `(IndirectWrap, IndirectWrap)` | For the two parts of the coordinate. |
| `add_previous` | `bool` | Adds the coordinate that the stage before made. |

### `IndirectFormat`

```rust,ignore
use porpoise::gx::IndirectFormat;

names!
```

How many bits of a color move a coordinate, for [`Indirect`](#indirect).

| Value | Meaning |
| --- | --- |
| `Eight` | `GX_ITF_8` |
| `Five` | `GX_ITF_5` |
| `Four` | `GX_ITF_4` |
| `Three` | `GX_ITF_3` |

### `IndirectBias`

```rust,ignore
use porpoise::gx::IndirectBias;

names!
```

Which parts of the color can move a coordinate both ways.

| Value | Meaning |
| --- | --- |
| `None` | `GX_ITB_NONE` |
| `S` | `GX_ITB_S` |
| `T` | `GX_ITB_T` |
| `St` | `GX_ITB_ST` |
| `U` | `GX_ITB_U` |
| `Su` | `GX_ITB_SU` |
| `Tu` | `GX_ITB_TU` |
| `Stu` | `GX_ITB_STU` |

### `IndirectMatrix`

```rust,ignore
use porpoise::gx::IndirectMatrix;

names!
```

The matrix that turns a color into a distance.

| Value | Meaning |
| --- | --- |
| `Off` | `GX_ITM_OFF` |
| `M0` | `GX_ITM_0` |
| `M1` | `GX_ITM_1` |
| `M2` | `GX_ITM_2` |
| `S0` | `GX_ITM_S0` |
| `S1` | `GX_ITM_S1` |
| `S2` | `GX_ITM_S2` |
| `T0` | `GX_ITM_T0` |
| `T1` | `GX_ITM_T1` |
| `T2` | `GX_ITM_T2` |

### `IndirectWrap`

```rust,ignore
use porpoise::gx::IndirectWrap;

names!
```

After how many pixels a moved coordinate starts again. `Zero` leaves only the distance.

| Value | Meaning |
| --- | --- |
| `Off` | `GX_ITW_OFF` |
| `W256` | `GX_ITW_256` |
| `W128` | `GX_ITW_128` |
| `W64` | `GX_ITW_64` |
| `W32` | `GX_ITW_32` |
| `W16` | `GX_ITW_16` |
| `Zero` | `GX_ITW_0` |

### `Source`

```rust,ignore
use porpoise::gx::Source;

names!
```

What a texture coordinate is made from.

| Value | Meaning |
| --- | --- |
| `Position` | `GX_TG_POS` |
| `Normal` | `GX_TG_NRM` |
| `Binormal` | `GX_TG_BINRM` |
| `Tangent` | `GX_TG_TANGENT` |
| `Tex0` | `GX_TG_TEX0` |
| `Tex1` | `GX_TG_TEX1` |
| `Tex2` | `GX_TG_TEX2` |
| `Tex3` | `GX_TG_TEX3` |
| `Tex4` | `GX_TG_TEX4` |
| `Tex5` | `GX_TG_TEX5` |
| `Tex6` | `GX_TG_TEX6` |
| `Tex7` | `GX_TG_TEX7` |

## Finish a pixel

### `Test`

```rust,ignore
use porpoise::gx::Test;

names!
```

A comparison with what is already there.

| Value | Meaning |
| --- | --- |
| `Never` | `GX_NEVER` |
| `Less` | `GX_LESS` |
| `Equal` | `GX_EQUAL` |
| `LessEqual` | `GX_LEQUAL` |
| `Greater` | `GX_GREATER` |
| `NotEqual` | `GX_NEQUAL` |
| `GreaterEqual` | `GX_GEQUAL` |
| `Always` | `GX_ALWAYS` |

### `Join`

```rust,ignore
use porpoise::gx::Join;

names!
```

How two alpha tests join.

| Value | Meaning |
| --- | --- |
| `And` | `GX_AOP_AND` |
| `Or` | `GX_AOP_OR` |
| `Xor` | `GX_AOP_XOR` |
| `Xnor` | `GX_AOP_XNOR` |

### `Factor`

```rust,ignore
use porpoise::gx::Factor;

names!
```

What a color is multiplied by before the two are added. `OtherColor` is the color of the other side: of the screen for the source, and of the source for the screen.

| Value | Meaning |
| --- | --- |
| `Zero` | `GX_BL_ZERO` |
| `One` | `GX_BL_ONE` |
| `OtherColor` | `GX_BL_SRCCLR` |
| `InverseOtherColor` | `GX_BL_INVSRCCLR` |
| `SourceAlpha` | `GX_BL_SRCALPHA` |
| `InverseSourceAlpha` | `GX_BL_INVSRCALPHA` |
| `TargetAlpha` | `GX_BL_DSTALPHA` |
| `InverseTargetAlpha` | `GX_BL_INVDSTALPHA` |

### `Cull`

```rust,ignore
use porpoise::gx::Cull;

names!
```

The side of a triangle that is not drawn. The front is clockwise.

| Value | Meaning |
| --- | --- |
| `None` | `GX_CULL_NONE` |
| `Front` | `GX_CULL_FRONT` |
| `Back` | `GX_CULL_BACK` |
| `All` | `GX_CULL_ALL` |

### `Fog`

```rust,ignore
use porpoise::gx::Fog;

names!
```

How fog grows with the distance.

| Value | Meaning |
| --- | --- |
| `None` | `GX_FOG_NONE` |
| `Linear` | `GX_FOG_LIN` |
| `Exp` | `GX_FOG_EXP` |
| `Exp2` | `GX_FOG_EXP2` |
| `ReverseExp` | `GX_FOG_REVEXP` |
| `ReverseExp2` | `GX_FOG_REVEXP2` |

### `PointTexture`

```rust,ignore
use porpoise::gx::PointTexture;

names!
```

How large a point or a line is on its texture.

| Value | Meaning |
| --- | --- |
| `Zero` | `GX_TO_ZERO` |
| `Sixteenth` | `GX_TO_SIXTEENTH` |
| `Eighth` | `GX_TO_EIGHTH` |
| `Fourth` | `GX_TO_FOURTH` |
| `Half` | `GX_TO_HALF` |
| `One` | `GX_TO_ONE` |

## Count pixels

### `pixels`

```rust,ignore
use porpoise::gx::pixels;

fn pixels() -> u32
```

Returns the number of pixels that passed the depth test since [`Gx::count_pixels`](#gxcount_pixels). It waits for the chip, so use it only to measure.

In C: `GX_ReadPixMetric`.

## Find a function of GX

| In C | In Rust |
| --- | --- |
| `GX_Begin` | [`Gx::begin`](#gxbegin) |
| `GX_BeginDispList` | [`Gx::record`](#gxrecord) |
| `GX_CallDispList` | [`Gx::call`](#gxcall) |
| `GX_ClearPixMetric` | [`Gx::count_pixels`](#gxcount_pixels) |
| `GX_ClearVtxDesc` | [`Gx::vertex_inputs`](#gxvertex_inputs) |
| `GX_Color1u32` | [`Vertices::color`](#verticescolor) |
| `GX_Color1x16` | [`Vertices::index16`](#verticesindex16) |
| `GX_Color1x8` | [`Vertices::index8`](#verticesindex8) |
| `GX_CopyTex` | [`Gx::copy_screen`](#gxcopy_screen) |
| `GX_DrawDone` | [`wait`](#wait) |
| `GX_EndDispList` | [`Gx::record`](#gxrecord) |
| `GX_InitLightAttn` | [`Gx::light`](#gxlight) |
| `GX_InitLightColor` | [`Gx::light`](#gxlight) |
| `GX_InitLightDir` | [`Gx::light`](#gxlight) |
| `GX_InitLightPos` | [`Gx::light`](#gxlight) |
| `GX_InvalidateTexAll` | [`Gx::forget_textures`](#gxforget_textures), [`Gx::copy_screen`](#gxcopy_screen) |
| `GX_LoadLightObj` | [`Gx::light`](#gxlight) |
| `GX_LoadNrmMtxImm` | [`Gx::normal_matrix`](#gxnormal_matrix) |
| `GX_LoadPosMtxImm` | [`Gx::position_matrix`](#gxposition_matrix) |
| `GX_LoadProjectionMtx` | [`Gx::perspective`](#gxperspective), [`Gx::orthographic`](#gxorthographic), [`Gx::projection`](#gxprojection) |
| `GX_LoadTexMtxImm` | [`Gx::texture_matrix`](#gxtexture_matrix), [`Gx::texture_matrix_2x4`](#gxtexture_matrix_2x4), [`Gx::after_matrix`](#gxafter_matrix) |
| `GX_LoadTexObj` | [`Gx::texture`](#gxtexture) |
| `GX_MatrixIndex1x8` | [`Vertices::matrix`](#verticesmatrix) |
| `GX_Normal1x16` | [`Vertices::index16`](#verticesindex16) |
| `GX_Normal1x8` | [`Vertices::index8`](#verticesindex8) |
| `GX_Normal3f32` | [`Vertices::xyz`](#verticesxyz) |
| `GX_PixModeSync` | [`Gx::copy_screen`](#gxcopy_screen) |
| `GX_Position1x16` | [`Vertices::index16`](#verticesindex16) |
| `GX_Position1x8` | [`Vertices::index8`](#verticesindex8) |
| `GX_Position3f32` | [`Vertices::xyz`](#verticesxyz) |
| `GX_ReadPixMetric` | [`pixels`](#pixels) |
| `GX_SetAlphaCompare` | [`Gx::alpha_test`](#gxalpha_test), [`Gx::no_alpha_test`](#gxno_alpha_test) |
| `GX_SetArray` | [`Gx::vertex_array`](#gxvertex_array), [`Gx::vertex_array_raw`](#gxvertex_array_raw) |
| `GX_SetBlendMode` | [`Gx::blend`](#gxblend), [`Gx::no_blend`](#gxno_blend) |
| `GX_SetChanAmbColor` | [`Gx::ambient`](#gxambient) |
| `GX_SetChanCtrl` | [`Gx::unlit`](#gxunlit), [`Gx::channel`](#gxchannel) |
| `GX_SetChanMatColor` | [`Gx::material`](#gxmaterial) |
| `GX_SetColorUpdate` | [`Gx::write_color`](#gxwrite_color) |
| `GX_SetCopyClear` | [`Gx::clear_values`](#gxclear_values) |
| `GX_SetCullMode` | [`Gx::cull`](#gxcull) |
| `GX_SetCurrentMtx` | [`Gx::current_matrix`](#gxcurrent_matrix) |
| `GX_SetFog` | [`Gx::fog`](#gxfog) |
| `GX_SetIndTexCoordScale` | [`Gx::ind_tex_coord_scale`](#gxind_tex_coord_scale) |
| `GX_SetIndTexMatrix` | [`Gx::ind_tex_matrix`](#gxind_tex_matrix) |
| `GX_SetIndTexOrder` | [`Gx::ind_tex_order`](#gxind_tex_order) |
| `GX_SetNumChans` | [`Gx::num_chans`](#gxnum_chans) |
| `GX_SetNumIndStages` | [`Gx::num_ind_stages`](#gxnum_ind_stages) |
| `GX_SetNumTevStages` | [`Gx::num_tev_stages`](#gxnum_tev_stages) |
| `GX_SetNumTexGens` | [`Gx::num_tex_gens`](#gxnum_tex_gens) |
| `GX_SetPointSize` | [`Gx::point_size`](#gxpoint_size) |
| `GX_SetScissor` | [`Gx::scissor`](#gxscissor) |
| `GX_SetTevAlphaIn` | [`Gx::tev_alpha_in`](#gxtev_alpha_in) |
| `GX_SetTevAlphaOp` | [`Gx::tev_alpha_op`](#gxtev_alpha_op) |
| `GX_SetTevColor` | [`Gx::tev_register`](#gxtev_register) |
| `GX_SetTevColorIn` | [`Gx::tev_color_in`](#gxtev_color_in) |
| `GX_SetTevColorOp` | [`Gx::tev_color_op`](#gxtev_color_op) |
| `GX_SetTevColorS10` | [`Gx::tev_register_wide`](#gxtev_register_wide) |
| `GX_SetTevDirect` | [`Gx::tev_direct`](#gxtev_direct) |
| `GX_SetTevIndirect` | [`Gx::tev_indirect`](#gxtev_indirect) |
| `GX_SetTevKAlphaSel` | [`Gx::tev_k_alpha_sel`](#gxtev_k_alpha_sel) |
| `GX_SetTevKColor` | [`Gx::tev_k_color`](#gxtev_k_color) |
| `GX_SetTevKColorSel` | [`Gx::tev_k_color_sel`](#gxtev_k_color_sel) |
| `GX_SetTevOp` | [`Gx::tev_mode`](#gxtev_mode) |
| `GX_SetTevOrder` | [`Gx::tev_order`](#gxtev_order) |
| `GX_SetTevSwapMode` | [`Gx::tev_swap`](#gxtev_swap) |
| `GX_SetTevSwapModeTable` | [`Gx::swap_table`](#gxswap_table) |
| `GX_SetTexCoordBias` | [`Gx::tex_coord_scale`](#gxtex_coord_scale), [`Gx::tex_coord_bias`](#gxtex_coord_bias) |
| `GX_SetTexCoordGen2` | [`Gx::tex_coord`](#gxtex_coord), [`Gx::tex_coord_3x4`](#gxtex_coord_3x4) |
| `GX_SetTexCoordScaleManually` | [`Gx::tex_coord_scale`](#gxtex_coord_scale) |
| `GX_SetTexCopyDst` | [`Gx::copy_screen`](#gxcopy_screen) |
| `GX_SetTexCopySrc` | [`Gx::copy_screen`](#gxcopy_screen) |
| `GX_SetViewport` | [`Gx::viewport`](#gxviewport) |
| `GX_SetVtxAttrFmt` | [`Gx::vertex_format`](#gxvertex_format), [`Gx::vertex_color_format`](#gxvertex_color_format) |
| `GX_SetVtxDesc` | [`Gx::vertex_inputs`](#gxvertex_inputs) |
| `GX_SetZCompLoc` | [`Gx::early_depth`](#gxearly_depth) |
| `GX_SetZMode` | [`Gx::depth`](#gxdepth) |
| `GX_TexCoord1x16` | [`Vertices::index16`](#verticesindex16) |
| `GX_TexCoord1x8` | [`Vertices::index8`](#verticesindex8) |
| `GX_TexCoord2f32` | [`Vertices::uv`](#verticesuv) |
| `guOrtho` | [`Gx::orthographic`](#gxorthographic) |
| `guPerspective` | [`Gx::perspective`](#gxperspective) |

Made from [`crates/porpoise/src/graphics/gx/mod.rs`](../../crates/porpoise/src/graphics/gx/mod.rs), [`crates/porpoise/src/graphics/gx/names.rs`](../../crates/porpoise/src/graphics/gx/names.rs), [`crates/porpoise/src/graphics/gx/memory.rs`](../../crates/porpoise/src/graphics/gx/memory.rs).
