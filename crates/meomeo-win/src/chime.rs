use std::f32::consts::TAU;

use windows::core::PCWSTR;
use windows::Win32::Media::Audio::{PlaySoundW, SND_MEMORY, SND_NODEFAULT, SND_SYNC};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChimeKind {
    FocusComplete,
    BreakComplete,
    SoftPurr,
}

const SAMPLE_RATE: u32 = 22_050;

fn append_tone(samples: &mut Vec<i16>, freq_hz: f32, dur_ms: u32, amp: f32) {
    let total = (SAMPLE_RATE * dur_ms / 1000) as usize;
    let fade_in = (SAMPLE_RATE * 12 / 1000).max(1) as usize;
    let fade_out = (SAMPLE_RATE * 28 / 1000).max(1) as usize;
    for i in 0..total {
        let t = i as f32 / SAMPLE_RATE as f32;
        let env_in = if i < fade_in {
            i as f32 / fade_in as f32
        } else {
            1.0
        };
        let env_out = if i + fade_out >= total {
            (total - i) as f32 / fade_out as f32
        } else {
            1.0
        };
        let env = env_in.min(env_out);
        let wave = (TAU * freq_hz * t).sin() + 0.18 * (TAU * freq_hz * 2.0 * t).sin();
        let val = (wave * amp * env * i16::MAX as f32).clamp(i16::MIN as f32, i16::MAX as f32);
        samples.push(val.round() as i16);
    }
}

fn append_silence(samples: &mut Vec<i16>, dur_ms: u32) {
    let count = (SAMPLE_RATE * dur_ms / 1000) as usize;
    samples.resize(samples.len() + count, 0);
}

fn push_bytes_le(dst: &mut Vec<u16>, bytes: &[u8]) {
    for &pair in bytes.as_chunks::<2>().0 {
        dst.push(u16::from_le_bytes(pair));
    }
}

pub fn build_wav_u16(kind: ChimeKind) -> Vec<u16> {
    let mut samples = Vec::with_capacity((SAMPLE_RATE / 2) as usize);
    match kind {
        ChimeKind::FocusComplete => {
            // Gentle C5 -> G5 ascending chime (~420 ms)
            append_tone(&mut samples, 523.25, 190, 0.24);
            append_silence(&mut samples, 25);
            append_tone(&mut samples, 783.99, 205, 0.24);
        }
        ChimeKind::BreakComplete => {
            // Gentle E5 -> A5 return chime (~380 ms)
            append_tone(&mut samples, 659.25, 175, 0.22);
            append_silence(&mut samples, 25);
            append_tone(&mut samples, 880.00, 180, 0.22);
        }
        ChimeKind::SoftPurr => {
            // Soft 26 Hz AM-modulated 110 Hz purr (~320 ms)
            let dur_ms = 320u32;
            let total = (SAMPLE_RATE * dur_ms / 1000) as usize;
            let fade_in = (SAMPLE_RATE * 45 / 1000).max(1) as usize;
            let fade_out = (SAMPLE_RATE * 85 / 1000).max(1) as usize;
            for i in 0..total {
                let t = i as f32 / SAMPLE_RATE as f32;
                let env_in = if i < fade_in {
                    i as f32 / fade_in as f32
                } else {
                    1.0
                };
                let env_out = if i + fade_out >= total {
                    (total - i) as f32 / fade_out as f32
                } else {
                    1.0
                };
                let env = env_in.min(env_out);
                let carrier = (TAU * 110.0 * t).sin() + 0.15 * (TAU * 220.0 * t).sin();
                let mod_26 = 0.55 + 0.45 * (TAU * 26.0 * t).sin();
                let val = (carrier * mod_26 * 0.14 * env * i16::MAX as f32)
                    .clamp(i16::MIN as f32, i16::MAX as f32);
                samples.push(val.round() as i16);
            }
        }
    }

    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36 + data_bytes;
    let byte_rate = SAMPLE_RATE * 2;

    let mut header = Vec::with_capacity(44);
    header.extend_from_slice(b"RIFF");
    header.extend_from_slice(&riff_size.to_le_bytes());
    header.extend_from_slice(b"WAVE");
    header.extend_from_slice(b"fmt ");
    header.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    header.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    header.extend_from_slice(&1u16.to_le_bytes()); // Mono
    header.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    header.extend_from_slice(&byte_rate.to_le_bytes());
    header.extend_from_slice(&2u16.to_le_bytes()); // Block align
    header.extend_from_slice(&16u16.to_le_bytes()); // Bits per sample
    header.extend_from_slice(b"data");
    header.extend_from_slice(&data_bytes.to_le_bytes());

    let mut wav = Vec::with_capacity(22 + samples.len());
    push_bytes_le(&mut wav, &header);
    for s in samples {
        wav.push(s as u16);
    }
    wav
}

pub fn play_chime_async(kind: ChimeKind) {
    std::thread::spawn(move || {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            let wav = build_wav_u16(kind);
            unsafe {
                let _ = PlaySoundW(
                    PCWSTR(wav.as_ptr()),
                    None,
                    SND_MEMORY | SND_SYNC | SND_NODEFAULT,
                );
            }
        }));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_in_memory_wav_around_twenty_kb() {
        for kind in [
            ChimeKind::FocusComplete,
            ChimeKind::BreakComplete,
            ChimeKind::SoftPurr,
        ] {
            let wav = build_wav_u16(kind);
            let byte_len = wav.len() * 2;
            assert!((12_000..=22_000).contains(&byte_len));
            assert_eq!(wav[0].to_le_bytes(), *b"RI");
            assert_eq!(wav[1].to_le_bytes(), *b"FF");
            assert_eq!(wav[4].to_le_bytes(), *b"WA");
            assert_eq!(wav[5].to_le_bytes(), *b"VE");
        }
    }
}
