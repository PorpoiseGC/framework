//! Draw with the graphics chip's own settings: several textures at once, your own lights, water that bends what is behind it, copies of the screen.
//!
//! Porpoise's `draw`, `text!` and shapes are enough for most games. Use `gx` for a look that they cannot make. The names are close to those of GX, the library that most guides for the GameCube describe: `GX_SetTevColorIn` is [`Gx::tev_color_in`]. Each function here says what it is in C.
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
mod coordinates;
mod fog;
mod inputs;
mod memory;
mod names;
#[cfg(test)]
mod tests;

pub use memory::*;
pub use names::*;

use crate::{
    color::Color,
    math::{RADIANS, Vec3, cos, sin},
    queue::flush,
    state::state,
    sys::{self, gx::*},
};
use coordinates::Coordinates;
use core::marker::PhantomData;
pub(crate) use inputs::Inputs;

/// A matrix with three rows and four columns, as the chip takes it. The last column moves.
pub type Rows = [[f32; 4]; 3];

/// The graphics chip. [`draw`] lends it to you.
pub struct Gx {
    /// The depth range of the viewport. The fog depends on it.
    depth: [f32; 2],
    coordinates: Coordinates,
    _one_thread: PhantomData<*mut ()>,
}

/// Runs your drawing code with full access to the graphics chip.
///
/// Everything that was drawn before is below. Set every setting that your drawing needs: it starts with those that Porpoise used last, and they differ from frame to frame.
///
/// Draw images, models and text before or after it, and not inside: Porpoise does not know what you set.
///
/// Afterwards Porpoise sets the chip up for its own drawing again. These keep your values until the next `draw`: the registers and constants of the stages, position matrices 1 to 9, texture matrices, lights, and [`Gx::clear_values`] until the end of the frame.
///
/// In `enter` or `update`, use it only to make display lists and textures. What you draw there can end up in the frame before.
pub fn draw<R>(work: impl FnOnce(&mut Gx) -> R) -> R {
    flush();
    state().vertex_inputs.forget();
    let result = work(&mut Gx { depth: [0.0, 1.0], coordinates: Coordinates::new(), _one_thread: PhantomData });
    reset();
    result
}

/// Sets the chip up for Porpoise's own drawing.
pub(crate) fn reset() {
    state().vertex_inputs.forget();
    unsafe { eng_gx_end() }
}

/// Waits until the graphics chip has drawn everything. Call it before you read or free what the chip may still use.
///
/// In C: `GX_DrawDone`.
pub fn wait() {
    sys::wait_graphics();
}

/// Returns the number of pixels that passed the depth test since [`Gx::count_pixels`]. It waits for the chip, so use it only to measure.
///
/// In C: `GX_ReadPixMetric`.
pub fn pixels() -> u32 {
    sys::pixels()
}

fn bytes(color: Color) -> [u8; 4] {
    color.0.to_be_bytes()
}

/// Sends the vertices that [`Gx::begin`] announced. No other call is possible until you are done with it.
///
/// Send the parts of each vertex in this order: matrices, position, normal, colors, texture coordinates. Porpoise does not check them: the chip takes every number as the next part of the format.
#[derive(Clone, Copy)]
pub struct Vertices<'a>(PhantomData<&'a mut Gx>);

impl Vertices<'_> {
    /// Chooses the matrix for this vertex.
    ///
    /// In C: `GX_MatrixIndex1x8`.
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
    ///
    /// In C: `GX_Position3f32`, `GX_Normal3f32`.
    #[inline(always)]
    pub fn xyz(self, x: f32, y: f32, z: f32) {
        pipe_f32(x);
        pipe_f32(y);
        pipe_f32(z);
    }
    /// Sends a color as `ColorSize::Rgba8`.
    ///
    /// In C: `GX_Color1u32`.
    #[inline(always)]
    pub fn color(self, color: Color) {
        pipe_u32(color.0)
    }
    /// Sends a texture coordinate of two `F32` numbers.
    ///
    /// In C: `GX_TexCoord2f32`.
    #[inline(always)]
    pub fn uv(self, u: f32, v: f32) {
        pipe_f32(u);
        pipe_f32(v);
    }
    /// Names an entry of an array, for an attribute with `Input::Index8`.
    ///
    /// In C: `GX_Position1x8`, `GX_Normal1x8`, `GX_Color1x8`, `GX_TexCoord1x8`.
    #[inline(always)]
    pub fn index8(self, index: u8) {
        pipe_u8(index)
    }
    /// Names an entry of an array, for an attribute with `Input::Index16`.
    ///
    /// In C: `GX_Position1x16`, `GX_Normal1x16`, `GX_Color1x16`, `GX_TexCoord1x16`.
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

