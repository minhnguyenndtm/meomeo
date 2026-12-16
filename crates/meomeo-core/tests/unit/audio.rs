use super::*;

#[test]
fn detects_120_bpm_pulses_without_double_firing() {
    let mut state = AudioReactiveState::new();
    let dt = 0.02;
    let mut hits = 0u32;
    let mut last_out = AudioReactiveOutput::default();

    // Simulate 6 seconds of 120 BPM (beat every 0.50s, 60ms burst)
    for step in 0..300 {
        let t = step as f32 * dt;
        let phase = t % 0.50;
        let peak = if phase < 0.06 { 0.80 } else { 0.10 };
        last_out = state.update(
            dt,
            AudioTelemetry {
                is_active: true,
                smtc_playing: true,
                peak_level: peak,
                source_kind: AudioSourceKind::SmtcMedia,
                seq: step,
            },
            BeatSensitivity::Normal,
        );
        if last_out.beat_hit {
            hits += 1;
        }
    }

    assert!(
        (10..=13).contains(&hits),
        "expected ~12 beats in 6s at 120 BPM, got {hits}"
    );
    assert!(
        (112.0..=128.0).contains(&last_out.bpm_estimate),
        "expected bpm_estimate near 120, got {}",
        last_out.bpm_estimate
    );
}

#[test]
fn adaptive_slow_ema_normalizes_quiet_and_loud_signals() {
    let mut quiet = AudioReactiveState::new();
    let mut loud = AudioReactiveState::new();
    let mut q_out = AudioReactiveOutput::default();
    let mut l_out = AudioReactiveOutput::default();

    for i in 0..100 {
        let peak_q = if i % 25 < 3 { 0.08 } else { 0.02 };
        let peak_l = if i % 25 < 3 { 0.85 } else { 0.20 };
        q_out = quiet.update(
            0.02,
            AudioTelemetry {
                is_active: true,
                peak_level: peak_q,
                ..Default::default()
            },
            BeatSensitivity::Normal,
        );
        l_out = loud.update(
            0.02,
            AudioTelemetry {
                is_active: true,
                peak_level: peak_l,
                ..Default::default()
            },
            BeatSensitivity::Normal,
        );
    }

    assert!((0.0..=1.0).contains(&q_out.energy));
    assert!((0.0..=1.0).contains(&l_out.energy));
    assert!(l_out.energy > q_out.energy * 0.5);
}

#[test]
fn flat_constant_signal_does_not_spam_onsets() {
    let mut state = AudioReactiveState::new();
    let mut hits_after_warmup = 0u32;
    for step in 0..250 {
        let out = state.update(
            0.02,
            AudioTelemetry {
                is_active: true,
                peak_level: 0.35,
                seq: step,
                ..Default::default()
            },
            BeatSensitivity::Normal,
        );
        if step >= 75 && out.beat_hit {
            hits_after_warmup += 1;
        }
    }
    assert_eq!(
        hits_after_warmup, 0,
        "flat signal after warm-up must not trigger onsets"
    );
}

#[test]
fn sensitivity_thresholds_control_moderate_beat_detection() {
    let mut high_state = AudioReactiveState::new();
    let mut low_state = AudioReactiveState::new();
    let mut high_hits = 0u32;
    let mut low_hits = 0u32;

    // Warm up at steady 0.020, then apply a moderate pulse (0.042)
    for step in 0..80 {
        let peak = if (50..53).contains(&step) {
            0.042
        } else {
            0.020
        };
        let tel = AudioTelemetry {
            is_active: true,
            peak_level: peak,
            seq: step,
            ..Default::default()
        };
        if high_state.update(0.02, tel, BeatSensitivity::High).beat_hit {
            high_hits += 1;
        }
        if low_state.update(0.02, tel, BeatSensitivity::Low).beat_hit {
            low_hits += 1;
        }
    }
    assert!(high_hits >= 1, "expected High sensitivity to trigger");
    assert_eq!(low_hits, 0, "expected Low sensitivity to ignore mild pulse");
}
