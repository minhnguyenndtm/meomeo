use super::*;

#[test]
fn legacy_toml_deserializes_with_v03_defaults() {
    let legacy = r#"
lang = "en"
scale = 1.25
idle_minutes = 5
skin = "orange"
"#;
    let cfg = Config::from_toml_str(legacy).expect("parse legacy config");
    assert_eq!(cfg.lang, Lang::En);
    assert!((cfg.scale - 1.25).abs() < f32::EPSILON);
    assert_eq!(cfg.idle_minutes, 5);
    assert_eq!(cfg.skin, SkinId::Orange);
    assert!(!cfg.auto_hide_fullscreen);
    assert!((cfg.opacity - 1.0).abs() < f32::EPSILON);
    assert!(cfg.show_key_popups);
    assert!(!cfg.show_kpm_badge);
    assert_eq!(cfg.keyboard_theme, KeyboardTheme::Dark);
    assert_eq!(cfg.rgb_led_mode, RgbLedMode::RainbowWave);
    assert!(!cfg.desk_flip_horizontal);
    assert!(cfg.rgb_keyboard_pulse.is_none());
    assert_eq!(cfg.hotkeys, HotkeyConfig::default());
    assert!(cfg.desk_pos_by_display.is_empty());
    assert!(!cfg.sync_system_audio);
    assert_eq!(cfg.audio_sync_mode, AudioSyncMode::Off);
    assert!(cfg.audio_reactive_visuals);
    assert_eq!(cfg.pomodoro_focus_mins, 25);
    assert_eq!(cfg.pomodoro_break_mins, 5);
    assert_eq!(cfg.pomodoro_long_break_mins, 15);
    assert_eq!(cfg.pomodoro_sessions_before_long_break, 4);
    assert!(cfg.pomodoro_auto_repeat);
    assert!(cfg.pomodoro_sound_enabled);
    assert!(cfg.custom_skin.is_none());
}

#[test]
fn legacy_sync_system_audio_migrates_to_any_audio_without_overriding_explicit_mode() {
    let v05_toml = r#"
sync_system_audio = true
"#;
    let cfg = Config::from_toml_str(v05_toml).expect("parse v0.5.0 config");
    assert_eq!(cfg.audio_sync_mode, AudioSyncMode::AnyAudio);
    assert!(!cfg.sync_system_audio);
    let serialized = cfg.to_toml_string().expect("serialize");
    assert!(!serialized.contains("sync_system_audio"));

    let explicit_toml = r#"
sync_system_audio = true
audio_sync_mode = "media_only"
"#;
    let cfg_explicit = Config::from_toml_str(explicit_toml).expect("parse explicit mode");
    assert_eq!(cfg_explicit.audio_sync_mode, AudioSyncMode::MediaOnly);
    assert!(!cfg_explicit.sync_system_audio);
}

#[test]
fn pomodoro_daily_stats_reset_on_new_date() {
    let mut cfg = Config {
        pomodoro_stats_date: "2026-12-08".to_string(),
        pomodoro_completed_today: 3,
        pomodoro_focus_mins_today: 75,
        pomodoro_history: vec![PomodoroDayRecord {
            date: "2026-12-08".to_string(),
            sessions: 3,
            focus_minutes: 75,
        }],
        ..Config::default()
    };
    assert!(!cfg.sync_pomodoro_stats_date("2026-12-08"));
    assert_eq!(cfg.pomodoro_completed_today, 3);

    assert!(cfg.sync_pomodoro_stats_date("2026-12-09"));
    assert_eq!(cfg.pomodoro_stats_date, "2026-12-09");
    assert_eq!(cfg.pomodoro_completed_today, 0);
    assert_eq!(cfg.pomodoro_focus_mins_today, 0);

    cfg.record_pomodoro_focus_complete("2026-12-09", 25);
    assert_eq!(cfg.pomodoro_completed_today, 1);
    assert_eq!(cfg.pomodoro_focus_mins_today, 25);
}

