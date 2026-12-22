use super::*;
use meomeo_core::InputEvent;
use meomeo_core::DESK_PACK_ROWS;

#[test]
fn renderer_reuses_buffers_and_matches_free_functions() {
    let mut renderer = Renderer::new();
    let mut kb = KeyboardState::default();
    kb.push_event(InputEvent::KeyDown {
        scan: 0x11,
        vk: b'W' as u16,
        extended: false,
    });
    let _ = kb.take_snapshot();

    let pose = Pose {
        desk_sub: DeskSubPose::Typing,
        gaze: (0.4, -0.3),
        left_paw_mode: LeftPawMode::SlapOuter,
        right_paw_mode: RightPawMode::SlapOuter,
        ..Pose::default()
    };

    for (skin, acc, prop) in [
        (SkinId::Black, HeadAccessory::None, DeskProp::None),
        (SkinId::Orange, HeadAccessory::Glasses, DeskProp::CoffeeMug),
        (SkinId::Tuxedo, HeadAccessory::Beanie, DeskProp::MiniPlant),
    ] {
        let opts = DeskRenderOpts {
            head_accessory: acc,
            desk_prop: prop,
            show_kpm_badge: true,
            kpm: 72,
            ..DeskRenderOpts::default()
        };
        let free = render_desk(&pose, &kb, skin, true, BubbleKind::Heart, 0.5, 1.0, &opts)
            .expect("free desk");
        let cached = renderer
            .render_desk(&pose, &kb, skin, true, BubbleKind::Heart, 0.5, 1.0, &opts)
            .expect("cached desk");
        assert_eq!(cached.data(), free.data());
    }

    let roam_pose = Pose {
        view: ViewMode::Side(Facing::Left),
        roam_sub: RoamSubPose::Walk,
        walk_phase: 1.6,
        ..Pose::default()
    };
    let free_roam = render_roam(
        &roam_pose,
        SkinId::Siamese,
        None,
        HeadAccessory::Glasses,
        BubbleKind::Zzz,
        0.3,
        1.0,
    )
    .expect("free roam");
    let cached_roam = renderer
        .render_roam(
            &roam_pose,
            SkinId::Siamese,
            None,
            HeadAccessory::Glasses,
            BubbleKind::Zzz,
            0.3,
            1.0,
        )
        .expect("cached roam");
    assert_eq!(cached_roam.data(), free_roam.data());
}

#[test]
fn renderer_rejects_invalid_scales_and_hides_beanie_in_music_mode() {
    let mut renderer = Renderer::new();
    let kb = KeyboardState::default();
    let music_pose = Pose {
        desk_sub: DeskSubPose::ListeningMusic { beat_phase: 0.4 },
        ..Pose::default()
    };
    for invalid in [0.0, -1.0, f32::NAN, 100.0] {
        assert!(renderer
            .render_desk(
                &music_pose,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::MusicNote,
                0.2,
                invalid,
                &DeskRenderOpts::default(),
            )
            .is_none());
    }

    let with_beanie = renderer
        .render_desk(
            &music_pose,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::MusicNote,
            0.2,
            1.0,
            &DeskRenderOpts {
                head_accessory: HeadAccessory::Beanie,
                ..DeskRenderOpts::default()
            },
        )
        .expect("beanie music")
        .data()
        .to_vec();
    let without_beanie = renderer
        .render_desk(
            &music_pose,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::MusicNote,
            0.2,
            1.0,
            &DeskRenderOpts::default(),
        )
        .expect("plain music")
        .data()
        .to_vec();
    assert_eq!(with_beanie, without_beanie);
}

#[test]
fn beat_pulse_brightens_headphones_and_pomodoro_hud_renders_all_states() {
    let mut renderer = Renderer::new();
    let kb = KeyboardState::default();

    let calm_music = Pose {
        desk_sub: DeskSubPose::ListeningMusic { beat_phase: 0.0 },
        audio_energy: 0.5,
        audio_beat_pulse: 0.0,
        ..Pose::default()
    };
    let beat_music = Pose {
        desk_sub: DeskSubPose::ListeningMusic { beat_phase: 0.0 },
        audio_energy: 0.5,
        audio_beat_pulse: 0.9,
        ..Pose::default()
    };
    let calm_bytes = renderer
        .render_desk(
            &calm_music,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &DeskRenderOpts::default(),
        )
        .expect("calm music")
        .data()
        .to_vec();
    let beat_bytes = renderer
        .render_desk(
            &beat_music,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &DeskRenderOpts::default(),
        )
        .expect("beat music")
        .data()
        .to_vec();
    assert_ne!(calm_bytes, beat_bytes);

    let idle_pose = Pose::default();
    for (phase, paused, label) in [
        (PomodoroPhase::Focus, false, "24:59 #2/4"),
        (PomodoroPhase::ShortBreak, false, "BRK 04:30"),
        (PomodoroPhase::LongBreak, false, "LONG 14:20"),
        (PomodoroPhase::Focus, true, "PAUSE 18:42"),
    ] {
        let pm = renderer.render_desk(
            &idle_pose,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &DeskRenderOpts {
                pomodoro_hud: Some(PomodoroHud {
                    phase,
                    paused,
                    progress: 0.45,
                    label: label.to_string(),
                }),
                ..DeskRenderOpts::default()
            },
        );
        assert!(pm.is_some());
    }
}

#[test]
fn roam_renders_head_accessories_and_mirrors_cleanly() {
    let mut renderer = Renderer::new();
    let right_pose = Pose {
        view: ViewMode::Side(Facing::Right),
        roam_sub: RoamSubPose::Sit,
        ..Pose::default()
    };
    let left_pose = Pose {
        view: ViewMode::Side(Facing::Left),
        roam_sub: RoamSubPose::Sit,
        ..Pose::default()
    };

    let plain = renderer
        .render_roam(
            &right_pose,
            SkinId::Orange,
            None,
            HeadAccessory::None,
            BubbleKind::None,
            0.0,
            1.0,
        )
        .expect("plain roam")
        .data()
        .to_vec();

    for acc in [
        HeadAccessory::Glasses,
        HeadAccessory::Bow,
        HeadAccessory::Beanie,
    ] {
        let with_acc = renderer
            .render_roam(
                &right_pose,
                SkinId::Orange,
                None,
                acc,
                BubbleKind::None,
                0.0,
                1.0,
            )
            .expect("acc roam")
            .data()
            .to_vec();
        assert_ne!(with_acc, plain, "expected {acc:?} to modify roam output");
    }

    let glasses_right = renderer
        .render_roam(
            &right_pose,
            SkinId::Orange,
            None,
            HeadAccessory::Glasses,
            BubbleKind::None,
            0.0,
            1.0,
        )
        .expect("right glasses")
        .data()
        .to_vec();
    let glasses_left = renderer
        .render_roam(
            &left_pose,
            SkinId::Orange,
            None,
            HeadAccessory::Glasses,
            BubbleKind::None,
            0.0,
            1.0,
        )
        .expect("left glasses")
        .data()
        .to_vec();
    assert_ne!(glasses_right, glasses_left);
}

