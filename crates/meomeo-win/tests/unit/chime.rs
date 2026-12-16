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
