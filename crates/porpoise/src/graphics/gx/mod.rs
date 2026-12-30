//! Draw with the graphics chip's own settings: several textures at once, your own lights, water that bends what is behind it, copies of the screen.
//!
//! Porpoise's `draw`, `text!` and shapes are enough for most games. Use `gx` for a look that they cannot make. The names are those of GX, the library that most guides for the GameCube describe: `GX_SetTevColorIn` is [`Gx::tev_color_in`].
//!
//! # Examples
//! ```ignore
//! use porpoise::gx::{self, Attribute, ColorSize, Input, Primitive, Size};
//!
//! gx::draw(|gx| {
//!     gx.perspective(60.0, 4.0 / 3.0, 1.0, 1000.0);
//!     gx.position_matrix(0, &[[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, -10.0]]);
//!     gx.vertex_inputs(&[(Attribute::Position, Input::Direct), (Attribute::Color0, Input::Direct)]);
//!     gx.vertex_format(2, Attribute::Position, 3, Size::F32, 0);
//!     gx.vertex_color_format(2, Attribute::Color0, true, ColorSize::Rgba8);
//!     gx.plain_colors();
//!     let v = gx.begin(Primitive::Triangles, 2, 3);
//!     for (x, y) in [(0.0, 2.0), (2.0, -2.0), (-2.0, -2.0)] {
//!         v.xyz(x, y, 0.0);
//!         v.color(GOLD);
//!     }
//! });
//! text!(20, 20, "Text and shapes work as usual, on top");
//! ```
mod fog;
mod memory;
mod names;

pub use memory::*;
pub use names::*;

use crate::{
    color::Color,
    math::{RADIANS, Vec3, cos, sin},
    queue::flush,
    state::state,
    sys::{self, gx::*},
};
use core::marker::PhantomData;

/// A matrix with three rows and four columns, as the chip takes it. The last column moves.
pub type Rows = [[f32; 4]; 3];

/// The graphics chip. [`draw`] lends it to you.
pub struct Gx {
    /// The depth range of the viewport. The fog depends on it.
    depth: [f32; 2],
    _one_thread: PhantomData<*mut ()>,
}

/// Runs your drawing code with full access to the graphics chip.
///
/// Everything that was drawn before is below. Afterwards Porpoise sets the chip up for its own drawing again. Your code starts with the settings that Porpoise left, so set everything that it needs.
///
/// In `enter` or `update`, use it only to make display lists and textures. What you draw there can end up in the frame before.
pub fn draw<R>(work: impl FnOnce(&mut Gx) -> R) -> R {
    flush();
    let result = work(&mut Gx { depth: [0.0, 1.0], _one_thread: PhantomData });
    unsafe { eng_gx_end() }
    result
}

/// Waits until the graphics chip has drawn everything. Call it before you read or free what the chip may still use.
pub fn wait() {
    sys::wait_graphics();
}

/// Returns the number of pixels that passed the depth test since [`Gx::count_pixels`]. It waits for the chip, so use it only to measure.
pub fn pixels() -> u32 {
    sys::pixels()
}

fn bytes(color: Color) -> [u8; 4] {
    color.0.to_be_bytes()
}

/// A vertex goes to the chip in this order: matrices, position, normal, colors, texture coordinates. [`Gx::begin`] says how many follow.
#[derive(Clone, Copy)]
pub struct Vertices(());

impl Vertices {
    /// Chooses the matrix for this vertex.
    #[inline(always)]
    pub fn matrix(self, slot: Slot) {
        pipe_u8(slot.0)
    }
    /// Sends a position of three `F32` numbers.
    #[inline(always)]
    pub fn position(self, at: Vec3) {
        self.xyz(at.x, at.y, at.z)
    }
    /// Sends three `F32` numbers, for a position or a normal.
    #[inline(always)]
    pub fn xyz(self, x: f32, y: f32, z: f32) {
        pipe_f32(x);
        pipe_f32(y);
        pipe_f32(z);
    }
    /// Sends a color as `ColorSize::Rgba8`.
    #[inline(always)]
    pub fn color(self, color: Color) {
        pipe_u32(color.0)
    }
    /// Sends a texture coordinate of two `F32` numbers.
    #[inline(always)]
    pub fn uv(self, u: f32, v: f32) {
        pipe_f32(u);
        pipe_f32(v);
    }
    /// Names an entry of an array, for an attribute with `Input::Index8`.
    #[inline(always)]
    pub fn index8(self, index: u8) {
        pipe_u8(index)
    }
    /// Names an entry of an array, for an attribute with `Input::Index16`.
    #[inline(always)]
    pub fn index16(self, index: u16) {
        pipe_u16(index)
    }
    /// Sends one number of 8 bits.
    #[inline(always)]
    pub fn u8(self, value: u8) {
        pipe_u8(value)
    }
    /// Sends one signed number of 16 bits.
    #[inline(always)]
    pub fn i16(self, value: i16) {
        pipe_u16(value as u16)
    }
    /// Sends one number of 32 bits.
    #[inline(always)]
    pub fn u32(self, value: u32) {
        pipe_u32(value)
    }
    /// Sends one `F32` number.
    #[inline(always)]
    pub fn f32(self, value: f32) {
        pipe_f32(value)
    }
}

