use super::*;
use meomeo_core::{KeyboardTheme, RgbLedMode};

#[test]
fn test_data_paths_precedence_order() {
    let exe_dir = PathBuf::from(r"C:\Portable\MeoMeo");
    let appdata = PathBuf::from(r"C:\Users\Test\AppData\Roaming\MeoMeo");

    // 1. Default -> AppData
    let p_default =
        resolve_data_paths_with(false, false, true, Some(exe_dir.clone()), appdata.clone());
    assert!(!p_default.is_portable);
    assert!(!p_default.launched_with_portable_flag);
    assert!(!p_default.portable_fallback_used);
    assert_eq!(p_default.config_path, appdata.join("config.toml"));

    // 2. Marker file -> Portable
    let p_marker =
        resolve_data_paths_with(false, true, true, Some(exe_dir.clone()), appdata.clone());
    assert!(p_marker.is_portable);
    assert!(!p_marker.launched_with_portable_flag);
    assert!(!p_marker.portable_fallback_used);
    assert_eq!(p_marker.config_path, exe_dir.join("config.toml"));

    // 3. CLI flag -> Portable with flag
    let p_cli = resolve_data_paths_with(true, false, true, Some(exe_dir.clone()), appdata.clone());
    assert!(p_cli.is_portable);
    assert!(p_cli.launched_with_portable_flag);
    assert!(!p_cli.portable_fallback_used);
    assert_eq!(p_cli.config_path, exe_dir.join("config.toml"));

    // 4. Unwritable exe_dir -> fallback to AppData with flag
    let p_ro = resolve_data_paths_with(false, true, false, Some(exe_dir), appdata.clone());
    assert!(!p_ro.is_portable);
    assert!(p_ro.portable_fallback_used);
    assert_eq!(p_ro.config_path, appdata.join("config.toml"));
}

