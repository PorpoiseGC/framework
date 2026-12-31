//! Turns sounds into data for the console, from a WAV file or from the `build.rs` of a game.
use crate::{
    Result, data,
    pack::{Packed, pack_samples},
    pad,
};
use std::{fmt::Write, fs, path::Path};

/// A sound for [`Assets::sound`](crate::Assets::sound).
pub struct Sound {
    /// The number of samples in each channel.
    pub length: usize,
    /// The number of samples in a second, such as 32,000.
    pub rate: u32,
    /// The sample where it continues after its end. `None` if it does not repeat.
    pub loop_start: Option<usize>,
    /// One channel, or two for left and right.
    pub channels: Vec<Packed>,
}

pub(crate) struct Wav<'a> {
    channels: usize,
    rate: u32,
    bits: u16,
    samples: &'a [u8],
    loop_start: Option<usize>,
}

/// Writes a constant for a WAV file.
pub fn write_wav(code: &mut String, name: &str, file: &Path) -> Result<()> {
    let bytes = fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let sound = Wav::read(&bytes).and_then(|wav| wav.sound()).map_err(|e| format!("{} {e}", file.display()))?;
    write(code, name, &sound)
}

pub fn write(code: &mut String, name: &str, sound: &Sound) -> Result<()> {
    let mut channels = String::new();
    for (side, channel) in sound.channels.iter().enumerate() {
        let mut bytes = channel.bytes.clone();
        pad(&mut bytes);
        data(code, &format!("{name}_{side}"), &bytes)?;
        let Packed { guesses, before, .. } = channel;
        write!(
            channels,
            "::porpoise::sound::Channel {{ packed: &{name}_{side}.0, guesses: {guesses:?}, before: {before:?} }}, "
        )?;
    }
    let Sound { length, rate, loop_start, .. } = sound;
    let called = name.to_lowercase();
    writeln!(
        code,
        "pub static {name}: ::porpoise::sound::Sound = ::porpoise::sound::Sound {{ channels: &[{channels}], \
         length: {length}, rate: {rate}, loop_start: {loop_start:?}, name: {called:?}, place: 0 }};"
    )?;
    Ok(())
}