/// How the color of one texture moves the coordinate of a stage, for [`Gx::tev_indirect`].
#[derive(Clone, Copy, Debug)]
pub struct Indirect {
    /// The indirect stage that reads the texture, 0 to 3. Set it with [`Gx::ind_tex_order`].
    pub from: u8,
    /// How many bits of the texture count.
    pub format: IndirectFormat,
    /// Which parts of the color can move the coordinate both ways.
    pub bias: IndirectBias,
    /// Set it with [`Gx::ind_tex_matrix`].
    pub matrix: IndirectMatrix,
    /// For the two parts of the coordinate.
    pub wrap: (IndirectWrap, IndirectWrap),
    /// Adds the coordinate that the stage before made.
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

/// Stops the game if a number is too large. libogc2 does not check them, and would write outside of its own memory.
#[inline]
fn within(number: u8, limit: u8, what: &str) {
    #[cold]
    #[inline(never)]
    fn stop(number: u8, limit: u8, what: &str) -> ! {
        panic!("there are {limit} {what}, 0 to {}, and not {number}", limit - 1)
    }
    if number >= limit {
        stop(number, limit, what)
    }
}

/// Returns the number of vertices for a command, which has 16 bits for it.
#[inline(always)]
#[track_caller]
fn few(count: usize) -> u16 {
    #[cold]
    #[inline(never)]
    #[track_caller]
    fn stop(count: usize) -> ! {
        panic!("one `begin` takes at most 65535 vertices, and not {count}. Use several")
    }
    if count > u16::MAX as usize {
        stop(count)
    }
    count as u16
}

impl Gx {
    // ---- the view ----

    /// Sets the part of the screen that is drawn to, and the range of depths from 0.0 to 1.0.
    ///
    /// 0.0 is near and 1.0 is far. Two worlds in two halves of the range never cut each other. Set the fog again after this.
    ///
    /// In C: `GX_SetViewport`.
    pub fn viewport(&mut self, x: f32, y: f32, width: f32, height: f32, near: f32, far: f32) {
        self.depth = [near, far];
        unsafe { GX_SetViewport(x, y, width, height, near, far) }
    }
    /// Draws only inside this rectangle, in pixels.
    ///
    /// In C: `GX_SetScissor`.
    pub fn scissor(&mut self, x: u32, y: u32, width: u32, height: u32) {
        unsafe { GX_SetScissor(x, y, width, height) }
    }
    /// Loads a projection for a camera. `fov` is the height of the view in degrees. Returns the matrix.
    ///
    /// In C: `guPerspective`, `GX_LoadProjectionMtx`.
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
    ///
    /// In C: `guOrtho`, `GX_LoadProjectionMtx`.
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
    ///
    /// In C: `GX_LoadProjectionMtx`.
    pub fn projection(&mut self, matrix: &[[f32; 4]; 4], is_perspective: bool) {
        unsafe { GX_LoadProjectionMtx(matrix.as_ptr(), !is_perspective as u8) }
    }
    /// Loads position matrix 0 to 9, from your units to the camera's.
    ///
    /// In C: `GX_LoadPosMtxImm`.
    pub fn position_matrix(&mut self, number: u8, matrix: &Rows) {
        unsafe { GX_LoadPosMtxImm(matrix.as_ptr(), Slot::position(number).0 as u32) }
    }
    /// Loads the matrix that turns normals, for the position matrix with the same number.
    ///
    /// In C: `GX_LoadNrmMtxImm`.
    pub fn normal_matrix(&mut self, number: u8, matrix: &Rows) {
        unsafe { GX_LoadNrmMtxImm(matrix.as_ptr(), Slot::position(number).0 as u32) }
    }
    /// Loads texture matrix 0 to 9 with three rows, for a coordinate that is divided by its third part.
    ///
    /// In C: `GX_LoadTexMtxImm`.
    pub fn texture_matrix(&mut self, number: u8, matrix: &Rows) {
        unsafe { GX_LoadTexMtxImm(matrix.as_ptr(), Slot::texture(number).0 as u32, 0) }
    }
    /// Loads texture matrix 0 to 9 with two rows.
    ///
    /// In C: `GX_LoadTexMtxImm`.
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
    ///
    /// In C: `GX_SetCurrentMtx`.
    pub fn current_matrix(&mut self, number: u8) {
        unsafe { GX_SetCurrentMtx(Slot::position(number).0 as u32) }
    }

