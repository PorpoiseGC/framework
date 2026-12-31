//! Packs long sound into a file that `porpoise::sound::Track` reads while it plays.
use crate::{Result, audio::Wav, pack::pack_samples};
use std::{fs, path::Path};

const NAME: &[u8] = b"TRK1";
const SAMPLES: usize = 14; // in a block of 8 bytes
const BLOCK: usize = 8;
const HEAD: usize = 96;

/// Packs a WAV file into a track of about a quarter of its size.
///
/// `wav` is the file to read, and `track` the file to write. Its folder must exist. With `repeats`, the track starts again at its end.
///
/// The track has the sample rate of the WAV file. A track that repeats is cut to a multiple of 14 samples, so that it repeats without a gap.
///
/// # Errors
/// Returns an error if the WAV file cannot be read, or the track cannot be written.
pub fn write_track(wav: impl AsRef<Path>, track: impl AsRef<Path>, repeats: bool) -> Result<()> {
    let wav = wav.as_ref();
    let bytes = fs::read(wav).map_err(|e| format!("{}: {e}", wav.display()))?;
    let (channels, rate, _) = Wav::plain(&bytes).map_err(|e| format!("{} {e}", wav.display()))?;
    Ok(fs::write(track, pack_track(&channels, rate, repeats))?)
}

fn pack_track(channels: &[Vec<i16>], rate: u32, repeats: bool) -> Vec<u8> {
    let length = channels[0].len();
    let length = if repeats { length / SAMPLES * SAMPLES } else { length };
    let sides = [0, 1].map(|side| pack_samples(&channels[side.min(channels.len() - 1)][..length], 0));
    let mut track = NAME.to_vec();
    for number in [sides[0].bytes.len() as u32 * 2, repeats as u32, rate] {
        track.extend(number.to_be_bytes());
    }
    track.extend(sides.iter().flat_map(|side| side.guesses).flat_map(i16::to_be_bytes));
    track.resize(HEAD, 0);
    for (left, right) in sides[0].bytes.chunks_exact(BLOCK).zip(sides[1].bytes.chunks_exact(BLOCK)) {
        track.extend(left);
        track.extend(right);
    }
    track
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_sides_in_turn_and_cuts_a_track_that_repeats() {
        let (left, right) = (vec![1000; 100], vec![-1000; 100]);
        let track = pack_track(&[left.clone(), right], 32_000, true);
        assert_eq!(track.len(), HEAD + 7 * 2 * BLOCK);
        assert_eq!(track[..16], [b'T', b'R', b'K', b'1', 0, 0, 0, 112, 0, 0, 0, 1, 0, 0, 125, 0]);
        assert_eq!(track[HEAD..HEAD + BLOCK], pack_samples(&left[..98], 0).bytes[..BLOCK]);
        assert_eq!(pack_track(&[left], 32_000, false).len(), HEAD + 8 * 2 * BLOCK);
    }
}
