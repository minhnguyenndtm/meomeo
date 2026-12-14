//! F04 — Pomodoro: date math, 7-day chart, timer state machine, HUD, tray copy
//! and daily/streak bookkeeping.

use meomeo_core::config::PomodoroDayRecord;
use meomeo_core::{
    build_pomodoro_7day_bars, days_to_ymd, format_streak, parse_ymd_to_days, weekday_from_days,
    Config, Lang, PomodoroEvent, PomodoroPhase, PomodoroPreset, PomodoroTimer,
};

fn cfg() -> Config {
    Config::default()
}

/// Drives one full focus block to completion and returns the event.
fn finish_focus(timer: &mut PomodoroTimer, c: &Config) -> PomodoroEvent {
    let secs = (c.pomodoro_focus_mins as f32) * 60.0;
    timer.tick(secs)
}

fn finish_break(timer: &mut PomodoroTimer, secs: f32) -> PomodoroEvent {
    timer.tick(secs)
}

// --------------------------------------------------------------- Date helpers

#[test]
fn ymd_conversion_round_trips() {
    for date in [
        "1970-01-01",
        "1969-12-31",
        "2000-02-29",
        "2024-02-29",
        "1900-03-01",
        "1999-12-31",
        "2038-01-19",
        "2100-12-31",
        "2024-03-10",
    ] {
        let days = parse_ymd_to_days(date).unwrap_or_else(|| panic!("{date} should parse"));
        assert_eq!(days_to_ymd(days), date, "round trip failed for {date}");
    }
}

#[test]
fn epoch_and_neighbouring_days_are_anchored() {
    assert_eq!(parse_ymd_to_days("1970-01-01"), Some(0));
    assert_eq!(parse_ymd_to_days("1970-01-02"), Some(1));
    assert_eq!(parse_ymd_to_days("1969-12-31"), Some(-1));
    assert_eq!(days_to_ymd(0), "1970-01-01");
    assert_eq!(days_to_ymd(-1), "1969-12-31");
    assert_eq!(days_to_ymd(-365), "1969-01-01");
}

#[test]
fn leap_year_rules_are_respected() {
    assert!(
        parse_ymd_to_days("2000-02-29").is_some(),
        "2000 is a leap year"
    );
    assert!(
        parse_ymd_to_days("2024-02-29").is_some(),
        "2024 is a leap year"
    );
    assert!(
        parse_ymd_to_days("1900-02-29").is_none(),
        "1900 is not a leap year"
    );
    assert!(
        parse_ymd_to_days("2100-02-29").is_none(),
        "2100 is not a leap year"
    );
    assert!(parse_ymd_to_days("2023-02-29").is_none());
    assert!(
        parse_ymd_to_days("2024-04-31").is_none(),
        "April has 30 days"
    );
    assert!(parse_ymd_to_days("2024-12-31").is_some());
}

#[test]
fn invalid_dates_are_rejected_instead_of_guessed() {
    for bad in [
        "",
        "not-a-date",
        "2024/01/01",
        "2024-13-01",
        "2024-00-10",
        "2024-01-00",
        "2024-01-32",
        "2024-01",
        "2024",
        " 2024-01-01",
    ] {
        assert!(
            parse_ymd_to_days(bad).is_none(),
            "{bad:?} must not parse as a date"
        );
    }
}

#[test]
fn weekday_indices_match_known_anchors() {
    // 0 = Monday .. 6 = Sunday
    assert_eq!(
        weekday_from_days(parse_ymd_to_days("1970-01-01").unwrap()),
        3
    );
    assert_eq!(
        weekday_from_days(parse_ymd_to_days("2024-01-01").unwrap()),
        0
    );
    assert_eq!(
        weekday_from_days(parse_ymd_to_days("2024-01-07").unwrap()),
        6
    );
    // Negative day numbers still wrap into range.
    for days in -400..400 {
        assert!(weekday_from_days(days) < 7);
    }
}

// --------------------------------------------------------------- 7-day chart