/// A light. Its position and direction are in camera space. Without a direction it shines everywhere.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    /// In camera space.
    pub position: Vec3,
    /// Where it shines to, for a spot light. Zero shines everywhere.
    pub direction: Vec3,
    /// White by default.
    pub color: Color,
    /// How the angle counts: `a0 + a1 * cos + a2 * cos²`.
    pub angle: [f32; 3],
    /// How the distance counts: the light is divided by `k0 + k1 * distance + k2 * distance²`.
    pub distance: [f32; 3],
}
impl Default for Light {
    fn default() -> Light {
        Light {
            position: Vec3::default(),
            direction: Vec3::default(),
            color: crate::color::WHITE,
            angle: [1.0, 0.0, 0.0],
            distance: [1.0, 0.0, 0.0],
        }
    }
}

/// How a texture bends the coordinate of a stage, for [`Gx::tev_indirect`].
#[derive(Clone, Copy, Debug)]
pub struct Bend {
    /// The stage of [`Gx::bend_order`] that reads the texture.
    pub from: u8,
    /// How many bits of the texture count.
    pub format: BendFormat,
    /// Which parts can bend both ways.
    pub bias: BendBias,
    /// Set it with [`Gx::bend_matrix`].
    pub matrix: BendMatrix,
    /// For the two parts of the coordinate.
    pub wrap: (BendWrap, BendWrap),
    /// Adds the bent coordinate of the stage before.
    pub add_previous: bool,
}

/// How a stage works on its four inputs.
#[derive(Clone, Copy, Debug)]
pub struct Combine {
    /// `Op::Add` by default.
    pub op: Op,
    /// `Bias::Zero` by default.
    pub bias: Bias,
    /// `Scale::One` by default.
    pub scale: Scale,
    /// Keeps the result from 0 to 255. On by default.
    pub clamp: bool,
    /// `Register::Prev` by default.
    pub to: Register,
}
impl Default for Combine {
    fn default() -> Combine {
        Combine { op: Op::Add, bias: Bias::Zero, scale: Scale::One, clamp: true, to: Register::Prev }
    }
}

const NONE: u8 = 0xFF;

impl Gx {
    // ---- the view ----

