//! F03 — Audio sync: source decoding, energy/beat reaction and BPM tracking.
//!
//! `AudioReactiveState` is the pure-logic half of the feature; the Windows
//! crate only feeds it `AudioTelemetry` frames.

use meomeo_core::{
    AudioReactiveOutput, AudioReactiveState, AudioSourceKind, AudioTelemetry, BeatSensitivity,
};

fn frame(peak: f32, active: bool) -> AudioTelemetry {
    AudioTelemetry {
        is_active: active,
        smtc_playing: active,
        peak_level: peak,
        source_kind: AudioSourceKind::PeakMeter,
        seq: 0,
    }
}

/// Runs `seconds` of a pulse train and returns `(beats, last output)`.
fn pulse_train(
    state: &mut AudioReactiveState,
    bpm: f32,
    seconds: f32,
    sensitivity: BeatSensitivity,
) -> (u32, AudioReactiveOutput) {
    let dt = 0.02;
    let period = 60.0 / bpm;
    let mut beats = 0;
    let mut out = AudioReactiveOutput::default();
    let steps = (seconds / dt) as usize;
    for step in 0..steps {
        let phase = (step as f32 * dt) % period;
        let peak = if phase < 0.06 { 0.80 } else { 0.10 };
        out = state.update(dt, frame(peak, true), sensitivity);
        if out.beat_hit {
            beats += 1;
        }
    }
    (beats, out)
}

#[test]
fn output_defaults_to_silence_at_the_fallback_tempo() {
    let out = AudioReactiveOutput::default();
    assert_eq!(out.energy, 0.0);
    assert_eq!(out.beat_pulse, 0.0);
    assert!(!out.beat_hit);
    assert_eq!(out.bpm_estimate, AudioReactiveState::DEFAULT_BPM);
    assert_eq!(AudioReactiveState::DEFAULT_BPM, 110.0);
}

#[test]
fn telemetry_defaults_to_inactive() {
    let t = AudioTelemetry::default();
    assert!(!t.is_active);
    assert!(!t.smtc_playing);
    assert_eq!(t.peak_level, 0.0);
    assert_eq!(t.source_kind, AudioSourceKind::Unknown);
    assert_eq!(t.seq, 0);
}

#[test]
fn source_kind_decodes_the_persisted_integers() {
    assert_eq!(AudioSourceKind::from_u8(0), AudioSourceKind::Unknown);
    assert_eq!(AudioSourceKind::from_u8(1), AudioSourceKind::PeakMeter);
    assert_eq!(AudioSourceKind::from_u8(2), AudioSourceKind::SmtcMedia);
    // Forward-compatible: anything else falls back to Unknown.
    for raw in [3u8, 7, 127, 255] {
        assert_eq!(AudioSourceKind::from_u8(raw), AudioSourceKind::Unknown);
    }
    assert_eq!(AudioSourceKind::default(), AudioSourceKind::Unknown);
    assert_eq!(AudioSourceKind::Unknown as u8, 0);
    assert_eq!(AudioSourceKind::PeakMeter as u8, 1);
    assert_eq!(AudioSourceKind::SmtcMedia as u8, 2);
}

#[test]
fn a_constant_loud_signal_builds_energy_without_fake_beats() {
    let mut state = AudioReactiveState::new();
    // The onset itself is a legitimate transient and the slow reference filter
    // needs a few seconds to catch up, so let the filters settle first.
    let mut out = AudioReactiveOutput::default();
    for _ in 0..300 {
        out = state.update(0.02, frame(0.90, true), BeatSensitivity::Normal);
    }
    let mut steady_beats = 0;
    for _ in 0..60 {
        out = state.update(0.02, frame(0.90, true), BeatSensitivity::Normal);
        if out.beat_hit {
            steady_beats += 1;
        }
    }
    assert!(
        out.energy > 0.4,
        "a sustained signal should raise energy, got {}",
        out.energy
    );
    assert_eq!(
        steady_beats, 0,
        "steady loudness is not a beat, it is just loud music"
    );
    assert!(out.energy <= 1.0);
    assert!(out.beat_pulse <= 1.0);
}

#[test]
fn pulses_are_detected_as_beats_and_reported_as_a_tempo() {
    let mut state = AudioReactiveState::new();
    let (beats, out) = pulse_train(&mut state, 100.0, 6.0, BeatSensitivity::Normal);
    assert!(
        beats >= 4,
        "expected several beats over 6 s of 100 BPM pulses, got {beats}"
    );
    assert!(
        (85.0..=120.0).contains(&out.bpm_estimate),
        "BPM estimate {} should track the 100 BPM pulse train",
        out.bpm_estimate
    );
}

#[test]
fn bpm_estimate_never_leaves_the_supported_range() {
    let mut state = AudioReactiveState::new();
    let mut seen = Vec::new();
    // A deliberately absurd, jumpy signal: bursts at ~10 Hz with gaps.
    for step in 0..600 {
        let peak = if step % 6 == 0 { 1.0 } else { 0.0 };
        let out = state.update(0.02, frame(peak, true), BeatSensitivity::High);
        seen.push(out.bpm_estimate);
    }
    assert!(
        seen.iter().all(|b| (75.0..=165.0).contains(b)),
        "BPM estimate escaped [75, 165]: {:?}",
        seen.iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), b| (
                lo.min(*b),
                hi.max(*b)
            ))
    );
}