#[test]
fn seven_day_bars_end_on_today_and_leave_gaps_empty() {
    let today = "2024-03-10";
    let today_days = parse_ymd_to_days(today).unwrap();
    let history = vec![
        PomodoroDayRecord {
            date: days_to_ymd(today_days),
            sessions: 3,
            focus_minutes: 75,
        },
        PomodoroDayRecord {
            date: days_to_ymd(today_days - 2),
            sessions: 1,
            focus_minutes: 25,
        },
        // Outside the window: must be ignored.
        PomodoroDayRecord {
            date: days_to_ymd(today_days - 40),
            sessions: 9,
            focus_minutes: 900,
        },
    ];

    let bars = build_pomodoro_7day_bars(&history, today);
    assert_eq!(bars[6].date, today);
    assert!(bars[6].is_today);
    assert_eq!(bars[0].date, days_to_ymd(today_days - 6));
    assert!(!bars[0].is_today);

    assert_eq!(bars[6].sessions, 3);
    assert_eq!(bars[6].focus_minutes, 75);
    assert_eq!(bars[4].date, days_to_ymd(today_days - 2));
    assert_eq!(bars[4].sessions, 1);
    assert_eq!(bars[4].focus_minutes, 25);

    for i in [0usize, 1, 2, 3, 5] {
        assert_eq!(bars[i].sessions, 0, "day {i} has no history");
        assert_eq!(bars[i].focus_minutes, 0);
    }
    // Dates are consecutive and weekdays follow them.
    for i in 1..7 {
        let prev = parse_ymd_to_days(&bars[i - 1].date).unwrap();
        let cur = parse_ymd_to_days(&bars[i].date).unwrap();
        assert_eq!(cur - prev, 1);
        assert_eq!(bars[i].weekday, weekday_from_days(cur));
    }
}

#[test]
fn seven_day_bars_survive_an_unparsable_today() {
    let bars = build_pomodoro_7day_bars(&[], "definitely-not-a-date");
    for (i, bar) in bars.iter().enumerate() {
        assert!(bar.date.is_empty(), "bar {i} should carry no date");
        assert_eq!(bar.sessions, 0);
        assert_eq!(bar.focus_minutes, 0);
        assert_eq!(bar.weekday, i as u8);
        assert_eq!(bar.is_today, i == 6);
    }
}

#[test]
fn seven_day_bars_handle_a_month_boundary() {
    let bars = build_pomodoro_7day_bars(&[], "2024-03-03");
    assert_eq!(bars[0].date, "2024-02-26");
    assert_eq!(bars[6].date, "2024-03-03");
}

// --------------------------------------------------------------- Streak copy

#[test]
fn streak_line_is_formatted_for_both_languages() {
    assert_eq!(format_streak(Lang::En, 3, 9), "Streak: 3d (Best: 9d)");
    assert_eq!(format_streak(Lang::Vi, 3, 9), "Chuỗi: 3 ngày (Kỷ lục: 9)");
    assert_eq!(format_streak(Lang::En, 0, 0), "Streak: 0d (Best: 0d)");
    // The two languages must not collapse into the same string.
    assert_ne!(format_streak(Lang::Vi, 3, 9), format_streak(Lang::En, 3, 9));
}

// --------------------------------------------------------------- Presets

#[test]
fn presets_report_their_durations() {
    assert_eq!(PomodoroPreset::Classic.durations(), (25, 5, 15));
    assert_eq!(PomodoroPreset::DeepWork.durations(), (50, 10, 20));
    assert_eq!(PomodoroPreset::Sprint.durations(), (15, 3, 10));
}

#[test]
fn preset_lookup_matches_the_configured_durations() {
    let mut c = cfg();
    assert_eq!(
        PomodoroPreset::from_config(&c),
        Some(PomodoroPreset::Classic)
    );

    c.pomodoro_focus_mins = 50;
    c.pomodoro_break_mins = 10;
    c.pomodoro_long_break_mins = 20;
    assert_eq!(
        PomodoroPreset::from_config(&c),
        Some(PomodoroPreset::DeepWork)
    );

    c.pomodoro_focus_mins = 15;
    c.pomodoro_break_mins = 3;
    c.pomodoro_long_break_mins = 10;
    assert_eq!(
        PomodoroPreset::from_config(&c),
        Some(PomodoroPreset::Sprint)
    );

    c.pomodoro_focus_mins = 33;
    assert_eq!(PomodoroPreset::from_config(&c), None);
}

// --------------------------------------------------------------- Timer core

#[test]
fn the_timer_starts_off_and_hides_the_hud() {
    let timer = PomodoroTimer::default();
    assert_eq!(timer.phase, PomodoroPhase::Off);
    assert!(!timer.is_active());
    assert!(timer.hud().is_none());
    assert_eq!(PomodoroPhase::default(), PomodoroPhase::Off);
}

