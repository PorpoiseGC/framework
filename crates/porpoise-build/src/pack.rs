//! Packs sound to about a quarter of its size. Each sample is predicted from the two before it, and 4 bits store the error of the prediction.
//!
//! 14 samples take 8 bytes. The first byte says which of eight predictors to use, and how large the errors are.

const SAMPLES: usize = 14; // in a block
const BYTES: usize = 8;
const WAYS: usize = 8;
const ONE: i32 = 2048; // the factors of a predictor are whole numbers, and this is 1.0
const SORTINGS: usize = 12;

/// One channel of a sound, compressed.
pub struct Packed {
    /// The compressed samples.
    pub bytes: Vec<u8>,
    /// The two factors of each of the eight predictors.
    pub guesses: [i16; WAYS * 2],
    /// The two samples before the start of the loop, the newest first.
    pub before: [i16; 2],
}

/// Compresses one channel of 16-bit samples. `loop_start` is the sample where the sound continues after its end. Give 0 if it does not repeat.
pub fn pack_samples(samples: &[i16], loop_start: usize) -> Packed {
    let mut samples = samples.to_vec();
    samples.resize(samples.len().next_multiple_of(SAMPLES), 0);
    let ways = find_ways(&samples);
    let mut packed = Packed {
        bytes: Vec::with_capacity(samples.len() / SAMPLES * BYTES),
        guesses: std::array::from_fn(|i| if i % 2 == 0 { ways[i / 2].0 } else { ways[i / 2].1 } as i16),
        before: [0; 2],
    };
    let mut before = [0, 0];
    for (number, pack) in samples.chunks_exact(SAMPLES).enumerate() {
        if number == loop_start / SAMPLES {
            packed.before = before.map(|sample| sample as i16);
        }
        let best = best_pack(pack, &ways, before);
        packed.bytes.extend(best.bytes);
        before = best.before;
    }
    packed
}

struct Try {
    bytes: [u8; BYTES],
    before: [i32; 2],
    wrong: i64,
}

fn best_pack(samples: &[i16], ways: &[(i32, i32); WAYS], before: [i32; 2]) -> Try {
    let tries = ways.iter().enumerate().flat_map(|(number, way)| {
        let size = size_of_corrections(samples, *way, before);
        (size.saturating_sub(1)..=(size + 1).min(12)).map(move |size| (number, *way, size))
    });
    let mut best: Option<Try> = None;
    for (number, way, size) in tries {
        let most = best.as_ref().map_or(i64::MAX, |best| best.wrong);
        if let Some(better) = try_pack(samples, (number << 4) as u8 | size as u8, way, size, before, most) {
            best = Some(better);
        }
    }
    best.expect("the first try always succeeds")
}

/// Returns the smallest power of two whose steps reach the largest error.
fn size_of_corrections(samples: &[i16], way: (i32, i32), mut before: [i32; 2]) -> u32 {
    let mut worst = 0;
    for sample in samples.iter().map(|sample| *sample as i32) {
        worst = worst.max((sample - (guess(way, before) >> 11)).abs());
        before = [sample, before[0]];
    }
    (0..12).find(|size| worst as f32 <= 7.5 * (1 << size) as f32).unwrap_or(12)
}

fn guess(way: (i32, i32), before: [i32; 2]) -> i32 {
    way.0 * before[0] + way.1 * before[1]
}

/// Packs a block with one predictor. Stops as soon as the error is larger than `most`.
fn try_pack(samples: &[i16], head: u8, way: (i32, i32), size: u32, mut before: [i32; 2], most: i64) -> Option<Try> {
    let mut bytes = [head, 0, 0, 0, 0, 0, 0, 0];
    let mut wrong = 0;
    for (i, sample) in samples.iter().map(|sample| *sample as i32).enumerate() {
        let guess = guess(way, before);
        let step = ((sample * ONE - guess) as f32 / (ONE << size) as f32).round().clamp(-8.0, 7.0) as i32;
        let heard = (((step << size) * ONE + ONE / 2 + guess) >> 11).clamp(i16::MIN as i32, i16::MAX as i32);
        wrong += ((sample - heard) as i64).pow(2);
        if wrong >= most {
            return None;
        }
        bytes[1 + i / 2] |= ((step & 15) as u8) << if i % 2 == 0 { 4 } else { 0 };
        before = [heard, before[0]];
    }
    Some(Try { bytes, before, wrong })
}

/// How the samples of a block relate to those before them: all that is needed to compare predictors.
type Sums = [f64; 6];