#[test]
fn petting_modifies_desk_and_roam_pixels_across_skins() {
    let mut renderer = Renderer::new();
    let kb = KeyboardState::default();
    let custom = CustomPalette {
        outline: [12, 12, 18],
        fur_dark: [60, 40, 90],
        fur_mid: [120, 90, 170],
        fur_light: [190, 165, 230],
        eye_dark: [20, 60, 60],
        eye_mid: [60, 180, 170],
        eye_bright: [140, 240, 230],
    };

    let normal_desk = Pose::default();
    let petted_desk = Pose {
        petted_intensity: 0.9,
        ..Pose::default()
    };
    let opts = DeskRenderOpts {
        custom_palette: Some(custom),
        ..DeskRenderOpts::default()
    };

    let d0 = renderer
        .render_desk(
            &normal_desk,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &opts,
        )
        .expect("normal desk")
        .data()
        .to_vec();
    let d1 = renderer
        .render_desk(
            &petted_desk,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &opts,
        )
        .expect("petted desk")
        .data()
        .to_vec();
    assert_ne!(d0, d1);

    let normal_roam = Pose {
        view: ViewMode::Side(Facing::Right),
        roam_sub: RoamSubPose::Sit,
        ..Pose::default()
    };
    let petted_roam = Pose {
        view: ViewMode::Side(Facing::Right),
        roam_sub: RoamSubPose::Sit,
        petted_intensity: 0.9,
        ..Pose::default()
    };
    let r0 = renderer
        .render_roam(
            &normal_roam,
            SkinId::Orange,
            Some(&custom),
            HeadAccessory::Bow,
            BubbleKind::None,
            0.0,
            1.0,
        )
        .expect("normal roam")
        .data()
        .to_vec();
    let r1 = renderer
        .render_roam(
            &petted_roam,
            SkinId::Orange,
            Some(&custom),
            HeadAccessory::Bow,
            BubbleKind::None,
            0.0,
            1.0,
        )
        .expect("petted roam")
        .data()
        .to_vec();
    assert_ne!(r0, r1);
}

#[test]
fn turbo_typing_modifies_desk_pixels_and_animates_sparks() {
    let mut renderer = Renderer::new();
    let kb = KeyboardState::default();
    let calm = Pose {
        desk_sub: DeskSubPose::Typing,
        ..Pose::default()
    };
    let turbo0 = Pose {
        desk_sub: DeskSubPose::Typing,
        turbo_typing: true,
        turbo_phase: 0.2,
        ..Pose::default()
    };
    let turbo1 = Pose {
        desk_sub: DeskSubPose::Typing,
        turbo_typing: true,
        turbo_phase: 1.5,
        ..Pose::default()
    };
    let b_calm = renderer
        .render_desk(
            &calm,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &DeskRenderOpts::default(),
        )
        .expect("calm")
        .data()
        .to_vec();
    let b_t0 = renderer
        .render_desk(
            &turbo0,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &DeskRenderOpts::default(),
        )
        .expect("turbo0")
        .data()
        .to_vec();
    let b_t1 = renderer
        .render_desk(
            &turbo1,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &DeskRenderOpts::default(),
        )
        .expect("turbo1")
        .data()
        .to_vec();
    assert_ne!(b_calm, b_t0);
    assert_ne!(b_t0, b_t1);
}

#[test]
fn pounce_lifts_roam_sprite_parabolically() {
    let mut renderer = Renderer::new();
    let crouch = Pose {
        view: ViewMode::Side(Facing::Right),
        roam_sub: RoamSubPose::Pounce,
        pounce_arc: 0.0,
        ..Pose::default()
    };
    let midair = Pose {
        view: ViewMode::Side(Facing::Right),
        roam_sub: RoamSubPose::Pounce,
        pounce_arc: 1.0,
        ..Pose::default()
    };
    let p0 = renderer
        .render_roam(
            &crouch,
            SkinId::Black,
            None,
            HeadAccessory::None,
            BubbleKind::None,
            0.0,
            1.0,
        )
        .expect("crouch")
        .data()
        .to_vec();
    let p1 = renderer
        .render_roam(
            &midair,
            SkinId::Black,
            None,
            HeadAccessory::None,
            BubbleKind::None,
            0.0,
            1.0,
        )
        .expect("midair")
        .data()
        .to_vec();
    assert_ne!(p0, p1);
}

#[test]
fn desk_paw_sprites_are_exact_mirror_images_across_x75() {
    let sheet = desk_sheet();
    for (col, label) in [
        (0, "raised"),
        (1, "mid"),
        (2, "slap_outer"),
        (3, "slap_inner"),
    ] {
        let l_ox = col * DESK_CELL_W;
        let l_oy = DESK_CELL_H;
        let r_ox = col * DESK_CELL_W;
        let r_oy = 2 * DESK_CELL_H;
        for y in 0..DESK_CELL_H {
            assert_eq!(sheet.pixel(l_ox, l_oy + y)[3], 0, "{label} left col 0");
            assert_eq!(sheet.pixel(r_ox, r_oy + y)[3], 0, "{label} right col 0");
            for x in 1..DESK_CELL_W {
                let mx = DESK_CELL_W - x;
                assert_eq!(
                    sheet.pixel(l_ox + x, l_oy + y),
                    sheet.pixel(r_ox + mx, r_oy + y),
                    "{label} mismatch at ({x}, {y}) vs ({mx}, {y})"
                );
            }
        }
    }
}