    /// Sets the part of the screen that is drawn to, and the range of depths from 0.0 to 1.0.
    ///
    /// 0.0 is near and 1.0 is far. Two worlds in two halves of the range never cut each other. Set the fog again after this.
    pub fn viewport(&mut self, x: f32, y: f32, width: f32, height: f32, near: f32, far: f32) {
        self.depth = [near, far];
        unsafe { GX_SetViewport(x, y, width, height, near, far) }
    }
    /// Draws only inside this rectangle, in pixels.
    pub fn scissor(&mut self, x: u32, y: u32, width: u32, height: u32) {
        unsafe { GX_SetScissor(x, y, width, height) }
    }
    /// Loads a projection for a camera. `fov` is the height of the view in degrees. Returns the matrix.
    pub fn perspective(&mut self, fov: f32, aspect: f32, near: f32, far: f32) -> [[f32; 4]; 4] {
        let half = fov * 0.5 * RADIANS;
        let cot = cos(half) / sin(half);
        let share = 1.0 / (far - near);
        let matrix = [
            [cot / aspect, 0.0, 0.0, 0.0],
            [0.0, cot, 0.0, 0.0],
            [0.0, 0.0, -near * share, -(far * near) * share],
            [0.0, 0.0, -1.0, 0.0],
        ];
        self.projection(&matrix, true);
        matrix
    }
    /// Loads a projection without perspective. The edges are in your own units, and depth goes from `near` to `far`.
    pub fn orthographic(&mut self, top: f32, bottom: f32, left: f32, right: f32, near: f32, far: f32) {
        let (across, up, share) = (1.0 / (right - left), 1.0 / (top - bottom), 1.0 / (far - near));
        let matrix = [
            [2.0 * across, 0.0, 0.0, -(right + left) * across],
            [0.0, 2.0 * up, 0.0, -(top + bottom) * up],
            [0.0, 0.0, -share, -far * share],
            [0.0, 0.0, 0.0, 1.0],
        ];
        self.projection(&matrix, false);
    }
    /// Loads a projection matrix that you made.
    pub fn projection(&mut self, matrix: &[[f32; 4]; 4], is_perspective: bool) {
        unsafe { GX_LoadProjectionMtx(matrix.as_ptr(), !is_perspective as u8) }
    }
    /// Loads position matrix 0 to 9, from your units to the camera's.
    pub fn position_matrix(&mut self, number: u8, matrix: &Rows) {
        unsafe { GX_LoadPosMtxImm(matrix.as_ptr(), Slot::position(number).0 as u32) }
    }
    /// Loads the matrix that turns normals, for the position matrix with the same number.
    pub fn normal_matrix(&mut self, number: u8, matrix: &Rows) {
        unsafe { GX_LoadNrmMtxImm(matrix.as_ptr(), Slot::position(number).0 as u32) }
    }
    /// Loads texture matrix 0 to 9 with three rows, for a coordinate that is divided by its third part.
    pub fn texture_matrix(&mut self, number: u8, matrix: &Rows) {
        unsafe { GX_LoadTexMtxImm(matrix.as_ptr(), Slot::texture(number).0 as u32, 0) }
    }
    /// Loads texture matrix 0 to 9 with two rows.
    pub fn texture_matrix_2x4(&mut self, number: u8, matrix: &[[f32; 4]; 2]) {
        unsafe { GX_LoadTexMtxImm(matrix.as_ptr(), Slot::texture(number).0 as u32, 1) }
    }
    /// Writes rows to the matrix memory of the chip, starting at row `row`. This is the fastest way to load several matrices, and works in a display list.
    pub fn matrix_rows(&mut self, row: u16, rows: &[[f32; 4]]) {
        self.transform_memory(row * 4, rows.as_flattened());
    }
    /// Writes numbers to the memory of the transform unit.
    ///
    /// The rows of position matrices start at 0, and the rows of normal matrices, with three numbers each, at 0x400.
    #[inline]
    pub fn transform_memory(&mut self, address: u16, values: &[f32]) {
        for (i, part) in values.chunks(16).enumerate() {
            pipe_u8(0x10);
            pipe_u16(part.len() as u16 - 1);
            pipe_u16(address + i as u16 * 16);
            part.iter().for_each(|value| pipe_f32(*value));
        }
    }
    /// Chooses the position matrix for vertices that name none.
    pub fn current_matrix(&mut self, number: u8) {
        unsafe { GX_SetCurrentMtx(Slot::position(number).0 as u32) }
    }

    // ---- vertices ----

