use super::*;

fn test_cfg(focus: u32, brk: u32, long_brk: u32, sessions: u32, auto_repeat: bool) -> Config {
    Config {
        pomodoro_focus_mins: focus,
        pomodoro_break_mins: brk,
        pomodoro_long_break_mins: long_brk,
        pomodoro_sessions_before_long_break: sessions,
        pomodoro_auto_repeat: auto_repeat,
        ..Config::default()
    }
}

#[test]
fn full_four_session_cycle_enters_long_break_and_resets() {
    let cfg = test_cfg(1, 1, 2, 4, true);
    let mut p = PomodoroTimer::default();
    p.start(&cfg);

    for idx in 1..=3 {
        let hud = p.hud().expect("focus hud");
        assert_eq!(hud.phase, PomodoroPhase::Focus);
        assert_eq!(hud.label, format!("01:00 #{idx}/4"));
        assert_eq!(
            p.tick(61.0),
            PomodoroEvent::FocusComplete {
                completed_in_cycle: idx,
                next_phase: PomodoroPhase::ShortBreak,
                focus_mins: 1,
            }
        );
        assert_eq!(p.phase, PomodoroPhase::ShortBreak);
        assert_eq!(
            p.tick(61.0),
            PomodoroEvent::BreakComplete {
                was_long_break: false,
                auto_started_focus: true,
            }
        );
        assert_eq!(p.phase, PomodoroPhase::Focus);
    }

    // 4th focus -> LongBreak
    assert_eq!(
        p.tick(61.0),
        PomodoroEvent::FocusComplete {
            completed_in_cycle: 4,
            next_phase: PomodoroPhase::LongBreak,
            focus_mins: 1,
        }
    );
    let long_hud = p.hud().expect("long break hud");
    assert_eq!(long_hud.phase, PomodoroPhase::LongBreak);
    assert_eq!(long_hud.label, "LONG 02:00");

    assert_eq!(
        p.tick(121.0),
        PomodoroEvent::BreakComplete {
            was_long_break: true,
            auto_started_focus: true,
        }
    );
    assert_eq!(p.completed_in_cycle, 0);
    assert_eq!(p.phase, PomodoroPhase::Focus);
    assert_eq!(p.hud().expect("restarted").label, "01:00 #1/4");
}

#[test]
fn auto_repeat_false_stops_after_break() {
    let cfg = test_cfg(1, 1, 2, 4, false);
    let mut p = PomodoroTimer::default();
    p.start(&cfg);
    assert!(matches!(p.tick(61.0), PomodoroEvent::FocusComplete { .. }));
    assert_eq!(
        p.tick(61.0),
        PomodoroEvent::BreakComplete {
            was_long_break: false,
            auto_started_focus: false,
        }
    );
    assert!(!p.is_active());
    assert!(p.hud().is_none());
}

#[test]
fn toggle_pause_freezes_timer_and_focus_suppression() {
    let cfg = test_cfg(2, 1, 2, 4, true);
    let mut p = PomodoroTimer::default();
    p.start(&cfg);
    assert!(p.is_focusing_active());
    assert_eq!(p.tick(30.0), PomodoroEvent::None);

    p.toggle_pause();
    assert!(p.is_paused());
    assert!(!p.is_focusing_active());
    assert_eq!(p.tick(500.0), PomodoroEvent::None);
    assert_eq!(p.hud().expect("paused hud").label, "PAUSE 01:30");

    p.toggle_pause();
    assert!(!p.is_paused());
    assert!(p.is_focusing_active());
    assert_eq!(p.hud().expect("resumed hud").label, "01:30 #1/4");
}

#[test]
fn skip_phase_transitions_without_incrementing_cycle_or_emitting_complete() {
    let cfg = test_cfg(25, 5, 15, 4, true);
    let mut p = PomodoroTimer::default();
    p.start(&cfg);
    p.skip_phase();
    assert_eq!(p.phase, PomodoroPhase::ShortBreak);
    assert_eq!(p.completed_in_cycle, 0);

    p.skip_phase();
    assert_eq!(p.phase, PomodoroPhase::Focus);
    assert_eq!(p.completed_in_cycle, 0);

    p.stop();
    assert!(!p.is_active());
    assert_eq!(p.completed_in_cycle, 0);
}

#[test]
fn preset_detection_returns_none_for_custom_durations() {
    let classic = Config::default();
    assert_eq!(
        PomodoroPreset::from_config(&classic),
        Some(PomodoroPreset::Classic)
    );
    let custom = test_cfg(30, 7, 15, 4, true);
    assert_eq!(PomodoroPreset::from_config(&custom), None);
}

#[test]
fn parse_ymd_to_days_handles_leap_years_rollovers_and_invalid_dates() {
    assert_eq!(parse_ymd_to_days("1970-01-01"), Some(0));
    let leap = parse_ymd_to_days("2024-02-29").expect("leap day");
    let mar1 = parse_ymd_to_days("2024-03-01").expect("mar 1");
    assert_eq!(mar1 - leap, 1);

    let dec31 = parse_ymd_to_days("2025-12-31").expect("dec 31");
    let jan1 = parse_ymd_to_days("2026-01-01").expect("jan 1");
    assert_eq!(jan1 - dec31, 1);

    assert_eq!(parse_ymd_to_days("2023-02-29"), None);
    assert_eq!(parse_ymd_to_days("2026-13-01"), None);
    assert_eq!(parse_ymd_to_days("2026-00-10"), None);
    assert_eq!(parse_ymd_to_days("2026-12-9"), None);
    assert_eq!(parse_ymd_to_days("invalid"), None);
}

#[test]
fn weekday_and_7day_bars_align_with_calendar() {
    // 2026-12-09 is a Wednesday -> weekday index 2 (Mon=0, Tue=1, Wed=2)
    let wed_days = parse_ymd_to_days("2026-12-09").expect("valid date");
    assert_eq!(weekday_from_days(wed_days), 2);
    assert_eq!(days_to_ymd(wed_days), "2026-12-09");

    let history = vec![
        PomodoroDayRecord {
            date: "2026-12-07".to_string(),
            sessions: 2,
            focus_minutes: 50,
        },
        PomodoroDayRecord {
            date: "2026-12-09".to_string(),
            sessions: 4,
            focus_minutes: 100,
        },
    ];
    let bars = build_pomodoro_7day_bars(&history, "2026-12-09");
    assert_eq!(bars[0].date, "2026-12-03");
    assert_eq!(bars[4].date, "2026-12-07");
    assert_eq!(bars[4].sessions, 2);
    assert!(!bars[4].is_today);
    assert_eq!(bars[6].date, "2026-12-09");
    assert_eq!(bars[6].sessions, 4);
    assert_eq!(bars[6].weekday, 2);
    assert!(bars[6].is_today);
}