#[test]
fn start_enters_focus_and_the_hud_counts_down() {
    let c = cfg();
    let mut timer = PomodoroTimer::default();
    timer.start(&c);

    assert_eq!(timer.phase, PomodoroPhase::Focus);
    assert!(timer.is_active());
    assert!(timer.is_focusing_active() && !timer.is_paused());

    let hud = timer.hud().expect("focus phase shows a hud");
    assert_eq!(hud.phase, PomodoroPhase::Focus);
    assert!(!hud.paused);
    assert_eq!(hud.progress, 0.0);
    assert!(hud.label.contains("25:00"), "label was {:?}", hud.label);
    assert!(hud.label.contains("#1/4"), "label was {:?}", hud.label);

    assert_eq!(timer.tick(60.0), PomodoroEvent::None);
    let hud = timer.hud().unwrap();
    assert!(hud.label.contains("24:00"), "label was {:?}", hud.label);
    assert!(
        (hud.progress - 1.0 / 25.0).abs() < 1e-3,
        "progress was {}",
        hud.progress
    );
}

#[test]
fn pause_freezes_the_countdown_and_resume_continues_it() {
    let c = cfg();
    let mut timer = PomodoroTimer::default();
    timer.start(&c);
    timer.tick(30.0);

    timer.toggle_pause();
    assert!(timer.is_paused());
    assert!(!timer.is_focusing_active());
    let frozen = timer.hud().unwrap();
    assert!(frozen.paused);
    assert!(
        frozen.label.starts_with("PAUSE"),
        "label was {:?}",
        frozen.label
    );

    for _ in 0..10 {
        assert_eq!(timer.tick(5.0), PomodoroEvent::None);
    }
    let still = timer.hud().unwrap();
    assert_eq!(still.label, frozen.label);
    assert_eq!(still.progress, frozen.progress);

    timer.toggle_pause();
    assert!(!timer.is_paused());
    timer.tick(60.0);
    assert_ne!(timer.hud().unwrap().label, frozen.label);
}

#[test]
fn completing_focus_moves_to_a_short_break_and_reports_it() {
    let c = cfg();
    let mut timer = PomodoroTimer::default();
    timer.start(&c);

    let event = finish_focus(&mut timer, &c);
    assert_eq!(
        event,
        PomodoroEvent::FocusComplete {
            completed_in_cycle: 1,
            next_phase: PomodoroPhase::ShortBreak,
            focus_mins: 25,
        }
    );
    assert_eq!(timer.phase, PomodoroPhase::ShortBreak);
    assert_eq!(timer.completed_in_cycle, 1);
    assert!(timer.is_active());
    assert!(!timer.is_focusing_active());
    let hud = timer.hud().unwrap();
    assert!(hud.label.starts_with("BRK"), "label was {:?}", hud.label);
    assert!(hud.label.contains("05:00"), "label was {:?}", hud.label);
}

#[test]
fn every_fourth_focus_leads_to_a_long_break_and_resets_the_cycle() {
    let c = cfg();
    assert_eq!(c.pomodoro_sessions_before_long_break, 4);
    let mut timer = PomodoroTimer::default();
    timer.start(&c);

    for round in 1..=4u32 {
        let event = finish_focus(&mut timer, &c);
        let expected_next = if round >= 4 {
            PomodoroPhase::LongBreak
        } else {
            PomodoroPhase::ShortBreak
        };
        assert_eq!(
            event,
            PomodoroEvent::FocusComplete {
                completed_in_cycle: round,
                next_phase: expected_next,
                focus_mins: 25,
            }
        );
        assert_eq!(timer.phase, expected_next);

        if round < 4 {
            let break_secs = (c.pomodoro_break_mins as f32) * 60.0;
            assert_eq!(
                finish_break(&mut timer, break_secs),
                PomodoroEvent::BreakComplete {
                    was_long_break: false,
                    auto_started_focus: true,
                }
            );
            assert_eq!(timer.phase, PomodoroPhase::Focus);
        }
    }

    assert_eq!(timer.completed_in_cycle, 4);
    let long_secs = (c.pomodoro_long_break_mins as f32) * 60.0;
    assert_eq!(
        finish_break(&mut timer, long_secs),
        PomodoroEvent::BreakComplete {
            was_long_break: true,
            auto_started_focus: true,
        }
    );
    assert_eq!(
        timer.completed_in_cycle, 0,
        "the cycle restarts after a long break"
    );
    assert_eq!(timer.phase, PomodoroPhase::Focus);
}