    /// Sets what each vertex has, and turns everything else off.
    pub fn vertex_inputs(&mut self, inputs: &[(Attribute, Input)]) {
        unsafe {
            GX_ClearVtxDesc();
            for (attribute, input) in inputs {
                GX_SetVtxDesc(*attribute as u8, *input as u8);
            }
        }
    }
    /// Sets how format 0 to 7 stores positions, normals or texture coordinates. A position has 2 or 3 numbers, a normal 3, and a coordinate 1 or 2. `fraction` is how many bits of a whole number are behind the point.
    pub fn vertex_format(&mut self, format: u8, attribute: Attribute, numbers: u8, size: Size, fraction: u8) {
        let kind = match attribute {
            Attribute::Position => numbers == 3,
            Attribute::Normal => false,
            _ => numbers == 2,
        };
        unsafe { GX_SetVtxAttrFmt(format, attribute as u32, kind as u32, size as u32, fraction as u32) }
    }
    /// Sets how format 0 to 7 stores vertex colors, for `Color0` or `Color1`.
    pub fn vertex_color_format(&mut self, format: u8, attribute: Attribute, has_alpha: bool, size: ColorSize) {
        unsafe { GX_SetVtxAttrFmt(format, attribute as u32, has_alpha as u32, size as u32, 0) }
    }
    /// Sets the array that indices of this attribute point into. The chip reads it while it draws, so keep the buffer and [`flush`](Buffer::flush) it after a change.
    pub fn vertex_array<T: Plain>(&mut self, attribute: Attribute, values: &Buffer<T>) {
        unsafe { GX_SetArray(attribute as u32, values.as_ptr() as *const _, size_of::<T>() as u8) }
    }
    /// Sets an array that starts anywhere in memory, with `stride` bytes from one entry to the next.
    ///
    /// # Safety
    /// The memory must stay for as long as the chip may draw with it.
    pub unsafe fn vertex_array_raw(&mut self, attribute: Attribute, start: *const u8, stride: u8) {
        unsafe { GX_SetArray(attribute as u32, start as *const _, stride) }
    }
    /// Starts `count` vertices. Write exactly that many, with everything that [`vertex_inputs`](Gx::vertex_inputs) named. Otherwise the chip hangs.
    #[inline]
    pub fn begin(&mut self, primitive: Primitive, format: u8, count: usize) -> Vertices {
        debug_assert!(count <= u16::MAX as usize, "one `begin` takes at most 65535 vertices, not {count}");
        #[cfg(target_os = "none")]
        unsafe {
            GX_Begin(primitive as u8, format, count as u16)
        }
        #[cfg(not(target_os = "none"))]
        let _ = (primitive, format);
        let triangles = match primitive {
            Primitive::Quads => count / 2,
            Primitive::Triangles => count / 3,
            Primitive::TriangleStrip | Primitive::TriangleFan => count.saturating_sub(2),
            _ => 0,
        };
        self.count(count as u32, triangles as u32);
        Vertices(())
    }
    /// Writes the command for `count` vertices without sending settings first. Use it for the second and later strips in [`record`](Gx::record), and where every byte counts.
    #[inline(always)]
    pub fn begin_inline(&mut self, primitive: Primitive, format: u8, count: usize) -> Vertices {
        pipe_u8(primitive as u8 | format);
        pipe_u16(count as u16);
        Vertices(())
    }
    /// Adds to the numbers of `porpoise perf` and the performance overlay. `begin` counts by itself, and [`call`](Gx::call) cannot know what is in a list.
    #[inline]
    pub fn count(&mut self, vertices: u32, triangles: u32) {
        let counts = &mut state().counts;
        counts.corners += vertices;
        counts.triangles += triangles;
    }
    /// Records everything that `work` sends, and draws nothing. `most_bytes` is the room for it: a strip takes 3 bytes, and each vertex what its inputs take.
    ///
    /// # Panics
    /// Panics if the commands do not fit in `most_bytes`.
    pub fn record(&mut self, most_bytes: usize, work: impl FnOnce(&mut Gx)) -> DisplayList {
        let mut room = Buffer::<u8>::new(most_bytes.next_multiple_of(32) + 64);
        room.reload(); // no old line of the cache may land on top of what the pipe writes
        let counts = state().counts;
        unsafe { GX_BeginDispList(room.as_mut_ptr() as *mut _, room.len() as u32) };
        work(self);
        let used = unsafe { GX_EndDispList() } as usize;
        state().counts = counts;
        if cfg!(target_os = "none") {
            assert!(used > 0, "this display list needs more than {most_bytes} bytes");
        }
        DisplayList(Buffer::of(&room[..used]))
    }
    /// Draws a display list.
    #[inline]
    pub fn call(&mut self, list: &DisplayList) {
        if !list.0.is_empty() {
            unsafe { GX_CallDispList(list.0.as_ptr() as *const _, list.0.len() as u32) }
        }
    }

    // ---- light ----

