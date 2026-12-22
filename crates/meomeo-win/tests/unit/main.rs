use super::compute_desired_timer_ms;
use crate::tray::{AppCommand, CMD_MUTE_ALL_SOUNDS};

#[test]
fn test_adaptive_timer_battery_saver() {
    assert_eq!(compute_desired_timer_ms(true, false, false, false), 16);
    assert_eq!(compute_desired_timer_ms(false, true, false, false), 16);
    assert_eq!(compute_desired_timer_ms(false, false, true, false), 100);
    assert_eq!(compute_desired_timer_ms(false, false, false, false), 33);

    assert_eq!(compute_desired_timer_ms(true, false, false, true), 33);
    assert_eq!(compute_desired_timer_ms(false, true, false, true), 33);
    assert_eq!(compute_desired_timer_ms(false, false, true, true), 200);
    assert_eq!(compute_desired_timer_ms(false, false, false, true), 66);
}

#[test]
fn test_mute_all_sounds_menu_command() {
    assert_eq!(
        AppCommand::from_menu_id(CMD_MUTE_ALL_SOUNDS),
        Some(AppCommand::ToggleMuteAllSounds)
    );
}

#[test]
fn test_make_session_seed_varies_and_never_zero() {
    assert_ne!(crate::make_session_seed(0, 0), 0);
    let s1 = crate::make_session_seed(1_700_000_000_000_123, 4242);
    let s2 = crate::make_session_seed(1_700_000_000_000_999, 4242);
    let s3 = crate::make_session_seed(1_700_000_000_000_123, 8888);
    assert_ne!(s1, 0);
    assert_ne!(s1, s2);
    assert_ne!(s1, s3);
}

#[test]
fn test_sync_settings_on_pomodoro_phase_complete_events() {
    use meomeo_core::{PomodoroEvent, PomodoroPhase};

    assert!(!crate::should_sync_settings_on_pomo_event(
        PomodoroEvent::None
    ));
    assert!(crate::should_sync_settings_on_pomo_event(
        PomodoroEvent::FocusComplete {
            completed_in_cycle: 1,
            next_phase: PomodoroPhase::ShortBreak,
            focus_mins: 25,
        }
    ));
    assert!(crate::should_sync_settings_on_pomo_event(
        PomodoroEvent::BreakComplete {
            was_long_break: false,
            auto_started_focus: false,
        }
    ));
}

#[test]
fn test_crash_log_line_redacts_panic_payload() {
    assert_eq!(
        super::format_crash_log_line(123, "1.2.0", "foo.rs:1:2"),
        "[unix=123] [v1.2.0] panic at foo.rs:1:2: <redacted>"
    );
    // The panic message must never reach crash.log, only the location.
    let source = include_str!("../../src/main.rs");
    assert!(!source.contains("info.payload()"));
}

#[test]
fn test_roam_scruff_drag_offset_scales_and_keeps_cat_under_cursor() {
    use crate::wnd_procs::roam_scruff_drag_offset;

    // Scruff of the 84x96 roam cell at ROAM_ZOOM 2.0 inside the desk canvas.
    assert_eq!(roam_scruff_drag_offset(1.0), (100, 44));
    assert_eq!(roam_scruff_drag_offset(1.5), (150, 66));
    assert_eq!(roam_scruff_drag_offset(2.0), (200, 88));

    // Bogus scales must not teleport the cat off screen.
    assert_eq!(roam_scruff_drag_offset(f32::NAN), (100, 44));
    assert_eq!(roam_scruff_drag_offset(f32::INFINITY), (100, 44));
    assert_eq!(roam_scruff_drag_offset(0.0), (100, 44));
    assert_eq!(roam_scruff_drag_offset(-3.0), (100, 44));

    // WM_MOUSEMOVE pushes `cursor - drag_offset` to the brain, so the window
    // must end up at cursor-minus-scruff and the scruff under the cursor.
    let off = roam_scruff_drag_offset(1.0);
    let (drag_x, drag_y) = (1000 - off.0, 500 - off.1);
    assert_eq!((drag_x, drag_y), (900, 456));
    assert_eq!((drag_x + off.0, drag_y + off.1), (1000, 500));
}
