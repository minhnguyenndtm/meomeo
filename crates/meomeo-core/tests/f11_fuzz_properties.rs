use meomeo_core::{
    days_to_ymd, parse_ymd_to_days, weekday_from_days, AudioTelemetry, BeatSensitivity, CatBrain,
    Config, DeskIdleMode, Env, InputSnapshot, Rect, Rng, RoamZone,
};

#[test]
fn cat_brain_100k_tick_fuzz() {
    let mut rng = Rng::new(0xC0FE_BABE_1234_5678);
    let mut brain = CatBrain::new();
    let mut brain_rng = Rng::new(0xDEAD_BEEF_CAFE_0001);

    for step in 0..100_000u32 {
        let dt = match rng.gen_range_usize(20) {
            0 => 0.0,
            1 => -1.0,
            2 => f32::NAN,
            3 => f32::INFINITY,
            4 => f32::NEG_INFINITY,
            _ => rng.range_f32(0.001, 0.1),
        };

        let wa_x = rng.range_f32(-3840.0, 5760.0);
        let wa_y = rng.range_f32(-2160.0, 3240.0);
        let wa_w = rng.range_f32(640.0, 3840.0);
        let wa_h = rng.range_f32(480.0, 2160.0);
        let desk_rect = Rect {
            x: rng.range_f32(-3840.0, 7680.0),
            y: rng.range_f32(-2160.0, 4320.0),
            w: rng.range_f32(100.0, 600.0),
            h: rng.range_f32(100.0, 600.0),
        };
        let work_area = Rect {
            x: wa_x,
            y: wa_y,
            w: wa_w,
            h: wa_h,
        };
        let mut env = Env {
            desk_rect,
            work_area,
            cursor_pos: (
                rng.range_f32(-3840.0, 7680.0),
                rng.range_f32(-2160.0, 4320.0),
            ),
            cursor_rel: (
                rng.range_f32(-4000.0, 4000.0),
                rng.range_f32(-4000.0, 4000.0),
            ),
            idle_minutes: (rng.next_u64() % 120) as u32,
            desk_idle_mode: match rng.gen_range_usize(3) {
                0 => DeskIdleMode::MusicThenDoze,
                1 => DeskIdleMode::MusicOnly,
                _ => DeskIdleMode::DozeOnly,
            },
            roam_zone: if rng.gen_range_usize(2) == 0 {
                RoamZone::FullScreen
            } else {
                RoamZone::TaskbarEdge
            },
            roam_window_perching: rng.gen_range_usize(2) == 0,
            petting_enabled: rng.gen_range_usize(2) == 0,
            turbo_typing_enabled: rng.gen_range_usize(2) == 0,
            turbo_typing_kpm_threshold: 100 + (rng.next_u64() % 401) as u32,
            audio: AudioTelemetry {
                is_active: rng.gen_range_usize(4) == 0,
                smtc_playing: rng.gen_range_usize(4) == 0,
                peak_level: if rng.gen_range_usize(32) == 0 {
                    f32::NAN
                } else {
                    rng.range_f32(0.0, 1.5)
                },
                ..AudioTelemetry::default()
            },
            audio_reactive_visuals: rng.gen_range_usize(2) == 0,
            audio_beat_sensitivity: BeatSensitivity::Normal,
            suppress_auto_roam: rng.gen_range_usize(4) == 0,
            daily_rhythm_enabled: rng.gen_range_usize(2) == 0,
            gentle_nudge_enabled: rng.gen_range_usize(2) == 0,
            gentle_nudge_minutes: 15 + (rng.next_u64() % 166) as u16,
            pomodoro_off: rng.gen_range_usize(2) == 0,
            scale: rng.range_f32(0.6, 1.5),
            rng: &mut brain_rng,
        };

        if rng.gen_range_usize(25) == 0 {
            match rng.gen_range_usize(6) {
                0 => brain.send_roaming(&mut env),
                1 => brain.call_back(),
                2 => brain.start_drag_roam(),
                3 => brain.move_drag_roam(
                    rng.range_f32(-3840.0, 7680.0),
                    rng.range_f32(-2160.0, 4320.0),
                    &env,
                ),
                4 => brain.end_drag_roam(&mut env),
                _ => brain.set_laser_active(rng.gen_range_usize(2) == 0, &mut env),
            }
        }

        let snap = InputSnapshot {
            mouse_dx: match rng.gen_range_usize(32) {
                0 => f32::NAN,
                1 => f32::INFINITY,
                _ => rng.range_f32(-500.0, 500.0),
            },
            mouse_dy: rng.range_f32(-500.0, 500.0),
            wake_action: rng.gen_range_usize(16) == 0,
            any_activity: rng.gen_range_usize(4) == 0,
            kpm: (rng.next_u64() % 600) as u32,
            had_keystroke: rng.gen_range_usize(8) == 0,
            ..InputSnapshot::default()
        };

        let frame = brain.tick(dt, &snap, &mut env);
        assert!(
            frame.roam_pos.0.is_finite() && frame.roam_pos.1.is_finite(),
            "non-finite roam_pos at step {step} (dt={dt}): {:?}",
            frame.roam_pos
        );
        assert!(
            frame.bubble_phase.is_finite(),
            "non-finite bubble_phase at step {step} (dt={dt}): {}",
            frame.bubble_phase
        );
    }
}

