use super::*;

#[test]
fn every_key_in_layout_is_unique() {
    let mut seen = HashSet::new();
    for cap in keyboard_layout() {
        assert!(
            seen.insert(cap.key),
            "duplicate key in layout: {:?}",
            cap.key
        );
    }
    assert_eq!(keyboard_layout().len(), 63);
}

#[test]
fn row_widths_sum_to_fifteen() {
    let mut row_sums = [0.0f32; 5];
    for cap in keyboard_layout() {
        row_sums[cap.row as usize] += cap.u_w * 15.0;
    }
    for (i, sum) in row_sums.iter().enumerate() {
        assert!((sum - 15.0).abs() < 1e-4, "row {i} width sum was {sum}");
    }
}

#[test]
fn alt_tab_chord_replaces_modifier_popup_and_blocks_key_repeat() {
    let mut kb = KeyboardState::default();
    // LeftAlt down + key-repeat
    kb.push_event(InputEvent::KeyDown {
        scan: 0x38,
        vk: 0xA4,
        extended: false,
    });
    kb.push_event(InputEvent::KeyDown {
        scan: 0x38,
        vk: 0xA4,
        extended: false,
    });
    assert_eq!(kb.kpm.current_kpm(), 1);
    assert_eq!(kb.popups.len(), 1);
    assert_eq!(kb.popups[0].label, "ALT");

    // Tab down + key-repeat while LeftAlt is held
    kb.push_event(InputEvent::KeyDown {
        scan: 0x0F,
        vk: 0x09,
        extended: false,
    });
    kb.push_event(InputEvent::KeyDown {
        scan: 0x0F,
        vk: 0x09,
        extended: false,
    });
    assert_eq!(kb.kpm.current_kpm(), 2);
    assert_eq!(kb.popups.len(), 1);
    assert_eq!(kb.popups[0].label, "ALT+TAB");

    // Release both
    kb.push_event(InputEvent::KeyUp {
        scan: 0x0F,
        vk: 0x09,
        extended: false,
    });
    kb.push_event(InputEvent::KeyUp {
        scan: 0x38,
        vk: 0xA4,
        extended: false,
    });
    assert!(kb.pressed_physical.is_empty());
    assert!(kb.pressed_visual.is_empty());
    assert!(!kb.has_any_modifier_pressed());
}

#[test]
fn multi_modifier_chords_format_canonically() {
    let mut kb = KeyboardState::default();
    // Ctrl + Shift + S
    kb.push_event(InputEvent::KeyDown {
        scan: 0x1D,
        vk: 0xA2,
        extended: false,
    });
    kb.push_event(InputEvent::KeyDown {
        scan: 0x2A,
        vk: 0xA0,
        extended: false,
    });
    kb.push_event(InputEvent::KeyDown {
        scan: 0x1F,
        vk: b'S' as u16,
        extended: false,
    });
    assert_eq!(kb.popups.len(), 1);
    assert_eq!(kb.popups[0].label, "CTRL+SHIFT+S");

    kb.push_event(InputEvent::KeyUp {
        scan: 0x1F,
        vk: b'S' as u16,
        extended: false,
    });
    kb.push_event(InputEvent::KeyUp {
        scan: 0x2A,
        vk: 0xA0,
        extended: false,
    });
    kb.push_event(InputEvent::KeyUp {
        scan: 0x1D,
        vk: 0xA2,
        extended: false,
    });

    // Win + D
    kb.push_event(InputEvent::KeyDown {
        scan: 0x5B,
        vk: 0x5B,
        extended: true,
    });
    kb.push_event(InputEvent::KeyDown {
        scan: 0x20,
        vk: b'D' as u16,
        extended: false,
    });
    assert_eq!(kb.popups.len(), 2);
    assert_eq!(kb.popups[1].label, "WIN+D");
}

