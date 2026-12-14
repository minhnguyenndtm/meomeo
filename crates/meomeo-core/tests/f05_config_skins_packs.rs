//! F05 — Config, migration/sanitize, skins, palettes, hotkeys and frame packs.

use meomeo_core::{
    builtin_palette, frame_pack_prompt_spec, hash_display_topology, is_safe_single_segment,
    load_custom_skins_from_dir, palette_for_skin, skin_static_accent,
    validate_and_slugify_pack_name, validate_custom_skin_name, Config, CustomPalette,
    FramePackManifest, FramePackMode, HotkeyAction, HotkeyBinding, HotkeyConfig, MonitorGeometry,
    SkinId, SkinNameError, CONFIG_SCHEMA_VERSION, MAX_CUSTOM_SKINS, MAX_FRAME_PACKS,
};

fn palette() -> CustomPalette {
    CustomPalette {
        outline: [1, 2, 3],
        fur_dark: [4, 5, 6],
        fur_mid: [7, 8, 9],
        fur_light: [10, 11, 12],
        eye_dark: [13, 14, 15],
        eye_mid: [16, 17, 18],
        eye_bright: [19, 20, 21],
    }
}

const PALETTE_TOML: &str = r#"
outline = [1, 2, 3]
fur_dark = [4, 5, 6]
fur_mid = [7, 8, 9]
fur_light = [10, 11, 12]
eye_dark = [13, 14, 15]
eye_mid = [16, 17, 18]
eye_bright = [19, 20, 21]
"#;

// ------------------------------------------------------------------ sanitize

#[test]
fn sanitize_clamps_scale_and_opacity() {
    let mut cfg = Config {
        scale: -5.0,
        opacity: 0.0,
        ..Config::default()
    };
    cfg.sanitize();
    assert_eq!(cfg.scale, 0.6);
    assert_eq!(cfg.opacity, 0.4);

    cfg.scale = 99.0;
    cfg.opacity = 7.5;
    cfg.sanitize();
    assert_eq!(cfg.scale, 1.5);
    assert_eq!(cfg.opacity, 1.0);

    cfg.scale = f32::NAN;
    cfg.opacity = f32::INFINITY;
    cfg.sanitize();
    assert_eq!(cfg.scale, 1.0, "non-finite scale falls back to 1.0");
    assert_eq!(cfg.opacity, 1.0, "non-finite opacity falls back to 1.0");
}

#[test]
fn sanitize_clamps_every_bounded_range() {
    let mut cfg = Config {
        idle_minutes: 100_000,
        turbo_typing_kpm_threshold: 0,
        gentle_nudge_minutes: 1,
        pomodoro_focus_mins: 0,
        pomodoro_break_mins: 0,
        pomodoro_long_break_mins: 999,
        pomodoro_sessions_before_long_break: 0,
        ..Config::default()
    };
    cfg.sanitize();
    assert_eq!(cfg.idle_minutes, 1440);
    assert_eq!(cfg.turbo_typing_kpm_threshold, 100);
    assert_eq!(cfg.gentle_nudge_minutes, 15);
    assert_eq!(cfg.pomodoro_focus_mins, 1);
    assert_eq!(cfg.pomodoro_break_mins, 1);
    assert_eq!(cfg.pomodoro_long_break_mins, 90);
    assert_eq!(cfg.pomodoro_sessions_before_long_break, 1);

    cfg.turbo_typing_kpm_threshold = 9_999;
    cfg.gentle_nudge_minutes = 9_999;
    cfg.pomodoro_focus_mins = 9_999;
    cfg.pomodoro_break_mins = 9_999;
    cfg.pomodoro_sessions_before_long_break = 9_999;
    cfg.sanitize();
    assert_eq!(cfg.turbo_typing_kpm_threshold, 500);
    assert_eq!(cfg.gentle_nudge_minutes, 180);
    assert_eq!(cfg.pomodoro_focus_mins, 120);
    assert_eq!(cfg.pomodoro_break_mins, 60);
    assert_eq!(cfg.pomodoro_sessions_before_long_break, 12);
}

#[test]
fn sanitize_upgrades_a_legacy_schema_version() {
    let mut cfg = Config {
        schema_version: 0,
        ..Config::default()
    };
    cfg.sanitize();
    assert_eq!(cfg.schema_version, CONFIG_SCHEMA_VERSION);
    assert_eq!(CONFIG_SCHEMA_VERSION, 1);

    // A future version is left alone so a newer build does not downgrade it.
    let mut newer = Config {
        schema_version: 99,
        ..Config::default()
    };
    newer.sanitize();
    assert_eq!(newer.schema_version, 99);
}