    /// Sets how many colors the vertices give to the stages, 0 to 2.
    pub fn channels(&mut self, count: u8) {
        unsafe { GX_SetNumChans(count) }
    }
    /// Uses the first vertex color as it is, or the material color with `From::Register`.
    pub fn unlit(&mut self, channel: Channel, from: From) {
        self.channel(channel, None, From::Register, from, Diffuse::None, Attenuation::None);
    }
    /// Sets how a channel is lit. `lights` has one bit for each light, and `None` turns the light off.
    pub fn channel(
        &mut self, channel: Channel, lights: Option<u8>, ambient: From, material: From, diffuse: Diffuse,
        attenuation: Attenuation,
    ) {
        unsafe {
            GX_SetChanCtrl(
                channel as i32,
                lights.is_some() as u8,
                ambient as u8,
                material as u8,
                lights.unwrap_or(0),
                diffuse as u8,
                attenuation as u8,
            )
        }
    }
    /// Sets the light that a channel gets from everywhere, for `From::Register`.
    pub fn ambient(&mut self, channel: Channel, color: Color) {
        unsafe { GX_SetChanAmbColor(channel as i32, &bytes(color)) }
    }
    /// Sets the color that a channel multiplies the light by, for `From::Register`.
    pub fn material(&mut self, channel: Channel, color: Color) {
        unsafe { GX_SetChanMatColor(channel as i32, &bytes(color)) }
    }
    /// Loads light 0 to 7.
    pub fn light(&mut self, number: u8, light: &Light) {
        debug_assert!(number < 8, "there are 8 lights, 0 to 7");
        let mut object = [0u32; 16];
        let at = object.as_mut_ptr() as *mut _;
        let (p, d, [a0, a1, a2], [k0, k1, k2]) = (light.position, light.direction, light.angle, light.distance);
        unsafe {
            GX_InitLightPos(at, p.x, p.y, p.z);
            GX_InitLightDir(at, d.x, d.y, d.z);
            GX_InitLightColor(at, &bytes(light.color));
            GX_InitLightAttn(at, a0, a1, a2, k0, k1, k2);
            GX_LoadLightObj(at, 1 << number);
        }
    }

    // ---- textures ----

    /// Puts a texture on map 0 to 7.
    pub fn texture(&mut self, map: u8, texture: &Texture) {
        unsafe { GX_LoadTexObj(texture.raw(), map) }
    }
    /// Makes the chip read all textures from memory again. Call it after it copied to one, or after you changed one.
    pub fn forget_textures(&mut self) {
        unsafe { GX_InvalidateTexAll() }
    }
    /// Sets how many texture coordinates each vertex gets, 0 to 8.
    pub fn tex_coords(&mut self, count: u8) {
        unsafe { GX_SetNumTexGens(count as u32) }
    }
    /// Makes coordinate 0 to 7 from a part of the vertex, times a matrix with two rows.
    pub fn tex_coord(&mut self, coordinate: u8, source: Source, matrix: Slot) {
        unsafe { GX_SetTexCoordGen2(coordinate as u16, 1, source as u32, matrix.0 as u32, 0, 125) }
    }
    /// Makes coordinate 0 to 7 with a matrix of three rows. With `normalize`, the result gets length 1 before the matrix `after`, 0 to 19.
    pub fn tex_coord_3x4(&mut self, coordinate: u8, source: Source, matrix: Slot, normalize: bool, after: Option<u8>) {
        let after = after.map_or(125, |number| 64 + number as u32 * 3);
        unsafe { GX_SetTexCoordGen2(coordinate as u16, 0, source as u32, matrix.0 as u32, normalize as u32, after) }
    }
    /// Loads matrix 0 to 19 for `after` in [`tex_coord_3x4`](Gx::tex_coord_3x4).
    pub fn after_matrix(&mut self, number: u8, matrix: &Rows) {
        unsafe { GX_LoadTexMtxImm(matrix.as_ptr(), 64 + number as u32 * 3, 0) }
    }

    // ---- stages: how a pixel gets its color ----

