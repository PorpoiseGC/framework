//! Fog that is right in every part of the depth range.
use super::{Color, Fog};

/// Works out the five registers of the fog.
///
/// The chip computes `a / (b - z) - c` from the depth `z`, after the viewport has moved it to `from + part * z`. So a view in a part of the range needs `a` and `b` for that part.
pub(super) fn registers(kind: Fog, reach: [f32; 2], planes: [f32; 2], depth: [f32; 2], color: Color) -> [u32; 5] {
    const ONE: f32 = 8_388_638.0; // half of 24 bits, with the rounding of libogc2
    let ([start, end], [near, far], part) = (reach, planes, depth[1] - depth[0]);
    let mut a = far * near / ((far - near) * (end - start)) * part / 2.0;
    let mut b = far / (far - near) * part + depth[0];
    let mut exponent = 1; // the chip multiplies both with 2 to this power
    while b > 1.0 {
        (a, b, exponent) = (a / 2.0, b / 2.0, exponent + 1);
    }
    while b < 0.5 && exponent > 0 {
        (a, b, exponent) = (a * 2.0, b * 2.0, exponent - 1);
    }
    let c = start / (end - start);
    [
        0xEE00_0000 | a.to_bits() >> 12,
        0xEF00_0000 | (b * ONE) as u32 & 0xFF_FFFF,
        0xF000_0000 | exponent,
        0xF100_0000 | (kind as u32) << 21 | c.to_bits() >> 12,
        0xF200_0000 | color.0 >> 8,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    /// Does what the chip does: returns the fog at a distance from the camera.
    fn fog_at(distance: f32, depth: [f32; 2]) -> f32 {
        let [near, far] = [0.5, 50.0];
        let r = registers(Fog::Linear, [4.0, 20.0], [near, far], depth, Color(0));
        let part = |register: u32| f32::from_bits((register & 0xF_FFFF) << 12);
        let power = (1 << (r[2] & 31)) as f32;
        let b = (r[1] & 0xFF_FFFF) as f32 / 16_777_216.0 * power;
        let z = far / (far - near) * (1.0 - near / distance) * (depth[1] - depth[0]) + depth[0];
        part(r[0]) * power / (b - z) - part(r[3])
    }

    it!("grows the same in every part of the depth range", {
        for depth in [[0.0, 1.0], [0.0, 0.5], [0.5, 1.0], [0.0, 0.1], [0.9, 1.0]] {
            for (distance, fog) in [(4.0, 0.0), (12.0, 0.5), (20.0, 1.0)] {
                let found = fog_at(distance, depth);
                assert!((found - fog).abs() < 0.01, "{found} at {distance} in {depth:?}");
            }
        }
    });
}