#[test]
fn sanitize_normalizes_and_dedupes_hotkeys() {
    let mut cfg = Config::default();
    cfg.hotkeys.set(
        HotkeyAction::ToggleClickThrough,
        Some(HotkeyBinding {
            modifiers: 0xFFFF_FFFF,
            vk: 0x41,
        }),
    );
    cfg.sanitize();
    let kept = cfg
        .hotkeys
        .get(HotkeyAction::ToggleClickThrough)
        .expect("valid binding survives");
    assert_eq!(
        kept.modifiers,
        HotkeyBinding::MOD_MASK,
        "modifiers are masked"
    );
    assert_eq!(kept.vk, 0x41);

    // Duplicates collapse onto the first action in declaration order.
    let mut dup = Config::default();
    let shared = HotkeyBinding {
        modifiers: HotkeyBinding::MOD_CTRL | HotkeyBinding::MOD_ALT,
        vk: 0x4D,
    };
    dup.hotkeys = HotkeyConfig {
        toggle_click_through: Some(shared),
        pomodoro_start_pause: Some(shared),
        toggle_desk_roam: None,
        toggle_laser_pointer: None,
    };
    dup.sanitize();
    assert_eq!(dup.hotkeys.toggle_click_through, Some(shared));
    assert_eq!(dup.hotkeys.pomodoro_start_pause, None);

    // Invalid bindings (no modifier, reserved keys) are dropped.
    let mut invalid = Config {
        hotkeys: HotkeyConfig {
            toggle_click_through: Some(HotkeyBinding {
                modifiers: 0,
                vk: 0x41,
            }),
            pomodoro_start_pause: Some(HotkeyBinding {
                modifiers: HotkeyBinding::MOD_CTRL,
                vk: 0x1B,
            }),
            toggle_desk_roam: Some(HotkeyBinding {
                modifiers: HotkeyBinding::MOD_CTRL,
                vk: 0x10,
            }),
            toggle_laser_pointer: None,
        },
        ..Config::default()
    };
    invalid.sanitize();
    assert!(invalid.hotkeys.as_array().iter().all(Option::is_none));
}

#[test]
fn sanitize_clears_unsafe_paths() {
    let mut cfg = Config {
        custom_skin: Some("../evil".to_string()),
        active_frame_pack: Some("a/b".to_string()),
        ..Config::default()
    };
    cfg.sanitize();
    assert_eq!(cfg.custom_skin, None);
    assert_eq!(cfg.active_frame_pack, None);

    let mut ok = Config {
        custom_skin: Some("  My Cat  ".to_string()),
        active_frame_pack: Some("  pack-1  ".to_string()),
        ..Config::default()
    };
    ok.sanitize();
    assert_eq!(ok.custom_skin.as_deref(), Some("My Cat"));
    assert_eq!(ok.active_frame_pack.as_deref(), Some("pack-1"));
}

#[test]
fn sanitize_repairs_the_history_list() {
    let mut cfg = Config {
        pomodoro_history: vec![
            meomeo_core::config::PomodoroDayRecord {
                date: "2024-03-10".to_string(),
                sessions: 2,
                focus_minutes: 50,
            },
            meomeo_core::config::PomodoroDayRecord {
                date: "garbage".to_string(),
                sessions: 9,
                focus_minutes: 900,
            },
            meomeo_core::config::PomodoroDayRecord {
                date: "2024-03-10".to_string(),
                sessions: 4,
                focus_minutes: 20,
            },
            meomeo_core::config::PomodoroDayRecord {
                date: " 2024-03-08 ".to_string(),
                sessions: 1,
                focus_minutes: 25,
            },
        ],
        ..Config::default()
    };
    cfg.sanitize();
    assert_eq!(cfg.pomodoro_history.len(), 2, "{:?}", cfg.pomodoro_history);
    assert_eq!(cfg.pomodoro_history[0].date, "2024-03-08");
    assert_eq!(cfg.pomodoro_history[1].date, "2024-03-10");
    assert_eq!(
        cfg.pomodoro_history[1].sessions, 4,
        "duplicates merge by max"
    );
    assert_eq!(cfg.pomodoro_history[1].focus_minutes, 50);
}

#[test]
fn sanitize_keeps_the_best_streak_at_least_as_high_as_the_current() {
    let mut cfg = Config {
        pomodoro_current_streak: 9,
        pomodoro_best_streak: 2,
        ..Config::default()
    };
    cfg.sanitize();
    assert_eq!(cfg.pomodoro_best_streak, 9);
}