#[test]
fn auto_repeat_off_stops_the_timer_after_the_break() {
    let mut c = cfg();
    c.pomodoro_auto_repeat = false;
    let mut timer = PomodoroTimer::default();
    timer.start(&c);

    assert!(matches!(
        finish_focus(&mut timer, &c),
        PomodoroEvent::FocusComplete { .. }
    ));
    let break_secs = (c.pomodoro_break_mins as f32) * 60.0;
    assert_eq!(
        finish_break(&mut timer, break_secs),
        PomodoroEvent::BreakComplete {
            was_long_break: false,
            auto_started_focus: false,
        }
    );
    assert_eq!(timer.phase, PomodoroPhase::Off);
    assert!(!timer.is_active());
    assert!(timer.hud().is_none());
}

#[test]
fn skipping_focus_does_not_count_toward_the_cycle() {
    let c = cfg();
    let mut timer = PomodoroTimer::default();
    timer.start(&c);
    timer.skip_phase();

    assert_eq!(timer.phase, PomodoroPhase::ShortBreak);
    assert_eq!(timer.completed_in_cycle, 0);
    assert!(timer.hud().unwrap().label.starts_with("BRK"));

    // Skipping the break returns to focus while auto-repeat is on.
    timer.skip_phase();
    assert_eq!(timer.phase, PomodoroPhase::Focus);
    assert_eq!(timer.completed_in_cycle, 0);
}

#[test]
fn skipping_from_off_is_a_no_op() {
    let mut timer = PomodoroTimer::default();
    timer.skip_phase();
    assert_eq!(timer.phase, PomodoroPhase::Off);
    assert!(!timer.is_active());
}

#[test]
fn stop_clears_phase_state_and_hud() {
    let c = cfg();
    let mut timer = PomodoroTimer::default();
    timer.start(&c);
    timer.tick(600.0);
    assert!(timer.is_active());

    timer.stop();
    assert_eq!(timer.phase, PomodoroPhase::Off);
    assert!(!timer.paused);
    assert!(!timer.is_active());
    assert!(!timer.is_paused());
    assert_eq!(timer.completed_in_cycle, 0);
    assert!(timer.hud().is_none());
    assert_eq!(timer.tick(1000.0), PomodoroEvent::None);
}

#[test]
fn bad_timesteps_never_advance_the_timer() {
    let c = cfg();
    let mut timer = PomodoroTimer::default();
    timer.start(&c);
    let before = timer.hud().unwrap();

    for dt in [f32::NAN, f32::INFINITY, 0.0, -30.0] {
        assert_eq!(timer.tick(dt), PomodoroEvent::None);
    }
    let after = timer.hud().unwrap();
    assert_eq!(before.label, after.label);
    assert_eq!(before.progress, after.progress);

    // Off is inert too.
    let mut off = PomodoroTimer::default();
    assert_eq!(off.tick(1e9), PomodoroEvent::None);
    assert_eq!(off.completed_in_cycle, 0);
}

#[test]
fn durations_are_clamped_when_syncing_from_config() {
    let mut c = cfg();
    c.pomodoro_focus_mins = 0;
    c.pomodoro_break_mins = 999;
    c.pomodoro_long_break_mins = 0;
    c.pomodoro_sessions_before_long_break = 99;

    let mut timer = PomodoroTimer::default();
    timer.start(&c);
    let hud = timer.hud().unwrap();
    assert!(
        hud.label.contains("01:00"),
        "focus minutes should clamp to 1, label {:?}",
        hud.label
    );
    assert!(
        hud.label.contains("/12"),
        "sessions per cycle should clamp to 12, label {:?}",
        hud.label
    );

    // The clamped break duration is what a completed focus transitions into.
    // (Focus was clamped to 1 minute = 60 s, so the config value is irrelevant here.)
    assert_eq!(
        timer.tick(60.0),
        PomodoroEvent::FocusComplete {
            completed_in_cycle: 1,
            next_phase: PomodoroPhase::ShortBreak,
            focus_mins: 1,
        }
    );
    let hud = timer.hud().unwrap();
    assert!(
        hud.label.contains("60:00"),
        "break minutes should clamp to 60, label {:?}",
        hud.label
    );
}

// --------------------------------------------------------------- HUD + tray

#[test]
fn hud_labels_cover_every_phase() {
    let mut c = cfg();
    c.pomodoro_focus_mins = 25;
    let mut timer = PomodoroTimer::default();

    timer.start(&c);
    assert!(timer.hud().unwrap().label.contains("#1/4"));
    timer.skip_phase();
    assert_eq!(timer.hud().unwrap().phase, PomodoroPhase::ShortBreak);

    // Force a long break through the cycle.
    timer.phase = PomodoroPhase::LongBreak;
    assert!(timer.hud().unwrap().label.starts_with("LONG"));

    timer.stop();
    assert!(timer.hud().is_none());
}

