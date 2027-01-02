//! Tests of what `gx` refuses. On the Mac its functions do nothing else.
use super::*;
use crate::testing::*;

fn texture(width: u16, height: u16) -> Texture {
    Texture::new(width, height, TextureFormat::I8, Wrap::Repeat, 1)
}

/// Draws with two stages that read textures of these widths, with these coordinates.
fn two_stages(widths: [u16; 2], coordinates: [u8; 2]) {
    let textures = widths.map(|width| texture(width, 32));
    draw(|gx| {
        gx.num_tev_stages(2);
        for i in 0..2 {
            gx.tev_order(i as u8, Some(coordinates[i]), Some(i as u8), Raster::None);
            gx.texture(i as u8, &textures[i]);
        }
        gx.begin(Primitive::Triangles, 2, 3);
    });
}

it!("lets stages share a coordinate for textures of one size", {
    two_stages([64, 64], [0, 0]);
    two_stages([64, 32], [0, 1]);
    expect(state().counts.triangles).to_be(2);
});

it!("lets stages share a coordinate whose size the game sets", {
    let (large, small) = (texture(64, 64), texture(32, 32));
    draw(|gx| {
        gx.num_tev_stages(2);
        gx.tex_coord_scale(0, Some((64, 64)));
        gx.tev_order(0, Some(0), Some(0), Raster::None);
        gx.tev_order(1, Some(0), Some(1), Raster::None);
        gx.texture(0, &large);
        gx.texture(1, &small);
        gx.begin(Primitive::Triangles, 2, 3);
    });
    expect(state().counts.triangles).to_be(1);
});

it!("forgets the stages that a later drawing does not use", {
    let (large, small) = (texture(64, 64), texture(32, 32));
    draw(|gx| {
        gx.tev_order(1, Some(0), Some(1), Raster::None);
        gx.texture(1, &large);
        gx.num_tev_stages(1);
        gx.tev_order(0, Some(0), Some(0), Raster::None);
        gx.texture(0, &small);
        gx.begin(Primitive::Triangles, 2, 3);
    });
    expect(state().counts.triangles).to_be(1);
});

#[test]
#[cfg(debug_assertions)] // a release does not look for it
#[should_panic(expected = "stages 0 and 1 share texture coordinate 0, but their textures have 64x32 and 32x32 pixels")]
fn refuses_one_coordinate_for_two_sizes() {
    two_stages([64, 32], [0, 0]);
}

#[test]
#[should_panic(expected = "at most 65535 vertices, and not 65536")]
fn refuses_too_many_vertices() {
    draw(|gx| {
        gx.begin(Primitive::Points, 2, 65_536);
    });
}

#[test]
#[should_panic(expected = "at most 65535 vertices, and not 70000")]
fn refuses_too_many_vertices_inline() {
    draw(|gx| {
        gx.begin_inline(Primitive::Points, 2, 70_000);
    });
}

it!("takes the last vertex format", {
    draw(|gx| {
        gx.begin(Primitive::Triangles, 7, 3);
        gx.begin_inline(Primitive::Triangles, 7, 3);
    });
    expect(state().counts.triangles).to_be(1);
});

#[test]
#[should_panic(expected = "there are 8 vertex formats, 0 to 7, and not 8")]
fn refuses_a_format_that_does_not_exist() {
    draw(|gx| {
        gx.begin(Primitive::Triangles, 8, 3);
    });
}

#[test]
#[should_panic(expected = "there are 8 vertex formats, 0 to 7, and not 8")]
fn refuses_a_format_that_does_not_exist_inline() {
    draw(|gx| {
        gx.begin_inline(Primitive::Triangles, 8, 3);
    });
}

#[test]
#[should_panic(expected = "the copy has 320x240 pixels, and its texture 160x120")]
fn refuses_a_copy_larger_than_its_texture() {
    draw(|gx| gx.copy_screen(&texture(160, 120), [0, 0, 320, 240], false, false));
}

#[test]
#[should_panic(expected = "there are 8 texture maps, 0 to 7, and not 8")]
fn refuses_a_map_that_does_not_exist() {
    draw(|gx| gx.texture(8, &texture(8, 8)));
}

#[test]
#[should_panic(expected = "K1 has no alpha. Use K1Alpha")]
fn refuses_a_constant_without_alpha() {
    draw(|gx| gx.tev_k_alpha_sel(0, Konst::K1));
}

it!("sends the inputs of the vertices again after a display list with others", {
    let (place, color) = ((Attribute::Position, Input::Direct), (Attribute::Color0, Input::Direct));
    draw(|gx| {
        let plain = gx.record(64, |_| ());
        let other = gx.record(64, |gx| gx.vertex_inputs(&[place, color]));
        gx.vertex_inputs(&[place]);
        gx.call(&plain);
        expect(gx.needs_inputs(&[place])).to_be(false);
        gx.call(&other);
        expect(gx.needs_inputs(&[place])).to_be(true);
    });
});

const PLACE: (Attribute, Input) = (Attribute::Position, Input::Direct);

it!("sends the inputs of the vertices again after a draw inside this one", {
    draw(|gx| {
        gx.vertex_inputs(&[PLACE]);
        draw(|gx| gx.vertex_inputs(&[PLACE, (Attribute::Color0, Input::Direct)]));
        expect(gx.needs_inputs(&[PLACE])).to_be(true);
    });
});

it!("sends the inputs of the vertices again after Porpoise has drawn", {
    draw(|gx| {
        gx.vertex_inputs(&[PLACE]);
        expect(gx.needs_inputs(&[PLACE])).to_be(false);
        crate::shapes::rectangle(0, 0, 10, 10, crate::color::WHITE);
        flush();
        expect(gx.needs_inputs(&[PLACE])).to_be(true);
    });
});