// ------------------------------------------------------------- TOML handling

#[test]
fn an_empty_document_yields_working_defaults() {
    let cfg = Config::from_toml_str("").expect("empty toml is valid");
    let default = Config::default();
    assert_eq!(cfg.scale, default.scale);
    assert_eq!(cfg.opacity, default.opacity);
    assert_eq!(cfg.idle_minutes, default.idle_minutes);
    assert_eq!(cfg.skin, default.skin);
    assert_eq!(cfg.schema_version, CONFIG_SCHEMA_VERSION);
    assert_eq!(cfg.hotkeys, HotkeyConfig::default());
    assert!(cfg.pomodoro_auto_repeat);
}

#[test]
fn partial_documents_keep_the_missing_defaults() {
    let cfg = Config::from_toml_str(
        r#"
scale = 1.25
idle_minutes = 7
[hotkeys]
toggle_click_through = { modifiers = 2, vk = 77 }
"#,
    )
    .expect("partial toml is valid");
    assert_eq!(cfg.scale, 1.25);
    assert_eq!(cfg.idle_minutes, 7);
    assert_eq!(
        cfg.hotkeys.toggle_click_through,
        Some(HotkeyBinding {
            modifiers: HotkeyBinding::MOD_CTRL,
            vk: 0x4D
        })
    );
    // Untouched fields fall back to defaults.
    assert_eq!(cfg.opacity, Config::default().opacity);
}

#[test]
fn unknown_fields_are_tolerated() {
    let cfg = Config::from_toml_str(
        r#"
brand_new_feature = true
scale = 1.1
"#,
    )
    .expect("unknown keys must not break the load");
    assert_eq!(cfg.scale, 1.1);
}

#[test]
fn malformed_documents_surface_an_error() {
    assert!(Config::from_toml_str("scale = ").is_err());
    assert!(Config::from_toml_str("scale = \"big\"").is_err());
}

#[test]
fn config_survives_a_toml_round_trip() {
    let mut cfg = Config {
        scale: 1.25,
        opacity: 0.75,
        idle_minutes: 9,
        skin: SkinId::Tuxedo,
        turbo_typing_kpm_threshold: 220,
        gentle_nudge_minutes: 45,
        pomodoro_focus_mins: 30,
        custom_skin: Some("Roundtrip".to_string()),
        ..Config::default()
    };
    cfg.hotkeys.set(
        HotkeyAction::ToggleDeskRoam,
        Some(HotkeyBinding {
            modifiers: HotkeyBinding::MOD_CTRL | HotkeyBinding::MOD_SHIFT,
            vk: 0x52,
        }),
    );
    cfg.sanitize();

    let text = cfg.to_toml_string().expect("serializes");
    let back = Config::from_toml_str(&text).expect("deserializes");
    assert_eq!(back.scale, cfg.scale);
    assert_eq!(back.opacity, cfg.opacity);
    assert_eq!(back.idle_minutes, cfg.idle_minutes);
    assert_eq!(back.skin, cfg.skin);
    assert_eq!(
        back.turbo_typing_kpm_threshold,
        cfg.turbo_typing_kpm_threshold
    );
    assert_eq!(back.gentle_nudge_minutes, cfg.gentle_nudge_minutes);
    assert_eq!(back.pomodoro_focus_mins, cfg.pomodoro_focus_mins);
    assert_eq!(back.custom_skin, cfg.custom_skin);
    assert_eq!(back.hotkeys, cfg.hotkeys);
}

// ------------------------------------------------------------------- hotkeys

#[test]
fn hotkey_validation_rejects_unsafe_bindings() {
    let ctrl = HotkeyBinding::MOD_CTRL;
    assert!(HotkeyBinding {
        modifiers: ctrl,
        vk: 0x4D
    }
    .is_valid());
    assert!(
        !HotkeyBinding {
            modifiers: 0,
            vk: 0x4D
        }
        .is_valid(),
        "needs a modifier"
    );
    assert!(
        !HotkeyBinding {
            modifiers: ctrl,
            vk: 0
        }
        .is_valid(),
        "needs a key"
    );
    assert!(
        !HotkeyBinding {
            modifiers: ctrl,
            vk: 0x1B
        }
        .is_valid(),
        "Esc is reserved"
    );
    assert!(
        !HotkeyBinding {
            modifiers: ctrl,
            vk: 0xFF
        }
        .is_valid(),
        "out of VK range"
    );
    // Modifier-only keys can never be the trigger themselves.
    for vk in [
        0x10u32, 0x11, 0x12, 0x5B, 0x5C, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5,
    ] {
        assert!(
            !HotkeyBinding {
                modifiers: ctrl,
                vk
            }
            .is_valid(),
            "vk {vk:#04X} must be rejected"
        );
    }
}