#[test]
fn swap_keyboard_desk_pixel_leaves_other_cells_and_rgb_strip_untouched() {
    let sample = [52, 56, 70, 255];
    // Cell (0,0) non-RGB pixel changes in RetroBeige
    let swapped = sprites::swap_keyboard_desk_pixel(25, 76, sample, KeyboardTheme::RetroBeige);
    assert_ne!(swapped, sample);

    // RGB strip at y == 107, x in 21..=128 stays untouched
    let rgb_px = [72, 212, 248, 255];
    assert_eq!(
        sprites::swap_keyboard_desk_pixel(45, 107, rgb_px, KeyboardTheme::Pastel),
        rgb_px
    );

    // Pixels outside cell (0,0) stay untouched
    assert_eq!(
        sprites::swap_keyboard_desk_pixel(160, 20, sample, KeyboardTheme::Mono),
        sample
    );
    assert_eq!(
        sprites::swap_keyboard_desk_pixel(25, 130, sample, KeyboardTheme::Mono),
        sample
    );
}

#[test]
fn flip_rgba_horizontal_twice_restores_exact_bytes() {
    let mut buf = vec![0u8; (DESK_CELL_W * DESK_CELL_H * 4) as usize];
    for (i, b) in buf.iter_mut().enumerate() {
        *b = ((i * 37 + 11) % 251) as u8;
    }
    let orig = buf.clone();
    flip_rgba_horizontal_in_place(&mut buf, DESK_CELL_W, DESK_CELL_H);
    assert_ne!(buf, orig);
    flip_rgba_horizontal_in_place(&mut buf, DESK_CELL_W, DESK_CELL_H);
    assert_eq!(buf, orig);
}

#[test]
fn animate_keyboard_rgb_strip_handles_all_five_modes() {
    let mut pm = Pixmap::new(DESK_CELL_W, DESK_CELL_H).expect("pixmap");
    for mode in [
        RgbLedMode::Off,
        RgbLedMode::RainbowWave,
        RgbLedMode::Breathing,
        RgbLedMode::ReactiveFlash,
        RgbLedMode::Static,
    ] {
        animate_keyboard_rgb_strip(
            &mut pm,
            mode,
            KeyboardTheme::Dark,
            1.25,
            0.7,
            true,
            0.85,
            [244, 188, 68],
        );
    }
}

#[test]
fn test_keyboard_theme_isolates_cat_master_palette() {
    let mut cache = SkinnedAtlasCache::new();
    cache.ensure(SkinId::Orange, None, KeyboardTheme::Dark);
    let dark_atlas = cache.desk_premul().to_vec();
    let sheet_w = desk_sheet().width;

    for theme in [
        KeyboardTheme::RetroBeige,
        KeyboardTheme::Pastel,
        KeyboardTheme::Mono,
    ] {
        cache.ensure(SkinId::Orange, None, theme);
        let themed_atlas = cache.desk_premul();
        let mut changed_cell00 = false;

        for (i, (&a, &b)) in dark_atlas
            .as_chunks::<4>()
            .0
            .iter()
            .zip(themed_atlas.as_chunks::<4>().0.iter())
            .enumerate()
        {
            let x = (i as u32) % sheet_w;
            let y = (i as u32) / sheet_w;
            let in_cell00 = x < DESK_CELL_W && y < DESK_CELL_H;
            let in_rgb_strip = y == 107 && (21..=128).contains(&x);
            if !in_cell00 || in_rgb_strip {
                assert_eq!(
                    a, b,
                    "pixel outside cell(0,0) or in RGB strip changed at ({x},{y})"
                );
            } else if a != b {
                changed_cell00 = true;
            }
        }
        assert!(changed_cell00, "theme {theme:?} did not change cell(0,0)");
    }

    // Also verify rendered cat head & CoffeeMug above desk (y < 200 on 360x320 canvas) are identical
    let mut renderer = Renderer::new();
    let kb = KeyboardState::default();
    let pose = Pose::default();
    let render_for = |theme: KeyboardTheme, r: &mut Renderer| -> Vec<u8> {
        let opts = DeskRenderOpts {
            keyboard_theme: theme,
            desk_prop: DeskProp::CoffeeMug,
            rgb_led_mode: RgbLedMode::Static,
            ..DeskRenderOpts::default()
        };
        r.render_desk(
            &pose,
            &kb,
            SkinId::Orange,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &opts,
        )
        .expect("render")
        .data()
        .to_vec()
    };
    let dark_img = render_for(KeyboardTheme::Dark, &mut renderer);
    let stride = (DESK_CANVAS_W as usize) * 4;
    for theme in [
        KeyboardTheme::RetroBeige,
        KeyboardTheme::Pastel,
        KeyboardTheme::Mono,
    ] {
        let img = render_for(theme, &mut renderer);
        // Cat head & CoffeeMug top region (y in 0..195 -> above desk edge y=45*3+64=199)
        assert_eq!(&dark_img[..195 * stride], &img[..195 * stride]);
    }
}

#[test]
fn test_skinned_atlas_cache_key_includes_theme() {
    let mut renderer = Renderer::new();
    let kb = KeyboardState::default();
    let pose = Pose::default();

    let render_theme = |theme: KeyboardTheme, r: &mut Renderer| -> Vec<u8> {
        let opts = DeskRenderOpts {
            keyboard_theme: theme,
            rgb_led_mode: RgbLedMode::Off,
            ..DeskRenderOpts::default()
        };
        r.render_desk(
            &pose,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &opts,
        )
        .expect("render")
        .data()
        .to_vec()
    };

    let dark_1 = render_theme(KeyboardTheme::Dark, &mut renderer);
    let retro = render_theme(KeyboardTheme::RetroBeige, &mut renderer);
    let dark_2 = render_theme(KeyboardTheme::Dark, &mut renderer);

    assert_ne!(dark_1, retro);
    assert_eq!(dark_1, dark_2);
}

