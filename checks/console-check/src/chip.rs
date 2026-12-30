//! A drawing that uses the graphics chip directly: a lit ring with a texture from a display list, and a small copy of the screen beside it. The numbers below come from the program's own C code and from work in the background.
use core::ffi::c_void;
use porpoise::{
    gx::{self, *},
    math::{cos, sin},
    performance::zone,
    prelude::*,
    task::{Task, spawn},
};

const SIDE: usize = 24; // the ring has as many pieces around as around its tube
const ROW: usize = SIDE + 1;
const POINTS: usize = ROW * ROW;
const FORMAT: u8 = 2;
const TILE: usize = 32; // bytes of a tile of 8 × 4 pixels
const TILES_ACROSS: usize = 4;
const TURN: f32 = core::f32::consts::TAU / SIDE as f32;
const IDENTITY: Rows = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];

unsafe extern "C" {
    fn check_squares(count: i32, tell: extern "C" fn(i32, *mut c_void), with: *mut c_void);
}

extern "C" fn add(square: i32, sum: *mut c_void) {
    unsafe { *(sum as *mut i32) += square }
}

pub struct Chip {
    points: Buffer<[f32; 3]>,
    normals: Buffer<[i8; 3]>,
    ring: DisplayList,
    checks: Texture,
    copy: Texture,
    from_c: i32,
    work: Task<u32>,
    from_work: u32,
}

impl Chip {
    pub fn new() -> Chip {
        let (mut points, mut normals) = (Buffer::new(POINTS), Buffer::new(POINTS));
        for i in 0..POINTS {
            let (around, tube) = ((i % ROW) as f32 * TURN, (i / ROW) as f32 * TURN);
            let (out, up) = (cos(tube), sin(tube));
            let radius = 1.0 + 0.4 * out;
            points[i] = [radius * cos(around), 0.4 * up, radius * sin(around)];
            normals[i] = [out * cos(around), up, out * sin(around)].map(|part| (part * 63.0) as i8);
        }
        points.flush();
        normals.flush();
        let mut from_c = 0;
        unsafe { check_squares(5, add, &raw mut from_c as *mut c_void) };
        Chip {
            points,
            normals,
            ring: gx::draw(|gx| gx.record(20_000, ring)),
            checks: checks(),
            copy: Texture::new(160, 120, TextureFormat::Rgb565, Wrap::Clamp, 1),
            from_c,
            work: spawn(|| (1..=100_000).fold(0, |sum: u32, n| sum.wrapping_mul(31) ^ n)),
            from_work: 0,
        }
    }

    pub fn update(&mut self) {
        if let Some(result) = self.work.take() {
            self.from_work = result;
        }
    }

    pub fn draw(&self) {
        rectangle(0, 0, 100, 480, BLUE);
        zone("ring", || {
            gx::draw(|gx| {
                self.draw_ring(gx);
                gx.copy_screen(&self.copy, [160, 120, 320, 240], true, false);
                self.draw_copy(gx);
            })
        });
        text!(120, 440, "{} from C, {:08X} from the background", self.from_c, self.from_work);
    }

    fn draw_ring(&self, gx: &mut Gx) {
        gx.viewport(0.0, 0.0, 640.0, 480.0, 0.5, 1.0); // the fog must be right in half of the depth range too
        gx.perspective(50.0, 4.0 / 3.0, 0.5, 50.0);
        let (s, c) = (sin(0.7), cos(0.7));
        let place = [[1.0, 0.0, 0.0, 0.0], [0.0, c, -s, 0.0], [0.0, s, c, -4.0]];
        gx.position_matrix(0, &place);
        gx.normal_matrix(0, &place);
        gx.current_matrix(0);
        gx.vertex_inputs(&[
            (Attribute::Position, Input::Index16),
            (Attribute::Normal, Input::Index16),
            (Attribute::Tex0, Input::Index16),
        ]);
        gx.vertex_format(FORMAT, Attribute::Position, 3, Size::F32, 0);
        gx.vertex_format(FORMAT, Attribute::Normal, 3, Size::I8, 6);
        gx.vertex_format(FORMAT, Attribute::Tex0, 2, Size::F32, 0);
        gx.vertex_array(Attribute::Position, &self.points);
        gx.vertex_array(Attribute::Normal, &self.normals);
        gx.vertex_array(Attribute::Tex0, &self.points);
        gx.channels(1);
        gx.channel(Channel::Both0, Some(1), From::Register, From::Register, Diffuse::Clamp, Attenuation::None);
        gx.ambient(Channel::Both0, rgb(60, 60, 90));
        gx.material(Channel::Both0, rgb(255, 220, 160));
        gx.light(0, &Light { position: vec3(3, 5, 2), ..Default::default() });
        gx.tex_coords(1);
        gx.tex_coord(0, Source::Tex0, Slot::IDENTITY);
        gx.texture(0, &self.checks);
        gx.stages(1);
        gx.tev_order(0, Some(0), Some(0), Raster::Color0);
        gx.tev_mode(0, Mode::Modulate);
        gx.depth(true, Test::LessEqual, true);
        gx.no_blend();
        gx.cull(Cull::None);
        gx.fog(Fog::Linear, 3.5, 6.0, 0.5, 50.0, BLACK);
        gx.call(&self.ring);
        gx.count(0, (SIDE * SIDE * 2) as u32);
    }

    fn draw_copy(&self, gx: &mut Gx) {
        gx.viewport(0.0, 0.0, 640.0, 480.0, 0.0, 1.0);
        gx.no_fog();
        gx.orthographic(0.0, 480.0, 0.0, 640.0, 0.0, 1.0);
        gx.position_matrix(0, &IDENTITY);
        gx.vertex_inputs(&[(Attribute::Position, Input::Direct), (Attribute::Tex0, Input::Direct)]);
        gx.channels(0);
        gx.texture(0, &self.copy);
        gx.tev_order(0, Some(0), Some(0), Raster::None);
        gx.tev_mode(0, Mode::Replace);
        gx.depth(false, Test::Always, false);
        let v = gx.begin(Primitive::Quads, FORMAT, 4);
        for (x, y) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            v.xyz(460.0 + 160.0 * x, 300.0 + 120.0 * y, 0.0);
            v.uv(x, y);
        }
    }
}

/// Sends the strips of the ring. Each vertex names its position, its normal and its texture coordinate.
fn ring(gx: &mut Gx) {
    for row in 0..SIDE {
        let v = gx.begin_inline(Primitive::TriangleStrip, FORMAT, ROW * 2);
        for i in 0..ROW {
            for point in [row * ROW + i, (row + 1) * ROW + i] {
                (0..3).for_each(|_| v.index16(point as u16));
            }
        }
    }
}

/// Returns a texture with light and dark squares.
fn checks() -> Texture {
    let mut texture = Texture::new(32, 32, TextureFormat::I8, Wrap::Repeat, 1);
    for (tile, pixels) in texture.pixels_mut().chunks_mut(TILE).enumerate() {
        let is_light = (tile % TILES_ACROSS / 2 + tile / TILES_ACROSS / 4).is_multiple_of(2);
        pixels.fill(if is_light { 255 } else { 90 });
    }
    texture.flush();
    texture
}
