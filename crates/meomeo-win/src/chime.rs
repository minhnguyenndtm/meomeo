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

    #[test]
    fn wav_container_and_pcm_payload_are_well_formed_for_every_kind() {
        // PCM frame counts: SAMPLE_RATE * duration_ms / 1000 per envelope segment.
        let cases: [(ChimeKind, usize); 3] = [
            (ChimeKind::FocusComplete, 4_189 + 551 + 4_520), // 190 ms + 25 ms gap + 205 ms
            (ChimeKind::BreakComplete, 3_858 + 551 + 3_969), // 175 ms + 25 ms gap + 180 ms
            (ChimeKind::SoftPurr, 7_056),                    // 320 ms purr
        ];
        for (kind, sample_count) in cases {
            let wav = build_wav_u16(kind);
            assert_eq!(wav.len(), 22 + sample_count, "{kind:?} word count");

            // The 44-byte header is stored as 22 little-endian u16 words.
            let mut header = [0u8; 44];
            for (i, word) in wav[..22].iter().enumerate() {
                header[i * 2..i * 2 + 2].copy_from_slice(&word.to_le_bytes());
            }

            let data_bytes = (sample_count * 2) as u32;
            assert_eq!(&header[0..4], b"RIFF");
            assert_eq!(&header[8..12], b"WAVE");
            assert_eq!(&header[12..16], b"fmt ");
            assert_eq!(&header[36..40], b"data");
            // Chunk sizes: riff_size = 36 + data, and the file is exactly that long.
            assert_eq!(
                u32::from_le_bytes(header[4..8].try_into().unwrap()),
                36 + data_bytes
            );
            assert_eq!(usize::try_from(36 + data_bytes).unwrap(), wav.len() * 2 - 8);
            assert_eq!(u32::from_le_bytes(header[16..20].try_into().unwrap()), 16);
            assert_eq!(
                u32::from_le_bytes(header[40..44].try_into().unwrap()),
                data_bytes
            );
            // fmt chunk: PCM, mono, 22 050 Hz, 16 bits per sample.
            assert_eq!(u16::from_le_bytes(header[20..22].try_into().unwrap()), 1);
            assert_eq!(u16::from_le_bytes(header[22..24].try_into().unwrap()), 1);
            assert_eq!(
                u32::from_le_bytes(header[24..28].try_into().unwrap()),
                22_050
            );
            assert_eq!(
                u32::from_le_bytes(header[28..32].try_into().unwrap()),
                44_100
            );
            assert_eq!(u16::from_le_bytes(header[32..34].try_into().unwrap()), 2);
            assert_eq!(u16::from_le_bytes(header[34..36].try_into().unwrap()), 16);

            // The payload must be real audio with headroom, not silence or clipped noise.
            let pcm: Vec<i16> = wav[22..].iter().map(|word| *word as i16).collect();
            let peak = pcm.iter().map(|s| s.unsigned_abs()).max().unwrap();
            assert!(peak > 1_000, "{kind:?} is effectively silent (peak {peak})");
            assert!(peak < 12_000, "{kind:?} leaves no headroom (peak {peak})");
            let crossings = pcm.windows(2).filter(|w| (w[0] < 0) != (w[1] < 0)).count();
            assert!(
                crossings > 50,
                "{kind:?} has no usable waveform ({crossings} zero crossings)"
            );
            // Both fades start and end the buffer near silence so playback cannot click.
            assert!(pcm[0].unsigned_abs() < 32, "{kind:?} starts mid-swing");
            assert!(
                pcm[pcm.len() - 1].unsigned_abs() < 1_000,
                "{kind:?} ends mid-swing"
            );
        }
    }

    #[test]
    fn chime_kinds_are_distinct_and_render_deterministically() {
        let kinds = [
            ChimeKind::FocusComplete,
            ChimeKind::BreakComplete,
            ChimeKind::SoftPurr,
        ];

        // Deterministic: repeated builds are byte-identical, in any build order.
        let first: Vec<Vec<u16>> = kinds.iter().map(|&kind| build_wav_u16(kind)).collect();
        for (kind, baseline) in kinds.iter().zip(&first) {
            assert_eq!(
                &build_wav_u16(*kind),
                baseline,
                "{kind:?} is not deterministic"
            );
        }
        assert_eq!(build_wav_u16(ChimeKind::FocusComplete), first[0]);

        // Distinct: different lengths and different waveform activity per kind.
        let profile = |kind: ChimeKind| {
            let wav = build_wav_u16(kind);
            let pcm: Vec<i16> = wav[22..].iter().map(|word| *word as i16).collect();
            let crossings = pcm.windows(2).filter(|w| (w[0] < 0) != (w[1] < 0)).count();
            let mean_abs =
                pcm.iter().map(|s| u64::from(s.unsigned_abs())).sum::<u64>() / pcm.len() as u64;
            (pcm.len(), crossings, mean_abs)
        };
        let focus = profile(ChimeKind::FocusComplete);
        let brk = profile(ChimeKind::BreakComplete);
        let purr = profile(ChimeKind::SoftPurr);

        assert_eq!((focus.0, brk.0, purr.0), (9_260, 8_378, 7_056));
        assert_ne!(focus, brk);
        assert_ne!(focus, purr);
        assert_ne!(brk, purr);
        // The purr is a low, quiet rumble: far fewer crossings and a lower mean level.
        assert!(
            purr.1 * 4 < focus.1,
            "purr crossings {} vs focus {}",
            purr.1,
            focus.1
        );
        assert!(
            purr.2 < focus.2 && purr.2 < brk.2,
            "purr mean {} not below focus {} / break {}",
            purr.2,
            focus.2,
            brk.2
        );

        // The two-note chimes each carry an exactly 25 ms (551 frame) silent gap.
        for (kind, gap_start) in [
            (ChimeKind::FocusComplete, 4_189usize),
            (ChimeKind::BreakComplete, 3_858usize),
        ] {
            let wav = build_wav_u16(kind);
            let payload = &wav[22..];
            assert!(
                payload[gap_start..gap_start + 551].iter().all(|&s| s == 0),
                "{kind:?} gap must be silent"
            );
            assert!(
                payload[gap_start - 32..gap_start].iter().any(|&s| s != 0),
                "{kind:?} first note is silent before the gap"
            );
            assert!(
                payload[gap_start + 551 + 16..gap_start + 551 + 64]
                    .iter()
                    .any(|&s| s != 0),
                "{kind:?} second note never resumes after the gap"
            );
        }
    }
}
