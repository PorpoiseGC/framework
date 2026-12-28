//! Sounds: one channel, 16 bits, as the sound chip plays them.
use crate::{Result, data};
use std::{fmt::Write, fs, path::Path};

pub fn wav(code: &mut String, name: &str, file: &Path) -> Result<()> {
    let bytes = fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let wrong = |e: &str| Err(format!("{}: {e}", file.display()));
    if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return wrong("is not a WAV file");
    }
    let (mut at, mut form, mut sound) = (12, None, None);
    while at + 8 <= bytes.len() {
        let size = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().unwrap()) as usize;
        let body = &bytes[at + 8..(at + 8 + size).min(bytes.len())];
        match &bytes[at..at + 4] {
            b"fmt " => form = Some(body),
            b"data" => sound = Some(body),
            _ => {}
        }
        at += 8 + size + size % 2;
    }
    let (Some(form), Some(sound)) = (form, sound) else { return wrong("has no sound in it") };
    let word = |i: usize| u16::from_le_bytes([form[i], form[i + 1]]) as usize;
    let (channels, rate, bits) = (word(2), u32::from_le_bytes(form[4..8].try_into().unwrap()), word(14));
    let values: Vec<i32> = match bits {
        16 => sound.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as i32).collect(),
        8 => sound.iter().map(|&b| (b as i32 - 128) << 8).collect(),
        24 => sound.chunks_exact(3).map(|b| i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 16).collect(),
        _ => return wrong("has a kind of samples that is not supported. Use 16 bits"),
    };
    let mut out: Vec<u8> = values
        .chunks_exact(channels)
        .flat_map(|c| ((c.iter().sum::<i32>() / channels as i32) as i16).to_be_bytes())
        .collect();
    while out.len() % 32 != 0 {
        out.push(0);
    }
    data(code, &format!("{name}_SAMPLES"), &out);
    writeln!(code, "pub static {name}: ::kit::sound::Sound = ::kit::sound::Sound {{ samples: &{name}_SAMPLES.0, rate: {rate}, name: {:?} }};", name.to_lowercase()).unwrap();
    Ok(())
}