#[test]
fn custom_palette_parses_from_toml() {
    let toml_str = r#"
outline = [10, 12, 16]
fur_dark = [40, 20, 60]
fur_mid = [90, 50, 130]
fur_light = [160, 120, 200]
eye_dark = [20, 60, 60]
eye_mid = [60, 180, 170]
eye_bright = [140, 240, 230]
"#;
    let pal = CustomPalette::from_toml_str(toml_str).expect("parse custom palette");
    assert_eq!(pal.fur_mid, [90, 50, 130]);
    assert_eq!(pal.eye_bright, [140, 240, 230]);
}

#[test]
fn sanitize_clamps_invalid_values_and_rejects_bad_custom_skin_names() {
    let mut cfg = Config {
        scale: f32::NAN,
        opacity: -2.0,
        idle_minutes: 99_999,
        pomodoro_focus_mins: 0,
        pomodoro_break_mins: 999,
        pomodoro_long_break_mins: 999,
        pomodoro_sessions_before_long_break: 0,
        pomodoro_stats_date: " 2026-12-09 ".to_string(),
        custom_skin: Some("../secret".to_string()),
        ..Config::default()
    };
    cfg.sanitize();
    assert!((cfg.scale - 1.0).abs() < f32::EPSILON);
    assert!((cfg.opacity - 0.4).abs() < f32::EPSILON);
    assert_eq!(cfg.idle_minutes, 1440);
    assert_eq!(cfg.pomodoro_focus_mins, 1);
    assert_eq!(cfg.pomodoro_break_mins, 60);
    assert_eq!(cfg.pomodoro_long_break_mins, 90);
    assert_eq!(cfg.pomodoro_sessions_before_long_break, 1);
    assert_eq!(cfg.pomodoro_stats_date, "2026-12-09");
    assert!(cfg.custom_skin.is_none());

    let mut ok_cfg = Config {
        custom_skin: Some("  pastel_cat  ".to_string()),
        ..Config::default()
    };
    ok_cfg.sanitize();
    assert_eq!(ok_cfg.custom_skin.as_deref(), Some("pastel_cat"));
}