    // ---- vertices ----

    /// Sets what each vertex has, and turns everything else off.
    ///
    /// In C: `GX_ClearVtxDesc`, `GX_SetVtxDesc`.
    pub fn vertex_inputs(&mut self, inputs: &[(Attribute, Input)]) {
        if !self.needs_inputs(inputs) {
            return;
        }
        unsafe {
            eng_gx_inputs();
            GX_ClearVtxDesc();
            for (attribute, input) in inputs {
                GX_SetVtxDesc(*attribute as u8, *input as u8);
            }
        }
    }
    /// Sets how format 0 to 7 stores positions, normals or texture coordinates. A position has 2 or 3 numbers, a normal 3, and a coordinate 1 or 2. `fraction` is how many bits of a whole number are behind the point.
    ///
    /// In C: `GX_SetVtxAttrFmt`.
    pub fn vertex_format(&mut self, format: u8, attribute: Attribute, numbers: u8, size: Size, fraction: u8) {
        let kind = match attribute {
            Attribute::Position => numbers == 3,
            Attribute::Normal => false,
            _ => numbers == 2,
        };
        within(format, 8, "vertex formats");
        unsafe { GX_SetVtxAttrFmt(format, attribute as u32, kind as u32, size as u32, fraction as u32) }
    }
    /// Sets how format 0 to 7 stores vertex colors, for `Color0` or `Color1`.
    ///
    /// In C: `GX_SetVtxAttrFmt`.
    pub fn vertex_color_format(&mut self, format: u8, attribute: Attribute, has_alpha: bool, size: ColorSize) {
        within(format, 8, "vertex formats");
        unsafe { GX_SetVtxAttrFmt(format, attribute as u32, has_alpha as u32, size as u32, 0) }
    }
    /// Sets the array that indices of this attribute point into. The chip reads it while it draws, so keep the buffer and [`flush`](Buffer::flush) it after a change.
    ///
    /// In C: `GX_SetArray`.
    pub fn vertex_array<T: Plain>(&mut self, attribute: Attribute, values: &Buffer<T>) {
        const { assert!(size_of::<T>() <= u8::MAX as usize, "an entry of a vertex array has at most 255 bytes") };
        unsafe { GX_SetArray(attribute as u32, values.as_ptr() as *const _, size_of::<T>() as u8) }
    }
    /// Sets an array that starts anywhere in memory, with `stride` bytes from one entry to the next.
    ///
    /// In C: `GX_SetArray`.
    ///
    /// # Safety
    /// The memory must stay for as long as the chip may draw with it.
    pub unsafe fn vertex_array_raw(&mut self, attribute: Attribute, start: *const u8, stride: u8) {
        unsafe { GX_SetArray(attribute as u32, start as *const _, stride) }
    }
    /// Starts `count` vertices. Write exactly that many, with everything that [`vertex_inputs`](Gx::vertex_inputs) named. Otherwise the chip hangs.
    ///
    /// In C: `GX_Begin`.
    ///
    /// # Panics
    /// Panics if `format` is above 7 or `count` above 65,535. In a debug build, also if two stages share a coordinate for textures of different sizes, see [`tev_order`](Gx::tev_order).
    #[inline]
    #[track_caller]
    pub fn begin(&mut self, primitive: Primitive, format: u8, count: usize) -> Vertices<'_> {
        within(format, 8, "vertex formats");
        let count = few(count);
        self.coordinates.check();
        #[cfg(target_os = "none")]
        unsafe {
            GX_Begin(primitive as u8, format, count)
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
        Vertices(PhantomData)
    }
    /// Writes the command for `count` vertices without sending settings first. Use it for the second and later strips in [`record`](Gx::record), and where every byte counts.
    ///
    /// # Panics
    /// Panics if `format` is above 7 or `count` above 65,535.
    #[inline(always)]
    #[track_caller]
    pub fn begin_inline(&mut self, primitive: Primitive, format: u8, count: usize) -> Vertices<'_> {
        within(format, 8, "vertex formats"); // more would change the primitive
        let count = few(count);
        pipe_u8(primitive as u8 | format);
        pipe_u16(count);
        Vertices(PhantomData)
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
    /// In C: `GX_BeginDispList`, `GX_EndDispList`.
    ///
    /// # Panics
    /// Panics if the commands do not fit in `most_bytes`.
    pub fn record(&mut self, most_bytes: usize, work: impl FnOnce(&mut Gx)) -> DisplayList {
        let mut room = Buffer::<u8>::new(most_bytes.next_multiple_of(32) + 64);
        room.reload(); // no old line of the cache may land on top of what the pipe writes
        let counts = state().counts;
        unsafe { GX_BeginDispList(room.as_mut_ptr() as *mut _, room.len() as u32) };
        let before = core::mem::replace(&mut state().vertex_inputs, Inputs::new());
        work(self);
        let sets_inputs = core::mem::replace(&mut state().vertex_inputs, before).were_sent;
        let used = unsafe { GX_EndDispList() } as usize;
        state().counts = counts;
        if cfg!(target_os = "none") {
            assert!(used > 0, "this display list needs more than {most_bytes} bytes");
        }
        DisplayList { commands: Buffer::of(&room[..used]), sets_inputs }
    }
    fn needs_inputs(&mut self, inputs: &[(Attribute, Input)]) -> bool {
        state().vertex_inputs.change(inputs)
    }
    /// Draws a display list.
    ///
    /// In C: `GX_CallDispList`.
    #[inline]
    #[track_caller]
    pub fn call(&mut self, list: &DisplayList) {
        self.coordinates.check();
        if !list.commands.is_empty() {
            unsafe { GX_CallDispList(list.commands.as_ptr() as *const _, list.commands.len() as u32) }
        }
        if list.sets_inputs {
            state().vertex_inputs.forget();
            unsafe { eng_gx_inputs() }
        }
    }

