//! The functions of libogc2 behind `porpoise::gx`, in one list. On the console it declares them. On the Mac each one does nothing, so that a test can run the same drawing code.
//!
//! C passes a small struct by value as a pointer on this chip, so a color is `&[u8; 4]` here.
#![allow(non_snake_case, clippy::too_many_arguments, clippy::missing_safety_doc)]
use core::ffi::c_void;

macro_rules! calls {
    ($(fn $name:ident($($argument:ident: $kind:ty),*) $(-> $result:ty)?;)+) => {
        #[cfg(target_os = "none")]
        unsafe extern "C" {
            $(pub fn $name($($argument: $kind),*) $(-> $result)?;)+
        }
        #[cfg(not(target_os = "none"))]
        mod nothing {
            use super::*;
            $(pub unsafe fn $name($(_: $kind),*) $(-> $result)? { $(<$result>::default())? })+
        }
        #[cfg(not(target_os = "none"))]
        pub use nothing::*;
    };
}

type Rgba<'a> = &'a [u8; 4];

calls! {
    fn eng_gx_end();
    fn eng_gx_inputs();
    fn GX_SetViewport(x: f32, y: f32, width: f32, height: f32, near: f32, far: f32);
    fn GX_SetScissor(x: u32, y: u32, width: u32, height: u32);
    fn GX_LoadProjectionMtx(matrix: *const [f32; 4], kind: u8);
    fn GX_LoadPosMtxImm(matrix: *const [f32; 4], slot: u32);
    fn GX_LoadNrmMtxImm(matrix: *const [f32; 4], slot: u32);
    fn GX_LoadTexMtxImm(matrix: *const [f32; 4], slot: u32, kind: u8);
    fn GX_SetCurrentMtx(slot: u32);
    fn GX_ClearVtxDesc();
    fn GX_SetVtxDesc(attribute: u8, kind: u8);
    fn GX_SetVtxAttrFmt(format: u8, attribute: u32, parts: u32, size: u32, fraction: u32);
    fn GX_SetArray(attribute: u32, start: *const c_void, stride: u8);
    fn GX_InvVtxCache();
    fn GX_InvalidateTexAll();
    fn GX_Begin(primitive: u8, format: u8, count: u16);
    fn GX_BeginDispList(list: *mut c_void, bytes: u32);
    fn GX_EndDispList() -> u32;
    fn GX_CallDispList(list: *const c_void, bytes: u32);
    fn GX_SetNumChans(count: u8);
    fn GX_SetChanCtrl(channel: i32, lit: u8, ambient: u8, material: u8, lights: u8, diffuse: u8, attenuation: u8);
    fn GX_SetChanAmbColor(channel: i32, color: Rgba);
    fn GX_SetChanMatColor(channel: i32, color: Rgba);
    fn GX_InitLightPos(light: *mut c_void, x: f32, y: f32, z: f32);
    fn GX_InitLightDir(light: *mut c_void, x: f32, y: f32, z: f32);
    fn GX_InitLightColor(light: *mut c_void, color: Rgba);
    fn GX_InitLightAttn(light: *mut c_void, a0: f32, a1: f32, a2: f32, k0: f32, k1: f32, k2: f32);
    fn GX_LoadLightObj(light: *const c_void, slot: u8);
    fn GX_SetNumTexGens(count: u32);
    fn GX_SetTexCoordGen2(coordinate: u16, kind: u32, source: u32, matrix: u32, normalize: u32, after: u32);
    fn GX_SetTexCoordScaleManually(coordinate: u8, on: u8, width: u16, height: u16);
    fn GX_SetTexCoordBias(coordinate: u8, s: u8, t: u8);
    fn GX_InitTexObj(texture: *mut c_void, pixels: *mut c_void, width: u16, height: u16, format: u8, wrap_s: u8, wrap_t: u8, mipmap: u8);
    fn GX_InitTexObjLOD(texture: *mut c_void, smaller: u8, larger: u8, first: f32, last: f32, bias: f32, clamp: u8, edge: u8, anisotropy: u8);
    fn GX_LoadTexObj(texture: *const c_void, map: u8);
    fn GX_SetNumTevStages(count: u8);
    fn GX_SetTevOp(stage: u8, mode: u8);
    fn GX_SetTevOrder(stage: u8, coordinate: u8, map: u32, color: u8);
    fn GX_SetTevColorIn(stage: u8, a: u8, b: u8, c: u8, d: u8);
    fn GX_SetTevAlphaIn(stage: u8, a: u8, b: u8, c: u8, d: u8);
    fn GX_SetTevColorOp(stage: u8, op: u8, bias: u8, scale: u8, clamp: u8, to: u8);
    fn GX_SetTevAlphaOp(stage: u8, op: u8, bias: u8, scale: u8, clamp: u8, to: u8);
    fn GX_SetTevColor(register: u8, color: Rgba);
    fn GX_SetTevColorS10(register: u8, color: &[i16; 4]);
    fn GX_SetTevKColor(register: u8, color: Rgba);
    fn GX_SetTevKColorSel(stage: u8, from: u8);
    fn GX_SetTevKAlphaSel(stage: u8, from: u8);
    fn GX_SetTevSwapMode(stage: u8, color: u8, texture: u8);
    fn GX_SetTevSwapModeTable(table: u8, r: u8, g: u8, b: u8, a: u8);
    fn GX_SetNumIndStages(count: u8);
    fn GX_SetIndTexOrder(stage: u8, coordinate: u8, map: u8);
    fn GX_SetIndTexCoordScale(stage: u8, s: u8, t: u8);
    fn GX_SetIndTexMatrix(matrix: u8, values: *const [f32; 3], exponent: i8);
    fn GX_SetTevIndirect(stage: u8, from: u8, format: u8, bias: u8, matrix: u8, wrap_s: u8, wrap_t: u8, add_previous: u8, original_lod: u8, alpha: u8);
    fn GX_SetTevDirect(stage: u8);
    fn GX_SetAlphaCompare(test: u8, value: u8, join: u8, test2: u8, value2: u8);
    fn GX_SetZMode(on: u8, test: u8, write: u8);
    fn GX_SetZCompLoc(before_texture: u8);
    fn GX_SetBlendMode(mode: u8, source: u8, target: u8, logic: u8);
    fn GX_SetCullMode(mode: u8);
    fn GX_SetColorUpdate(on: u8);
    fn GX_SetPointSize(width: u8, texture: u8);
    fn GX_SetTexCopySrc(x: u16, y: u16, width: u16, height: u16);
    fn GX_SetTexCopyDst(width: u16, height: u16, format: u32, half: u8);
    fn GX_SetCopyClear(color: Rgba, depth: u32);
    fn GX_CopyTex(to: *mut c_void, clear: u8);
    fn GX_PixModeSync();
    fn GX_GetTexBufferSize(width: u16, height: u16, format: u32, mipmap: u8, last: u8) -> u32;
    fn GX_ClearPixMetric();
    fn GX_DrawDone();
    fn DCStoreRange(start: *mut c_void, bytes: u32);
    fn DCInvalidateRange(start: *mut c_void, bytes: u32);
}

/// The pipe that carries commands to the graphics chip. Every write to this address goes in, whatever its size.
#[cfg(target_os = "none")]
const PIPE: usize = 0xCC00_8000;

macro_rules! pipe {
    ($($name:ident $kind:ty)+) => {
        $(#[inline(always)]
        pub fn $name(value: $kind) {
            #[cfg(target_os = "none")]
            unsafe { (PIPE as *mut $kind).write_volatile(value) }
            #[cfg(not(target_os = "none"))]
            let _ = value;
        })+
    };
}
pipe! { pipe_u8 u8 pipe_u16 u16 pipe_u32 u32 pipe_f32 f32 }