#[test]
fn hotkey_labels_are_human_readable() {
    let all = HotkeyBinding {
        modifiers: HotkeyBinding::MOD_CTRL
            | HotkeyBinding::MOD_ALT
            | HotkeyBinding::MOD_SHIFT
            | HotkeyBinding::MOD_WIN,
        vk: 0x4D,
    };
    let label = all.format_label();
    for part in ["Ctrl", "Alt", "Shift", "Win", "M"] {
        assert!(label.contains(part), "{label:?} is missing {part}");
    }
    assert_eq!(label, "Ctrl + Alt + Shift + Win + M");

    assert_eq!(
        HotkeyBinding {
            modifiers: HotkeyBinding::MOD_CTRL,
            vk: 0x70
        }
        .format_label(),
        "Ctrl + F1"
    );
    assert_eq!(
        HotkeyBinding {
            modifiers: HotkeyBinding::MOD_ALT,
            vk: 0x31
        }
        .format_label(),
        "Alt + 1"
    );
    // Unmapped virtual keys still render deterministically.
    let odd = HotkeyBinding {
        modifiers: HotkeyBinding::MOD_CTRL,
        vk: 0xE2,
    }
    .format_label();
    assert!(odd.starts_with("Ctrl + "), "{odd:?}");
}

#[test]
fn hotkey_normalization_masks_stray_bits() {
    let raw = HotkeyBinding {
        modifiers: 0xFFFF_FFF9,
        vk: 0x41,
    };
    let norm = raw.normalized();
    assert_eq!(
        norm.modifiers,
        HotkeyBinding::MOD_WIN | HotkeyBinding::MOD_ALT
    );
    assert_eq!(norm.vk, 0x41, "vk is untouched");
}

#[test]
fn hotkey_config_set_get_and_duplicate_lookup() {
    let mut cfg = HotkeyConfig::default();
    assert_eq!(
        cfg.get(HotkeyAction::ToggleClickThrough),
        Some(HotkeyBinding {
            modifiers: 0x0007,
            vk: 0x4D
        })
    );
    assert_eq!(cfg.get(HotkeyAction::PomodoroStartPause), None);

    let binding = HotkeyBinding {
        modifiers: HotkeyBinding::MOD_CTRL,
        vk: 0x50,
    };
    cfg.set(HotkeyAction::PomodoroStartPause, Some(binding));
    assert_eq!(cfg.get(HotkeyAction::PomodoroStartPause), Some(binding));

    // The same combo on another action is reported as a duplicate.
    assert_eq!(
        cfg.find_duplicate(HotkeyAction::ToggleDeskRoam, binding),
        Some(HotkeyAction::PomodoroStartPause)
    );
    // Asking about the owning action itself is not a conflict.
    assert_eq!(
        cfg.find_duplicate(HotkeyAction::PomodoroStartPause, binding),
        None
    );
    // Extra modifier bits do not hide a conflict.
    assert_eq!(
        cfg.find_duplicate(
            HotkeyAction::ToggleDeskRoam,
            HotkeyBinding {
                modifiers: binding.modifiers | 0xF0,
                vk: binding.vk
            }
        ),
        Some(HotkeyAction::PomodoroStartPause)
    );

    cfg.set(HotkeyAction::PomodoroStartPause, None);
    assert_eq!(cfg.get(HotkeyAction::PomodoroStartPause), None);
    assert_eq!(
        cfg.find_duplicate(HotkeyAction::ToggleDeskRoam, binding),
        None
    );
}

#[test]
fn every_hotkey_action_round_trips_through_its_index() {
    let mut seen = Vec::new();
    for action in HotkeyAction::ALL {
        let idx = action.index();
        assert!(idx < HotkeyAction::ALL.len());
        assert_eq!(HotkeyAction::ALL[idx], action, "index must address ALL");
        assert!(!seen.contains(&idx));
        seen.push(idx);
    }
    assert_eq!(HotkeyAction::ALL.len(), 4);
}

// --------------------------------------------------------------- skin names