#[test]
fn test_rgb_led_modes_pixel_strip_behavior() {
    let accent = [244, 188, 68];
    let strip_px = |mode: RgbLedMode, phase: f32, flash: f32, x: u32| -> [u8; 4] {
        let mut pm = Pixmap::new(DESK_CELL_W, DESK_CELL_H).expect("pixmap");
        animate_keyboard_rgb_strip(
            &mut pm,
            mode,
            KeyboardTheme::Dark,
            phase,
            0.0,
            false,
            flash,
            accent,
        );
        let off = ((107 * DESK_CELL_W + x) * 4) as usize;
        let d = pm.data();
        [d[off], d[off + 1], d[off + 2], d[off + 3]]
    };

    // Off matches dark recess
    assert_eq!(strip_px(RgbLedMode::Off, 0.0, 1.0, 75), [36, 40, 50, 255]);
    // Static uniformly matches accent
    assert_eq!(
        strip_px(RgbLedMode::Static, 0.0, 0.0, 25),
        [accent[0], accent[1], accent[2], 255]
    );
    assert_eq!(
        strip_px(RgbLedMode::Static, 2.0, 0.0, 120),
        [accent[0], accent[1], accent[2], 255]
    );
    // ReactiveFlash brighter at 1.0 than 0.0
    let f_hi = strip_px(RgbLedMode::ReactiveFlash, 0.0, 1.0, 75);
    let f_lo = strip_px(RgbLedMode::ReactiveFlash, 0.0, 0.0, 75);
    assert!(f_hi[0] > f_lo[0]);
    // RainbowWave shifts with phase
    assert_ne!(
        strip_px(RgbLedMode::RainbowWave, 0.0, 0.0, 40),
        strip_px(RgbLedMode::RainbowWave, 1.2, 0.0, 40)
    );
    // Breathing varies with phase
    assert_ne!(
        strip_px(RgbLedMode::Breathing, 0.0, 0.0, 75),
        strip_px(RgbLedMode::Breathing, 1.1, 0.0, 75)
    );
}

#[test]
fn test_desk_visual_key_static_no_redundant_redraw() {
    let pose = Pose::default();
    for mode in [RgbLedMode::Off, RgbLedMode::Static] {
        let opts1 = DeskRenderOpts {
            rgb_led_mode: mode,
            rgb_phase: 0.1,
            ..DeskRenderOpts::default()
        };
        let opts2 = DeskRenderOpts {
            rgb_led_mode: mode,
            rgb_phase: 1.9,
            ..DeskRenderOpts::default()
        };
        let k1 = DeskVisualKey::from_state(
            (100, 100),
            255,
            1.0,
            true,
            &pose,
            SkinId::Black,
            BubbleKind::None,
            0.0,
            &opts1,
            true,
        );
        let k2 = DeskVisualKey::from_state(
            (100, 100),
            255,
            1.0,
            true,
            &pose,
            SkinId::Black,
            BubbleKind::None,
            0.0,
            &opts2,
            true,
        );
        assert_eq!(k1, k2);
    }
}

#[test]
fn test_flip_rgba_horizontal_roundtrip() {
    let mut buf = vec![0u8; (DESK_CELL_W * DESK_CELL_H * 4) as usize];
    for (i, b) in buf.iter_mut().enumerate() {
        *b = ((i * 53 + 17) % 251) as u8;
    }
    let orig = buf.clone();
    flip_rgba_horizontal_in_place(&mut buf, DESK_CELL_W, DESK_CELL_H);
    assert_ne!(buf, orig);
    flip_rgba_horizontal_in_place(&mut buf, DESK_CELL_W, DESK_CELL_H);
    assert_eq!(buf, orig);
}

#[test]
fn test_desk_flip_horizontal_preserves_text_overlays() {
    let mut renderer = Renderer::new();
    let mut kb = KeyboardState::default();
    kb.push_event(meomeo_core::InputEvent::KeyDown {
        scan: 0x38,
        vk: 0x12,
        extended: false,
    });
    kb.push_event(meomeo_core::InputEvent::KeyDown {
        scan: 0x0F,
        vk: 0x09,
        extended: false,
    });
    let _ = kb.take_snapshot();

    let pose = Pose::default();
    let hud = PomodoroHud {
        phase: PomodoroPhase::Focus,
        paused: false,
        progress: 0.5,
        label: "24:59 #2/4".to_string(),
    };
    let opts_norm = DeskRenderOpts {
        show_key_popups: true,
        show_kpm_badge: true,
        kpm: 90,
        desk_prop: DeskProp::CoffeeMug,
        desk_flip_horizontal: false,
        pomodoro_hud: Some(hud.clone()),
        rgb_led_mode: RgbLedMode::Static,
        ..DeskRenderOpts::default()
    };
    let opts_flip = DeskRenderOpts {
        desk_flip_horizontal: true,
        ..opts_norm.clone()
    };

    let img_norm = renderer
        .render_desk(
            &pose,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &opts_norm,
        )
        .expect("normal")
        .data()
        .to_vec();
    let img_flip = renderer
        .render_desk(
            &pose,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &opts_flip,
        )
        .expect("flipped")
        .data()
        .to_vec();

    // Sprite area (CoffeeMug on desk) changed due to flip
    assert_ne!(img_norm, img_flip);
    // Bottom Pomodoro HUD + KPM badge overlay region below DeskBg (y = 297..311) is unflipped and byte-identical
    let stride = (DESK_CANVAS_W as usize) * 4;
    assert_eq!(
        &img_norm[297 * stride..311 * stride],
        &img_flip[297 * stride..311 * stride]
    );
}

#[test]
fn test_desk_visual_key_changes_on_flip_toggle() {
    let pose = Pose::default();
    let opts_a = DeskRenderOpts {
        desk_flip_horizontal: false,
        ..DeskRenderOpts::default()
    };
    let opts_b = DeskRenderOpts {
        desk_flip_horizontal: true,
        ..DeskRenderOpts::default()
    };
    let k0 = DeskVisualKey::from_state(
        (0, 0),
        255,
        1.0,
        true,
        &pose,
        SkinId::Black,
        BubbleKind::None,
        0.0,
        &opts_a,
        true,
    );
    let k1 = DeskVisualKey::from_state(
        (0, 0),
        255,
        1.0,
        true,
        &pose,
        SkinId::Black,
        BubbleKind::None,
        0.0,
        &opts_b,
        true,
    );
    assert_ne!(k0, k1);
}

