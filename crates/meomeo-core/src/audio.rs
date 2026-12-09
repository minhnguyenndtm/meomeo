use crate::config::BeatSensitivity;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum AudioSourceKind {
    #[default]
    Unknown = 0,
    PeakMeter = 1,
    SmtcMedia = 2,
}

impl AudioSourceKind {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::PeakMeter,
            2 => Self::SmtcMedia,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AudioTelemetry {
    pub is_active: bool,
    pub smtc_playing: bool,
    pub peak_level: f32,
    pub source_kind: AudioSourceKind,
    pub seq: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioReactiveOutput {
    pub energy: f32,
    pub beat_pulse: f32,
    pub beat_hit: bool,
    pub bpm_estimate: f32,
}

impl Default for AudioReactiveOutput {
    fn default() -> Self {
        Self {
            energy: 0.0,
            beat_pulse: 0.0,
            beat_hit: false,
            bpm_estimate: 110.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AudioReactiveState {
    fast_ema: f32,
    slow_ema: f32,
    energy: f32,
    beat_pulse: f32,
    refractory_s: f32,
    bpm_estimate: f32,
    since_last_beat_s: f32,
}

impl Default for AudioReactiveState {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioReactiveState {
    pub const DEFAULT_BPM: f32 = 110.0;
    const MIN_BPM: f32 = 75.0;
    const MAX_BPM: f32 = 165.0;

    pub fn new() -> Self {
        Self {
            fast_ema: 0.0,
            slow_ema: 0.0,
            energy: 0.0,
            beat_pulse: 0.0,
            refractory_s: 0.0,
            bpm_estimate: Self::DEFAULT_BPM,
            since_last_beat_s: 10.0,
        }
    }

    pub fn update(
        &mut self,
        dt: f32,
        telemetry: AudioTelemetry,
        sensitivity: BeatSensitivity,
    ) -> AudioReactiveOutput {
        if !dt.is_finite() || dt <= 0.0 {
            return AudioReactiveOutput {
                energy: self.energy,
                beat_pulse: self.beat_pulse,
                beat_hit: false,
                bpm_estimate: self.bpm_estimate,
            };
        }
        let dt = dt.clamp(0.001, 0.1);
        self.refractory_s = (self.refractory_s - dt).max(0.0);
        self.since_last_beat_s = (self.since_last_beat_s + dt).min(30.0);

        if !telemetry.is_active {
            let decay = (-dt / 0.18).exp();
            self.fast_ema *= (-dt / 0.08).exp();
            self.slow_ema *= (-dt / 0.40).exp();
            self.energy *= decay;
            self.beat_pulse *= (-dt / 0.14).exp();
            let bpm_alpha = 1.0 - (-dt * 1.2).exp();
            self.bpm_estimate += (Self::DEFAULT_BPM - self.bpm_estimate) * bpm_alpha;
            return AudioReactiveOutput {
                energy: self.energy,
                beat_pulse: self.beat_pulse,
                beat_hit: false,
                bpm_estimate: self.bpm_estimate,
            };
        }

        let peak = if telemetry.peak_level.is_finite() {
            telemetry.peak_level.clamp(0.0, 1.0)
        } else {
            0.0
        };

        let fast_alpha = 1.0 - (-dt / 0.050).exp();
        let slow_alpha = 1.0 - (-dt / 0.700).exp();
        self.fast_ema += (peak - self.fast_ema) * fast_alpha;
        self.slow_ema += (peak - self.slow_ema) * slow_alpha;

        let norm_energy = (self.fast_ema / (self.slow_ema * 1.45).max(0.06)).clamp(0.0, 1.0);
        let energy_tau = if norm_energy > self.energy {
            0.060
        } else {
            0.180
        };
        let energy_alpha = 1.0 - (-dt / energy_tau).exp();
        self.energy = (self.energy + (norm_energy - self.energy) * energy_alpha).clamp(0.0, 1.0);

        self.beat_pulse = (self.beat_pulse * (-dt / 0.160).exp()).clamp(0.0, 1.0);

        let (ratio_threshold, min_energy, refractory_reset) = match sensitivity {
            BeatSensitivity::Low => (1.48, 0.040, 0.30),
            BeatSensitivity::Normal => (1.32, 0.025, 0.26),
            BeatSensitivity::High => (1.20, 0.015, 0.22),
        };

        let beat_hit = self.refractory_s <= 0.0
            && self.fast_ema > self.slow_ema * ratio_threshold
            && self.fast_ema > min_energy;

        if beat_hit {
            self.beat_pulse = 1.0;
            self.refractory_s = refractory_reset;
            if (0.36..=0.80).contains(&self.since_last_beat_s) {
                let inst_bpm = (60.0 / self.since_last_beat_s).clamp(Self::MIN_BPM, Self::MAX_BPM);
                self.bpm_estimate = (self.bpm_estimate * 0.75 + inst_bpm * 0.25)
                    .clamp(Self::MIN_BPM, Self::MAX_BPM);
            }
            self.since_last_beat_s = 0.0;
        } else if self.since_last_beat_s > 2.0 {
            let bpm_alpha = 1.0 - (-dt * 0.8).exp();
            self.bpm_estimate = (self.bpm_estimate
                + (Self::DEFAULT_BPM - self.bpm_estimate) * bpm_alpha)
                .clamp(Self::MIN_BPM, Self::MAX_BPM);
        }

        AudioReactiveOutput {
            energy: self.energy,
            beat_pulse: self.beat_pulse,
            beat_hit,
            bpm_estimate: self.bpm_estimate,
        }
    }
}

#[cfg(test)]
mod tests {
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
}