#[test]
fn skin_name_validation_covers_every_error_kind() {
    let none: Vec<String> = Vec::new();
    assert_eq!(
        validate_custom_skin_name("", &none),
        Err(SkinNameError::Empty)
    );
    assert_eq!(
        validate_custom_skin_name("   ", &none),
        Err(SkinNameError::Empty)
    );
    let long = "a".repeat(33);
    assert_eq!(
        validate_custom_skin_name(&long, &none),
        Err(SkinNameError::TooLong)
    );
    assert_eq!(
        validate_custom_skin_name("_hidden", &none),
        Err(SkinNameError::StartsWithUnderscore)
    );
    assert_eq!(
        validate_custom_skin_name("a..b", &none),
        Err(SkinNameError::PathTraversal)
    );
    for bad in [
        "a/b",
        "a\\b",
        "a:b",
        "a*b",
        "a?b",
        "a\"b",
        "a<b",
        "a>b",
        "a|b",
        "trailing.",
    ] {
        assert_eq!(
            validate_custom_skin_name(bad, &none),
            Err(SkinNameError::InvalidChars),
            "{bad:?} should be rejected"
        );
    }
    for reserved in ["CON", "con", "NUL", "com1.txt", "LPT9"] {
        assert_eq!(
            validate_custom_skin_name(reserved, &none),
            Err(SkinNameError::ReservedDeviceName),
            "{reserved:?} is a reserved device name"
        );
    }
    for builtin in ["Black", "orange", "WHITE", "tuxedo"] {
        assert_eq!(
            validate_custom_skin_name(builtin, &none),
            Err(SkinNameError::DuplicateName),
            "{builtin:?} collides with a built-in skin"
        );
    }
}

#[test]
fn skin_name_validation_accepts_and_trims_good_names() {
    let none: Vec<String> = Vec::new();
    assert_eq!(
        validate_custom_skin_name("  My Cat  ", &none),
        Ok("My Cat".to_string())
    );
    assert_eq!(
        validate_custom_skin_name("Mèo Vàng", &none),
        Ok("Mèo Vàng".to_string())
    );
    assert_eq!(
        validate_custom_skin_name("a", &none),
        Ok("a".to_string()),
        "one character is enough"
    );
    let max = "b".repeat(32);
    assert_eq!(validate_custom_skin_name(&max, &none), Ok(max.clone()));

    let existing = vec!["taken".to_string()];
    assert_eq!(
        validate_custom_skin_name("TAKEN", &existing),
        Err(SkinNameError::DuplicateName),
        "duplicates are case-insensitive"
    );
    assert_eq!(
        validate_custom_skin_name("free", &existing),
        Ok("free".to_string())
    );
}

#[test]
fn skin_name_validation_enforces_the_custom_skin_cap() {
    let existing: Vec<String> = (0..MAX_CUSTOM_SKINS).map(|i| format!("skin-{i}")).collect();
    assert_eq!(MAX_CUSTOM_SKINS, 16);
    assert_eq!(
        validate_custom_skin_name("one-more", &existing),
        Err(SkinNameError::TooManySkins)
    );
    // Still fine when there is room.
    let fewer: Vec<String> = existing[..MAX_CUSTOM_SKINS - 1].to_vec();
    assert!(validate_custom_skin_name("one-more", &fewer).is_ok());
}

// ------------------------------------------------------------ path segments

#[test]
fn single_segment_safety_matrix() {
    for good in ["cat", "pack-1", "a b", "  padded  ", "file.png"] {
        assert!(is_safe_single_segment(good), "{good:?} should be safe");
    }
    for bad in [
        "", "   ", "_led", ".dot", "trail.", "a..b", "a/b", "a\\b", "c:", "st*r", "q?", "quo\"te",
        "<a>", "|pipe",
    ] {
        assert!(!is_safe_single_segment(bad), "{bad:?} must be rejected");
    }
    assert!(
        !is_safe_single_segment("bad\u{7}char"),
        "control chars are unsafe"
    );
}

// -------------------------------------------------------------- frame packs

#[test]
fn pack_names_are_slugified_for_the_filesystem() {
    let none: Vec<String> = Vec::new();
    assert_eq!(
        validate_and_slugify_pack_name("My Cool Pack", &none, &none),
        Ok(("my-cool-pack".to_string(), "My Cool Pack".to_string()))
    );
    assert_eq!(
        validate_and_slugify_pack_name("  Spaced  ", &none, &none),
        Ok(("spaced".to_string(), "Spaced".to_string()))
    );
    // Punctuation is folded into underscores, whitespace into dashes.
    let (id, name) = validate_and_slugify_pack_name("Mèo #1!", &none, &none).unwrap();
    assert_eq!(name, "Mèo #1!");
    assert!(id.starts_with('m'), "{id}");

    // Reserved device names fall back to a generated id.
    let (id, _) = validate_and_slugify_pack_name("CON", &none, &none).unwrap();
    assert_eq!(id, "pack-1");
    let (id, _) = validate_and_slugify_pack_name("_.", &none, &none).unwrap();
    assert_eq!(id, "pack-1", "an all-punctuation name must be replaced");
}