#[test]
fn desk_atlas_5x5_roam_6x4_and_non_swapped_rows_3_4() {
    let sheet = desk_sheet();
    assert_eq!(sheet.width, 750);
    assert_eq!(sheet.height, 600);

    let rsheet = roam_sheet();
    assert_eq!(rsheet.width, 504);
    assert_eq!(rsheet.height, 384);

    let mut cache = SkinnedAtlasCache::new();
    for skin in [
        SkinId::Black,
        SkinId::Orange,
        SkinId::White,
        SkinId::Grey,
        SkinId::Tuxedo,
        SkinId::Siamese,
        SkinId::Calico,
    ] {
        cache.ensure(skin, None, KeyboardTheme::Dark);
        let baked = cache.desk_premul();
        let row3_start = (DESK_CELL_H * 3 * sheet.width * 4) as usize;
        assert_eq!(
            &baked[row3_start..],
            &sheet.premul_rgba[row3_start..],
            "rows 3 and 4 must bypass palette swap for {skin:?}"
        );
    }
}

#[test]
fn roam_crown_renders_pixels() {
    let mut renderer = Renderer::new();
    for facing in [Facing::Right, Facing::Left] {
        let pose = Pose {
            view: ViewMode::Side(facing),
            roam_sub: RoamSubPose::Sit,
            ..Pose::default()
        };
        let plain = renderer
            .render_roam(
                &pose,
                SkinId::Orange,
                None,
                HeadAccessory::None,
                BubbleKind::None,
                0.0,
                1.0,
            )
            .expect("plain roam")
            .data()
            .to_vec();
        let with_crown = renderer
            .render_roam(
                &pose,
                SkinId::Orange,
                None,
                HeadAccessory::Crown,
                BubbleKind::None,
                0.0,
                1.0,
            )
            .expect("crown roam")
            .data()
            .to_vec();
        assert_ne!(plain, with_crown);
    }
}

#[test]
fn desk_pack2_flipped_no_panic() {
    let mut renderer = Renderer::new();
    let kb = KeyboardState::default();
    let stretch = Pose {
        desk_sub: DeskSubPose::MorningStretch { elapsed_s: 1.0 },
        nudge_pulse: 0.8,
        ..Pose::default()
    };
    let yawn = Pose {
        desk_sub: DeskSubPose::Yawn { elapsed_s: 0.8 },
        nudge_pulse: 0.5,
        ..Pose::default()
    };
    for (pose, prop) in [(&stretch, DeskProp::DeskLamp), (&yawn, DeskProp::Cactus)] {
        let opts = DeskRenderOpts {
            head_accessory: HeadAccessory::Crown,
            desk_prop: prop,
            desk_flip_horizontal: true,
            rgb_led_mode: RgbLedMode::Off,
            ..DeskRenderOpts::default()
        };
        let pm = renderer
            .render_desk(
                pose,
                &kb,
                SkinId::Siamese,
                true,
                BubbleKind::WaterDrop,
                0.5,
                1.0,
                &opts,
            )
            .expect("render pack2 flipped");
        assert_eq!(pm.width(), 360);
        assert_eq!(pm.height(), 320);
    }
}

#[test]
fn pomodoro_chart_bgra_bounds() {
    use meomeo_core::{build_pomodoro_7day_bars, Lang, PomodoroDayRecord};

    let empty_bars = build_pomodoro_7day_bars(&[], "2026-12-09");
    let buf_empty = render_pomodoro_chart_bgra(&empty_bars, 280, 92, Lang::Vi);
    assert_eq!(buf_empty.len(), 280 * 92 * 4);

    let high_history = vec![PomodoroDayRecord {
        date: "2026-12-09".to_string(),
        sessions: 99,
        focus_minutes: 2475,
    }];
    let high_bars = build_pomodoro_7day_bars(&high_history, "2026-12-09");
    let buf_high = render_pomodoro_chart_bgra(&high_bars, 360, 100, Lang::En);
    assert_eq!(buf_high.len(), 360 * 100 * 4);
    assert_ne!(
        buf_empty,
        render_pomodoro_chart_bgra(&high_bars, 280, 92, Lang::Vi)
    );

    assert!(render_pomodoro_chart_bgra(&empty_bars, 0, 92, Lang::Vi).is_empty());
    assert!(render_pomodoro_chart_bgra(&empty_bars, 280, 0, Lang::En).is_empty());

    let (no_lbl_buf, layout) =
        render_pomodoro_chart_bgra_with_layout(&high_bars, 360, 160, Lang::Vi, false);
    assert_eq!(layout.width, 360);
    assert_eq!(layout.height, 160);
    assert_eq!(no_lbl_buf.len(), 360 * 160 * 4);
    assert_ne!(
        no_lbl_buf,
        render_pomodoro_chart_bgra(&high_bars, 360, 160, Lang::Vi)
    );
    assert_eq!(layout.bars[6].sessions, 99);
    assert!(layout.bars[6].is_today);
    for slot in &layout.bars {
        assert!(slot.x_left < slot.x_right);
        assert!(slot.bar_top_y <= slot.bar_bottom_y);
    }
    // Bottom label row (except 2px black border) stays pure white when bitmap labels are off.
    let label_y = (layout.bars[0].label_y + 6) as usize;
    let sample_off = (label_y * 360 + 180) * 4;
    assert_eq!(
        &no_lbl_buf[sample_off..sample_off + 4],
        &[255, 255, 255, 255]
    );
}

