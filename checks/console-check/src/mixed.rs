//! Triangles of `porpoise::gx` before and after a frame that `antialias` shows again. Both change what the chip expects of a vertex. If one does not notice the other, the chip reads the vertices wrongly.
use crate::BALL;
use porpoise::{
    antialias::antialias,
    gx::{self, *},
    prelude::*,
};

const FORMAT: u8 = 2;
const STILL: Rows = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];

pub fn draw_mixed() {
    rectangle(0, 400, 640, 80, BLUE);
    gx::draw(|gx| {
        triangle(gx, 60.0, GREEN);
        antialias(Camera::new(vec3(0, 0, 5), vec3(0, 0, 0)), &[], &[], || porpoise::prelude::draw(BALL, vec3(0, 0, 0)));
        triangle(gx, 480.0, ORANGE);
    });
}

fn triangle(gx: &mut Gx, x: f32, color: Color) {
    gx.viewport(0.0, 0.0, 640.0, 480.0, 0.0, 1.0);
    gx.orthographic(0.0, 480.0, 0.0, 640.0, 0.0, 1.0);
    gx.position_matrix(0, &STILL);
    gx.current_matrix(0);
    gx.vertex_inputs(&[(Attribute::Position, Input::Direct), (Attribute::Color0, Input::Direct)]);
    gx.vertex_format(FORMAT, Attribute::Position, 3, Size::F32, 0);
    gx.vertex_color_format(FORMAT, Attribute::Color0, true, ColorSize::Rgba8);
    gx.num_chans(1);
    gx.channel(Channel::Both0, None, From::Register, From::Vertex, Diffuse::None, Attenuation::None);
    gx.num_tex_gens(0);
    gx.num_tev_stages(1);
    gx.tev_order(0, None, None, Raster::Color0);
    gx.tev_mode(0, Mode::PassColor);
    gx.depth(false, Test::Always, false);
    gx.no_blend();
    gx.cull(Cull::None);
    let v = gx.begin(Primitive::Triangles, FORMAT, 3);
    for (right, down) in [(50.0, 0.0), (100.0, 90.0), (0.0, 90.0)] {
        v.xyz(x + right, 190.0 + down, 0.0);
        v.color(color);
    }
}
