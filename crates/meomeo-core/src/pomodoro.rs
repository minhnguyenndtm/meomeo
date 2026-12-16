use crate::config::{Config, PomodoroDayRecord};
use crate::i18n::Lang;

fn is_leap_year(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Parses `"YYYY-MM-DD"` into days since Unix epoch (Howard Hinnant's civil-to-days algorithm).
pub fn parse_ymd_to_days(date: &str) -> Option<i64> {
    let bytes = date.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    if !bytes[..4].iter().all(u8::is_ascii_digit)
        || !bytes[5..7].iter().all(u8::is_ascii_digit)
        || !bytes[8..10].iter().all(u8::is_ascii_digit)
    {
        return None;
    }
    let year: i64 = date[..4].parse().ok()?;
    let month: i64 = date[5..7].parse().ok()?;
    let day: i64 = date[8..10].parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=days_in_month(year, month)).contains(&day) {
        return None;
    }
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let m_adj = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * m_adj + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// Converts days since Unix epoch to `"YYYY-MM-DD"` (Howard Hinnant's civil-from-days algorithm).
pub fn days_to_ymd(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    format!("{year:04}-{m:02}-{d:02}")
}

/// Returns weekday index (`0 = Mon/T2 .. 6 = Sun/CN`) from Unix epoch days (`1970-01-01` was Thursday = `3`).
pub fn weekday_from_days(days: i64) -> u8 {
    (days + 3).rem_euclid(7) as u8
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PomodoroChartBar {
    pub date: String,
    pub weekday: u8,
    pub sessions: u32,
    pub focus_minutes: u32,
    pub is_today: bool,
}

/// Builds a fixed 7-day rolling window ending at `today_ymd` (oldest -> newest).
pub fn build_pomodoro_7day_bars(
    history: &[PomodoroDayRecord],
    today_ymd: &str,
) -> [PomodoroChartBar; 7] {
    if let Some(today_days) = parse_ymd_to_days(today_ymd) {
        std::array::from_fn(|i| {
            let d = today_days - 6 + i as i64;
            let rec = history
                .iter()
                .find(|r| parse_ymd_to_days(&r.date) == Some(d));
            PomodoroChartBar {
                date: days_to_ymd(d),
                weekday: weekday_from_days(d),
                sessions: rec.map_or(0, |r| r.sessions),
                focus_minutes: rec.map_or(0, |r| r.focus_minutes),
                is_today: i == 6,
            }
        })
    } else {
        std::array::from_fn(|i| PomodoroChartBar {
            date: String::new(),
            weekday: i as u8,
            sessions: 0,
            focus_minutes: 0,
            is_today: i == 6,
        })
    }
}

pub fn format_streak(lang: Lang, current: u32, best: u32) -> String {
    match lang {
        Lang::Vi => format!("Chuỗi: {current} ngày (Kỷ lục: {best})"),
        Lang::En => format!("Streak: {current}d (Best: {best}d)"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PomodoroPhase {
    #[default]
    Off,
    Focus,
    ShortBreak,
    LongBreak,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PomodoroEvent {
    None,
    FocusComplete {
        completed_in_cycle: u32,
        next_phase: PomodoroPhase,
        focus_mins: u32,
    },
    BreakComplete {
        was_long_break: bool,
        auto_started_focus: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PomodoroPreset {
    Classic,
    DeepWork,
    Sprint,
}

impl PomodoroPreset {
    pub fn durations(self) -> (u32, u32, u32) {
        match self {
            Self::Classic => (25, 5, 15),
            Self::DeepWork => (50, 10, 20),
            Self::Sprint => (15, 3, 10),
        }
    }

    pub fn from_config(cfg: &Config) -> Option<Self> {
        let cur = (
            cfg.pomodoro_focus_mins,
            cfg.pomodoro_break_mins,
            cfg.pomodoro_long_break_mins,
        );
        if cur == Self::Classic.durations() {
            Some(Self::Classic)
        } else if cur == Self::DeepWork.durations() {
            Some(Self::DeepWork)
        } else if cur == Self::Sprint.durations() {
            Some(Self::Sprint)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PomodoroHud {
    pub phase: PomodoroPhase,
    pub paused: bool,
    pub progress: f32,
    pub label: String,
}

#[derive(Debug, Clone)]
pub struct PomodoroTimer {
    pub phase: PomodoroPhase,
    pub paused: bool,
    remaining_s: f32,
    total_s: f32,
    pub completed_in_cycle: u32,
    focus_mins: u32,
    break_mins: u32,
    long_break_mins: u32,
    sessions_before_long_break: u32,
    auto_repeat: bool,
}

impl Default for PomodoroTimer {
    fn default() -> Self {
        Self {
            phase: PomodoroPhase::Off,
            paused: false,
            remaining_s: 0.0,
            total_s: 0.0,
            completed_in_cycle: 0,
            focus_mins: 25,
            break_mins: 5,
            long_break_mins: 15,
            sessions_before_long_break: 4,
            auto_repeat: true,
        }
    }
}

impl PomodoroTimer {
    pub fn sync_config(&mut self, cfg: &Config) {
        self.focus_mins = cfg.pomodoro_focus_mins.clamp(1, 120);
        self.break_mins = cfg.pomodoro_break_mins.clamp(1, 60);
        self.long_break_mins = cfg.pomodoro_long_break_mins.clamp(1, 90);
        self.sessions_before_long_break = cfg.pomodoro_sessions_before_long_break.clamp(1, 12);
        self.auto_repeat = cfg.pomodoro_auto_repeat;
    }

    pub fn start(&mut self, cfg: &Config) {
        self.sync_config(cfg);
        self.paused = false;
        self.completed_in_cycle = 0;
        self.enter_focus();
    }

    fn enter_focus(&mut self) {
        let secs = (self.focus_mins as f32) * 60.0;
        self.phase = PomodoroPhase::Focus;
        self.remaining_s = secs;
        self.total_s = secs;
    }

    fn enter_short_break(&mut self) {
        let secs = (self.break_mins as f32) * 60.0;
        self.phase = PomodoroPhase::ShortBreak;
        self.remaining_s = secs;
        self.total_s = secs;
    }

    fn enter_long_break(&mut self) {
        let secs = (self.long_break_mins as f32) * 60.0;
        self.phase = PomodoroPhase::LongBreak;
        self.remaining_s = secs;
        self.total_s = secs;
    }

    pub fn toggle_pause(&mut self) {
        if self.is_active() {
            self.paused = !self.paused;
        }
    }

    pub fn skip_phase(&mut self) {
        match self.phase {
            PomodoroPhase::Off => {}
            PomodoroPhase::Focus => {
                // Skipping Focus does not count toward cycle or daily stats.
                self.paused = false;
                self.enter_short_break();
            }
            PomodoroPhase::ShortBreak | PomodoroPhase::LongBreak => {
                if self.phase == PomodoroPhase::LongBreak {
                    self.completed_in_cycle = 0;
                }
                self.paused = false;
                if self.auto_repeat {
                    self.enter_focus();
                } else {
                    self.stop();
                }
            }
        }
    }

    pub fn stop(&mut self) {
        self.phase = PomodoroPhase::Off;
        self.paused = false;
        self.remaining_s = 0.0;
        self.total_s = 0.0;
        self.completed_in_cycle = 0;
    }

    pub fn is_active(&self) -> bool {
        !matches!(self.phase, PomodoroPhase::Off)
    }

    pub fn is_paused(&self) -> bool {
        self.is_active() && self.paused
    }

    pub fn is_focusing_active(&self) -> bool {
        self.phase == PomodoroPhase::Focus && !self.paused
    }

    pub fn tick(&mut self, dt: f32) -> PomodoroEvent {
        if !dt.is_finite() || dt <= 0.0 || self.paused || self.phase == PomodoroPhase::Off {
            return PomodoroEvent::None;
        }
        let next = self.remaining_s - dt;
        if next > 0.0 {
            self.remaining_s = next;
            return PomodoroEvent::None;
        }

        match self.phase {
            PomodoroPhase::Off => PomodoroEvent::None,
            PomodoroPhase::Focus => {
                self.completed_in_cycle = self.completed_in_cycle.saturating_add(1);
                if self.completed_in_cycle >= self.sessions_before_long_break {
                    self.enter_long_break();
                } else {
                    self.enter_short_break();
                }
                PomodoroEvent::FocusComplete {
                    completed_in_cycle: self.completed_in_cycle,
                    next_phase: self.phase,
                    focus_mins: self.focus_mins,
                }
            }
            PomodoroPhase::ShortBreak | PomodoroPhase::LongBreak => {
                let was_long_break = self.phase == PomodoroPhase::LongBreak;
                if was_long_break {
                    self.completed_in_cycle = 0;
                }
                let auto_started_focus = self.auto_repeat;
                if auto_started_focus {
                    self.enter_focus();
                } else {
                    self.stop();
                }
                PomodoroEvent::BreakComplete {
                    was_long_break,
                    auto_started_focus,
                }
            }
        }
    }

    pub fn hud(&self) -> Option<PomodoroHud> {
        if self.phase == PomodoroPhase::Off {
            return None;
        }
        let progress = if self.total_s > 0.0 {
            (1.0 - self.remaining_s / self.total_s).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let secs = self.remaining_s.ceil().max(0.0) as u32;
        let mins = secs / 60;
        let rem_secs = secs % 60;
        let label = if self.paused {
            format!("PAUSE {mins:02}:{rem_secs:02}")
        } else {
            match self.phase {
                PomodoroPhase::Off => return None,
                PomodoroPhase::Focus => {
                    let current_num =
                        (self.completed_in_cycle + 1).min(self.sessions_before_long_break);
                    format!(
                        "{mins:02}:{rem_secs:02} #{current_num}/{}",
                        self.sessions_before_long_break
                    )
                }
                PomodoroPhase::ShortBreak => format!("BRK {mins:02}:{rem_secs:02}"),
                PomodoroPhase::LongBreak => format!("LONG {mins:02}:{rem_secs:02}"),
            }
        };
        Some(PomodoroHud {
            phase: self.phase,
            paused: self.paused,
            progress,
            label,
        })
    }

    pub fn tray_summary(
        &self,
        lang: Lang,
        completed_today: u32,
        focus_mins_today: u32,
        current_streak: u32,
        best_streak: u32,
    ) -> String {
        let base = match lang {
            Lang::Vi => {
                if best_streak > 0 {
                    format!(
                        "Hôm nay: {completed_today} phiên · {focus_mins_today} phút · Chuỗi {current_streak}d (Max {best_streak})"
                    )
                } else {
                    format!("Hôm nay: {completed_today} phiên · {focus_mins_today} phút")
                }
            }
            Lang::En => {
                if best_streak > 0 {
                    format!(
                        "Today: {completed_today} sessions · {focus_mins_today} min · Streak {current_streak}d (Best {best_streak})"
                    )
                } else {
                    format!("Today: {completed_today} sessions · {focus_mins_today} min")
                }
            }
        };
        if self.phase == PomodoroPhase::Off {
            return base;
        }
        let secs = self.remaining_s.ceil().max(0.0) as u32;
        let mins = secs / 60;
        let rem_secs = secs % 60;
        let phase_str = match (lang, self.phase, self.paused) {
            (Lang::Vi, _, true) => format!("Tạm dừng · {mins:02}:{rem_secs:02}"),
            (Lang::En, _, true) => format!("Paused · {mins:02}:{rem_secs:02}"),
            (_, PomodoroPhase::Focus, false) => {
                let current_num =
                    (self.completed_in_cycle + 1).min(self.sessions_before_long_break);
                format!(
                    "Focus #{current_num}/{} · {mins:02}:{rem_secs:02}",
                    self.sessions_before_long_break
                )
            }
            (Lang::Vi, PomodoroPhase::ShortBreak, false) => {
                format!("Nghỉ ngắn · {mins:02}:{rem_secs:02}")
            }
            (Lang::En, PomodoroPhase::ShortBreak, false) => {
                format!("Short break · {mins:02}:{rem_secs:02}")
            }
            (Lang::Vi, PomodoroPhase::LongBreak, false) => {
                format!("Nghỉ dài · {mins:02}:{rem_secs:02}")
            }
            (Lang::En, PomodoroPhase::LongBreak, false) => {
                format!("Long break · {mins:02}:{rem_secs:02}")
            }
            (_, PomodoroPhase::Off, false) => String::new(),
        };
        format!("{base} | {phase_str}")
    }
}

#[cfg(test)]
#[path = "../tests/unit/pomodoro.rs"]
mod tests;