#[test]
fn test_desk_key_popup_and_bubble_coords_v2_and_flipped() {
    use meomeo_core::input::find_keycap;
    use meomeo_core::PhysicalKey;

    let qx = find_keycap(PhysicalKey::Q).expect("Q").desk_center().0;
    let sx = find_keycap(PhysicalKey::Space)
        .expect("Space")
        .desk_center()
        .0;
    let px = find_keycap(PhysicalKey::P).expect("P").desk_center().0;

    // Viewer-aligned normal mode: Q on left (< 180), Space near center, P on right (> 180)
    let q_norm = desk_key_popup_x(qx, false);
    let s_norm = desk_key_popup_x(sx, false);
    let p_norm = desk_key_popup_x(px, false);
    assert!(q_norm < 140.0, "Q should sit on left side: {q_norm}");
    assert!((s_norm - 180.0).abs() < 40.0, "Space near center: {s_norm}");
    assert!(p_norm > 220.0, "P should sit on right side: {p_norm}");

    // Flipped mirrors cleanly around canvas center 180
    assert!((desk_key_popup_x(qx, true) - (DESK_CANVAS_W - q_norm)).abs() < 1e-4);
    assert!((desk_key_popup_x(px, true) - (DESK_CANVAS_W - p_norm)).abs() < 1e-4);

    // Bubble anchors mirror around X=180
    assert_eq!(
        desk_bubble_anchor(BubbleKind::MusicNote, false),
        (242.0, 78.0)
    );
    assert_eq!(
        desk_bubble_anchor(BubbleKind::MusicNote, true),
        (118.0, 78.0)
    );
    assert_eq!(desk_bubble_anchor(BubbleKind::Heart, false), (246.0, 94.0));
    assert_eq!(desk_bubble_anchor(BubbleKind::Heart, true), (114.0, 94.0));
}

#[test]
fn test_roam_render_does_not_invalidate_desk_pastel_cache() {
    let mut renderer = Renderer::new();
    let kb = KeyboardState::default();
    let desk_pose = Pose::default();
    let roam_pose = Pose {
        view: ViewMode::Side(Facing::Right),
        roam_sub: RoamSubPose::Walk,
        ..Pose::default()
    };
    let opts = DeskRenderOpts {
        keyboard_theme: KeyboardTheme::Pastel,
        ..DeskRenderOpts::default()
    };

    assert!(renderer
        .render_desk(
            &desk_pose,
            &kb,
            SkinId::Orange,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &opts,
        )
        .is_some());
    assert_eq!(renderer.atlas_cache.desk_bake_count(), 1);

    assert!(renderer
        .render_roam(
            &roam_pose,
            SkinId::Orange,
            None,
            HeadAccessory::None,
            BubbleKind::None,
            0.0,
            1.0,
        )
        .is_some());
    assert!(renderer
        .render_desk(
            &desk_pose,
            &kb,
            SkinId::Orange,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &opts,
        )
        .is_some());
    assert_eq!(
        renderer.atlas_cache.desk_bake_count(),
        1,
        "render_roam must not evict desk_premul cache"
    );
}

#[test]
fn water_drop_bubble_anchor_and_dirty_key_normal_and_flipped() {
    let normal = desk_bubble_anchor(BubbleKind::WaterDrop, false);
    let flipped = desk_bubble_anchor(BubbleKind::WaterDrop, true);
    assert_eq!(normal, (246.0, 94.0));
    assert_eq!(flipped, (114.0, 94.0));
    assert!((normal.0 + flipped.0 - DESK_CANVAS_W).abs() < 1e-4);
    assert!(normal.0 > 0.0 && normal.0 < DESK_CANVAS_W);
    assert!(flipped.0 > 0.0 && flipped.0 < DESK_CANVAS_W);
    assert!(normal.1 > 0.0 && normal.1 < DESK_CANVAS_H);

    let mut renderer = Renderer::new();
    let kb = KeyboardState::default();
    let pose = Pose {
        desk_sub: DeskSubPose::ListeningMusic { beat_phase: 0.6 },
        nudge_pulse: 0.9,
        ..Pose::default()
    };
    for flip in [false, true] {
        let opts = DeskRenderOpts {
            desk_flip_horizontal: flip,
            ..DeskRenderOpts::default()
        };
        let plain = renderer
            .render_desk(
                &pose,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &opts,
            )
            .expect("render plain")
            .data()
            .to_vec();
        let with_drop = renderer
            .render_desk(
                &pose,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::WaterDrop,
                0.35,
                1.0,
                &opts,
            )
            .expect("render waterdrop")
            .data()
            .to_vec();
        assert_eq!(with_drop.len(), 360 * 320 * 4);
        assert_ne!(plain, with_drop);
    }

    let opts = DeskRenderOpts::default();
    let key_music = DeskVisualKey::from_state(
        (0, 0),
        255,
        1.0,
        true,
        &pose,
        SkinId::Black,
        BubbleKind::MusicNote,
        0.35,
        &opts,
        true,
    );
    let key_drop = DeskVisualKey::from_state(
        (0, 0),
        255,
        1.0,
        true,
        &pose,
        SkinId::Black,
        BubbleKind::WaterDrop,
        0.35,
        &opts,
        true,
    );
    assert_ne!(key_music, key_drop);
}

#[test]
fn palette_for_skin_matches_master_colors_and_updates_atlas_cache() {
    let skins = [
        SkinId::Black,
        SkinId::Orange,
        SkinId::White,
        SkinId::Grey,
        SkinId::Tuxedo,
        SkinId::Siamese,
        SkinId::Calico,
    ];
    for sk in skins {
        let pal = palette_for_skin(sk, None);
        assert_eq!(pal.as_rgb_array().len(), 7);
        let swapped_outline = sprites::swap_cat_pixel([14, 15, 20, 255], sk, None);
        assert_eq!(
            [swapped_outline[0], swapped_outline[1], swapped_outline[2]],
            pal.outline
        );
        let swapped_eye = sprites::swap_cat_pixel([244, 188, 68, 255], sk, None);
        assert_eq!(
            [swapped_eye[0], swapped_eye[1], swapped_eye[2]],
            pal.eye_bright
        );
    }

    let mut custom = palette_for_skin(SkinId::Black, None);
    let mut cache = SkinnedAtlasCache::new();
    cache.ensure(SkinId::Black, Some(&custom), KeyboardTheme::Dark);
    let before = cache.desk_premul().to_vec();
    custom.set_color_at(2, [250, 40, 120]);
    cache.ensure(SkinId::Black, Some(&custom), KeyboardTheme::Dark);
    assert_ne!(before, cache.desk_premul());
}