#[test]
fn test_portable_atomic_config_save_and_reload() {
    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(1);
    let dir = std::env::temp_dir().join(format!("meomeo_portable_cfg_{uniq}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp portable dir");

    let paths = resolve_data_paths_with(
        false,
        true,
        true,
        Some(dir.clone()),
        PathBuf::from(r"C:\Unused"),
    );
    fs::create_dir_all(&paths.skins_dir).expect("create skins dir");
    assert!(paths.skins_dir.is_dir());

    let cfg = Config {
        keyboard_theme: KeyboardTheme::Pastel,
        rgb_led_mode: RgbLedMode::ReactiveFlash,
        desk_flip_horizontal: true,
        ..Config::default()
    };
    save_config_to_path(&cfg, &paths.config_path);
    assert!(paths.config_path.is_file());
    assert!(!paths.config_path.with_extension("toml.tmp").exists());

    let raw = fs::read_to_string(&paths.config_path).expect("read saved config");
    let reloaded = Config::from_toml_str(&raw).expect("reload saved config");
    assert_eq!(reloaded.keyboard_theme, KeyboardTheme::Pastel);
    assert_eq!(reloaded.rgb_led_mode, RgbLedMode::ReactiveFlash);
    assert!(reloaded.desk_flip_horizontal);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_config_backup_and_recovery_from_corrupt_primary() {
    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(1);
    let dir = std::env::temp_dir().join(format!("meomeo_bak_recover_{uniq}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join("config.toml");

    let v1 = Config {
        skin: meomeo_core::SkinId::Orange,
        mute_all_sounds: true,
        first_run_seen: true,
        ..Config::default()
    };
    assert!(save_config_to_path(&v1, &path));

    let v2 = Config {
        skin: meomeo_core::SkinId::Calico,
        mute_all_sounds: false,
        first_run_seen: true,
        ..Config::default()
    };
    assert!(save_config_to_path(&v2, &path));
    assert!(backup_path_for(&path).is_file());

    // Corrupt primary file
    fs::write(&path, "not valid toml = [[[").expect("corrupt primary");

    let loaded = load_config_from_path(&path, Lang::En);
    assert!(loaded.recovered_from_backup);
    assert!(!loaded.is_first_run);
    assert_eq!(loaded.cfg.skin, meomeo_core::SkinId::Orange);
    assert!(loaded.cfg.mute_all_sounds);

    // Primary should now be repaired
    let repaired_raw = fs::read_to_string(&path).expect("read repaired primary");
    let repaired = Config::from_toml_str(&repaired_raw).expect("parse repaired primary");
    assert_eq!(repaired.skin, meomeo_core::SkinId::Orange);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_corrupt_primary_does_not_clobber_healthy_backup() {
    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(2);
    let dir = std::env::temp_dir().join(format!("meomeo_bak_noclobber_{uniq}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join("config.toml");
    let bak_path = backup_path_for(&path);

    let v1 = Config {
        skin: meomeo_core::SkinId::Tuxedo,
        first_run_seen: true,
        ..Config::default()
    };
    assert!(save_config_to_path(&v1, &path));
    let v2 = Config {
        skin: meomeo_core::SkinId::Siamese,
        first_run_seen: true,
        ..Config::default()
    };
    assert!(save_config_to_path(&v2, &path));

    // Corrupt primary while healthy backup (v1) exists
    fs::write(&path, "corrupted = ===").expect("corrupt primary");

    let v3 = Config {
        skin: meomeo_core::SkinId::White,
        first_run_seen: true,
        ..Config::default()
    };
    assert!(save_config_to_path(&v3, &path));

    let bak_raw = fs::read_to_string(&bak_path).expect("read backup");
    let bak_cfg = Config::from_toml_str(&bak_raw).expect("backup must stay valid TOML");
    assert_eq!(bak_cfg.skin, meomeo_core::SkinId::Tuxedo);

    let cur_raw = fs::read_to_string(&path).expect("read primary");
    let cur_cfg = Config::from_toml_str(&cur_raw).expect("primary must have v3");
    assert_eq!(cur_cfg.skin, meomeo_core::SkinId::White);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_first_run_vs_legacy_upgrade() {
    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(3);
    let dir = std::env::temp_dir().join(format!("meomeo_first_run_{uniq}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir.join("config.toml");

    let fresh = load_config_from_path(&path, Lang::En);
    assert!(fresh.is_first_run);
    assert!(!fresh.recovered_from_backup);
    assert_eq!(fresh.cfg.lang, Lang::En);

    fs::write(&path, "lang = \"vi\"\nscale = 1.0\n").expect("write legacy");
    let upgraded = load_config_from_path(&path, Lang::En);
    assert!(!upgraded.is_first_run);
    assert!(upgraded.cfg.first_run_seen);
    assert_eq!(upgraded.cfg.lang, Lang::Vi);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn default_appdata_fallback_does_not_double_meomeo_dir() {
    let temp = PathBuf::from(r"C:\Temp");
    assert_eq!(
        default_appdata_dir_with(None, temp),
        PathBuf::from(r"C:\Temp\MeoMeo")
    );
    assert_eq!(
        default_appdata_dir_with(
            Some(PathBuf::from(r"C:\Users\Test\AppData\Roaming")),
            PathBuf::from(r"C:\Temp"),
        ),
        PathBuf::from(r"C:\Users\Test\AppData\Roaming\MeoMeo")
    );
}

#[test]
fn launch_at_login_matches_only_current_exe_path() {
    let cur = Path::new(r"C:\Tools\MeoMeo\meomeo.exe");
    assert!(run_value_matches_exe(
        r#""C:\Tools\MeoMeo\meomeo.exe" --portable"#,
        cur
    ));
    assert!(run_value_matches_exe(r#"c:\tools\meomeo\meomeo.exe"#, cur));
    assert!(!run_value_matches_exe(
        r#""D:\Other\meomeo.exe" --portable"#,
        cur
    ));
    assert!(!run_value_matches_exe("", cur));
}

#[test]
fn save_and_delete_custom_skin_atomic_and_safe() {
    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(99);
    let dir = std::env::temp_dir().join(format!("meomeo_custom_skin_io_{uniq}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let paths = resolve_data_paths_with(
        false,
        true,
        true,
        Some(dir.clone()),
        PathBuf::from(r"C:\Unused"),
    );

    let pal = meomeo_core::palette_for_skin(meomeo_core::SkinId::Orange, None);
    let saved = save_custom_skin(&paths, "pastel_fox", &pal).expect("save custom skin");
    assert!(saved.is_file());
    assert!(!paths.skins_dir.join("_pastel_fox.toml.tmp").exists());

    // Reject duplicate save & traversal delete
    assert!(save_custom_skin(&paths, "Pastel_Fox", &pal).is_err());
    assert!(delete_custom_skin(&paths, "../config").is_err());
    assert!(delete_custom_skin(&paths, "_template").is_err());

    let loaded = load_custom_skins_from_dir(&paths.skins_dir);
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].0, "pastel_fox");
    assert_eq!(loaded[0].1, pal);

    delete_custom_skin(&paths, "pastel_fox").expect("delete custom skin");
    assert!(!saved.exists());
    assert!(load_custom_skins_from_dir(&paths.skins_dir).is_empty());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn frame_pack_crud_import_accessory_and_delete_roundtrip() {
    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(101);
    let dir = std::env::temp_dir().join(format!("meomeo_frame_pack_io_{uniq}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let paths = resolve_data_paths_with(
        false,
        true,
        true,
        Some(dir.clone()),
        PathBuf::from(r"C:\Unused"),
    );

    let m = create_frame_pack(&paths, "Pixel Kitty").expect("create pack");
    assert_eq!(list_frame_packs(&paths).len(), 1);

    // Import single cell at Idle (0) and Away (14)
    let mut cell_rgba = vec![0u8; (DESK_CELL_W * DESK_CELL_H * 4) as usize];
    cell_rgba[0..4].copy_from_slice(&[255, 80, 80, 255]);
    let cell_png = encode_rgba_png(&cell_rgba, DESK_CELL_W, DESK_CELL_H).expect("cell png");
    let m2 = import_pack_single_cell(&paths, &m.id, FramePackMode::Desk, 0, &cell_png)
        .expect("import idle");
    assert!(m2.has_desk);
    assert!(!m2.has_desk_away);

    let m3 = import_pack_single_cell(&paths, &m.id, FramePackMode::Desk, 14, &cell_png)
        .expect("import away");
    assert!(m3.has_desk_away);

    // Toggle 5x4 smooth mode & import intermediate cell 19 (preserves 0 & 14)
    let m3_smooth = set_frame_pack_desk_smooth(&paths, &m.id, true).expect("enable desk_smooth");
    assert!(m3_smooth.desk_smooth);
    let m3_mid = import_pack_single_cell(&paths, &m.id, FramePackMode::Desk, 19, &cell_png)
        .expect("import cell 19");
    assert!(m3_mid.has_desk_away);
    let loaded_smooth = load_frame_pack_assets(&paths, &m.id).expect("load 5x4");
    assert!(loaded_smooth.desk_smooth);
    assert_eq!(
        loaded_smooth.desk.as_ref().map(|d| (d.width, d.height)),
        Some((
            DESK_CELL_W * DESK_PACK_COLS,
            DESK_CELL_H * DESK_PACK_SMOOTH_ROWS
        ))
    );

    // Import accessory, toggle off, load assets, toggle on, delete accessory
    let m4 = import_pack_accessory(&paths, &m.id, FramePackMode::Desk, "Glasses", &cell_png)
        .expect("import acc");
    assert_eq!(m4.desk_accessories.len(), 1);
    let acc_id = m4.desk_accessories[0].id.clone();

    let loaded_on = load_frame_pack_assets(&paths, &m.id).expect("load assets on");
    assert_eq!(loaded_on.desk_accessories.len(), 1);
    assert!(loaded_on.has_desk_away);
    assert!(loaded_on.roam.is_none());

    let m5 =
        toggle_pack_accessory(&paths, &m.id, FramePackMode::Desk, &acc_id).expect("toggle off");
    assert!(!m5.desk_accessories[0].enabled);
    let loaded_off = load_frame_pack_assets(&paths, &m.id).expect("load assets off");
    assert_eq!(loaded_off.desk_accessories.len(), 0);
    assert_ne!(loaded_on.state_hash, loaded_off.state_hash);

    let m6 =
        delete_pack_accessory(&paths, &m.id, FramePackMode::Desk, &acc_id).expect("delete acc");
    assert!(m6.desk_accessories.is_empty());

    delete_frame_pack(&paths, &m.id).expect("delete pack");
    assert!(list_frame_packs(&paths).is_empty());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn run_value_matches_exe_real_path_and_lookalike_edges() {
    let exe = env::current_exe().expect("current exe");
    let exe_str = exe.to_string_lossy().into_owned();

    // The live binary path is accepted in every common Run-value shape.
    assert!(run_value_matches_exe(&format!("\"{exe_str}\""), &exe));
    assert!(run_value_matches_exe(
        &format!("\"{exe_str}\" --portable"),
        &exe
    ));
    assert!(run_value_matches_exe(
        &format!("{exe_str} --portable"),
        &exe
    ));
    assert!(run_value_matches_exe(&format!("\t{exe_str}\t"), &exe));
    assert!(run_value_matches_exe(&format!("\"{exe_str}"), &exe));
    assert!(run_value_matches_exe(&exe_str.to_ascii_uppercase(), &exe));

    // Lookalike, prefix-trap, and different-root values must not match.
    let fake = Path::new(r"C:\Tools\MeoMeo\meomeo.exe");
    assert!(run_value_matches_exe(
        r#""C:\Tools\MeoMeo\meomeo.exe""#,
        fake
    ));
    assert!(run_value_matches_exe(
        r#""C:\Tools\MeoMeo\meomeo.exe" --portable"#,
        fake
    ));
    assert!(run_value_matches_exe(
        r"C:\Tools\MeoMeo\meomeo.EXE --portable",
        fake
    ));
    assert!(!run_value_matches_exe(r"C:\Tools\MeoMeo\meomeo2.exe", fake));
    assert!(!run_value_matches_exe(
        r"C:\Tools\MeoMeo\meomeo.exe.bak",
        fake
    ));
    assert!(!run_value_matches_exe(
        r"C:\Tools\MeoMeo\meomeo.exe2 --portable",
        fake
    ));
    assert!(!run_value_matches_exe(
        r"C:\Tools\MeoMeo\my.exe.bak\meomeo.exe",
        fake
    ));
    assert!(!run_value_matches_exe(r"D:\Tools\MeoMeo\meomeo.exe", fake));
    assert!(!run_value_matches_exe("   ", fake));
    assert!(!run_value_matches_exe("meomeo.exe", fake));
    assert!(!run_value_matches_exe("", fake));

    // extract_exe_from_run_cmd trims, unwraps quotes, and cuts trailing args.
    assert_eq!(extract_exe_from_run_cmd("   "), "");
    assert_eq!(
        extract_exe_from_run_cmd(r#"  "C:\A\b.exe" --flag  "#),
        r"C:\A\b.exe"
    );
    assert_eq!(
        extract_exe_from_run_cmd(r"C:\A\b.exe --flag"),
        r"C:\A\b.exe"
    );
    assert_eq!(
        extract_exe_from_run_cmd(r"C:\A\b.exe.bak"),
        r"C:\A\b.exe.bak"
    );
}

#[test]
fn custom_skin_save_delete_rejects_unsafe_names_without_side_effects() {
    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(201);
    let dir = std::env::temp_dir().join(format!(
        "meomeo_skin_name_edges_{}_{uniq}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let paths = resolve_data_paths_with(
        false,
        true,
        true,
        Some(dir.clone()),
        PathBuf::from(r"C:\Unused"),
    );

    let listed = || {
        let mut names: Vec<String> = fs::read_dir(&paths.skins_dir)
            .map(|rd| {
                rd.flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    };
    assert!(listed().is_empty());

    let pal = meomeo_core::palette_for_skin(meomeo_core::SkinId::Grey, None);
    let valid = save_custom_skin(&paths, "mint_fox", &pal).expect("save valid skin");
    assert_eq!(listed(), vec!["mint_fox.toml".to_string()]);
    let valid_bytes = fs::read(&valid).expect("read saved skin");
    assert!(!valid_bytes.is_empty());

    let long_name = "s".repeat(meomeo_core::MAX_CUSTOM_SKIN_NAME_LEN + 1);
    let cases: Vec<(String, &str)> = vec![
        (String::new(), "Empty"),
        ("   ".to_string(), "Empty"),
        (long_name, "TooLong"),
        ("_template".to_string(), "StartsWithUnderscore"),
        ("../escape".to_string(), "PathTraversal"),
        (r"nested\skin".to_string(), "InvalidChars"),
        ("skin:one".to_string(), "InvalidChars"),
        ("trailing.".to_string(), "InvalidChars"),
        ("CON".to_string(), "ReservedDeviceName"),
        ("MINT_FOX".to_string(), "DuplicateName"),
    ];
    for (name, expected) in cases {
        let err = save_custom_skin(&paths, &name, &pal)
            .expect_err(&format!("name {name:?} must be rejected"));
        assert_eq!(
            err,
            format!("invalid custom skin name: {expected}"),
            "unexpected rejection reason for {name:?}"
        );
        assert_eq!(
            listed(),
            vec!["mint_fox.toml".to_string()],
            "rejected name {name:?} left files behind"
        );
        assert!(!paths.skins_dir.join("_mint_fox.toml.tmp").exists());
    }
    assert_eq!(fs::read(&valid).expect("re-read saved skin"), valid_bytes);

    // Deleting an absent skin fails cleanly; unsafe deletes never touch disk.
    assert_eq!(
        delete_custom_skin(&paths, "ghost_skin").expect_err("missing skin delete"),
        "custom skin file not found"
    );
    for bad in ["../config", r"nested\skin", "mint_fox.", "_template", ""] {
        assert_eq!(
            delete_custom_skin(&paths, bad).expect_err(&format!("delete {bad:?}")),
            "invalid skin name"
        );
    }
    assert_eq!(listed(), vec!["mint_fox.toml".to_string()]);
    assert_eq!(fs::read(&valid).expect("valid skin survived"), valid_bytes);

    delete_custom_skin(&paths, "mint_fox").expect("delete valid skin");
    assert!(listed().is_empty());
    assert!(!valid.exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn frame_pack_import_rejects_bad_png_and_unsafe_ids_preserving_pack() {
    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(202);
    let dir = std::env::temp_dir().join(format!(
        "meomeo_pack_import_safety_{}_{uniq}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let paths = resolve_data_paths_with(
        false,
        true,
        true,
        Some(dir.clone()),
        PathBuf::from(r"C:\Unused"),
    );

    let m = create_frame_pack(&paths, "Safety Pack").expect("create pack");
    assert_eq!(m.id, "safety-pack");
    assert_eq!(m.name, "Safety Pack");
    let pack_dir = frame_packs_dir(&paths).join(&m.id);
    assert!(pack_dir.is_dir());

    // Import a valid Roam sheet first; later failures must preserve it.
    let roam_png = {
        let w = ROAM_CELL_W * ROAM_PACK_COLS;
        let h = ROAM_CELL_H * ROAM_PACK_ROWS;
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        rgba[0..4].copy_from_slice(&[10, 200, 30, 255]);
        encode_rgba_png(&rgba, w, h).expect("roam sheet png")
    };
    let m_roam =
        import_pack_sheet(&paths, &m.id, FramePackMode::Roam, &roam_png).expect("import roam");
    assert!(m_roam.has_roam);
    assert!(!m_roam.has_desk);
    let roam_path = pack_dir.join("roam.png");
    let roam_bytes = fs::read(&roam_path).expect("read roam sheet");
    let (rw, rh, _) = decode_png_rgba(&roam_bytes).expect("decode roam sheet");
    assert_eq!((rw, rh), (504, 384));
    let manifest_bytes = fs::read(pack_dir.join("pack.toml")).expect("read manifest");
    let desk_path = pack_dir.join("desk.png");

    for (label, bad) in [
        ("garbage", b"not a png".to_vec()),
        ("empty", Vec::new()),
        ("oversized", vec![0u8; MAX_FRAME_PNG_BYTES + 1]),
    ] {
        let err = import_pack_sheet(&paths, &m.id, FramePackMode::Desk, &bad)
            .expect_err(&format!("{label} png must be rejected"));
        let expected_err = if label == "oversized" {
            FramePackImportError::FileTooLarge
        } else {
            FramePackImportError::InvalidPng
        };
        assert_eq!(err, expected_err, "unexpected error for {label}: {err}");
        assert!(
            !desk_path.exists(),
            "{label} payload created a desk sheet file"
        );
        assert_eq!(
            fs::read(pack_dir.join("pack.toml")).expect("manifest after failure"),
            manifest_bytes,
            "{label} payload rewrote pack.toml"
        );
        assert_eq!(
            fs::read(&roam_path).expect("roam after failure"),
            roam_bytes,
            "{label} payload damaged the existing roam sheet"
        );
    }
    let after_failures = load_pack_manifest(&pack_dir, &m.id).expect("manifest still parses");
    assert!(!after_failures.has_desk);
    assert!(after_failures.has_roam);

    // Unsafe pack ids are rejected before any path is touched.
    let desk_png = {
        let w = DESK_CELL_W * DESK_PACK_COLS;
        let h = DESK_CELL_H * DESK_PACK_ROWS;
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        rgba[0..4].copy_from_slice(&[255, 120, 0, 255]);
        encode_rgba_png(&rgba, w, h).expect("desk sheet png")
    };
    for bad_id in ["../escape", "_hidden", "nested/pack", r"nested\pack", ""] {
        assert_eq!(
            import_pack_sheet(&paths, bad_id, FramePackMode::Desk, &desk_png)
                .expect_err(&format!("id {bad_id:?} must be rejected")),
            FramePackImportError::InvalidPackName
        );
    }
    assert_eq!(list_frame_packs(&paths).len(), 1);
    assert!(!dir.join("escape").exists());

    // Importing Desk afterwards keeps Roam, metadata, and away state intact.
    let m_desk =
        import_pack_sheet(&paths, &m.id, FramePackMode::Desk, &desk_png).expect("import desk");
    assert!(m_desk.has_desk);
    assert!(!m_desk.has_desk_away);
    assert_eq!(m_desk.name, "Safety Pack");
    assert_eq!(m_desk.id, "safety-pack");
    assert_eq!(
        fs::read(&roam_path).expect("roam after desk import"),
        roam_bytes
    );
    let loaded = load_frame_pack_assets(&paths, &m.id).expect("load pack assets");
    assert!(loaded.roam.is_some());
    assert!(loaded.desk.is_some());
    let packs = list_frame_packs(&paths);
    assert_eq!(packs.len(), 1);
    assert_eq!(packs[0].name, "Safety Pack");
    assert!(packs[0].has_desk && packs[0].has_roam);

    delete_frame_pack(&paths, &m.id).expect("delete pack");
    assert!(list_frame_packs(&paths).is_empty());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn export_frame_pack_templates_writes_decodable_pngs_with_expected_dims() {
    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(203);
    let dir = std::env::temp_dir().join(format!(
        "meomeo_pack_template_export_{}_{uniq}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");

    let cases: [(FramePackMode, bool, &str, u32, u32); 3] = [
        (FramePackMode::Desk, false, "desk_5x3.png", 750, 360),
        (FramePackMode::Desk, true, "desk_smooth_5x4.png", 750, 480),
        (FramePackMode::Roam, false, "roam_6x4.png", 504, 384),
    ];
    for (mode, desk_smooth, file, w, h) in cases {
        let path = dir.join(file);
        export_frame_template(&path, mode, desk_smooth).expect("export template");
        let bytes = fs::read(&path).expect("read template");
        assert!(
            bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]),
            "{file} lacks a PNG signature"
        );
        let (dw, dh, rgba) = decode_png_rgba(&bytes).expect("decode template");
        assert_eq!((dw, dh), (w, h), "unexpected dimensions for {file}");
        assert_eq!(
            rgba.len(),
            (w * h * 4) as usize,
            "unexpected RGBA buffer size for {file}"
        );
        let opaque = (0..rgba.len())
            .step_by(4)
            .filter(|&i| rgba[i + 3] == 255)
            .count();
        assert!(opaque > 0, "{file} template is fully transparent");
        assert!(
            !path.with_extension("tmp").exists(),
            "{file} left a temp file behind"
        );
    }
    assert_eq!(fs::read_dir(&dir).expect("list exports").count(), 3);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn rename_and_duplicate_frame_pack_are_atomic_and_validated() {
    let uniq = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(204);
    let dir = std::env::temp_dir().join(format!(
        "meomeo_pack_rename_dup_{}_{uniq}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    let paths = resolve_data_paths_with(
        false,
        true,
        true,
        Some(dir.clone()),
        PathBuf::from(r"C:\Unused"),
    );

    let src = create_frame_pack(&paths, "Alpha Pack").expect("create alpha");
    let other = create_frame_pack(&paths, "Beta Pack").expect("create beta");
    let w = DESK_CELL_W * DESK_PACK_COLS;
    let h = DESK_CELL_H * DESK_PACK_ROWS;
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    rgba[0..4].copy_from_slice(&[20, 180, 220, 255]);
    let desk_png = encode_rgba_png(&rgba, w, h).expect("desk sheet png");
    import_pack_sheet(&paths, &src.id, FramePackMode::Desk, &desk_png).expect("import desk");
    let src_dir = frame_packs_dir(&paths).join(&src.id);
    let src_desk_bytes = fs::read(src_dir.join("desk.png")).expect("read src desk");

    // Rename keeps pack_id and desk.png intact, and allows case-only self-rename.
    let renamed = rename_frame_pack(&paths, &src.id, "Alpha Renamed").expect("rename");
    assert_eq!(renamed.id, src.id);
    assert_eq!(renamed.name, "Alpha Renamed");
    assert_eq!(
        fs::read(src_dir.join("desk.png")).expect("desk after rename"),
        src_desk_bytes
    );
    let recased = rename_frame_pack(&paths, &src.id, "ALPHA RENAMED").expect("case-only rename");
    assert_eq!(recased.id, src.id);
    assert_eq!(recased.name, "ALPHA RENAMED");

    // Duplicate name, empty name, and path-traversal pack_id are rejected.
    assert!(rename_frame_pack(&paths, &src.id, &other.name).is_err());
    assert!(rename_frame_pack(&paths, &src.id, "   ").is_err());
    assert!(rename_frame_pack(&paths, "../escape", "Safe Name").is_err());

    // Duplicate creates an independent directory with copied desk.png and pack.toml.
    let dup = duplicate_frame_pack(&paths, &src.id, "Alpha Copy").expect("duplicate");
    assert_ne!(dup.id, src.id);
    assert_eq!(dup.name, "Alpha Copy");
    assert!(dup.has_desk);
    let dup_dir = frame_packs_dir(&paths).join(&dup.id);
    assert_eq!(
        fs::read(dup_dir.join("desk.png")).expect("dup desk"),
        src_desk_bytes
    );
    assert!(dup_dir.join("pack.toml").is_file());
    fs::write(dup_dir.join("desk.png"), b"modified-copy").expect("mutate copy");
    assert_eq!(
        fs::read(src_dir.join("desk.png")).expect("src desk untouched"),
        src_desk_bytes
    );

    // Collision is rejected and leaves no _dup_*.tmp directory behind.
    assert!(duplicate_frame_pack(&paths, &src.id, "Alpha Copy").is_err());
    assert!(duplicate_frame_pack(&paths, "../escape", "Bad Copy").is_err());
    for entry in fs::read_dir(frame_packs_dir(&paths)).expect("list packs dir") {
        let name = entry
            .expect("entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        assert!(
            !name.starts_with("_dup_") && !name.ends_with(".tmp"),
            "leftover temp directory: {name}"
        );
    }

    let _ = fs::remove_dir_all(&dir);
}