#[test]
fn config_toml_fuzz() {
    let mut rng = Rng::new(0x51C0_FF16_2026_0001);
    let keys = [
        "scale",
        "opacity",
        "idle_minutes",
        "pomodoro_focus_mins",
        "pomodoro_break_mins",
        "pomodoro_long_break_mins",
        "pomodoro_sessions_before_long_break",
        "turbo_typing_kpm_threshold",
        "gentle_nudge_minutes",
        "unknown_key",
        "custom_skin",
        "active_frame_pack",
        "pomodoro_stats_date",
        "schema_version",
    ];
    let values = [
        "0",
        "-1",
        "1",
        "999999999999",
        "9223372036854775807",
        "-9223372036854775808",
        "18446744073709551615",
        "0.0",
        "-0.5",
        "0.39",
        "0.59",
        "1.01",
        "1.51",
        "nan",
        "+nan",
        "-nan",
        "inf",
        "+inf",
        "-inf",
        "1e308",
        "-1e308",
        "true",
        "false",
        "\"\"",
        "\"../evil\"",
        "\"hello\\nworld\"",
        "\"unterminated",
        "[]",
        "{ a = 1 }",
        "[1, 2, \"x\"]",
        "2026-02-29",
    ];
    let garbage_chars: &[char] = &[
        '=', '[', ']', '{', '}', '"', '\'', '#', '\n', '\t', '\\', '.', ',', ':', '-', '_', 'x',
        '0', '9', 'é',
    ];

    let targeted = [
        "scale = nan\nopacity = inf\n",
        "scale = -inf\nopacity = -nan\n",
        "scale = 1e308\nopacity = -1e308\n",
        "scale = 0.0\nopacity = 0.0\n",
        "pomodoro_focus_mins = 0\npomodoro_break_mins = 99999\npomodoro_long_break_mins = 0\npomodoro_sessions_before_long_break = 999\n",
        "pomodoro_focus_mins = 4294967295\nunknown_nested = { foo = \"bar\" }\n",
    ];

    for i in 0..2_000usize {
        let input = if i < targeted.len() {
            targeted[i].to_string()
        } else if rng.gen_range_usize(4) == 0 {
            let len = rng.gen_range_usize(96);
            let mut s = String::with_capacity(len);
            for _ in 0..len {
                s.push(garbage_chars[rng.gen_range_usize(garbage_chars.len())]);
            }
            s
        } else {
            let lines = 1 + rng.gen_range_usize(8);
            let mut s = String::new();
            for _ in 0..lines {
                let k = keys[rng.gen_range_usize(keys.len())];
                let v = values[rng.gen_range_usize(values.len())];
                s.push_str(k);
                s.push_str(" = ");
                s.push_str(v);
                s.push('\n');
            }
            s
        };

        if let Ok(cfg) = Config::from_toml_str(&input) {
            assert!(
                cfg.scale.is_finite() && (0.6..=1.5).contains(&cfg.scale),
                "scale out of range for input {input:?}: {}",
                cfg.scale
            );
            assert!(
                cfg.opacity.is_finite() && (0.4..=1.0).contains(&cfg.opacity),
                "opacity out of range for input {input:?}: {}",
                cfg.opacity
            );
            assert!(
                (1..=120).contains(&cfg.pomodoro_focus_mins),
                "pomodoro_focus_mins out of range: {}",
                cfg.pomodoro_focus_mins
            );
            assert!(
                (1..=60).contains(&cfg.pomodoro_break_mins),
                "pomodoro_break_mins out of range: {}",
                cfg.pomodoro_break_mins
            );
            assert!(
                (1..=90).contains(&cfg.pomodoro_long_break_mins),
                "pomodoro_long_break_mins out of range: {}",
                cfg.pomodoro_long_break_mins
            );
            assert!(
                (1..=12).contains(&cfg.pomodoro_sessions_before_long_break),
                "pomodoro_sessions_before_long_break out of range: {}",
                cfg.pomodoro_sessions_before_long_break
            );
            assert!(
                (100..=500).contains(&cfg.turbo_typing_kpm_threshold),
                "turbo_typing_kpm_threshold out of range: {}",
                cfg.turbo_typing_kpm_threshold
            );
            assert!(
                (15..=180).contains(&cfg.gentle_nudge_minutes),
                "gentle_nudge_minutes out of range: {}",
                cfg.gentle_nudge_minutes
            );
        }
    }
}