#[test]
fn pack_ids_are_made_unique_against_existing_ones() {
    let existing_ids = vec!["my-pack".to_string()];
    let none: Vec<String> = Vec::new();
    assert_eq!(
        validate_and_slugify_pack_name("My Pack", &existing_ids, &none),
        Ok(("my-pack-2".to_string(), "My Pack".to_string()))
    );
    let existing_ids = vec![
        "my-pack".to_string(),
        "my-pack-2".to_string(),
        "my-pack-3".to_string(),
    ];
    assert_eq!(
        validate_and_slugify_pack_name("My Pack", &existing_ids, &none).map(|(id, _)| id),
        Ok("my-pack-4".to_string())
    );
}

#[test]
fn pack_name_validation_rejects_bad_input() {
    let none: Vec<String> = Vec::new();
    assert_eq!(
        validate_and_slugify_pack_name("", &none, &none),
        Err(SkinNameError::Empty)
    );
    assert_eq!(
        validate_and_slugify_pack_name("   ", &none, &none),
        Err(SkinNameError::Empty)
    );
    assert_eq!(
        validate_and_slugify_pack_name(&"x".repeat(33), &none, &none),
        Err(SkinNameError::TooLong)
    );
    let names = vec!["Taken".to_string()];
    assert_eq!(
        validate_and_slugify_pack_name("taken", &none, &names),
        Err(SkinNameError::DuplicateName)
    );
    let ids: Vec<String> = (0..MAX_FRAME_PACKS).map(|i| format!("p{i}")).collect();
    assert_eq!(
        validate_and_slugify_pack_name("fresh", &ids, &none),
        Err(SkinNameError::TooManySkins)
    );
}

#[test]
fn pack_manifest_reports_its_grid_shape() {
    let plain = FramePackManifest::from_toml_str("plain".to_string(), "name = \"Plain\"\n")
        .expect("minimal manifest is valid");
    assert_eq!(plain.name, "Plain");
    assert_eq!(plain.desk_rows(), 3);
    assert_eq!(plain.desk_cells(), 15);
    assert!(!plain.has_desk && !plain.has_roam);

    let smooth = FramePackManifest::from_toml_str(
        "smooth".to_string(),
        "name = \"Smooth\"\ndesk_smooth = true\nhas_desk = true\n",
    )
    .expect("smooth manifest is valid");
    assert!(smooth.desk_smooth && smooth.has_desk);
    assert_eq!(smooth.desk_rows(), 4);
    assert_eq!(smooth.desk_cells(), 20);
}

#[test]
fn pack_manifest_keeps_the_id_and_falls_back_to_it_as_a_name() {
    let m =
        FramePackManifest::from_toml_str("my-id".to_string(), "name = \"   \"\nhas_desk = true\n")
            .expect("blank name is accepted");
    assert_eq!(m.id, "my-id");
    assert_eq!(m.name, "my-id");
}

#[test]
fn pack_manifest_filters_unsafe_and_excess_accessories() {
    let mut toml = String::from("name = \"Pack\"\n");
    for i in 0..20 {
        toml.push_str(&format!(
            "[[desk_accessories]]\nid = \"a{i}\"\nname = \"Acc {i}\"\nfile = \"a{i}.png\"\n\n"
        ));
    }
    toml.push_str(
        "[[desk_accessories]]\nid = \"../escape\"\nname = \"Bad\"\nfile = \"x.png\"\n\n\
         [[desk_accessories]]\nid = \"ok\"\nname = \"Bad file\"\nfile = \"_hidden.png\"\n\n\
         [[roam_accessories]]\nid = \"roam\"\nname = \"Roam\"\nfile = \"roam.png\"\n",
    );

    let m = FramePackManifest::from_toml_str("pack".to_string(), &toml).expect("manifest parses");
    assert_eq!(m.desk_accessories.len(), 16, "the list is truncated");
    assert!(
        m.desk_accessories.iter().all(|a| a.id != "../escape"),
        "path traversal accessories are dropped"
    );
    assert!(
        m.desk_accessories.iter().all(|a| a.file != "_hidden.png"),
        "names starting with _ are dropped"
    );
    assert!(
        m.desk_accessories.iter().all(|a| a.enabled),
        "enabled defaults to true"
    );
    assert_eq!(m.roam_accessories.len(), 1);
    assert_eq!(m.accessories(FramePackMode::Roam).len(), 1);
    assert_eq!(m.accessories(FramePackMode::Desk).len(), 16);
}