impl Wav<'_> {
    /// Reads a WAV file, which is a row of blocks. Each has a name of four characters and a size.
    fn read(bytes: &[u8]) -> Result<Wav<'_>> {
        if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
            return Err("is not a WAV file".into());
        }
        let (mut form, mut samples, mut loop_start) = (None, None, None);
        let mut at = 12;
        while at + 8 <= bytes.len() {
            let size = u32::from_le_bytes(bytes[at + 4..at + 8].try_into()?) as usize;
            let body = &bytes[at + 8..(at + 8 + size).min(bytes.len())];
            match &bytes[at..at + 4] {
                b"fmt " if body.len() >= 16 => form = Some(body),
                b"data" => samples = Some(body),
                // Sound editors keep loops here. The first one begins 44 bytes in.
                b"smpl" if body.len() >= 48 => loop_start = Some(u32::from_le_bytes(body[44..48].try_into()?) as usize),
                _ => {}
            }
            at += 8 + size.next_multiple_of(2);
        }
        let (Some(form), Some(samples)) = (form, samples) else { return Err("has no samples".into()) };
        Ok(Wav {
            channels: u16::from_le_bytes([form[2], form[3]]).max(1) as usize,
            rate: u32::from_le_bytes(form[4..8].try_into()?),
            bits: u16::from_le_bytes([form[14], form[15]]),
            samples,
            loop_start,
        })
    }

    fn sound(&self) -> Result<Sound> {
        let (all, channels) = (self.values()?, self.channels);
        let channel = |side: usize| all.iter().skip(side).step_by(channels).map(|&value| value as i16).collect();
        let length = all.len() / channels;
        let loop_start = self.loop_start.filter(|from| *from < length);
        let pack = |samples: Vec<i16>| pack_samples(&samples[..length], loop_start.unwrap_or(0));
        Ok(Sound {
            length,
            rate: self.rate,
            loop_start,
            channels: (0..channels.min(2)).map(channel).map(pack).collect(),
        })
    }

    /// Returns the sound without packing it: the channels, the samples in a second and the start of its loop.
    pub(crate) fn plain(bytes: &[u8]) -> Result<(Vec<Vec<i16>>, u32, Option<usize>)> {
        let wav = Wav::read(bytes)?;
        let all = wav.values()?;
        let channel = |side: usize| all.iter().skip(side).step_by(wav.channels).map(|&value| value as i16).collect();
        Ok(((0..wav.channels.min(2)).map(channel).collect(), wav.rate, wav.loop_start))
    }

    /// Returns all samples as 16-bit values, with the channels in turn.
    fn values(&self) -> Result<Vec<i32>> {
        let samples = self.samples;
        Ok(match self.bits {
            8 => samples.iter().map(|&b| (b as i32 - 128) << 8).collect(),
            16 => samples.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as i32).collect(),
            24 => samples.chunks_exact(3).map(|b| i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 16).collect(),
            bits => return Err(format!("has {bits}-bit samples. Export it as 16-bit PCM").into()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns a WAV file with 8000 samples a second.
    fn wav(channels: u16, bits: u16, samples: &[u8]) -> Vec<u8> {
        let mut form = Vec::new();
        form.extend(1u16.to_le_bytes());
        form.extend(channels.to_le_bytes());
        form.extend(8000u32.to_le_bytes());
        form.extend([0; 6]); // bytes a second and bytes in a frame, which Porpoise does not read
        form.extend(bits.to_le_bytes());
        let piece = |name: &[u8], body: &[u8]| {
            let mut all = [name, &(body.len() as u32).to_le_bytes(), body].concat();
            all.resize(all.len().next_multiple_of(2), 0);
            all
        };
        let pieces = [piece(b"fmt ", &form), piece(b"LIST", b"odd"), piece(b"data", samples)].concat();
        [&b"RIFF"[..], &(pieces.len() as u32 + 4).to_le_bytes(), b"WAVE", &pieces].concat()
    }
    fn values(file: &[u8]) -> Vec<i32> {
        Wav::read(file).unwrap().values().unwrap()
    }
    fn problem(file: &[u8]) -> String {
        let sound = Wav::read(file).and_then(|wav| wav.sound());
        sound.err().expect("this file is wrong").to_string()
    }

    #[test]
    fn reads_the_same_sound_from_8_16_and_24_bits() {
        let sound = [0i32, 0x4000, -0x4000, 0x7F00, -0x8000];
        let in_8 = sound.map(|v| ((v >> 8) + 128) as u8);
        let in_16: Vec<u8> = sound.iter().flat_map(|v| (*v as i16).to_le_bytes()).collect();
        let in_24: Vec<u8> = sound.iter().flat_map(|v| (v << 8).to_le_bytes()[..3].to_vec()).collect();
        assert_eq!(values(&wav(1, 8, &in_8)), sound);
        assert_eq!(values(&wav(1, 16, &in_16)), sound);
        assert_eq!(values(&wav(1, 24, &in_24)), sound);
    }

    #[test]
    fn keeps_left_and_right_apart() {
        let both: Vec<u8> = (0..100).flat_map(|_| [100i16, -5000]).flat_map(i16::to_le_bytes).collect();
        let sound = Wav::read(&wav(2, 16, &both)).unwrap().sound().unwrap();
        assert_eq!((sound.length, sound.rate, sound.loop_start), (100, 8000, None));
        assert_eq!(sound.channels.len(), 2);
        assert_eq!(sound.channels[0].bytes, pack_samples(&[100; 100], 0).bytes);
        assert_eq!(sound.channels[1].bytes, pack_samples(&[-5000; 100], 0).bytes);
    }

    #[test]
    fn says_what_is_wrong_with_a_file() {
        assert_eq!(problem(b"ID3 this is an MP3"), "is not a WAV file");
        assert_eq!(problem(b"RIFF\x04\0\0\0WAVE"), "has no samples");
        assert_eq!(problem(&wav(1, 32, &[0; 8])), "has 32-bit samples. Export it as 16-bit PCM");
    }
}