    /// Sets how many stages each pixel goes through, 1 to 16. Each one costs time for every pixel.
    pub fn stages(&mut self, count: u8) {
        unsafe { GX_SetNumTevStages(count) }
    }
    /// Shows the vertex colors and nothing else.
    pub fn plain_colors(&mut self) {
        self.channels(1);
        self.unlit(Channel::Both0, From::Vertex);
        self.tex_coords(0);
        self.stages(1);
        self.tev_order(0, None, None, Raster::Color0);
        self.tev_mode(0, Mode::PassColor);
    }
    /// Sets a stage to one of the ready-made ways to join a texture and a color.
    pub fn tev_mode(&mut self, stage: u8, mode: Mode) {
        unsafe { GX_SetTevOp(stage, mode as u8) }
    }
    /// Sets the coordinate, the texture and the vertex color that a stage reads.
    pub fn tev_order(&mut self, stage: u8, coordinate: Option<u8>, map: Option<u8>, color: Raster) {
        unsafe { GX_SetTevOrder(stage, coordinate.unwrap_or(NONE), map.unwrap_or(NONE) as u32, color as u8) }
    }
    /// Sets the four colors that go into a stage. [`ColorIn`] has the formula.
    pub fn tev_color_in(&mut self, stage: u8, a: ColorIn, b: ColorIn, c: ColorIn, d: ColorIn) {
        unsafe { GX_SetTevColorIn(stage, a as u8, b as u8, c as u8, d as u8) }
    }
    /// Sets the four alphas that go into a stage. The formula is the one of [`ColorIn`].
    pub fn tev_alpha_in(&mut self, stage: u8, a: AlphaIn, b: AlphaIn, c: AlphaIn, d: AlphaIn) {
        unsafe { GX_SetTevAlphaIn(stage, a as u8, b as u8, c as u8, d as u8) }
    }
    /// Sets how a stage joins its four colors, and where the result goes.
    pub fn tev_color_op(&mut self, stage: u8, how: Combine) {
        unsafe { GX_SetTevColorOp(stage, how.op as u8, how.bias as u8, how.scale as u8, how.clamp as u8, how.to as u8) }
    }
    /// Sets how a stage joins its four alphas, and where the result goes.
    pub fn tev_alpha_op(&mut self, stage: u8, how: Combine) {
        unsafe { GX_SetTevAlphaOp(stage, how.op as u8, how.bias as u8, how.scale as u8, how.clamp as u8, how.to as u8) }
    }
    /// Sets a register that stages read as `C0` to `C2` and `A0` to `A2`.
    pub fn tev_register(&mut self, register: Register, color: Color) {
        unsafe { GX_SetTevColor(register as u8, &bytes(color)) }
    }
    /// Sets a register to values from -1024 to 1023, where 255 is full.
    pub fn tev_register_wide(&mut self, register: Register, color: [i16; 4]) {
        unsafe { GX_SetTevColorS10(register as u8, &color) }
    }
    /// Sets constant 0 to 3, which a stage reads as `Konst`.
    pub fn konst(&mut self, number: u8, color: Color) {
        unsafe { GX_SetTevKColor(number, &bytes(color)) }
    }
    /// Chooses the constant that `ColorIn::Konst` is in this stage.
    pub fn konst_color(&mut self, stage: u8, from: Konst) {
        unsafe { GX_SetTevKColorSel(stage, from as u8) }
    }
    /// Chooses the constant that `AlphaIn::Konst` is in this stage. `K0` to `K3` do not work here.
    pub fn konst_alpha(&mut self, stage: u8, from: Konst) {
        unsafe { GX_SetTevKAlphaSel(stage, from as u8) }
    }
    /// Chooses the swap tables of a stage, for the vertex color and for the texture.
    pub fn tev_swap(&mut self, stage: u8, color: u8, texture: u8) {
        unsafe { GX_SetTevSwapMode(stage, color, texture) }
    }
    /// Sets which parts of a color swap table 0 to 3 gives. Porpoise sets all four back after `draw`.
    pub fn swap_table(&mut self, table: u8, [r, g, b, a]: [Part; 4]) {
        unsafe { GX_SetTevSwapModeTable(table, r as u8, g as u8, b as u8, a as u8) }
    }

    // ---- one texture bends another ----

    /// Sets how many textures bend the coordinates of others, 0 to 4.
    pub fn bends(&mut self, count: u8) {
        unsafe { GX_SetNumIndStages(count) }
    }
    /// Sets the coordinate and the texture of bend 0 to 3. The coordinate is divided by 2 to the power of `smaller`.
    pub fn bend_order(&mut self, bend: u8, coordinate: u8, map: u8, smaller: (u8, u8)) {
        unsafe {
            GX_SetIndTexOrder(bend, coordinate, map);
            GX_SetIndTexCoordScale(bend, smaller.0, smaller.1);
        }
    }
    /// Sets matrix 0 to 2 for bends. Every number is below 1.0, and all are multiplied by 2 to the power of `exponent`.
    pub fn bend_matrix(&mut self, matrix: BendMatrix, values: &[[f32; 3]; 2], exponent: i8) {
        unsafe { GX_SetIndTexMatrix(matrix as u8, values.as_ptr(), exponent) }
    }
    /// Bends the texture coordinate of a stage by the color of another texture.
    pub fn tev_indirect(&mut self, stage: u8, bend: Bend) {
        unsafe {
            GX_SetTevIndirect(
                stage,
                bend.from,
                bend.format as u8,
                bend.bias as u8,
                bend.matrix as u8,
                bend.wrap.0 as u8,
                bend.wrap.1 as u8,
                bend.add_previous as u8,
                0,
                0,
            )
        }
    }
    /// Turns the bend of a stage off.
    pub fn tev_direct(&mut self, stage: u8) {
        unsafe { GX_SetTevDirect(stage) }
    }

