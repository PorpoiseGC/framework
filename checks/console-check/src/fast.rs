//! Compares the fast functions for drawing with the exact ones. A test on the Mac cannot run them, because they use the console's own instructions.
use porpoise::{prelude::*, sys};

const LINE: usize = 32; // bytes in a line of the cache
const PLACES: usize = 50; // not a whole number of lines
const NORMALS: usize = 50;
const GUARD: u8 = 0x5A;

/// Logs how many results are wrong, for each function.
pub fn compare() {
    log!("fast: {} points, {} matrices, {} directions, {} poses wrong", points(), matrices(), directions(), poses());
}

fn numbers<const N: usize>(size: f32) -> [f32; N] {
    core::array::from_fn(|_| random(-size, size))
}

fn matrix() -> Matrix {
    let [x, y, z] = numbers(180.0);
    Matrix::rotated(x, y, z, vec3(5, -20, 90)).scaled(vec3(2, 1, 3))
}

fn is_close(a: Vec3, b: Vec3, most: f32) -> bool {
    let gap = a - b;
    gap.x.abs() < most && gap.y.abs() < most && gap.z.abs() < most // `max` would hide a result that is not a number
}

fn points() -> usize {
    let mut wrong = 0;
    for count in 0..20 {
        let matrix = matrix();
        let from: Vec<Vec3> = (0..count + 1).map(|_| numbers(50.0)).map(|[x, y, z]| vec3(x, y, z)).collect();
        let mut moved = from.clone();
        matrix.transform_points(&mut moved[..count]);
        wrong += (0..count).filter(|&i| !is_close(moved[i], matrix.transform_point(from[i]), 0.001)).count();
        wrong += (moved[count] != from[count]) as usize; // the one behind the last must stay
    }
    wrong
}

fn matrices() -> usize {
    let is_wrong = |_: &i32| {
        let (a, b) = (matrix(), matrix());
        let (fast, exact) = (sys::product(&a.0, &b.0), a.after(&b).0);
        !fast.iter().flatten().zip(exact.iter().flatten()).all(|(a, b)| (a - b).abs() <= 0.001)
    };
    (0..50).filter(is_wrong).count()
}

fn directions() -> usize {
    let is_wrong = |i: &i32| {
        let size = [0.001, 1.0, 1000.0][*i as usize % 3];
        let [x, y, z] = numbers(size);
        let way = vec3(x, y, z);
        !is_close(way.fast_direction(), way.direction(), 0.0001)
    };
    let nothing = vec3(0, 0, 0);
    (0..60).filter(is_wrong).count() + (nothing.fast_direction() != nothing) as usize
}

#[repr(C, align(32))]
struct Target {
    places: [i16; PLACES.next_multiple_of(LINE / 2)],
    guard: [u8; LINE],
    normals: [i8; NORMALS.next_multiple_of(LINE)],
    last_guard: [u8; LINE],
}

fn poses() -> usize {
    let mut wrong = 0;
    for part in [0, 1, 77, 128, 255, 256] {
        let places: [[i16; PLACES]; 2] = core::array::from_fn(|_| numbers(32000.0).map(|n| n as i16));
        let normals: [[i8; NORMALS]; 2] = core::array::from_fn(|_| numbers(64.0).map(|n| n as i8));
        let mut to = Target { places: [1; _], guard: [GUARD; LINE], normals: [1; _], last_guard: [GUARD; LINE] };
        let blend = |a: i32, b: i32| a + (((b - a) * part) >> 8);
        sys::pose((&places[0], &normals[0]), (&places[1], &normals[1]), part, &mut to.places, &mut to.normals);
        wrong +=
            (0..PLACES).filter(|&i| to.places[i] as i32 != blend(places[0][i] as i32, places[1][i] as i32)).count();
        wrong +=
            (0..NORMALS).filter(|&i| to.normals[i] as i32 != blend(normals[0][i] as i32, normals[1][i] as i32)).count();
        wrong += to.guard.iter().chain(&to.last_guard).filter(|&&byte| byte != GUARD).count();
    }
    wrong
}