    // ---- light ----

    /// Sets how many colors the vertices give to the stages, 0 to 2.
    ///
    /// In C: `GX_SetNumChans`.
    pub fn num_chans(&mut self, count: u8) {
        assert!(count <= 2, "there are at most 2 colors, and not {count}");
        unsafe { GX_SetNumChans(count) }
    }
    /// Uses the first vertex color as it is, or the material color with `From::Register`.
    ///
    /// In C: `GX_SetChanCtrl`.
    pub fn unlit(&mut self, channel: Channel, from: From) {
        self.channel(channel, None, From::Register, from, Diffuse::None, Attenuation::None);
    }
    /// Sets how a channel is lit. `lights` has one bit for each light, and `None` turns the light off.
    ///
    /// In C: `GX_SetChanCtrl`.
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
    ///
    /// In C: `GX_SetChanAmbColor`.
    pub fn ambient(&mut self, channel: Channel, color: Color) {
        unsafe { GX_SetChanAmbColor(channel as i32, &bytes(color)) }
    }
    /// Sets the color that a channel multiplies the light by, for `From::Register`.
    ///
    /// In C: `GX_SetChanMatColor`.
    pub fn material(&mut self, channel: Channel, color: Color) {
        unsafe { GX_SetChanMatColor(channel as i32, &bytes(color)) }
    }
    /// Loads light 0 to 7.
    ///
    /// In C: `GX_InitLightPos`, `GX_InitLightDir`, `GX_InitLightColor`, `GX_InitLightAttn`, `GX_LoadLightObj`.
    pub fn light(&mut self, number: u8, light: &Light) {
        within(number, 8, "lights");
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
    ///
    /// In C: `GX_LoadTexObj`.
    pub fn texture(&mut self, map: u8, texture: &Texture) {
        within(map, 8, "texture maps");
        self.coordinates.texture(map, texture.size());
        unsafe { GX_LoadTexObj(texture.raw(), map) }
    }
    /// Makes the chip read all textures from memory again. Call it after it copied to one, or after you changed one.
    ///
    /// In C: `GX_InvalidateTexAll`.
    pub fn forget_textures(&mut self) {
        unsafe { GX_InvalidateTexAll() }
    }
    /// Sets how many texture coordinates each vertex gets, 0 to 8.
    ///
    /// In C: `GX_SetNumTexGens`.
    pub fn num_tex_gens(&mut self, count: u8) {
        assert!(count <= 8, "there are at most 8 texture coordinates, and not {count}");
        unsafe { GX_SetNumTexGens(count as u32) }
    }
    /// Makes coordinate 0 to 7 from a part of the vertex, times a matrix with two rows.
    ///
    /// In C: `GX_SetTexCoordGen2`.
    pub fn tex_coord(&mut self, coordinate: u8, source: Source, matrix: Slot) {
        within(coordinate, 8, "texture coordinates");
        unsafe { GX_SetTexCoordGen2(coordinate as u16, 1, source as u32, matrix.0 as u32, 0, 125) }
    }
    /// Makes coordinate 0 to 7 with a matrix of three rows. With `normalize`, the result gets length 1 before the matrix `after`, 0 to 19.
    ///
    /// In C: `GX_SetTexCoordGen2`.
    pub fn tex_coord_3x4(&mut self, coordinate: u8, source: Source, matrix: Slot, normalize: bool, after: Option<u8>) {
        within(after.unwrap_or(0), 20, "matrices for `after`");
        let after = after.map_or(125, |number| 64 + number as u32 * 3);
        within(coordinate, 8, "texture coordinates");
        unsafe { GX_SetTexCoordGen2(coordinate as u16, 0, source as u32, matrix.0 as u32, normalize as u32, after) }
    }
    /// Sets the size in pixels that coordinate 0 to 7 is multiplied by, whatever its textures have. Without it, the chip takes the size of a texture that the coordinate reads.
    ///
    /// Use it when stages must share a coordinate for textures of different sizes, because all 8 are in use. Each side has 1 to 1024 pixels. `None` takes the size from the texture again, from the next [`tev_order`](Gx::tev_order) on. Each [`draw`] starts with `None`.
    ///
    /// In C: `GX_SetTexCoordScaleManually`, `GX_SetTexCoordBias`.
    ///
    /// # Panics
    /// Panics if a side is 0 or above 1024.
    pub fn tex_coord_scale(&mut self, coordinate: u8, size: Option<(u16, u16)>) {
        within(coordinate, 8, "texture coordinates");
        let (width, height) = size.unwrap_or((1, 1));
        assert!(
            (1..=1024).contains(&width) && (1..=1024).contains(&height),
            "a texture has 1 to 1024 pixels on each side, and not {width}x{height}"
        );
        self.coordinates.scale(coordinate, size.is_some());
        unsafe {
            GX_SetTexCoordScaleManually(coordinate, size.is_some() as u8, width, height);
            GX_SetTexCoordBias(coordinate, 0, 0);
        }
    }
    /// Sets in which directions coordinate 0 to 7 repeats, after [`tex_coord_scale`](Gx::tex_coord_scale), which turns both off.
    ///
    /// The chip then moves the coordinates of a triangle by whole repeats, close to 0, where they are exact. Turn a direction on if all textures of the coordinate repeat or are uniform in it. A texture with [`Wrap::Clamp`] would show another part. Without `tex_coord_scale`, the chip takes this from the texture.
    ///
    /// In C: `GX_SetTexCoordBias`.
    pub fn tex_coord_bias(&mut self, coordinate: u8, across: bool, down: bool) {
        within(coordinate, 8, "texture coordinates");
        unsafe { GX_SetTexCoordBias(coordinate, across as u8, down as u8) }
    }
    /// Loads matrix 0 to 19 for `after` in [`tex_coord_3x4`](Gx::tex_coord_3x4).
    ///
    /// In C: `GX_LoadTexMtxImm`.
    pub fn after_matrix(&mut self, number: u8, matrix: &Rows) {
        within(number, 20, "matrices for `after`");
        unsafe { GX_LoadTexMtxImm(matrix.as_ptr(), 64 + number as u32 * 3, 0) }
    }

    // ---- stages: how a pixel gets its color ----

    /// Sets how many stages each pixel goes through, 1 to 16. Each one costs time for every pixel.
    ///
    /// In C: `GX_SetNumTevStages`.
    pub fn num_tev_stages(&mut self, count: u8) {
        assert!((1..=16).contains(&count), "a pixel goes through 1 to 16 stages, and not {count}");
        self.coordinates.stages(count);
        unsafe { GX_SetNumTevStages(count) }
    }
    /// Shows the vertex colors and nothing else.
    pub fn plain_colors(&mut self) {
        self.num_chans(1);
        self.unlit(Channel::Both0, From::Vertex);
        self.num_tex_gens(0);
        self.num_tev_stages(1);
        self.tev_order(0, None, None, Raster::Color0);
        self.tev_mode(0, Mode::PassColor);
    }
    /// Sets a stage to one of the ready-made ways to join a texture and a color.
    ///
    /// In C: `GX_SetTevOp`.
    pub fn tev_mode(&mut self, stage: u8, mode: Mode) {
        within(stage, 16, "stages");
        unsafe { GX_SetTevOp(stage, mode as u8) }
    }
    /// Sets the coordinate, the texture and the vertex color that a stage reads.
    ///
    /// Two stages can share a coordinate only if their textures have the same size, because the chip multiplies the coordinate by the size of one of them. Give each size a coordinate of its own, or set the size with [`tex_coord_scale`](Gx::tex_coord_scale). A debug build stops with a message in [`begin`](Gx::begin) or [`call`](Gx::call), if this drawing set both stages and both textures.
    ///
    /// In C: `GX_SetTevOrder`.
    pub fn tev_order(&mut self, stage: u8, coordinate: Option<u8>, map: Option<u8>, color: Raster) {
        within(stage, 16, "stages");
        within(coordinate.unwrap_or(0), 8, "texture coordinates");
        within(map.unwrap_or(0), 8, "texture maps");
        self.coordinates.order(stage, coordinate, map);
        unsafe { GX_SetTevOrder(stage, coordinate.unwrap_or(NONE), map.unwrap_or(NONE) as u32, color as u8) }
    }
    /// Sets the four colors that go into a stage. [`ColorIn`] has the formula.
    ///
    /// In C: `GX_SetTevColorIn`.
    pub fn tev_color_in(&mut self, stage: u8, a: ColorIn, b: ColorIn, c: ColorIn, d: ColorIn) {
        within(stage, 16, "stages");
        unsafe { GX_SetTevColorIn(stage, a as u8, b as u8, c as u8, d as u8) }
    }
    /// Sets the four alphas that go into a stage. The formula is the one of [`ColorIn`].
    ///
    /// In C: `GX_SetTevAlphaIn`.
    pub fn tev_alpha_in(&mut self, stage: u8, a: AlphaIn, b: AlphaIn, c: AlphaIn, d: AlphaIn) {
        within(stage, 16, "stages");
        unsafe { GX_SetTevAlphaIn(stage, a as u8, b as u8, c as u8, d as u8) }
    }
    /// Sets how a stage joins its four colors, and where the result goes.
    ///
    /// In C: `GX_SetTevColorOp`.
    pub fn tev_color_op(&mut self, stage: u8, how: Combine) {
        within(stage, 16, "stages");
        unsafe { GX_SetTevColorOp(stage, how.op as u8, how.bias as u8, how.scale as u8, how.clamp as u8, how.to as u8) }
    }
    /// Sets how a stage joins its four alphas, and where the result goes.
    ///
    /// In C: `GX_SetTevAlphaOp`.
    pub fn tev_alpha_op(&mut self, stage: u8, how: Combine) {
        within(stage, 16, "stages");
        unsafe { GX_SetTevAlphaOp(stage, how.op as u8, how.bias as u8, how.scale as u8, how.clamp as u8, how.to as u8) }
    }
    /// Sets a register that stages read as `C0` to `C2` and `A0` to `A2`.
    ///
    /// In C: `GX_SetTevColor`.
    pub fn tev_register(&mut self, register: Register, color: Color) {
        unsafe { GX_SetTevColor(register as u8, &bytes(color)) }
    }
    /// Sets a register to values from -1024 to 1023, where 255 is full.
    ///
    /// In C: `GX_SetTevColorS10`.
    pub fn tev_register_wide(&mut self, register: Register, color: [i16; 4]) {
        unsafe { GX_SetTevColorS10(register as u8, &color) }
    }
    /// Sets constant 0 to 3, which a stage reads as `Konst`.
    ///
    /// In C: `GX_SetTevKColor`.
    pub fn tev_k_color(&mut self, number: u8, color: Color) {
        within(number, 4, "constants");
        unsafe { GX_SetTevKColor(number, &bytes(color)) }
    }
    /// Chooses the constant that `ColorIn::Konst` is in this stage.
    ///
    /// In C: `GX_SetTevKColorSel`.
    pub fn tev_k_color_sel(&mut self, stage: u8, from: Konst) {
        within(stage, 16, "stages");
        unsafe { GX_SetTevKColorSel(stage, from as u8) }
    }
    /// Chooses the constant that `AlphaIn::Konst` is in this stage.
    ///
    /// In C: `GX_SetTevKAlphaSel`.
    ///
    /// # Panics
    /// Panics for `K0` to `K3`, which are colors. Use `K0Alpha` to `K3Alpha`.
    pub fn tev_k_alpha_sel(&mut self, stage: u8, from: Konst) {
        within(stage, 16, "stages");
        assert!(
            !matches!(from, Konst::K0 | Konst::K1 | Konst::K2 | Konst::K3),
            "{from:?} has no alpha. Use {from:?}Alpha"
        );
        unsafe { GX_SetTevKAlphaSel(stage, from as u8) }
    }
    /// Chooses the swap tables of a stage, for the vertex color and for the texture.
    ///
    /// In C: `GX_SetTevSwapMode`.
    pub fn tev_swap(&mut self, stage: u8, color: u8, texture: u8) {
        within(stage, 16, "stages");
        unsafe { GX_SetTevSwapMode(stage, color, texture) }
    }
    /// Sets which parts of a color swap table 0 to 3 gives. Porpoise sets all four back after `draw`.
    ///
    /// In C: `GX_SetTevSwapModeTable`.
    pub fn swap_table(&mut self, table: u8, [r, g, b, a]: [Part; 4]) {
        within(table, 4, "swap tables");
        unsafe { GX_SetTevSwapModeTable(table, r as u8, g as u8, b as u8, a as u8) }
    }

    // ---- one texture moves another ----

    /// Sets how many indirect stages there are, 0 to 4. Each one reads a texture that moves the coordinates of others.
    ///
    /// In C: `GX_SetNumIndStages`.
    pub fn num_ind_stages(&mut self, count: u8) {
        assert!(count <= 4, "there are at most 4 indirect stages, and not {count}");
        unsafe { GX_SetNumIndStages(count) }
    }
    /// Sets the coordinate and the texture that indirect stage 0 to 3 reads.
    ///
    /// In C: `GX_SetIndTexOrder`.
    pub fn ind_tex_order(&mut self, indirect: u8, coordinate: u8, map: u8) {
        within(indirect, 4, "indirect stages");
        within(coordinate, 8, "texture coordinates");
        within(map, 8, "texture maps");
        unsafe { GX_SetIndTexOrder(indirect, coordinate, map) }
    }
    /// Makes the coordinate of indirect stage 0 to 3 smaller. It is divided by 2 to the power of `s` and `t`, 0 to 8. Use it when the stage shares its coordinate with a larger texture. Each [`draw`] starts with 0.
    ///
    /// In C: `GX_SetIndTexCoordScale`.
    pub fn ind_tex_coord_scale(&mut self, indirect: u8, s: u8, t: u8) {
        within(indirect, 4, "indirect stages");
        within(s.max(t), 9, "scales");
        unsafe { GX_SetIndTexCoordScale(indirect, s, t) }
    }
    /// Sets `M0`, `M1` or `M2`, which turns the color of an indirect texture into a distance. Every number is from -1.0 to below 1.0, and all are multiplied by 2 to the power of `exponent`.
    ///
    /// In C: `GX_SetIndTexMatrix`.
    pub fn ind_tex_matrix(&mut self, matrix: IndirectMatrix, values: &[[f32; 3]; 2], exponent: i8) {
        unsafe { GX_SetIndTexMatrix(matrix as u8, values.as_ptr(), exponent) }
    }
    /// Moves the texture coordinate of a stage by the color of another texture.
    ///
    /// In C: `GX_SetTevIndirect`.
    pub fn tev_indirect(&mut self, stage: u8, how: Indirect) {
        within(stage, 16, "stages");
        unsafe {
            GX_SetTevIndirect(
                stage,
                how.from,
                how.format as u8,
                how.bias as u8,
                how.matrix as u8,
                how.wrap.0 as u8,
                how.wrap.1 as u8,
                how.add_previous as u8,
                0,
                0,
            )
        }
    }
    /// Lets a stage read its texture without an indirect one.
    ///
    /// In C: `GX_SetTevDirect`.
    pub fn tev_direct(&mut self, stage: u8) {
        within(stage, 16, "stages");
        unsafe { GX_SetTevDirect(stage) }
    }

    // ---- the last steps of a pixel ----

    /// Draws only pixels whose alpha passes both tests, or one of them. An alpha is 0 to 255.
    ///
    /// In C: `GX_SetAlphaCompare`.
    pub fn alpha_test(&mut self, test: Test, value: u8, join: Join, test2: Test, value2: u8) {
        unsafe { GX_SetAlphaCompare(test as u8, value, join as u8, test2 as u8, value2) }
    }
    /// Draws every pixel, whatever its alpha.
    ///
    /// In C: `GX_SetAlphaCompare`.
    pub fn no_alpha_test(&mut self) {
        self.alpha_test(Test::Always, 0, Join::And, Test::Always, 0);
    }
    /// Sets which pixels are hidden by what is already there, and whether new pixels write their depth.
    ///
    /// In C: `GX_SetZMode`.
    pub fn depth(&mut self, on: bool, test: Test, write: bool) {
        unsafe { GX_SetZMode(on as u8, test as u8, write as u8) }
    }
    /// Tests the depth before the texture is read, which is faster. It must be off for a texture with holes that writes its depth.
    ///
    /// In C: `GX_SetZCompLoc`.
    pub fn early_depth(&mut self, on: bool) {
        unsafe { GX_SetZCompLoc(on as u8) }
    }
    /// Mixes a pixel with the screen: `source * source_factor + screen * screen_factor`.
    ///
    /// In C: `GX_SetBlendMode`.
    pub fn blend(&mut self, source: Factor, screen: Factor) {
        unsafe { GX_SetBlendMode(1, source as u8, screen as u8, 0) }
    }
    /// Replaces what is on the screen.
    ///
    /// In C: `GX_SetBlendMode`.
    pub fn no_blend(&mut self) {
        unsafe { GX_SetBlendMode(0, 1, 0, 0) }
    }
    /// Skips the triangles that show this side.
    ///
    /// In C: `GX_SetCullMode`.
    pub fn cull(&mut self, side: Cull) {
        unsafe { GX_SetCullMode(side as u8) }
    }
    /// Turns the color of new pixels on or off. Their depth is still written.
    ///
    /// In C: `GX_SetColorUpdate`.
    pub fn write_color(&mut self, on: bool) {
        unsafe { GX_SetColorUpdate(on as u8) }
    }
    /// Sets the size of points, in sixths of a pixel.
    ///
    /// In C: `GX_SetPointSize`.
    pub fn point_size(&mut self, sixths: u8, texture: PointTexture) {
        unsafe { GX_SetPointSize(sixths, texture as u8) }
    }
    /// Sets the fog of a perspective view. `near` and `far` are those of [`perspective`](Gx::perspective). It is also right when the [`viewport`](Gx::viewport) has only a part of the depth range.
    ///
    /// In C: `GX_SetFog`.
    pub fn fog(&mut self, kind: Fog, start: f32, end: f32, near: f32, far: f32, color: Color) {
        for register in fog::registers(kind, [start, end], [near, far], self.depth, color) {
            // SAFETY: these are the five registers of the fog, which touch no memory.
            unsafe { self.raw_register(register) };
        }
    }
    /// Turns the fog off.
    pub fn no_fog(&mut self) {
        self.fog(Fog::None, 0.0, 1.0, 0.1, 1.0, Color(0));
    }
    /// Writes a register of the pixel pipeline as the chip has it, for what GX has no function for. The top 8 bits are its number.
    ///
    /// # Safety
    /// Some registers start a copy to memory. The value must not make the chip write to memory that something else uses.
    pub unsafe fn raw_register(&mut self, value: u32) {
        pipe_u8(0x61);
        pipe_u32(value);
    }

    // ---- copies of the screen ----

    /// Copies a rectangle of the screen to a texture, and keeps drawing on the screen. With `half`, the copy has half the width and height, softened. The texture must have the size of the copy, because the chip writes all of it.
    ///
    /// The next use of the texture waits for the copy. Vertices that read an array which the chip wrote need [`wait`] instead.
    ///
    /// In C: `GX_SetTexCopySrc`, `GX_SetTexCopyDst`, `GX_CopyTex`, `GX_PixModeSync`, `GX_InvalidateTexAll`.
    ///
    /// # Panics
    /// Panics if the texture has another size than the copy, or the format `Cmpr`, which the chip cannot write.
    #[track_caller]
    pub fn copy_screen(&mut self, to: &Texture, [x, y, width, height]: [u16; 4], half: bool, clear: bool) {
        let ((width_out, height_out), (memory, format)) = (to.size(), to.target());
        let copied = if half { (width / 2, height / 2) } else { (width, height) };
        assert!(
            copied == (width_out, height_out),
            "the copy has {}x{} pixels, and its texture {width_out}x{height_out}",
            copied.0,
            copied.1
        );
        assert!(
            format != TextureFormat::Cmpr,
            "the graphics chip cannot copy the screen to a texture with the format Cmpr"
        );
        unsafe {
            GX_SetTexCopySrc(x, y, width, height);
            GX_SetTexCopyDst(width_out, height_out, format as u32, half as u8);
            GX_CopyTex(memory, clear as u8);
            GX_PixModeSync();
            GX_InvalidateTexAll();
        }
    }
    /// Sets the color and the depth that a copy with `clear` leaves. The greatest depth is `0xFFFFFF`.
    ///
    /// In C: `GX_SetCopyClear`.
    pub fn clear_values(&mut self, color: Color, depth: u32) {
        unsafe { GX_SetCopyClear(&bytes(color), depth) }
    }
    /// Starts to count pixels from 0. Read the count with [`pixels`]. A [`zone`](crate::performance::zone) inside also starts from 0, if it counts pixels.
    ///
    /// In C: `GX_ClearPixMetric`.
    pub fn count_pixels(&mut self) {
        unsafe { GX_ClearPixMetric() }
    }
}
