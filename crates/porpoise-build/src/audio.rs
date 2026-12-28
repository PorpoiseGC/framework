//! Sounds: one channel or two, from a WAV file or from what a game makes itself.
use crate::{
    Result, data,
    pack::{Packed, pack},
    pad,
};
use std::{fmt::Write, fs, path::Path};

/// A sound for `Assets::sound`.
pub struct Sound {
    /// How many samples, and how many of them are played in a second.
    pub length: usize,
    pub rate: u32,
    /// Where it goes on after its end, when it repeats.
    pub repeat_from: Option<usize>,
    /// One, or two for left and right.
    pub tracks: Vec<Packed>,
}

struct Wav<'a> {
    channels: usize,
    rate: u32,
    bits: u16,
    samples: &'a [u8],
    repeat_from: Option<usize>,
}

/// Writes a constant for a WAV file.
pub fn write_wav(code: &mut String, name: &str, file: &Path) -> Result<()> {
    let bytes = fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let sound = Wav::read(&bytes).and_then(|wav| wav.sound()).map_err(|e| format!("{} {e}", file.display()))?;
    write(code, name, &sound)
}

pub fn write(code: &mut String, name: &str, sound: &Sound) -> Result<()> {
    let mut tracks = String::new();
    for (side, track) in sound.tracks.iter().enumerate() {
        let mut bytes = track.bytes.clone();
        pad(&mut bytes);
        data(code, &format!("{name}_{side}"), &bytes)?;
        let Packed { guesses, before, .. } = track;
        write!(
            tracks,
            "::porpoise::sound::Track {{ packed: &{name}_{side}.0, guesses: {guesses:?}, before: {before:?} }}, "
        )?;
    }
    let Sound { length, rate, repeat_from, .. } = sound;
    let called = name.to_lowercase();
    writeln!(
        code,
        "pub static {name}: ::porpoise::sound::Sound = ::porpoise::sound::Sound {{ tracks: &[{tracks}], \
         length: {length}, rate: {rate}, repeat_from: {repeat_from:?}, name: {called:?} }};"
    )?;
    Ok(())
}

impl Wav<'_> {
    /// A WAV file is a row of pieces, each with a name of four letters and a size.
    fn read(bytes: &[u8]) -> Result<Wav<'_>> {
        if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
            return Err("is not a WAV file".into());
        }
        let (mut form, mut samples, mut repeat_from) = (None, None, None);
        let mut at = 12;
        while at + 8 <= bytes.len() {
            let size = u32::from_le_bytes(bytes[at + 4..at + 8].try_into()?) as usize;
            let body = &bytes[at + 8..(at + 8 + size).min(bytes.len())];
            match &bytes[at..at + 4] {
                b"fmt " if body.len() >= 16 => form = Some(body),
                b"data" => samples = Some(body),
                // Sound editors keep loops here. The first one begins 44 bytes in.
                b"smpl" if body.len() >= 48 => {
                    repeat_from = Some(u32::from_le_bytes(body[44..48].try_into()?) as usize)
                }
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
            repeat_from,
        })
    }

    fn sound(&self) -> Result<Sound> {
        let (all, channels) = (self.values()?, self.channels);
        let channel = |side: usize| all.iter().skip(side).step_by(channels).map(|&value| value as i16).collect();
        let length = all.len() / channels;
        let repeat_from = self.repeat_from.filter(|from| *from < length);
        let pack = |samples: Vec<i16>| pack(&samples[..length], repeat_from.unwrap_or(0));
        Ok(Sound {
            length,
            rate: self.rate,
            repeat_from,
            tracks: (0..channels.min(2)).map(channel).map(pack).collect(),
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
