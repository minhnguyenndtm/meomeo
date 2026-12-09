#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PomodoroPhase {
    Off,
    Focus { remaining_s: f32, total_s: f32 },
    Break { remaining_s: f32, total_s: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PomodoroEvent {
    None,
    FocusComplete,
    BreakComplete,
}

#[derive(Debug, Clone)]
pub struct PomodoroTimer {
    pub phase: PomodoroPhase,
    break_secs: f32,
}

impl Default for PomodoroTimer {
    fn default() -> Self {
        Self {
            phase: PomodoroPhase::Off,
            break_secs: 5.0 * 60.0,
        }
    }
}

impl PomodoroTimer {
    pub fn start(&mut self, focus_mins: u32, break_mins: u32) {
        let focus_s = (focus_mins.clamp(1, 120) as f32) * 60.0;
        self.break_secs = (break_mins.clamp(1, 60) as f32) * 60.0;
        self.phase = PomodoroPhase::Focus {
            remaining_s: focus_s,
            total_s: focus_s,
        };
    }

    pub fn stop(&mut self) {
        self.phase = PomodoroPhase::Off;
    }

    pub fn is_active(&self) -> bool {
        !matches!(self.phase, PomodoroPhase::Off)
    }

    pub fn is_focusing(&self) -> bool {
        matches!(self.phase, PomodoroPhase::Focus { .. })
    }

    pub fn tick(&mut self, dt: f32) -> PomodoroEvent {
        if !dt.is_finite() || dt <= 0.0 {
            return PomodoroEvent::None;
        }
        match self.phase {
            PomodoroPhase::Off => PomodoroEvent::None,
            PomodoroPhase::Focus {
                remaining_s,
                total_s,
            } => {
                let next = remaining_s - dt;
                if next <= 0.0 {
                    self.phase = PomodoroPhase::Break {
                        remaining_s: self.break_secs,
                        total_s: self.break_secs,
                    };
                    PomodoroEvent::FocusComplete
                } else {
                    self.phase = PomodoroPhase::Focus {
                        remaining_s: next,
                        total_s,
                    };
                    PomodoroEvent::None
                }
            }
            PomodoroPhase::Break {
                remaining_s,
                total_s,
            } => {
                let next = remaining_s - dt;
                if next <= 0.0 {
                    self.phase = PomodoroPhase::Off;
                    PomodoroEvent::BreakComplete
                } else {
                    self.phase = PomodoroPhase::Break {
                        remaining_s: next,
                        total_s,
                    };
                    PomodoroEvent::None
                }
            }
        }
    }

    /// Returns `(progress_0_to_1, is_break, "MM:SS")` while active.
    pub fn status_bar(&self) -> Option<(f32, bool, String)> {
        let (rem, total, is_break) = match self.phase {
            PomodoroPhase::Off => return None,
            PomodoroPhase::Focus {
                remaining_s,
                total_s,
            } => (remaining_s, total_s, false),
            PomodoroPhase::Break {
                remaining_s,
                total_s,
            } => (remaining_s, total_s, true),
        };
        let progress = if total > 0.0 {
            (1.0 - rem / total).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let secs = rem.ceil().max(0.0) as u32;
        let mins = secs / 60;
        let rem_secs = secs % 60;
        Some((progress, is_break, format!("{mins:02}:{rem_secs:02}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pomodoro_transitions_focus_to_break_to_off_and_formats_time() {
        let mut p = PomodoroTimer::default();
        assert!(!p.is_active());
        assert!(p.status_bar().is_none());

        p.start(1, 1);
        assert!(p.is_active());
        assert!(p.is_focusing());
        assert_eq!(p.status_bar(), Some((0.0, false, "01:00".to_string())));

        assert_eq!(p.tick(30.0), PomodoroEvent::None);
        let (prog, is_break, label) = p.status_bar().expect("active");
        assert!(!is_break);
        assert!((prog - 0.5).abs() < 0.01);
        assert_eq!(label, "00:30");

        // Completing focus transitions to Break
        assert_eq!(p.tick(30.5), PomodoroEvent::FocusComplete);
        assert!(p.is_active());
        assert!(!p.is_focusing());
        assert_eq!(p.status_bar(), Some((0.0, true, "01:00".to_string())));

        // Completing break transitions to Off
        assert_eq!(p.tick(60.5), PomodoroEvent::BreakComplete);
        assert!(!p.is_active());
        assert!(p.status_bar().is_none());

        // Stop resets cleanly
        p.start(25, 5);
        p.stop();
        assert!(!p.is_active());
    }

    #[test]
    fn pomodoro_clamps_bounds_and_ignores_invalid_dt() {
        let mut p = PomodoroTimer::default();
        p.start(0, 999);
        assert!(p.is_focusing());
        assert_eq!(p.status_bar(), Some((0.0, false, "01:00".to_string())));

        assert_eq!(p.tick(0.0), PomodoroEvent::None);
        assert_eq!(p.tick(-5.0), PomodoroEvent::None);
        assert_eq!(p.tick(f32::NAN), PomodoroEvent::None);
        assert_eq!(p.status_bar(), Some((0.0, false, "01:00".to_string())));

        assert_eq!(p.tick(61.0), PomodoroEvent::FocusComplete);
        assert!(!p.is_focusing());
        assert_eq!(p.status_bar(), Some((0.0, true, "60:00".to_string())));
    }
}