/// Finds eight predictors for this sound. Sorts the blocks by the predictor that suits each best, finds the best predictor for each group, and repeats that.
fn find_ways(samples: &[i16]) -> [(i32, i32); WAYS] {
    let packs: Vec<Sums> =
        (0..samples.len() / SAMPLES).map(|pack| sums(samples, pack)).filter(|s| s[0] > 14.0).collect();
    let mut ways =
        [(0.0, 0.0), (0.9, 0.0), (1.6, -0.7), (1.9, -0.92), (1.2, -0.3), (1.8, -0.85), (0.5, 0.3), (1.96, -0.97)];
    for _ in 0..SORTINGS {
        let mut heaps = [[0.0; 6]; WAYS];
        for pack in &packs {
            let wrong = |way: &usize| wrongness(pack, ways[*way]);
            let best = (0..WAYS).min_by(|a, b| wrong(a).total_cmp(&wrong(b))).unwrap_or(0);
            // Normalize by loudness, so that loud blocks do not dominate the fit.
            heaps[best].iter_mut().zip(pack).for_each(|(heap, sum)| *heap += sum * 1e6 / (pack[0] + 100.0));
        }
        for (way, heap) in ways.iter_mut().zip(&heaps).filter(|(_, heap)| heap[0] > 0.0) {
            *way = best_way(heap);
        }
    }
    ways.map(|(one, two)| ((one * ONE as f64).round() as i32, (two * ONE as f64).round() as i32))
}

fn sums(samples: &[i16], pack: usize) -> Sums {
    let sample = |at: usize, back: usize| at.checked_sub(back).map_or(0.0, |at| samples[at] as f64);
    let mut sums = [0.0; 6];
    for at in pack * SAMPLES..(pack + 1) * SAMPLES {
        let (now, one, two) = (sample(at, 0), sample(at, 1), sample(at, 2));
        let more = [now * now, now * one, now * two, one * one, one * two, two * two];
        sums.iter_mut().zip(more).for_each(|(sum, more)| *sum += more);
    }
    sums
}

fn wrongness(s: &Sums, (p, q): (f64, f64)) -> f64 {
    (s[0] - 2.0 * p * s[1] - 2.0 * q * s[2] + p * p * s[3] + 2.0 * p * q * s[4] + q * q * s[5]) / (s[0] + 100.0)
}

/// Returns the factors with the smallest errors. Limits them so that an error fades and does not grow.
fn best_way(s: &Sums) -> (f64, f64) {
    let little = s[3] * 1e-4 + 1.0;
    let (a, d) = (s[3] + little, s[5] + little);
    let whole = a * d - s[4] * s[4];
    let one = (s[1] * d - s[2] * s[4]) / whole;
    let two = (s[2] * a - s[1] * s[4]) / whole;
    (one.clamp(-1.98, 1.98), two.clamp(-0.99, 0.99))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Unpacks as `unpack` in `crates/porpoise/engine/mixer.c` does.
    fn unpack(packed: &Packed) -> Vec<i32> {
        let (mut before, mut out) = ([0, 0], Vec::new());
        for pack in packed.bytes.chunks_exact(BYTES) {
            let way = (pack[0] >> 4) as usize * 2;
            let way = (packed.guesses[way] as i32, packed.guesses[way + 1] as i32);
            for i in 0..SAMPLES {
                let bits = if i % 2 == 0 { pack[1 + i / 2] as i8 >> 4 } else { (pack[1 + i / 2] << 4) as i8 >> 4 };
                let sample = ((bits as i32) << (pack[0] & 15)) * ONE + ONE / 2 + guess(way, before);
                before = [(sample >> 11).clamp(-32768, 32767), before[0]];
                out.push(before[0]);
            }
        }
        out
    }

    #[test]
    fn a_packed_sound_is_almost_the_same() {
        let wave = |i: usize| ((i as f32 * 0.05).sin() * 9000.0 + (i as f32 * 0.31).sin() * 3000.0) as i16;
        let samples: Vec<i16> = (0..5000).map(wave).collect();
        let packed = pack_samples(&samples, 2800);
        assert_eq!(packed.bytes.len(), 5000usize.div_ceil(SAMPLES) * BYTES);

        let heard = unpack(&packed);
        let wrong: f64 = samples.iter().zip(&heard).map(|(a, b)| (*a as f64 - *b as f64).powi(2)).sum();
        let all: f64 = samples.iter().map(|a| (*a as f64).powi(2)).sum();
        assert!(all / wrong > 10_000.0, "the noise is only {:.0} times quieter", (all / wrong).sqrt());
        assert_eq!(packed.before.map(|sample| sample as i32), [heard[2799], heard[2798]]);
    }

    #[test]
    fn silence_stays_silent() {
        assert!(unpack(&pack_samples(&[0; 100], 0)).iter().all(|sample| *sample == 0));
    }
}