#[test]
fn tray_summary_reports_daily_totals_and_the_live_phase() {
    let mut c = cfg();
    c.pomodoro_focus_mins = 25;
    let mut timer = PomodoroTimer::default();

    let idle = timer.tray_summary(Lang::En, 2, 50, 3, 7);
    assert!(idle.contains("Today: 2 sessions"), "got {idle:?}");
    assert!(idle.contains("50 min"), "got {idle:?}");
    assert!(idle.contains("Streak 3d"), "got {idle:?}");
    assert!(idle.contains("Best 7"), "got {idle:?}");

    let no_streak = timer.tray_summary(Lang::En, 0, 0, 0, 0);
    assert!(!no_streak.contains("Streak"), "got {no_streak:?}");

    let vi = timer.tray_summary(Lang::Vi, 2, 50, 3, 7);
    assert!(vi.contains("Hôm nay"), "got {vi:?}");
    assert!(vi.contains("50"), "got {vi:?}");

    timer.start(&c);
    let running = timer.tray_summary(Lang::En, 0, 0, 0, 0);
    assert!(running.contains("Focus #1/4"), "got {running:?}");
    assert!(running.contains("25:00"), "got {running:?}");

    timer.toggle_pause();
    let paused = timer.tray_summary(Lang::En, 0, 0, 0, 0);
    assert!(paused.contains("Paused"), "got {paused:?}");
}

// --------------------------------------------------------------- Daily stats

#[test]
fn daily_counters_reset_when_the_date_rolls_over() {
    let mut c = cfg();
    c.pomodoro_stats_date = "2024-03-10".to_string();
    c.pomodoro_completed_today = 3;
    c.pomodoro_focus_mins_today = 75;

    assert!(c.sync_pomodoro_stats_date("2024-03-11"));
    assert_eq!(c.pomodoro_stats_date, "2024-03-11");
    assert_eq!(c.pomodoro_completed_today, 0);
    assert_eq!(c.pomodoro_focus_mins_today, 0);

    // Same day again: nothing to do.
    assert!(!c.sync_pomodoro_stats_date("2024-03-11"));
}

#[test]
fn today_counters_are_backfilled_into_an_empty_history() {
    let mut c = cfg();
    c.pomodoro_stats_date = "2024-03-10".to_string();
    c.pomodoro_completed_today = 2;
    c.pomodoro_focus_mins_today = 50;
    assert!(c.pomodoro_history.is_empty());

    assert!(c.sync_pomodoro_stats_date("2024-03-10"));
    assert_eq!(c.pomodoro_history.len(), 1);
    assert_eq!(c.pomodoro_history[0].date, "2024-03-10");
    assert_eq!(c.pomodoro_history[0].sessions, 2);
    assert_eq!(c.pomodoro_history[0].focus_minutes, 50);
}

#[test]
fn the_streak_breaks_after_a_missed_day() {
    let mut c = cfg();
    c.pomodoro_current_streak = 5;
    c.pomodoro_last_streak_date = "2024-03-01".to_string();
    c.sync_pomodoro_stats_date("2024-03-10");
    assert_eq!(c.pomodoro_current_streak, 0);

    let mut fresh = cfg();
    fresh.pomodoro_current_streak = 4;
    fresh.pomodoro_last_streak_date = "2024-03-09".to_string();
    fresh.sync_pomodoro_stats_date("2024-03-10");
    assert_eq!(
        fresh.pomodoro_current_streak, 4,
        "yesterday keeps the streak alive"
    );
}

#[test]
fn history_is_pruned_to_the_chart_window() {
    let mut c = cfg();
    c.pomodoro_stats_date = "2024-03-10".to_string();
    c.pomodoro_history = vec![
        PomodoroDayRecord {
            date: "2024-01-01".to_string(),
            sessions: 1,
            focus_minutes: 25,
        },
        PomodoroDayRecord {
            date: "2024-03-05".to_string(),
            sessions: 2,
            focus_minutes: 50,
        },
        PomodoroDayRecord {
            date: "2024-03-10".to_string(),
            sessions: 1,
            focus_minutes: 25,
        },
    ];

    c.sync_pomodoro_stats_date("2024-03-10");
    assert_eq!(c.pomodoro_history.len(), 2, "{:?}", c.pomodoro_history);
    assert!(c
        .pomodoro_history
        .iter()
        .all(|r| r.date.as_str() >= "2024-03-04"));
    // Sorted oldest first.
    assert_eq!(c.pomodoro_history[0].date, "2024-03-05");
    assert_eq!(c.pomodoro_history[1].date, "2024-03-10");
}
