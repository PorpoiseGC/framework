//! Packs long music into a file that `porpoise::sound::Song` reads while it plays.
use crate::{Result, audio::Wav, pack::pack_samples};
use std::{fs, path::Path};

const NAME: &[u8] = b"MUS1";
const SAMPLES: usize = 14; // in a block of 8 bytes
const BLOCK: usize = 8;
const HEAD: usize = 96;

/// Packs a WAV file into a song file of about a quarter of its size. `repeats` says whether it starts again at its end.
///
/// The song has the sample rate of the WAV file. A song that repeats is cut to a multiple of 14 samples, so that it goes round without a gap.
///
/// # Errors
/// Returns an error if the WAV file cannot be read, or the song cannot be written.
pub fn write_song(wav: impl AsRef<Path>, song: impl AsRef<Path>, repeats: bool) -> Result<()> {
    let wav = wav.as_ref();
    let bytes = fs::read(wav).map_err(|e| format!("{}: {e}", wav.display()))?;
    let (channels, ..) = Wav::plain(&bytes).map_err(|e| format!("{} {e}", wav.display()))?;
    Ok(fs::write(song, pack_song(&channels, repeats))?)
}

fn pack_song(channels: &[Vec<i16>], repeats: bool) -> Vec<u8> {
    let length = channels[0].len();
    let length = if repeats { length / SAMPLES * SAMPLES } else { length };
    let sides = [0, 1].map(|side| pack_samples(&channels[side.min(channels.len() - 1)][..length], 0));
    let blocks = sides[0].bytes.len() / BLOCK;
    let mut song = NAME.to_vec();
    for number in [blocks * BLOCK * 2, repeats as usize, length] {
        song.extend((number as u32).to_be_bytes());
    }
    song.extend(sides.iter().flat_map(|side| side.guesses).flat_map(i16::to_be_bytes));
    song.resize(HEAD, 0);
    for (left, right) in sides[0].bytes.chunks_exact(BLOCK).zip(sides[1].bytes.chunks_exact(BLOCK)) {
        song.extend(left);
        song.extend(right);
    }
    song
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_sides_in_turn_and_cuts_a_song_that_repeats() {
        let (left, right) = (vec![1000; 100], vec![-1000; 100]);
        let song = pack_song(&[left.clone(), right], true);
        assert_eq!(song.len(), HEAD + 7 * 2 * BLOCK);
        assert_eq!(song[..16], [b'M', b'U', b'S', b'1', 0, 0, 0, 112, 0, 0, 0, 1, 0, 0, 0, 98]);
        assert_eq!(song[HEAD..HEAD + BLOCK], pack_samples(&left[..98], 0).bytes[..BLOCK]);
        assert_eq!(pack_song(&[left], false).len(), HEAD + 8 * 2 * BLOCK);
    }
}