#[test]
fn stuck_modifier_auto_releases_after_timeout() {
    let mut kb = KeyboardState::default();
    kb.push_event(InputEvent::KeyDown {
        scan: 0x38,
        vk: 0xA4,
        extended: false,
    });
    assert!(kb.has_any_modifier_pressed());

    kb.advance_popups(MODIFIER_STUCK_TIMEOUT_SECS + 0.1);
    assert!(!kb.has_any_modifier_pressed());
    assert!(kb.pressed_physical.is_empty());

    kb.push_event(InputEvent::KeyDown {
        scan: 0x1E,
        vk: b'A' as u16,
        extended: false,
    });
    assert_eq!(kb.popups.len(), 1);
    assert_eq!(kb.popups[0].label, "A");
}

#[test]
fn maps_tab_and_all_modifiers() {
    assert_eq!(
        PhysicalKey::from_windows_raw(0x0F, false, 0x09),
        Some(PhysicalKey::Tab)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0, false, 0x09),
        Some(PhysicalKey::Tab)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0x38, false, 0xA4),
        Some(PhysicalKey::LeftAlt)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0x38, true, 0xA5),
        Some(PhysicalKey::RightAlt)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0x1D, false, 0xA2),
        Some(PhysicalKey::LeftControl)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0x1D, true, 0xA3),
        Some(PhysicalKey::RightControl)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0x2A, false, 0xA0),
        Some(PhysicalKey::LeftShift)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0x36, false, 0xA1),
        Some(PhysicalKey::RightShift)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0x5B, true, 0x5B),
        Some(PhysicalKey::LeftWin)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0x5C, true, 0x5C),
        Some(PhysicalKey::RightWin)
    );
    // VK-only fallback
    assert_eq!(
        PhysicalKey::from_windows_raw(0, true, 0x12),
        Some(PhysicalKey::RightAlt)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0, false, 0x11),
        Some(PhysicalKey::LeftControl)
    );
}

#[test]
fn refreshed_modifier_does_not_timeout_while_held() {
    let mut kb = KeyboardState::default();
    kb.push_event(InputEvent::KeyDown {
        scan: 0x38,
        vk: 0xA4,
        extended: false,
    });
    kb.advance_popups(2.0);
    kb.refresh_modifier(PhysicalKey::LeftAlt);
    kb.advance_popups(1.0);
    assert!(kb.is_key_pressed(PhysicalKey::LeftAlt));

    kb.push_event(InputEvent::KeyDown {
        scan: 0x0F,
        vk: 0x09,
        extended: false,
    });
    assert_eq!(kb.popups.last().map(|p| p.label.as_str()), Some("ALT+TAB"));
}

#[test]
fn kpm_tracker_counts_and_decays_over_60_seconds() {
    let mut kpm = KpmTracker::default();
    for _ in 0..15 {
        kpm.record_keystroke();
    }
    assert_eq!(kpm.current_kpm(), 15);

    kpm.advance(30.0);
    for _ in 0..10 {
        kpm.record_keystroke();
    }
    assert_eq!(kpm.current_kpm(), 25);

    // Advance another 30s -> first 15 expire, 10 remain
    kpm.advance(30.0);
    assert_eq!(kpm.current_kpm(), 10);

    // Advance >= 60s -> all expire
    kpm.advance(60.0);
    assert_eq!(kpm.current_kpm(), 0);
}

#[test]
fn kpm_ignores_key_repeat_held_events() {
    let mut kb = KeyboardState::default();
    for _ in 0..5 {
        kb.push_event(InputEvent::KeyDown {
            scan: 0x1E,
            vk: b'A' as u16,
            extended: false,
        });
    }
    assert_eq!(kb.kpm.current_kpm(), 1);
}