#[test]
fn frame_pack_png_decode_scale_bomb_and_template_tests() {
    // Valid 2x2 RGBA PNG -> scales cleanly to 150x120
    let small_rgba = [
        255u8, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 128,
    ];
    let small_png = encode_rgba_png(&small_rgba, 2, 2).expect("encode 2x2");
    let norm = decode_and_normalize_png(&small_png, 150, 120).expect("normalize");
    assert_eq!(norm.len(), 150 * 120 * 4);

    // PNG decompression bomb guard: forge IHDR with huge width/height (8000x8000)
    let mut bomb = small_png.clone();
    bomb[16..20].copy_from_slice(&8000u32.to_be_bytes());
    bomb[20..24].copy_from_slice(&8000u32.to_be_bytes());
    assert!(decode_and_normalize_png(&bomb, 150, 120).is_err());
    assert!(decode_and_normalize_png(&[1, 2, 3, 4], 150, 120).is_err());

    // Cut & compose sheet roundtrip (standard 5x3 & smooth 5x4)
    let tpl_desk = generate_template_grid_png(meomeo_core::FramePackMode::Desk, false);
    let (tw, th, trgba) = decode_png_rgba(&tpl_desk).expect("decode desk template");
    assert_eq!(
        (tw, th),
        (DESK_CELL_W * DESK_PACK_COLS, DESK_CELL_H * DESK_PACK_ROWS)
    );
    let tpl_smooth = generate_template_grid_png(meomeo_core::FramePackMode::Desk, true);
    let (sw, sh, _) = decode_png_rgba(&tpl_smooth).expect("decode smooth template");
    assert_eq!(
        (sw, sh),
        (
            DESK_CELL_W * DESK_PACK_COLS,
            DESK_CELL_H * meomeo_core::DESK_PACK_SMOOTH_ROWS
        )
    );
    let cells = cut_sheet_into_cells(
        &trgba,
        tw,
        th,
        DESK_PACK_COLS,
        DESK_PACK_ROWS,
        DESK_CELL_W,
        DESK_CELL_H,
    );
    assert_eq!(cells.len(), 15);
    let recomposed = compose_cells_into_sheet(
        &cells,
        DESK_PACK_COLS,
        DESK_PACK_ROWS,
        DESK_CELL_W,
        DESK_CELL_H,
    );
    assert_eq!(recomposed, trgba);
}

#[test]
fn frame_pack_independent_fallback_and_accessory_layers() {
    let mut cell_main = vec![0u8; (DESK_CELL_W * DESK_CELL_H * 4) as usize];
    // Paint solid red pixel at (20, 20)
    let p_idx = ((20 * DESK_CELL_W + 20) * 4) as usize;
    cell_main[p_idx..p_idx + 4].copy_from_slice(&[220, 40, 40, 255]);
    let mut cells = vec![vec![0u8; cell_main.len()]; 15];
    cells[0] = cell_main;
    let sheet = compose_cells_into_sheet(
        &cells,
        DESK_PACK_COLS,
        DESK_PACK_ROWS,
        DESK_CELL_W,
        DESK_CELL_H,
    );
    let desk_layer = premultiply_layer(
        &sheet,
        DESK_CELL_W * DESK_PACK_COLS,
        DESK_CELL_H * DESK_PACK_ROWS,
    );

    let mut acc_rgba = vec![0u8; (DESK_CELL_W * DESK_CELL_H * 4) as usize];
    let a_idx = ((25 * DESK_CELL_W + 25) * 4) as usize;
    acc_rgba[a_idx..a_idx + 4].copy_from_slice(&[40, 200, 240, 255]);
    let acc_layer = premultiply_layer(&acc_rgba, DESK_CELL_W, DESK_CELL_H);

    let mut renderer = Renderer::new();
    // Pack with ONLY desk (no roam -> roam falls back to built-in)
    renderer.set_frame_pack(Some(LoadedFramePack {
        id: "test".to_string(),
        desk: Some(desk_layer.clone()),
        has_desk_away: false,
        desk_smooth: false,
        roam: None,
        desk_accessories: vec![],
        roam_accessories: vec![],
        state_hash: 1,
        source_scale: 1,
    }));

    let pose = Pose::default();
    let kb = KeyboardState::default();
    let opts = DeskRenderOpts {
        frame_pack_hash: 1,
        ..DeskRenderOpts::default()
    };
    let without_acc = renderer
        .render_desk(
            &pose,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &opts,
        )
        .expect("desk without acc")
        .data()
        .to_vec();

    // Check keyboard pixel (at native x=50,y=90 -> canvas x=30+100=130,y=64+180=244) is transparent (built-in desk skipped!)
    let kb_px_off = ((244 * 360 + 130) * 4) as usize;
    assert_eq!(without_acc[kb_px_off + 3], 0);

    // Roam falls back cleanly to built-in sprite
    let roam_fb = renderer
        .render_roam(
            &pose,
            SkinId::Black,
            None,
            HeadAccessory::None,
            BubbleKind::None,
            0.0,
            1.0,
        )
        .expect("roam fallback");
    assert!(roam_fb.data().as_chunks::<4>().0.iter().any(|px| px[3] > 0));

    // Now enable custom accessory layer
    renderer.set_frame_pack(Some(LoadedFramePack {
        id: "test".to_string(),
        desk: Some(desk_layer),
        has_desk_away: false,
        desk_smooth: false,
        roam: None,
        desk_accessories: vec![acc_layer],
        roam_accessories: vec![],
        state_hash: 2,
        source_scale: 1,
    }));
    let with_acc = renderer
        .render_desk(
            &pose,
            &kb,
            SkinId::Black,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &DeskRenderOpts {
                frame_pack_hash: 2,
                ..opts
            },
        )
        .expect("desk with acc")
        .data()
        .to_vec();
    assert_ne!(without_acc, with_acc);
}