#[test]
fn load_custom_skins_skips_corrupt_files_and_caps_at_limit() {
    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(1);
    let dir = std::env::temp_dir().join(format!("meomeo_skins_test_{uniq}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp skins dir");

    fs::write(dir.join("broken.toml"), "not valid = [toml").expect("write broken");
    fs::write(dir.join("ignored.txt"), "outline = [1, 2, 3]").expect("write txt");

    let valid_toml = r#"
outline = [10, 12, 16]
fur_dark = [40, 20, 60]
fur_mid = [90, 50, 130]
fur_light = [160, 120, 200]
eye_dark = [20, 60, 60]
eye_mid = [60, 180, 170]
eye_bright = [140, 240, 230]
"#;
    fs::write(dir.join("_template.toml"), valid_toml).expect("write template");
    for i in 0..20 {
        fs::write(dir.join(format!("skin_{i:02}.toml")), valid_toml).expect("write skin");
    }

    let loaded = load_custom_skins_from_dir(&dir);
    assert_eq!(loaded.len(), MAX_CUSTOM_SKINS);
    assert_eq!(loaded[0].0, "skin_00");
    assert_eq!(loaded[15].0, "skin_15");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pomodoro_streak_tracks_consecutive_days_resets_on_gap_and_survives_clock_rollback() {
    let mut cfg = Config::default();

    // First session ever -> streak 1, best 1
    cfg.record_pomodoro_focus_complete("2026-12-08", 25);
    assert_eq!(cfg.pomodoro_current_streak, 1);
    assert_eq!(cfg.pomodoro_best_streak, 1);
    assert_eq!(cfg.pomodoro_last_streak_date, "2026-12-08");

    // Multiple sessions same day -> streak stays 1
    cfg.record_pomodoro_focus_complete("2026-12-08", 25);
    assert_eq!(cfg.pomodoro_current_streak, 1);
    assert_eq!(cfg.pomodoro_best_streak, 1);
    assert_eq!(cfg.pomodoro_completed_today, 2);

    // Next consecutive day -> streak 2, best 2
    cfg.record_pomodoro_focus_complete("2026-12-09", 25);
    assert_eq!(cfg.pomodoro_current_streak, 2);
    assert_eq!(cfg.pomodoro_best_streak, 2);

    // Clock rolled backward -> does not reset current streak
    let _ = cfg.sync_pomodoro_stats_date("2026-12-07");
    assert_eq!(cfg.pomodoro_current_streak, 2);

    // Skip a day (diff == 2 from 2026-12-09 to 2026-12-11) -> current resets to 0, best preserved
    assert!(cfg.sync_pomodoro_stats_date("2026-12-11"));
    assert_eq!(cfg.pomodoro_current_streak, 0);
    assert_eq!(cfg.pomodoro_best_streak, 2);

    // Completing a session after gap starts new streak at 1 while best stays 2
    cfg.record_pomodoro_focus_complete("2026-12-11", 25);
    assert_eq!(cfg.pomodoro_current_streak, 1);
    assert_eq!(cfg.pomodoro_best_streak, 2);
}

#[test]
fn v06_toml_deserializes_with_v07_defaults() {
    let v06_toml = r#"
lang = "en"
audio_sync_mode = "media_only"
pomodoro_focus_mins = 50
"#;
    let cfg = Config::from_toml_str(v06_toml).expect("parse v0.6.0 config");
    assert_eq!(cfg.audio_sync_mode, AudioSyncMode::MediaOnly);
    assert_eq!(cfg.audio_beat_sensitivity, BeatSensitivity::Normal);
    assert_eq!(cfg.pomodoro_current_streak, 0);
    assert_eq!(cfg.pomodoro_best_streak, 0);
    assert!(cfg.pomodoro_last_streak_date.is_empty());
}

#[test]
fn v07_toml_deserializes_with_v08_defaults() {
    let v07_toml = r#"
lang = "vi"
audio_sync_mode = "any_audio"
audio_beat_sensitivity = "high"
pomodoro_current_streak = 3
"#;
    let cfg = Config::from_toml_str(v07_toml).expect("parse v0.7.0 config");
    assert!(cfg.roam_window_perching);
    assert!(cfg.petting_enabled);
    assert!(!cfg.petting_sound_enabled);
    assert!(cfg.turbo_typing_enabled);
    assert_eq!(cfg.turbo_typing_kpm_threshold, 200);
}

#[test]
fn sanitize_clamps_turbo_kpm_threshold() {
    let mut low = Config {
        turbo_typing_kpm_threshold: 50,
        ..Config::default()
    };
    low.sanitize();
    assert_eq!(low.turbo_typing_kpm_threshold, 100);

    let mut high = Config {
        turbo_typing_kpm_threshold: 999,
        ..Config::default()
    };
    high.sanitize();
    assert_eq!(high.turbo_typing_kpm_threshold, 500);
}

#[test]
fn legacy_rgb_keyboard_pulse_migrates_to_rgb_led_mode_and_omits_legacy_flag() {
    let off_toml = r#"
rgb_keyboard_pulse = false
"#;
    let cfg_off = Config::from_toml_str(off_toml).expect("parse legacy rgb=false");
    assert_eq!(cfg_off.rgb_led_mode, RgbLedMode::Off);
    assert!(cfg_off.rgb_keyboard_pulse.is_none());
    let ser_off = cfg_off.to_toml_string().expect("serialize");
    assert!(!ser_off.contains("rgb_keyboard_pulse"));

    let on_toml = r#"
rgb_keyboard_pulse = true
"#;
    let cfg_on = Config::from_toml_str(on_toml).expect("parse legacy rgb=true");
    assert_eq!(cfg_on.rgb_led_mode, RgbLedMode::RainbowWave);
    assert!(cfg_on.rgb_keyboard_pulse.is_none());
}

#[test]
fn v08_toml_deserializes_with_v09_defaults() {
    let v08_toml = r#"
lang = "en"
roam_window_perching = true
turbo_typing_kpm_threshold = 220
"#;
    let cfg = Config::from_toml_str(v08_toml).expect("parse v0.8.0 config");
    assert_eq!(cfg.keyboard_theme, KeyboardTheme::Dark);
    assert_eq!(cfg.rgb_led_mode, RgbLedMode::RainbowWave);
    assert!(!cfg.desk_flip_horizontal);
    assert_eq!(cfg.hotkeys, HotkeyConfig::default());
    assert!(cfg.desk_pos_by_display.is_empty());
}

#[test]
fn hotkey_binding_validation_formatting_and_deduplication() {
    assert!(!HotkeyBinding {
        modifiers: 0,
        vk: 0x4D
    }
    .is_valid());
    assert!(!HotkeyBinding {
        modifiers: HotkeyBinding::MOD_CTRL,
        vk: 0x11
    }
    .is_valid());
    assert!(!HotkeyBinding {
        modifiers: HotkeyBinding::MOD_CTRL,
        vk: 0x1B
    }
    .is_valid());

    let b = HotkeyBinding {
        modifiers: HotkeyBinding::MOD_CTRL | HotkeyBinding::MOD_ALT | HotkeyBinding::MOD_SHIFT,
        vk: 0x4D,
    };
    assert!(b.is_valid());
    assert_eq!(b.format_label(), "Ctrl + Alt + Shift + M");

    let dup = HotkeyBinding {
        modifiers: HotkeyBinding::MOD_CTRL | HotkeyBinding::MOD_SHIFT,
        vk: 0x78, // F9
    };
    assert_eq!(dup.format_label(), "Ctrl + Shift + F9");

    let mut cfg = Config::default();
    cfg.hotkeys.toggle_click_through = Some(dup);
    cfg.hotkeys.pomodoro_start_pause = Some(dup);
    cfg.hotkeys.toggle_desk_roam = Some(HotkeyBinding {
        modifiers: 0,
        vk: 0x41,
    });
    cfg.sanitize();
    assert_eq!(cfg.hotkeys.toggle_click_through, Some(dup));
    assert_eq!(cfg.hotkeys.pomodoro_start_pause, None);
    assert_eq!(cfg.hotkeys.toggle_desk_roam, None);
}

#[test]
fn desk_pos_by_display_is_capped_at_sixteen_entries() {
    let mut cfg = Config::default();
    for i in 0..24 {
        cfg.desk_pos_by_display
            .insert(format!("topo_{i:02}"), ScreenPos { x: i * 10, y: 20 });
    }
    cfg.sanitize();
    assert_eq!(cfg.desk_pos_by_display.len(), 16);
}

#[test]
fn test_config_v050_to_v090_migration() {
    let old_toml = r#"
rgb_keyboard_pulse = false
sync_system_audio = true
"#;
    let cfg = Config::from_toml_str(old_toml).expect("parse v0.5.0/v0.8.0 config");
    assert_eq!(cfg.rgb_led_mode, RgbLedMode::Off);
    assert!(cfg.rgb_keyboard_pulse.is_none());
    assert_eq!(cfg.audio_sync_mode, AudioSyncMode::AnyAudio);
    assert_eq!(cfg.keyboard_theme, KeyboardTheme::Dark);
    assert!(!cfg.desk_flip_horizontal);
    assert_eq!(
        cfg.hotkeys.toggle_click_through,
        Some(HotkeyBinding {
            modifiers: 0x0007,
            vk: 0x4D,
        })
    );
    assert!(cfg.hotkeys.pomodoro_start_pause.is_none());
    assert!(cfg.hotkeys.toggle_desk_roam.is_none());
    assert!(cfg.hotkeys.toggle_laser_pointer.is_none());
}

#[test]
fn test_config_rgb_pulse_true_migrates_rainbow() {
    let old_toml = r#"
rgb_keyboard_pulse = true
"#;
    let cfg = Config::from_toml_str(old_toml).expect("parse legacy pulse=true");
    assert_eq!(cfg.rgb_led_mode, RgbLedMode::RainbowWave);
    assert!(cfg.rgb_keyboard_pulse.is_none());
}

#[test]
fn test_static_led_accent_all_skins_and_custom() {
    let built_ins = [
        SkinId::Black,
        SkinId::Orange,
        SkinId::White,
        SkinId::Grey,
        SkinId::Tuxedo,
        SkinId::Siamese,
        SkinId::Calico,
    ];
    for skin in built_ins {
        let c1 = skin_static_accent(skin, None);
        let c2 = skin_static_accent(skin, None);
        assert_eq!(c1, c2);
        assert_ne!(c1, [0, 0, 0]);
    }

    let dark_custom = CustomPalette {
        outline: [5, 5, 5],
        fur_dark: [10, 10, 10],
        fur_mid: [20, 20, 20],
        fur_light: [30, 30, 30],
        eye_dark: [0, 0, 0],
        eye_mid: [5, 5, 5],
        eye_bright: [10, 10, 10],
    };
    let fallback = skin_static_accent(SkinId::Black, Some(&dark_custom));
    assert_eq!(fallback, [72, 212, 248]);
    assert_ne!(fallback, [0, 0, 0]);

    let bright_custom = CustomPalette {
        eye_bright: [250, 120, 180],
        ..dark_custom
    };
    assert_eq!(
        skin_static_accent(SkinId::Black, Some(&bright_custom)),
        [250, 120, 180]
    );
}

#[test]
fn test_hotkey_validation_rules() {
    // (1) Modifier-only Ctrl+Shift
    assert!(!HotkeyBinding {
        modifiers: HotkeyBinding::MOD_CTRL | HotkeyBinding::MOD_SHIFT,
        vk: 0x11,
    }
    .is_valid());
    // (2) Single key M without modifier
    assert!(!HotkeyBinding {
        modifiers: 0,
        vk: 0x4D,
    }
    .is_valid());
    // (3) Esc
    assert!(!HotkeyBinding {
        modifiers: HotkeyBinding::MOD_CTRL,
        vk: 0x1B,
    }
    .is_valid());
    // (4) Ctrl+Alt+Shift+M
    let valid = HotkeyBinding {
        modifiers: HotkeyBinding::MOD_CTRL | HotkeyBinding::MOD_ALT | HotkeyBinding::MOD_SHIFT,
        vk: 0x4D,
    };
    assert!(valid.is_valid());
    assert_eq!(valid.format_label(), "Ctrl + Alt + Shift + M");
}

#[test]
fn test_hotkey_internal_conflict_detection() {
    let ctrl_alt_p = HotkeyBinding {
        modifiers: HotkeyBinding::MOD_CTRL | HotkeyBinding::MOD_ALT,
        vk: 0x50,
    };
    let mut cfg = Config::default();
    cfg.hotkeys.pomodoro_start_pause = Some(ctrl_alt_p);
    cfg.hotkeys.toggle_desk_roam = Some(ctrl_alt_p);

    assert_eq!(
        cfg.hotkeys
            .find_duplicate(HotkeyAction::ToggleDeskRoam, ctrl_alt_p),
        Some(HotkeyAction::PomodoroStartPause)
    );

    cfg.sanitize();
    assert_eq!(cfg.hotkeys.pomodoro_start_pause, Some(ctrl_alt_p));
    assert_eq!(cfg.hotkeys.toggle_desk_roam, None);
}

#[test]
fn test_display_topology_hash_order_invariant() {
    let m1 = (0, 0, 1920, 1080, 0, 0, 1920, 1040, true);
    let m2 = (1920, 0, 3840, 1080, 1920, 0, 3840, 1040, false);

    let h1 = hash_display_topology(&[m1, m2]);
    let h2 = hash_display_topology(&[m2, m1]);
    assert_eq!(h1, h2);
    assert_eq!(h1.len(), 16);

    let m2_changed = (1920, 0, 4480, 1440, 1920, 0, 4480, 1400, false);
    assert_ne!(h1, hash_display_topology(&[m1, m2_changed]));
}

#[test]
fn test_display_pos_map_cap_limit() {
    let mut cfg = Config::default();
    for i in 0..25 {
        cfg.desk_pos_by_display
            .insert(format!("display_{i:02}"), ScreenPos { x: i * 15, y: 40 });
    }
    cfg.sanitize();
    assert!(cfg.desk_pos_by_display.len() <= 16);
}

#[test]
fn config_v090_backward_compat() {
    let v090 = r#"
lang = "en"
scale = 1.0
keyboard_theme = "pastel"
rgb_led_mode = "breathing"
desk_flip_horizontal = true
gentle_nudge_minutes = 999
"#;
    let cfg = Config::from_toml_str(v090).expect("parse v0.9.0 config");
    assert!(cfg.daily_rhythm_enabled);
    assert!(cfg.gentle_nudge_enabled);
    assert_eq!(cfg.gentle_nudge_minutes, 180);
    assert!(cfg.pomodoro_history.is_empty());

    let mut low_cfg = Config {
        gentle_nudge_minutes: 3,
        ..Config::default()
    };
    low_cfg.sanitize();
    assert_eq!(low_cfg.gentle_nudge_minutes, 15);
}

#[test]
fn pack2_enum_roundtrip() {
    let cfg = Config {
        head_accessory: HeadAccessory::Crown,
        desk_prop: DeskProp::DeskLamp,
        ..Config::default()
    };
    let toml_str = cfg.to_toml_string().expect("serialize lamp");
    let parsed = Config::from_toml_str(&toml_str).expect("deserialize lamp");
    assert_eq!(parsed.head_accessory, HeadAccessory::Crown);
    assert_eq!(parsed.desk_prop, DeskProp::DeskLamp);

    let cfg_cactus = Config {
        desk_prop: DeskProp::Cactus,
        ..Config::default()
    };
    let parsed_cactus =
        Config::from_toml_str(&cfg_cactus.to_toml_string().expect("serialize cactus"))
            .expect("deserialize cactus");
    assert_eq!(parsed_cactus.desk_prop, DeskProp::Cactus);
}

#[test]
fn pomodoro_7day_history_rolling() {
    let mut cfg = Config::default();
    // 8 consecutive days -> keeps only latest 7
    for day in 2..=9 {
        let ymd = format!("2026-12-{day:02}");
        cfg.record_pomodoro_focus_complete(&ymd, 25);
    }
    assert_eq!(cfg.pomodoro_history.len(), 7);
    assert_eq!(cfg.pomodoro_history[0].date, "2026-12-03");
    assert_eq!(cfg.pomodoro_history[6].date, "2026-12-09");

    // Clock rollback must NOT delete history
    let _ = cfg.sync_pomodoro_stats_date("2026-12-01");
    assert_eq!(cfg.pomodoro_history.len(), 7);

    // One-time migration from legacy today stats when pomodoro_history is empty
    let mut legacy_cfg = Config {
        pomodoro_stats_date: "2026-12-09".to_string(),
        pomodoro_completed_today: 3,
        pomodoro_focus_mins_today: 75,
        pomodoro_history: Vec::new(),
        ..Config::default()
    };
    assert!(legacy_cfg.sync_pomodoro_stats_date("2026-12-09"));
    assert_eq!(legacy_cfg.pomodoro_history.len(), 1);
    assert_eq!(legacy_cfg.pomodoro_history[0].sessions, 3);
    assert_eq!(legacy_cfg.pomodoro_history[0].focus_minutes, 75);
}

#[test]
fn test_polish_config_defaults_and_migration() {
    let legacy = r#"
lang = "vi"
scale = 1.0
"#;
    let parsed_legacy = Config::from_toml_str(legacy).expect("parse legacy config");
    assert_eq!(parsed_legacy.schema_version, CONFIG_SCHEMA_VERSION);
    assert!(!parsed_legacy.mute_all_sounds);
    assert!(!parsed_legacy.first_run_seen);

    let mut zero_schema = Config {
        schema_version: 0,
        mute_all_sounds: true,
        first_run_seen: true,
        ..Config::default()
    };
    zero_schema.sanitize();
    assert_eq!(zero_schema.schema_version, CONFIG_SCHEMA_VERSION);

    let serialized = zero_schema.to_toml_string().expect("serialize polish cfg");
    let roundtrip = Config::from_toml_str(&serialized).expect("roundtrip polish cfg");
    assert_eq!(roundtrip.schema_version, CONFIG_SCHEMA_VERSION);
    assert!(roundtrip.mute_all_sounds);
    assert!(roundtrip.first_run_seen);
}

#[test]
fn record_pomodoro_focus_complete_does_not_mutate_turbo_kpm_threshold() {
    let mut cfg = Config {
        turbo_typing_kpm_threshold: 42,
        ..Config::default()
    };
    cfg.record_pomodoro_focus_complete("2026-12-13", 25);
    assert_eq!(cfg.turbo_typing_kpm_threshold, 42);
}

#[test]
fn validate_custom_skin_name_enforces_rules_and_limits() {
    let existing = vec!["Sakura".to_string(), "Mint".to_string()];

    assert_eq!(
        validate_custom_skin_name("   ", &existing),
        Err(SkinNameError::Empty)
    );
    assert_eq!(
        validate_custom_skin_name("_template", &existing),
        Err(SkinNameError::StartsWithUnderscore)
    );
    assert_eq!(
        validate_custom_skin_name("../evil", &existing),
        Err(SkinNameError::PathTraversal)
    );
    for bad in [
        "a/b", "a\\b", "a:b", "a*b", "a?b", "a\"b", "a<b", "a>b", "a|b", "bad.",
    ] {
        assert_eq!(
            validate_custom_skin_name(bad, &existing),
            Err(SkinNameError::InvalidChars),
            "expected InvalidChars for {bad}"
        );
    }
    for dev in ["CON", "nul", "com1", "Lpt9.toml"] {
        assert_eq!(
            validate_custom_skin_name(dev, &existing),
            Err(SkinNameError::ReservedDeviceName),
            "expected ReservedDeviceName for {dev}"
        );
    }
    assert_eq!(
        validate_custom_skin_name("sakura", &existing),
        Err(SkinNameError::DuplicateName)
    );
    assert_eq!(
        validate_custom_skin_name("Calico", &existing),
        Err(SkinNameError::DuplicateName)
    );
    assert_eq!(
        validate_custom_skin_name(&"a".repeat(33), &existing),
        Err(SkinNameError::TooLong)
    );

    let full: Vec<String> = (0..MAX_CUSTOM_SKINS).map(|i| format!("skin_{i}")).collect();
    assert_eq!(
        validate_custom_skin_name("brand_new", &full),
        Err(SkinNameError::TooManySkins)
    );

    assert_eq!(
        validate_custom_skin_name("  mocha_cat  ", &existing),
        Ok("mocha_cat".to_string())
    );
}

#[test]
fn custom_palette_rgb_array_and_toml_roundtrip() {
    let mut pal = palette_for_skin(SkinId::Orange, None);
    assert_eq!(pal.as_rgb_array()[1], [194, 96, 36]);
    assert_eq!(pal.as_rgb_array()[6], [142, 232, 128]);
    pal.set_color_at(0, [1, 2, 3]);
    pal.set_color_at(6, [4, 5, 6]);
    pal.set_color_at(99, [9, 9, 9]);
    let toml_str = pal.to_toml_string().expect("serialize palette");
    let parsed = CustomPalette::from_toml_str(&toml_str).expect("roundtrip palette");
    assert_eq!(parsed, pal);
    assert_eq!(
        palette_for_skin(SkinId::Black, Some(&parsed)).eye_bright,
        [4, 5, 6]
    );
}

#[test]
fn frame_pack_manifest_and_config_backward_compat() {
    let old_toml = r#"
lang = "en"
skin = "calico"
"#;
    let cfg = Config::from_toml_str(old_toml).expect("parse v1.1.0 config");
    assert_eq!(cfg.active_frame_pack, None);

    let manifest = FramePackManifest {
        id: "my_pack".to_string(),
        name: "My Pack".to_string(),
        has_desk: true,
        has_roam: false,
        has_desk_away: true,
        desk_smooth: false,
        desk_accessories: vec![FramePackAccessory {
            id: "glasses".to_string(),
            name: "Glasses".to_string(),
            file: "acc_glasses.png".to_string(),
            enabled: true,
        }],
        roam_accessories: Vec::new(),
    };
    assert_eq!(manifest.desk_rows(), DESK_PACK_ROWS);
    assert_eq!(manifest.desk_cells(), DESK_PACK_CELLS);
    let toml_str = manifest.to_toml_string().expect("serialize manifest");
    let parsed =
        FramePackManifest::from_toml_str("my_pack".to_string(), &toml_str).expect("roundtrip");
    assert_eq!(parsed, manifest);

    let prompt_std = frame_pack_prompt_spec(Some(FramePackMode::Desk), false);
    assert!(prompt_std.contains("750x360"));
    assert!(!prompt_std.contains("15 HALF-BLINK"));
    let prompt_smooth = frame_pack_prompt_spec(Some(FramePackMode::Desk), true);
    assert!(prompt_smooth.contains("750x480"));
    assert!(prompt_smooth.contains("15 HALF-BLINK"));
    assert!(prompt_smooth.contains("19 MUSIC-MID"));
    let prompt_all = frame_pack_prompt_spec(None, true);
    assert!(prompt_all.contains("504x384"));
    assert!(prompt_all.contains("750x480"));

    let (id, name) = validate_and_slugify_pack_name("Mèo Mướp!", &[], &[]).expect("slugify");
    assert!(!id.is_empty());
    assert!(is_safe_single_segment(&id));
    assert_eq!(name, "Mèo Mướp!");
}

#[test]
fn frame_pack_prompt_spec_v2_sections_constraints_and_honesty() {
    let divider = "=== APP NOTES (DO NOT PASTE TO AI) ===";
    let desk_std = frame_pack_prompt_spec(Some(FramePackMode::Desk), false);
    let desk_smooth = frame_pack_prompt_spec(Some(FramePackMode::Desk), true);
    let roam = frame_pack_prompt_spec(Some(FramePackMode::Roam), false);
    let both = frame_pack_prompt_spec(None, true);

    for (name, spec) in [
        ("desk_std", &desk_std),
        ("desk_smooth", &desk_smooth),
        ("roam", &roam),
        ("both", &both),
    ] {
        let (body, app_notes) = spec
            .split_once(divider)
            .unwrap_or_else(|| panic!("{name} missing APP NOTES divider"));
        assert!(
            body.contains("NO text, NO numbers, NO cell labels, NO borders/frames"),
            "{name} missing AI no-text constraint"
        );
        assert!(
            body.contains("NO fake checkerboard pattern"),
            "{name} missing fake checkerboard ban"
        );
        assert!(
            body.contains("NO ambient color bounce"),
            "{name} missing ambient bounce ban"
        );
        assert!(
            body.contains("00 IDLE") && body.contains("3x2") && body.contains("2x2"),
            "{name} missing chunked workflow"
        );
        assert!(
            body.contains("#00FF00") && body.contains("#FF00FF") && body.contains("#0000FF"),
            "{name} missing chroma key guidance"
        );
        assert!(
            body.contains("Exact 2x/4x sheets") && body.contains("preserve source resolution"),
            "{name} must document HiDPI 2x/4x preservation"
        );
        assert!(
            body.contains("Cross-sheet consistency lock"),
            "{name} missing cross-sheet lock"
        );
        assert!(
            !body.contains("8 MiB")
                && !body.contains("16,777,216")
                && !body.contains("Custom Accessories")
                && !body.contains("Smooth 5x4 Tip"),
            "{name} leaked app notes above divider"
        );
        assert!(
            app_notes.contains("8 MiB")
                && app_notes.contains("4096x4096")
                && app_notes.contains("16,777,216")
                && app_notes.contains("Custom Accessories"),
            "{name} missing file/accessory details in APP NOTES"
        );
    }

    assert!(desk_std.contains("Smooth 5x4 Tip"));
    assert!(!desk_smooth.contains("Smooth 5x4 Tip"));
    assert!(!roam.contains("Smooth 5x4 Tip"));
    assert!(!both.contains("Smooth 5x4 Tip"));

    // Desk-specific constraints
    assert!(desk_std.contains("strictly inside each cell, zero clipping"));
    assert!(desk_std.contains("desk & keyboard LOCKED"));
    assert!(desk_std.contains("both paws raised/tensed above keyboard"));
    assert!(desk_std.contains("NO detached speech bubbles, KPM text, or HUD"));

    // Roam physics, mirror, scruff honesty, and multi-frame beats
    assert!(roam.contains("ONLY for grounded frames"));
    assert!(roam.contains("19 JUMP1 is mid-air"));
    assert!(roam.contains("NOT standing on Y=84"));
    assert!(roam.contains("X=42, Y=20 ± 4 px"));
    assert!(roam.contains("auto-snaps the cursor to this scruff point on drag start"));
    assert!(roam.contains("flat top-down studio lighting"));
    assert!(roam.contains("Biped 3-3 cycle") && roam.contains("Quadruped diagonal-pair cycle"));
    assert!(roam.contains("06 raise paw -> 07 lick paw -> 08 wipe face/ear -> 09 lower paw"));
    assert!(roam.contains("21 low crouch coil -> 22 forward lunge right -> 23 landing pounce"));

    assert!(
        both.len() < 12_000,
        "combined prompt length {} exceeds safe Win32 Edit budget",
        both.len()
    );
}