#[test]
fn pack_manifest_round_trips_through_toml() {
    let src = r#"
name = "Round Trip"
has_desk = true
has_roam = true
has_desk_away = true
desk_smooth = true

[[desk_accessories]]
id = "mug"
name = "Mug"
file = "mug.png"
enabled = false

[[roam_accessories]]
id = "scarf"
name = "Scarf"
file = "scarf.png"
"#;
    let m = FramePackManifest::from_toml_str("rt".to_string(), src).expect("parses");
    let text = m.to_toml_string().expect("serializes");
    let back = FramePackManifest::from_toml_str("rt".to_string(), &text).expect("reparses");
    assert_eq!(back, m);
    assert!(!back.desk_accessories[0].enabled);
    assert_eq!(back.roam_accessories[0].id, "scarf");
}

#[test]
fn pack_manifest_rejects_invalid_toml() {
    assert!(FramePackManifest::from_toml_str("bad".to_string(), "name =").is_err());
    assert!(FramePackManifest::from_toml_str("bad".to_string(), "desk_smooth = \"yes\"").is_err());
}

#[test]
fn accessory_lookup_mutates_the_right_mode() {
    let mut m = FramePackManifest::default();
    m.accessories_mut(FramePackMode::Desk)
        .push(meomeo_core::config::FramePackAccessory {
            id: "a".to_string(),
            name: "A".to_string(),
            file: "a.png".to_string(),
            enabled: true,
        });
    assert_eq!(m.desk_accessories.len(), 1);
    assert_eq!(m.roam_accessories.len(), 0);
    m.accessories_mut(FramePackMode::Roam)
        .push(meomeo_core::config::FramePackAccessory {
            id: "b".to_string(),
            name: "B".to_string(),
            file: "b.png".to_string(),
            enabled: true,
        });
    assert_eq!(m.accessories(FramePackMode::Desk)[0].id, "a");
    assert_eq!(m.accessories(FramePackMode::Roam)[0].id, "b");
}

// ------------------------------------------------------------------ palettes

#[test]
fn custom_palette_round_trips_and_round_trips_through_toml() {
    let pal = CustomPalette::from_toml_str(PALETTE_TOML).expect("palette parses");
    assert_eq!(pal, palette());
    assert_eq!(pal.as_rgb_array()[0], pal.outline);
    assert_eq!(pal.as_rgb_array()[3], pal.fur_light);
    assert_eq!(pal.as_rgb_array()[6], pal.eye_bright);

    let text = pal.to_toml_string().expect("serializes");
    assert_eq!(CustomPalette::from_toml_str(&text).unwrap(), pal);
}

#[test]
fn palette_colors_are_addressable_by_index() {
    let mut pal = palette();
    for (idx, expected) in [
        (0usize, [100u8, 0, 0]),
        (1, [0, 100, 0]),
        (2, [0, 0, 100]),
        (3, [11, 11, 11]),
        (4, [22, 22, 22]),
        (5, [33, 33, 33]),
        (6, [44, 44, 44]),
    ] {
        pal.set_color_at(idx, expected);
        assert_eq!(pal.as_rgb_array()[idx], expected);
    }
    // Out-of-range indices are ignored instead of panicking.
    let before = pal;
    pal.set_color_at(7, [9, 9, 9]);
    pal.set_color_at(999, [9, 9, 9]);
    assert_eq!(pal, before);
}

#[test]
fn malformed_palettes_are_rejected() {
    assert!(CustomPalette::from_toml_str("outline = [1, 2, 3]").is_err());
    assert!(CustomPalette::from_toml_str("outline = [1, 2]").is_err());
    let mut broken = PALETTE_TOML.to_string();
    broken.push_str("extra = [1, 2, 3]\n");
    // Unknown keys are ignored by serde's default behaviour only if allowed;
    // either way the call must not panic and must stay usable.
    let _ = CustomPalette::from_toml_str(&broken);
}

#[test]
fn builtin_palettes_are_distinct_across_skins() {
    let skins = [
        SkinId::Black,
        SkinId::Orange,
        SkinId::White,
        SkinId::Grey,
        SkinId::Tuxedo,
        SkinId::Siamese,
        SkinId::Calico,
    ];
    let mut seen = Vec::new();
    for skin in skins {
        let pal = builtin_palette(skin);
        assert!(!seen.contains(&pal), "{skin:?} duplicates another palette");
        seen.push(pal);
        // Every built-in palette must be fully specified.
        for rgb in pal.as_rgb_array() {
            assert!(rgb.iter().any(|c| *c > 0), "{skin:?} has an all-black slot");
        }
    }
    assert_eq!(seen.len(), 7);
    assert_eq!(SkinId::default(), SkinId::Black);
}