#[test]
fn silence_pulls_every_reactive_field_back_to_idle() {
    let mut state = AudioReactiveState::new();
    let (_, loud) = pulse_train(&mut state, 120.0, 4.0, BeatSensitivity::Normal);
    assert!(loud.energy > 0.05);

    let mut out = loud;
    for _ in 0..150 {
        out = state.update(0.02, frame(0.0, false), BeatSensitivity::Normal);
        assert!(!out.beat_hit, "no beats while nothing plays");
    }
    assert!(
        out.energy < 0.05,
        "energy must decay after the music stops, got {}",
        out.energy
    );
    assert!(
        out.beat_pulse < 0.05,
        "beat pulse must decay after the music stops, got {}",
        out.beat_pulse
    );
    assert!(
        (out.bpm_estimate - AudioReactiveState::DEFAULT_BPM).abs() < 20.0,
        "tempo should drift back toward {} BPM, got {}",
        AudioReactiveState::DEFAULT_BPM,
        out.bpm_estimate
    );
}

#[test]
fn out_of_range_peak_levels_are_clamped() {
    let mut state = AudioReactiveState::new();
    let mut max_energy: f32 = 0.0;
    for step in 0..200 {
        let peak = if step % 2 == 0 { 9.5 } else { -3.0 };
        let out = state.update(0.02, frame(peak, true), BeatSensitivity::Normal);
        assert!(out.energy.is_finite());
        assert!((0.0..=1.0).contains(&out.energy));
        assert!((0.0..=1.0).contains(&out.beat_pulse));
        max_energy = max_energy.max(out.energy);
    }
    assert!(max_energy > 0.3, "clamped-to-1.0 peaks must still register");
}

#[test]
fn non_finite_inputs_are_ignored_instead_of_poisoning_the_state() {
    let mut state = AudioReactiveState::new();

    // Non-finite peak behaves like silence, not like a spike.
    let out = state.update(0.02, frame(f32::NAN, true), BeatSensitivity::Normal);
    assert!(out.energy.is_finite());
    assert_eq!(out.energy, 0.0);

    let baseline = state.update(0.02, frame(0.5, true), BeatSensitivity::Normal);

    // Bad timesteps must be a no-op that echoes the current state.
    for bad_dt in [f32::NAN, f32::INFINITY, 0.0, -0.05] {
        let out = state.update(bad_dt, frame(f32::INFINITY, true), BeatSensitivity::Normal);
        assert!(!out.beat_hit);
        assert!(out.energy.is_finite());
        assert_eq!(out.bpm_estimate, baseline.bpm_estimate);
    }

    // The very next sane tick still works.
    let out = state.update(0.02, frame(0.5, true), BeatSensitivity::Normal);
    assert!(out.energy.is_finite());
    assert!(out.energy >= 0.0);
}

#[test]
fn oversized_timesteps_are_clamped_to_one_hundred_milliseconds() {
    let mut big = AudioReactiveState::new();
    let mut exact = AudioReactiveState::new();
    let a = big.update(30.0, frame(0.75, true), BeatSensitivity::Normal);
    let b = exact.update(0.1, frame(0.75, true), BeatSensitivity::Normal);
    assert!(
        (a.energy - b.energy).abs() < 1e-6,
        "30 s and 0.1 s must converge identically ({} vs {})",
        a.energy,
        b.energy
    );

    let mut tiny = AudioReactiveState::new();
    let mut floor = AudioReactiveState::new();
    let c = tiny.update(1e-9, frame(0.75, true), BeatSensitivity::Normal);
    let d = floor.update(0.001, frame(0.75, true), BeatSensitivity::Normal);
    assert!((c.energy - d.energy).abs() < 1e-6);
}

#[test]
fn higher_sensitivity_reacts_at_least_as_strongly() {
    let mut low = AudioReactiveState::new();
    let mut high = AudioReactiveState::new();
    // Quiet, shallow pulses that sit near the detection floor.
    let mut low_beats = 0;
    let mut high_beats = 0;
    for step in 0..500 {
        let phase = (step as f32 * 0.02) % 0.5;
        let peak = if phase < 0.05 { 0.16 } else { 0.04 };
        let a = low.update(0.02, frame(peak, true), BeatSensitivity::Low);
        let b = high.update(0.02, frame(peak, true), BeatSensitivity::High);
        assert!(
            b.energy + 1e-6 >= a.energy * 0.5,
            "high sensitivity should not react less than low"
        );
        if a.beat_hit {
            low_beats += 1;
        }
        if b.beat_hit {
            high_beats += 1;
        }
    }
    assert!(
        high_beats >= low_beats,
        "High sensitivity found {high_beats} beats, Low found {low_beats}"
    );
}

#[test]
fn beat_pulse_spikes_then_decays_between_beats() {
    let mut state = AudioReactiveState::new();
    let (_, after) = pulse_train(&mut state, 120.0, 4.0, BeatSensitivity::Normal);
    // Finish exactly on a beat so the pulse is fresh.
    let hit = loop {
        let phase = 0.0;
        let out = state.update(
            0.02,
            frame(if phase < 0.06 { 0.9 } else { 0.05 }, true),
            BeatSensitivity::Normal,
        );
        if out.beat_hit {
            break out;
        }
    };
    assert!(hit.beat_pulse > 0.9);

    let mut prev = hit.beat_pulse;
    for _ in 0..8 {
        let out = state.update(0.02, frame(0.02, true), BeatSensitivity::Normal);
        assert!(
            out.beat_pulse <= prev + 1e-6,
            "pulse must not grow between beats ({} -> {})",
            prev,
            out.beat_pulse
        );
        prev = out.beat_pulse;
    }
    assert!(prev < hit.beat_pulse);
    let _ = after;
}