#[test]
fn calendar_roundtrip_2000_2100() {
    let mut prev_days = None;
    let mut prev_weekday = None;

    for year in 2000..=2100u32 {
        let is_leap =
            (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
        if year == 2100 {
            assert!(!is_leap);
        }
        let feb_29 = format!("{year:04}-02-29");
        assert_eq!(
            parse_ymd_to_days(&feb_29).is_some(),
            is_leap,
            "leap-day mismatch for {feb_29}"
        );
        assert!(parse_ymd_to_days(&format!("{year:04}-02-30")).is_none());

        for month in 1..=12u32 {
            let max_day = match month {
                1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
                4 | 6 | 9 | 11 => 30,
                2 if is_leap => 29,
                2 => 28,
                _ => unreachable!(),
            };
            assert!(parse_ymd_to_days(&format!("{year:04}-{month:02}-00")).is_none());
            assert!(
                parse_ymd_to_days(&format!("{year:04}-{month:02}-{:02}", max_day + 1)).is_none()
            );

            for day in 1..=max_day {
                let ymd = format!("{year:04}-{month:02}-{day:02}");
                let days = parse_ymd_to_days(&ymd).expect("valid date must parse");
                assert_eq!(days_to_ymd(days), ymd, "round-trip mismatch for {ymd}");

                let wd = weekday_from_days(days);
                assert!(wd < 7, "weekday out of range for {ymd}: {wd}");
                if let (Some(pd), Some(pw)) = (prev_days, prev_weekday) {
                    assert_eq!(days, pd + 1, "non-contiguous day at {ymd}");
                    assert_eq!(wd, (pw + 1) % 7, "weekday step mismatch at {ymd}");
                }
                prev_days = Some(days);
                prev_weekday = Some(wd);
            }
        }
    }

    assert!(parse_ymd_to_days("2000-02-29").is_some());
    assert!(parse_ymd_to_days("2004-02-29").is_some());
    assert!(parse_ymd_to_days("2096-02-29").is_some());
    assert!(parse_ymd_to_days("2100-02-29").is_none());
}