#[test]
fn frame_pack_smooth_5x4_uses_intermediate_cells_and_falls_back() {
    let cell_len = (DESK_CELL_W * DESK_CELL_H * 4) as usize;
    let mut cells = vec![vec![0u8; cell_len]; 20];
    let paint_cell = |buf: &mut [u8], rgb: [u8; 3]| {
        let off = ((10 * DESK_CELL_W + 10) * 4) as usize;
        buf[off..off + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
    };
    paint_cell(&mut cells[0], [200, 200, 200]); // 00 IDLE
    paint_cell(&mut cells[2], [200, 50, 50]); // 02 L-PAW
    paint_cell(&mut cells[15], [50, 200, 50]); // 15 HALF-BLINK
    paint_cell(&mut cells[16], [50, 50, 200]); // 16 L-MID
    paint_cell(&mut cells[19], [200, 200, 50]); // 19 MUSIC-MID
    let sheet = compose_cells_into_sheet(
        &cells,
        DESK_PACK_COLS,
        meomeo_core::DESK_PACK_SMOOTH_ROWS,
        DESK_CELL_W,
        DESK_CELL_H,
    );
    let layer = premultiply_layer(
        &sheet,
        DESK_CELL_W * DESK_PACK_COLS,
        DESK_CELL_H * meomeo_core::DESK_PACK_SMOOTH_ROWS,
    );

    let mut pose = Pose {
        eye_open: 0.5,
        ..Pose::default()
    };
    assert_eq!(
        frame_pack::desk_pack_cell_for_pose(&pose, &layer, false),
        (0, 0)
    );
    assert_eq!(
        frame_pack::desk_pack_cell_for_pose(&pose, &layer, true),
        (0, 3)
    );

    pose.eye_open = 1.0;
    pose.left_paw_mode = LeftPawMode::Mid;
    assert_eq!(
        frame_pack::desk_pack_cell_for_pose(&pose, &layer, true),
        (1, 3)
    );

    // Missing smooth cell 17 R-MID falls back cleanly to 03 R-PAW (or 00 if empty)
    pose.left_paw_mode = LeftPawMode::Raised;
    pose.right_paw_mode = RightPawMode::Mid;
    assert_eq!(
        frame_pack::desk_pack_cell_for_pose(&pose, &layer, true),
        (0, 0)
    );

    pose.right_paw_mode = RightPawMode::Raised;
    pose.desk_sub = DeskSubPose::ListeningMusic { beat_phase: 0.0 };
    assert_eq!(
        frame_pack::desk_pack_cell_for_pose(&pose, &layer, true),
        (4, 3)
    );
}

#[test]
fn frame_pack_fast_typing_and_turbo_never_freeze_on_single_cell() {
    let cell_len = (DESK_CELL_W * DESK_CELL_H * 4) as usize;
    let mut cells = vec![vec![0u8; cell_len]; 15];
    let paint_cell = |buf: &mut [u8], rgb: [u8; 3]| {
        let off = ((10 * DESK_CELL_W + 10) * 4) as usize;
        buf[off..off + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
    };
    paint_cell(&mut cells[0], [200, 200, 200]); // 00 IDLE
    paint_cell(&mut cells[2], [200, 50, 50]); // 02 L-PAW
    paint_cell(&mut cells[3], [50, 200, 50]); // 03 R-PAW
    paint_cell(&mut cells[4], [50, 50, 200]); // 04 BOTH
    paint_cell(&mut cells[13], [240, 200, 40]); // 13 TURBO

    let sheet = compose_cells_into_sheet(
        &cells,
        DESK_PACK_COLS,
        DESK_PACK_ROWS,
        DESK_CELL_W,
        DESK_CELL_H,
    );
    let layer = premultiply_layer(
        &sheet,
        DESK_CELL_W * DESK_PACK_COLS,
        DESK_CELL_H * DESK_PACK_ROWS,
    );

    let left_turbo = Pose {
        desk_sub: DeskSubPose::Typing,
        turbo_typing: true,
        left_paw_mode: LeftPawMode::SlapOuter,
        right_paw_mode: RightPawMode::SlapOuter,
        pack_typing: PackTypingPose::Left,
        ..Pose::default()
    };
    let right_turbo = Pose {
        pack_typing: PackTypingPose::Right,
        ..left_turbo
    };
    let rebound_turbo = Pose {
        pack_typing: PackTypingPose::Rebound,
        ..left_turbo
    };
    let both_turbo = Pose {
        pack_typing: PackTypingPose::Both,
        ..left_turbo
    };

    assert_eq!(
        frame_pack::desk_pack_cell_for_pose(&left_turbo, &layer, false),
        (2, 0)
    );
    assert_eq!(
        frame_pack::desk_pack_cell_for_pose(&right_turbo, &layer, false),
        (3, 0)
    );
    assert_eq!(
        frame_pack::desk_pack_cell_for_pose(&rebound_turbo, &layer, false),
        (3, 2)
    );
    assert_eq!(
        frame_pack::desk_pack_cell_for_pose(&both_turbo, &layer, false),
        (3, 2)
    );

    let opts = DeskRenderOpts::default();
    let k_left = DeskVisualKey::from_state(
        (0, 0),
        255,
        1.0,
        true,
        &left_turbo,
        SkinId::Black,
        BubbleKind::None,
        0.0,
        &opts,
        true,
    );
    let k_right = DeskVisualKey::from_state(
        (0, 0),
        255,
        1.0,
        true,
        &right_turbo,
        SkinId::Black,
        BubbleKind::None,
        0.0,
        &opts,
        true,
    );
    let k_rebound = DeskVisualKey::from_state(
        (0, 0),
        255,
        1.0,
        true,
        &rebound_turbo,
        SkinId::Black,
        BubbleKind::None,
        0.0,
        &opts,
        true,
    );
    assert_ne!(k_left, k_right);
    assert_ne!(k_left, k_rebound);
}

#[test]
fn partial_desk_pack_with_empty_idle_falls_back_to_first_visible_non_away_cell() {
    let cell_len = (DESK_CELL_W * DESK_CELL_H * 4) as usize;
    let mut cells = vec![vec![0u8; cell_len]; 15];
    let paint_cell = |buf: &mut [u8], rgb: [u8; 3]| {
        let off = ((10 * DESK_CELL_W + 10) * 4) as usize;
        buf[off..off + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
    };
    // Leave 00 IDLE blank, put content only in 02 L-PAW and 14 AWAY
    paint_cell(&mut cells[2], [200, 50, 50]);
    paint_cell(&mut cells[14], [100, 100, 100]);
    let sheet = compose_cells_into_sheet(
        &cells,
        DESK_PACK_COLS,
        DESK_PACK_ROWS,
        DESK_CELL_W,
        DESK_CELL_H,
    );
    let layer = premultiply_layer(
        &sheet,
        DESK_CELL_W * DESK_PACK_COLS,
        DESK_CELL_H * DESK_PACK_ROWS,
    );

    assert_eq!(
        frame_pack::desk_pack_cell_for_pose(&Pose::default(), &layer, false),
        (2, 0)
    );
}