#[test]
fn petting_detector_distinguishes_gentle_strokes_from_idle_and_fast_shakes() {
    let mut det = PettingDetector::new();

    // Stationary cursor inside hitbox does not trigger petting.
    for _ in 0..30 {
        let out = det.update(0.016, true, 0.0, 0.0, true);
        assert!(!out.active);
        assert!(out.intensity < 0.01);
    }

    // Fast shake (~3000 px/s) yields to Hunting and does not trigger petting.
    for _ in 0..30 {
        let out = det.update(0.016, true, 48.0, 0.0, true);
        assert!(!out.active);
        assert!(out.intensity < 0.01);
    }

    // Gentle strokes (~500 px/s) inside hitbox trigger petting & decay once stopped.
    let mut saw_chime = false;
    let mut saw_heart = false;
    for _ in 0..30 {
        let out = det.update(0.016, true, 8.0, 0.0, true);
        saw_chime |= out.chime_trigger;
        saw_heart |= out.heart_trigger;
    }
    let peak = det.update(0.016, true, 8.0, 0.0, true);
    assert!(peak.active);
    assert!(peak.intensity > 0.35);
    assert!(saw_chime);
    assert!(saw_heart);

    // Stop moving and let timer + spring decay back to 0.
    for _ in 0..160 {
        det.update(0.016, true, 0.0, 0.0, true);
    }
    let calm = det.update(0.016, true, 0.0, 0.0, true);
    assert!(!calm.active);
    assert!(calm.intensity < 0.02);
}

#[test]
fn screen_aligned_paw_zones_cover_left_right_and_center() {
    use PhysicalKey::*;

    for k in [
        Escape,
        Grave,
        F1,
        F2,
        F3,
        K1,
        K2,
        Tab,
        Q,
        W,
        CapsLock,
        A,
        S,
        LeftShift,
        Z,
        X,
        LeftControl,
        LeftWin,
        LeftAlt,
    ] {
        assert_eq!(k.paw_zone(), PawZone::LeftOuter, "{k:?}");
    }

    for k in [F4, F5, F6, K3, K4, K5, E, R, T, D, F, G, C, V, B] {
        assert_eq!(k.paw_zone(), PawZone::LeftInner, "{k:?}");
    }

    for k in [F7, F8, F9, K6, K7, K8, Y, U, I, H, J, K, N, M, Comma] {
        assert_eq!(k.paw_zone(), PawZone::RightInner, "{k:?}");
    }

    for k in [
        F10,
        F11,
        F12,
        K9,
        K0,
        Minus,
        Equal,
        Backspace,
        O,
        P,
        LeftBracket,
        RightBracket,
        Backslash,
        L,
        Semicolon,
        Quote,
        Enter,
        Period,
        Slash,
        RightShift,
        RightAlt,
        RightWin,
        RightControl,
        Insert,
        Delete,
        Home,
        End,
        PageUp,
        PageDown,
        ArrowUp,
        ArrowDown,
        ArrowLeft,
        ArrowRight,
        NumLock,
        Numpad0,
        Numpad1,
        Numpad2,
        Numpad3,
        Numpad4,
        Numpad5,
        Numpad6,
        Numpad7,
        Numpad8,
        Numpad9,
        NumpadDecimal,
        NumpadAdd,
        NumpadSubtract,
        NumpadMultiply,
        NumpadDivide,
    ] {
        assert_eq!(k.paw_zone(), PawZone::RightOuter, "{k:?}");
    }

    assert_eq!(Space.paw_zone(), PawZone::Center);
}

