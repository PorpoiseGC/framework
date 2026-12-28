//! Sounds: one channel, 16 bits, as the sound chip plays them.
use crate::{Result, data, pad};
use std::{fmt::Write, fs, path::Path};

struct Wav<'a> {
    channels: usize,
    rate: u32,
    bits: u16,
    samples: &'a [u8],
}

/// Writes a constant for a WAV file.
pub fn write(code: &mut String, name: &str, file: &Path) -> Result<()> {
    let bytes = fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let wav = Wav::read(&bytes).map_err(|e| format!("{} {e}", file.display()))?;
    let samples = wav.values().map_err(|e| format!("{} {e}", file.display()))?;
    let channels = wav.channels as i32;
    let one_channel = samples.chunks_exact(wav.channels).map(|all| (all.iter().sum::<i32>() / channels) as i16);
    let mut out: Vec<u8> = one_channel.flat_map(i16::to_be_bytes).collect();
    pad(&mut out);
    data(code, &format!("{name}_SAMPLES"), &out)?;
    let (rate, called) = (wav.rate, name.to_lowercase());
    writeln!(
        code,
        "pub static {name}: ::kit::sound::Sound = ::kit::sound::Sound {{ \
         samples: &{name}_SAMPLES.0, rate: {rate}, name: {called:?} }};"
    )?;
    Ok(())
}

impl Wav<'_> {
    /// A WAV file is a row of pieces, each with a name of four letters and a size.
    fn read(bytes: &[u8]) -> Result<Wav<'_>> {
        if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
            return Err("is not a WAV file".into());
        }
        let (mut form, mut samples) = (None, None);
        let mut at = 12;
        while at + 8 <= bytes.len() {
            let size = u32::from_le_bytes(bytes[at + 4..at + 8].try_into()?) as usize;
            let body = &bytes[at + 8..(at + 8 + size).min(bytes.len())];
            match &bytes[at..at + 4] {
                b"fmt " if body.len() >= 16 => form = Some(body),
                b"data" => samples = Some(body),
                _ => {}
            }
            at += 8 + size.next_multiple_of(2);
        }
        let (Some(form), Some(samples)) = (form, samples) else { return Err("has no sound in it".into()) };
        Ok(Wav {
            channels: u16::from_le_bytes([form[2], form[3]]).max(1) as usize,
            rate: u32::from_le_bytes(form[4..8].try_into()?),
            bits: u16::from_le_bytes([form[14], form[15]]),
            samples,
        })
    }

    /// All samples as if they had 16 bits, with the channels in turn.
    fn values(&self) -> Result<Vec<i32>> {
        let samples = self.samples;
        Ok(match self.bits {
            8 => samples.iter().map(|&b| (b as i32 - 128) << 8).collect(),
            16 => samples.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as i32).collect(),
            24 => samples.chunks_exact(3).map(|b| i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 16).collect(),
            bits => return Err(format!("has samples of {bits} bits. Use 16").into()),
        })
    }
}