    // ---- the last steps of a pixel ----

    /// Draws only pixels whose alpha passes both tests, or one of them. An alpha is 0 to 255.
    pub fn alpha_test(&mut self, test: Test, value: u8, join: Join, test2: Test, value2: u8) {
        unsafe { GX_SetAlphaCompare(test as u8, value, join as u8, test2 as u8, value2) }
    }
    /// Draws every pixel, whatever its alpha.
    pub fn no_alpha_test(&mut self) {
        self.alpha_test(Test::Always, 0, Join::And, Test::Always, 0);
    }
    /// Sets which pixels are hidden by what is already there, and whether new pixels write their depth.
    pub fn depth(&mut self, on: bool, test: Test, write: bool) {
        unsafe { GX_SetZMode(on as u8, test as u8, write as u8) }
    }
    /// Tests the depth before the texture is read, which is faster. It must be off for a texture with holes that writes its depth.
    pub fn early_depth(&mut self, on: bool) {
        unsafe { GX_SetZCompLoc(on as u8) }
    }
    /// Mixes a pixel with the screen: `source * source_factor + screen * screen_factor`.
    pub fn blend(&mut self, source: Factor, screen: Factor) {
        unsafe { GX_SetBlendMode(1, source as u8, screen as u8, 0) }
    }
    /// Replaces what is on the screen.
    pub fn no_blend(&mut self) {
        unsafe { GX_SetBlendMode(0, 1, 0, 0) }
    }
    /// Skips the triangles that show this side.
    pub fn cull(&mut self, side: Cull) {
        unsafe { GX_SetCullMode(side as u8) }
    }
    /// Turns the color of new pixels on or off. Their depth is still written.
    pub fn write_color(&mut self, on: bool) {
        unsafe { GX_SetColorUpdate(on as u8) }
    }
    /// Sets the size of points, in sixths of a pixel.
    pub fn point_size(&mut self, sixths: u8, texture: PointTexture) {
        unsafe { GX_SetPointSize(sixths, texture as u8) }
    }
    /// Sets the fog of a perspective view. `near` and `far` are those of [`perspective`](Gx::perspective). It is also right when the [`viewport`](Gx::viewport) has only a part of the depth range.
    pub fn fog(&mut self, kind: Fog, start: f32, end: f32, near: f32, far: f32, color: Color) {
        for register in fog::registers(kind, [start, end], [near, far], self.depth, color) {
            self.raw_register(register);
        }
    }
    /// Turns the fog off.
    pub fn no_fog(&mut self) {
        self.fog(Fog::None, 0.0, 1.0, 0.1, 1.0, Color(0));
    }
    /// Writes a register of the pixel pipeline as the chip has it, for what GX has no function for. The top 8 bits are its number.
    pub fn raw_register(&mut self, value: u32) {
        pipe_u8(0x61);
        pipe_u32(value);
    }

    // ---- copies of the screen ----

    /// Copies a rectangle of the screen to a texture, and keeps drawing on the screen. With `half`, the copy has half the width and height, softened. The texture must have the size of the copy.
    ///
    /// The next use of the texture waits for the copy. Vertices that read an array which the chip wrote need [`wait`] instead.
    pub fn copy_screen(&mut self, to: &Texture, [x, y, width, height]: [u16; 4], half: bool, clear: bool) {
        let ((width_out, height_out), (memory, format)) = (to.size(), to.target());
        unsafe {
            GX_SetTexCopySrc(x, y, width, height);
            GX_SetTexCopyDst(width_out, height_out, format as u32, half as u8);
            GX_CopyTex(memory, clear as u8);
            GX_PixModeSync();
            GX_InvalidateTexAll();
        }
    }
    /// Sets the color and the depth that a copy with `clear` leaves. The greatest depth is `0xFFFFFF`.
    pub fn clear_values(&mut self, color: Color, depth: u32) {
        unsafe { GX_SetCopyClear(&bytes(color), depth) }
    }
    /// Starts to count pixels from 0. Read the count with [`pixels`].
    pub fn count_pixels(&mut self) {
        unsafe { GX_ClearPixMetric() }
    }
}