#[test]
fn raw_input_distinguishes_numpad_and_navigation_from_left_top_row() {
    // Top-row 1..5 -> Left half
    assert_eq!(
        PhysicalKey::from_windows_raw(0x02, false, b'1' as u16).map(PhysicalKey::paw_zone),
        Some(PawZone::LeftOuter)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0x06, false, b'5' as u16).map(PhysicalKey::paw_zone),
        Some(PawZone::LeftInner)
    );

    // Numpad 1..5 (even with NumLock off VK fallback or NumLock on VK_NUMPAD1..5) -> RightOuter
    assert_eq!(
        PhysicalKey::from_windows_raw(0x4F, false, 0x61),
        Some(PhysicalKey::Numpad1)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0x4C, false, 0x65),
        Some(PhysicalKey::Numpad5)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0x4F, false, 0x23).map(PhysicalKey::paw_zone),
        Some(PawZone::RightOuter)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0x4C, false, 0x0C).map(PhysicalKey::paw_zone),
        Some(PawZone::RightOuter)
    );

    // Extended navigation keys -> RightOuter
    for (scan, vk, expected) in [
        (0x52, 0x2D, PhysicalKey::Insert),
        (0x47, 0x24, PhysicalKey::Home),
        (0x4F, 0x23, PhysicalKey::End),
        (0x49, 0x21, PhysicalKey::PageUp),
        (0x51, 0x22, PhysicalKey::PageDown),
        (0x35, 0x6F, PhysicalKey::NumpadDivide),
    ] {
        let pk = PhysicalKey::from_windows_raw(scan, true, vk).expect("extended key");
        assert_eq!(pk, expected);
        assert_eq!(pk.paw_zone(), PawZone::RightOuter);
        assert!(find_keycap(pk).is_some());
    }
}

#[test]
fn unmapped_held_key_repeat_does_not_inflate_kpm() {
    let mut kb = KeyboardState::default();
    // Media/unmapped scancode 0x7E
    assert_eq!(PhysicalKey::from_windows_raw(0x7E, false, 0xFF), None);
    for _ in 0..10 {
        kb.push_event(InputEvent::KeyDown {
            scan: 0x7E,
            vk: 0xFF,
            extended: false,
        });
    }
    assert_eq!(kb.kpm.current_kpm(), 1);

    kb.push_event(InputEvent::KeyUp {
        scan: 0x7E,
        vk: 0xFF,
        extended: false,
    });
    kb.push_event(InputEvent::KeyDown {
        scan: 0x7E,
        vk: 0xFF,
        extended: false,
    });
    assert_eq!(kb.kpm.current_kpm(), 2);
}

#[test]
fn petting_detector_rejects_non_finite_and_non_positive_dt() {
    for dt in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0, -0.05] {
        let mut det = PettingDetector::new();
        let out = det.update(dt, true, 10.0, 0.0, true);
        assert!(out.intensity.is_finite(), "dt = {dt}");
        assert!(!out.heart_trigger, "dt = {dt}");
        assert!(!out.chime_trigger, "dt = {dt}");
        assert!(!out.active, "dt = {dt}");
    }

    // Detector still works normally after bad dt frames.
    let mut det = PettingDetector::new();
    for dt in [f32::NAN, 0.0, -1.0] {
        det.update(dt, true, 50.0, 0.0, true);
    }
    let mut triggered = false;
    for _ in 0..64 {
        let out = det.update(0.05, true, 10.0, 0.0, true);
        triggered |= out.active;
    }
    assert!(triggered, "detector stuck after bad dt frames");

    // NaN dx/dy must not poison stroke accumulation.
    let mut det = PettingDetector::new();
    det.update(0.05, true, f32::NAN, f32::INFINITY, true);
    let out = det.update(0.05, true, 10.0, 0.0, true);
    assert!(out.intensity.is_finite());
}

#[test]
fn petting_detector_bad_dt_preserves_prior_accumulated_state() {
    let mut det = PettingDetector::new();
    let mut out = det.update(0.05, true, 10.0, 0.0, true);
    for _ in 0..100 {
        out = det.update(0.05, true, 10.0, 0.0, true);
        if out.active && out.intensity > 0.0 {
            break;
        }
    }
    assert!(out.active && out.intensity > 0.0, "warmup did not activate");
    let prev_intensity = out.intensity;
    for dt in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0, -0.016] {
        let bad = det.update(dt, true, 10.0, 0.0, true);
        assert!(bad.active, "dt = {dt}");
        assert!(!bad.heart_trigger, "dt = {dt}");
        assert!(!bad.chime_trigger, "dt = {dt}");
        assert!(
            (bad.intensity - prev_intensity).abs() < 1e-6,
            "dt = {dt}: {} vs {prev_intensity}",
            bad.intensity
        );
    }
}