#[test]
fn a_custom_palette_overrides_the_builtin_skin() {
    let custom = palette();
    assert_eq!(palette_for_skin(SkinId::Orange, Some(&custom)), custom);
    assert_eq!(
        palette_for_skin(SkinId::Orange, None),
        builtin_palette(SkinId::Orange)
    );
}

#[test]
fn static_accent_falls_back_to_a_light_blue_on_dark_eyes() {
    let mut dark = palette();
    dark.eye_bright = [10, 10, 10];
    assert_eq!(
        skin_static_accent(SkinId::Black, Some(&dark)),
        [72, 212, 248]
    );

    let mut bright = palette();
    bright.eye_bright = [200, 220, 100];
    assert_eq!(
        skin_static_accent(SkinId::Black, Some(&bright)),
        [200, 220, 100]
    );

    // Built-in skins keep their own bright eye colour when it is visible enough.
    assert_eq!(
        skin_static_accent(SkinId::Orange, None),
        builtin_palette(SkinId::Orange).eye_bright
    );
}

// ---------------------------------------------------------- display topology

fn monitor(
    full: (i32, i32, i32, i32),
    work: (i32, i32, i32, i32),
    primary: bool,
) -> MonitorGeometry {
    (
        full.0, full.1, full.2, full.3, work.0, work.1, work.2, work.3, primary,
    )
}

#[test]
fn topology_hash_is_stable_and_order_independent() {
    let a = monitor((0, 0, 1920, 1080), (0, 0, 1920, 1040), true);
    let b = monitor((1920, 0, 3840, 1080), (1920, 0, 3840, 1040), false);

    let h1 = hash_display_topology(&[a, b]);
    let h2 = hash_display_topology(&[b, a]);
    assert_eq!(h1, h2, "enumeration order must not matter");
    assert_eq!(h1.len(), 16);
    assert!(h1.chars().all(|c| c.is_ascii_hexdigit()));

    // A different layout yields a different hash.
    let c = monitor((0, 0, 1920, 1200), (0, 0, 1920, 1160), true);
    assert_ne!(
        hash_display_topology(&[a, b]),
        hash_display_topology(&[a, c])
    );
    // The primary flag is part of the identity.
    let b_primary = monitor((1920, 0, 3840, 1080), (1920, 0, 3840, 1040), true);
    assert_ne!(
        hash_display_topology(&[a, b]),
        hash_display_topology(&[a, b_primary])
    );

    // Degenerate inputs are still deterministic.
    let empty = hash_display_topology(&[]);
    assert_eq!(empty, hash_display_topology(&[]));
    assert_eq!(empty.len(), 16);
}

// ------------------------------------------------------------- prompt spec

#[test]
fn art_prompt_spec_covers_each_mode() {
    let head = "[CHARACTER / STYLE]";
    let desk = frame_pack_prompt_spec(Some(FramePackMode::Desk), false);
    assert!(desk.contains(head));
    assert!(desk.contains("DESK SPRITE SHEET"));
    assert!(desk.contains("5x3"));
    assert!(desk.contains("150x120"));
    assert!(!desk.contains("ROAM SPRITE SHEET"));
    assert!(!desk.contains("SMOOTH MODE"));

    let smooth = frame_pack_prompt_spec(Some(FramePackMode::Desk), true);
    assert!(smooth.contains("5x4"));
    assert!(smooth.contains("SMOOTH MODE"));

    let roam = frame_pack_prompt_spec(Some(FramePackMode::Roam), false);
    assert!(roam.contains("ROAM SPRITE SHEET"));
    assert!(roam.contains("6x4"));
    assert!(!roam.contains("DESK SPRITE SHEET"));

    let both = frame_pack_prompt_spec(None, true);
    assert!(both.contains("DESK SPRITE SHEET") && both.contains("ROAM SPRITE SHEET"));
    assert!(both.len() > desk.len() && both.len() > roam.len());

    for spec in [&desk, &smooth, &roam, &both] {
        assert!(
            spec.contains("Do NOT draw key popups"),
            "every spec must forbid the HUD overlays"
        );
        assert!(
            spec.contains("84x96"),
            "every spec mentions the roam cell size"
        );
    }
}

// ------------------------------------------------------------- skin loading

#[test]
fn missing_skin_directories_load_as_empty() {
    let missing = std::env::temp_dir().join("meomeo-no-such-skin-dir-f05");
    assert!(load_custom_skins_from_dir(&missing).is_empty());
}
