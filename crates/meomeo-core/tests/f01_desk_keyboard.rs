//! F01 — Desk mode: mini keyboard layout, keycaps, paw zones, key popups,
//! KPM badge and mouse petting on the desk cat.
//!
//! These tests only use the public `meomeo-core` API, so they document the
//! contract that both `meomeo-render` (drawing) and `meomeo-win` (Raw Input
//! plumbing) rely on.

use meomeo_core::input::{find_keycap, MODIFIER_STUCK_TIMEOUT_SECS};
use meomeo_core::{
    InputEvent, KeyboardState, KpmTracker, PawDepth, PawZone, PettingDetector, PhysicalKey,
};

const DESK_CANVAS_W: f32 = 360.0;
const DESK_CANVAS_H: f32 = 320.0;

fn down(scan: u16, vk: u16, extended: bool) -> InputEvent {
    InputEvent::KeyDown { scan, vk, extended }
}

fn up(scan: u16, vk: u16, extended: bool) -> InputEvent {
    InputEvent::KeyUp { scan, vk, extended }
}

/// Standard (non-extended) scancode of a letter key.
fn letter_scan(ch: char) -> u16 {
    match ch {
        'A' => 0x1E,
        'S' => 0x1F,
        'D' => 0x20,
        'F' => 0x21,
        'G' => 0x22,
        'H' => 0x23,
        'J' => 0x24,
        'K' => 0x25,
        'L' => 0x26,
        'Q' => 0x10,
        'W' => 0x11,
        'E' => 0x12,
        'R' => 0x13,
        'T' => 0x14,
        'Y' => 0x15,
        'U' => 0x16,
        'I' => 0x17,
        'O' => 0x18,
        'P' => 0x19,
        'Z' => 0x2C,
        'X' => 0x2D,
        'C' => 0x2E,
        'V' => 0x2F,
        'B' => 0x30,
        'N' => 0x31,
        'M' => 0x32,
        other => panic!("no scancode for {other}"),
    }
}

// ---------------------------------------------------------------------------
// Keyboard layout geometry
// ---------------------------------------------------------------------------

#[test]
fn layout_keycaps_never_overlap_within_a_row() {
    let mut rows: [Vec<(f32, f32)>; 5] = Default::default();
    for cap in meomeo_core::input::keyboard_layout() {
        rows[cap.row as usize].push((cap.u_x, cap.u_w));
    }
    for (row, caps) in rows.iter().enumerate() {
        assert!(!caps.is_empty(), "row {row} must not be empty");
        let mut sorted = caps.clone();
        sorted.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for pair in sorted.windows(2) {
            let (ax, aw) = pair[0];
            let (bx, _bw) = pair[1];
            assert!(
                ax + aw <= bx + 1e-4,
                "row {row}: cap at {ax} (w={aw}) overlaps cap at {bx}"
            );
        }
    }
}

#[test]
fn layout_rows_are_normalized_and_cover_the_full_keyboard_width() {
    let mut rows: [Vec<(f32, f32)>; 5] = Default::default();
    for cap in meomeo_core::input::keyboard_layout() {
        assert!(cap.u_w > 0.0 && cap.u_w <= 1.0, "{:?} width", cap.key);
        assert!((0.0..=1.0).contains(&cap.u_x), "{:?} left edge", cap.key);
        rows[cap.row as usize].push((cap.u_x, cap.u_w));
    }
    assert_eq!(rows.iter().map(Vec::len).sum::<usize>(), 63);
    for (row, caps) in rows.iter().enumerate() {
        let min_x = caps.iter().fold(f32::INFINITY, |m, c| m.min(c.0));
        let max_x = caps.iter().fold(f32::NEG_INFINITY, |m, c| m.max(c.0 + c.1));
        assert!(min_x.abs() < 1e-4, "row {row} must start at u = 0");
        assert!(
            (max_x - 1.0).abs() < 1e-4,
            "row {row} must end at u = 1, got {max_x}"
        );
    }
}

#[test]
fn keycap_centres_stay_inside_the_desk_canvas() {
    for cap in meomeo_core::input::keyboard_layout() {
        let (nx, ny) = cap.normalized_center();
        assert!((0.0..=1.0).contains(&nx), "normalized x out of range: {nx}");
        assert!((0.0..=1.0).contains(&ny), "normalized y out of range: {ny}");

        let (x, y) = cap.desk_center();
        assert!(
            (100.0..=300.0).contains(&x) && (230.0..=300.0).contains(&y),
            "keycap {:?} centre ({x}, {y}) outside the mini-keyboard box",
            cap.key
        );
        assert!(x < DESK_CANVAS_W && y < DESK_CANVAS_H);
    }
}

#[test]
fn desk_projection_is_rotated_180_degrees() {
    // The mini keyboard is drawn upside-down so it reads correctly from the
    // cat's point of view: u grows to the right, v grows to the bottom.
    use meomeo_core::input::KeycapSpec;

    let bottom_right = KeycapSpec::canvas_point_on_desk(0.0, 0.0);
    let bottom_left = KeycapSpec::canvas_point_on_desk(1.0, 0.0);
    let top_right = KeycapSpec::canvas_point_on_desk(0.0, 1.0);
    let top_left = KeycapSpec::canvas_point_on_desk(1.0, 1.0);

    assert!(
        (bottom_right.0 - 287.0).abs() < 0.5 && (bottom_right.1 - 287.0).abs() < 0.5,
        "{bottom_right:?}"
    );
    assert!(
        (bottom_left.0 - 103.0).abs() < 0.5 && (bottom_left.1 - 287.0).abs() < 0.5,
        "{bottom_left:?}"
    );
    assert!(
        (top_right.0 - 281.0).abs() < 0.5 && (top_right.1 - 242.0).abs() < 0.5,
        "{top_right:?}"
    );
    assert!(
        (top_left.0 - 109.0).abs() < 0.5 && (top_left.1 - 242.0).abs() < 0.5,
        "{top_left:?}"
    );

    let centre = KeycapSpec::canvas_point_on_desk(0.5, 0.5);
    assert!(
        (centre.0 - 195.0).abs() < 0.5 && (centre.1 - 264.5).abs() < 0.5,
        "{centre:?}"
    );

    // Mirrored on both axes: larger u moves left, larger v moves up.
    assert!(
        KeycapSpec::canvas_point_on_desk(0.25, 0.5).0
            > KeycapSpec::canvas_point_on_desk(0.75, 0.5).0
    );
    assert!(
        KeycapSpec::canvas_point_on_desk(0.5, 0.25).1
            > KeycapSpec::canvas_point_on_desk(0.5, 0.75).1
    );
}

#[test]
fn space_is_one_wide_cap_in_the_centre_zone() {
    let spaces: Vec<_> = meomeo_core::input::keyboard_layout()
        .iter()
        .filter(|c| c.key == PhysicalKey::Space)
        .collect();
    assert_eq!(spaces.len(), 1, "space bar is a single wide cap, not split");
    let space = spaces[0];
    assert!(
        (space.u_w - 6.25 / 15.0).abs() < 1e-4,
        "space width {}",
        space.u_w
    );
    assert!(
        (space.u_x - 3.75 / 15.0).abs() < 1e-4,
        "space left edge {}",
        space.u_x
    );
    assert_eq!(PhysicalKey::Space.paw_zone(), PawZone::Center);

    let resolved = find_keycap(PhysicalKey::Space).expect("space must have a keycap");
    assert!((resolved.u_x - space.u_x).abs() < 1e-6);

    let (x, y) = space.desk_center();
    assert!(
        (195.0..=212.0).contains(&x) && (240.0..=252.0).contains(&y),
        "space centre ({x}, {y}) must sit in the middle of the mini keyboard"
    );
}

#[test]
fn paw_zones_band_the_keyboard_from_outer_to_inner() {
    // Paw zones follow the physical keyboard (not the mirrored canvas): the
    // left paw covers the leftmost columns, the right paw the rightmost ones.
    for cap in meomeo_core::input::keyboard_layout() {
        let u = cap.u_x + cap.u_w * 0.5;
        match cap.key.paw_zone() {
            PawZone::Center => {
                assert_eq!(cap.key, PhysicalKey::Space, "only space is centred")
            }
            PawZone::LeftOuter => assert!(
                u < 0.3,
                "{:?} at u≈{u} is too far right for LeftOuter",
                cap.key
            ),
            PawZone::LeftInner => {
                assert!(u < 0.5, "{:?} at u≈{u} must stay in the left half", cap.key)
            }
            PawZone::RightInner => assert!(
                u > 0.4,
                "{:?} at u≈{u} must stay in the middle-right",
                cap.key
            ),
            PawZone::RightOuter => assert!(
                u > 0.6,
                "{:?} at u≈{u} is too far left for RightOuter",
                cap.key
            ),
        }
    }

    // Because the keyboard is mirrored for the cat, its left paw lands on the
    // viewer's right half of the canvas and vice versa.
    for cap in meomeo_core::input::keyboard_layout() {
        let x = cap.desk_center().0;
        match cap.key.paw_zone() {
            PawZone::LeftOuter => assert!(
                x > 195.0,
                "{:?} must appear on the viewer's right half",
                cap.key
            ),
            PawZone::RightOuter => assert!(
                x < 195.0,
                "{:?} must appear on the viewer's left half",
                cap.key
            ),
            _ => {}
        }
    }
}

#[test]
fn paw_zones_match_the_documented_hand_map() {
    let expected = [
        (PhysicalKey::Escape, PawZone::LeftOuter),
        (PhysicalKey::K1, PawZone::LeftOuter),
        (PhysicalKey::K2, PawZone::LeftOuter),
        (PhysicalKey::Q, PawZone::LeftOuter),
        (PhysicalKey::W, PawZone::LeftOuter),
        (PhysicalKey::A, PawZone::LeftOuter),
        (PhysicalKey::Z, PawZone::LeftOuter),
        (PhysicalKey::LeftShift, PawZone::LeftOuter),
        (PhysicalKey::E, PawZone::LeftInner),
        (PhysicalKey::R, PawZone::LeftInner),
        (PhysicalKey::T, PawZone::LeftInner),
        (PhysicalKey::D, PawZone::LeftInner),
        (PhysicalKey::G, PawZone::LeftInner),
        (PhysicalKey::C, PawZone::LeftInner),
        (PhysicalKey::B, PawZone::LeftInner),
        (PhysicalKey::Y, PawZone::RightInner),
        (PhysicalKey::U, PawZone::RightInner),
        (PhysicalKey::H, PawZone::RightInner),
        (PhysicalKey::J, PawZone::RightInner),
        (PhysicalKey::N, PawZone::RightInner),
        (PhysicalKey::M, PawZone::RightInner),
        (PhysicalKey::Comma, PawZone::RightInner),
        (PhysicalKey::O, PawZone::RightOuter),
        (PhysicalKey::P, PawZone::RightOuter),
        (PhysicalKey::L, PawZone::RightOuter),
        (PhysicalKey::Enter, PawZone::RightOuter),
        (PhysicalKey::Backspace, PawZone::RightOuter),
        (PhysicalKey::ArrowUp, PawZone::RightOuter),
        (PhysicalKey::Numpad5, PawZone::RightOuter),
        (PhysicalKey::Space, PawZone::Center),
    ];
    for (key, zone) in expected {
        assert_eq!(key.paw_zone(), zone, "wrong paw zone for {key:?}");
    }
}

#[test]
fn only_physical_modifier_keys_are_flagged_as_modifiers() {
    let modifiers = [
        PhysicalKey::LeftControl,
        PhysicalKey::RightControl,
        PhysicalKey::LeftAlt,
        PhysicalKey::RightAlt,
        PhysicalKey::LeftShift,
        PhysicalKey::RightShift,
        PhysicalKey::LeftWin,
        PhysicalKey::RightWin,
    ];
    for key in modifiers {
        assert!(key.is_modifier(), "{key:?} must be a modifier");
    }
    for key in meomeo_core::input::keyboard_layout().iter().map(|c| c.key) {
        if !modifiers.contains(&key) {
            assert!(!key.is_modifier(), "{key:?} must not be a modifier");
        }
    }
}

// ---------------------------------------------------------------------------
// Scancode mapping + visual key redirects
// ---------------------------------------------------------------------------

#[test]
fn raw_scancodes_decode_to_the_expected_physical_keys() {
    let cases = [
        (0x01, false, PhysicalKey::Escape),
        (0x02, false, PhysicalKey::K1),
        (0x0B, false, PhysicalKey::K0),
        (0x0E, false, PhysicalKey::Backspace),
        (0x1C, false, PhysicalKey::Enter),
        (0x1C, true, PhysicalKey::Enter),
        (0x1D, false, PhysicalKey::LeftControl),
        (0x1D, true, PhysicalKey::RightControl),
        (0x2A, false, PhysicalKey::LeftShift),
        (0x36, true, PhysicalKey::RightShift),
        (0x38, false, PhysicalKey::LeftAlt),
        (0x38, true, PhysicalKey::RightAlt),
        (0x39, false, PhysicalKey::Space),
        (0x3A, false, PhysicalKey::CapsLock),
        (0x3B, false, PhysicalKey::F1),
        (0x44, false, PhysicalKey::F10),
        (0x57, false, PhysicalKey::F11),
        (0x58, false, PhysicalKey::F12),
        (0x48, true, PhysicalKey::ArrowUp),
        (0x50, true, PhysicalKey::ArrowDown),
        (0x4B, true, PhysicalKey::ArrowLeft),
        (0x4D, true, PhysicalKey::ArrowRight),
        (0x53, true, PhysicalKey::Delete),
        (0x35, true, PhysicalKey::NumpadDivide),
        (0x5B, true, PhysicalKey::LeftWin),
        (0x5C, true, PhysicalKey::RightWin),
    ];
    for (scan, extended, expected) in cases {
        assert_eq!(
            PhysicalKey::from_windows_raw(scan, extended, 0),
            Some(expected),
            "scancode {scan:#04X} extended={extended}"
        );
    }
}

#[test]
fn vk_fallback_handles_keyboards_without_scancodes() {
    assert_eq!(
        PhysicalKey::from_windows_raw(0x00, false, 0x41),
        Some(PhysicalKey::A)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0x00, false, 0x5A),
        Some(PhysicalKey::Z)
    );
    assert_eq!(
        PhysicalKey::from_windows_raw(0x00, false, 0x30),
        Some(PhysicalKey::K0)
    );
    assert_eq!(PhysicalKey::from_windows_raw(0x00, false, 0x00), None);
    assert_eq!(PhysicalKey::from_windows_raw(0x00, true, 0xFF), None);
    assert_eq!(PhysicalKey::from_windows_raw(0x7F, false, 0xFF), None);
}

#[test]
fn extra_keys_are_redirected_onto_drawn_keycaps() {
    let redirects = [
        (PhysicalKey::Grave, PhysicalKey::Escape),
        (PhysicalKey::Delete, PhysicalKey::Backspace),
        (PhysicalKey::Insert, PhysicalKey::Backspace),
        (PhysicalKey::Home, PhysicalKey::Equal),
        (PhysicalKey::PageUp, PhysicalKey::Equal),
        (PhysicalKey::End, PhysicalKey::Enter),
        (PhysicalKey::PageDown, PhysicalKey::Enter),
        (PhysicalKey::NumLock, PhysicalKey::Enter),
        (PhysicalKey::Numpad0, PhysicalKey::Enter),
        (PhysicalKey::Numpad9, PhysicalKey::Enter),
        (PhysicalKey::NumpadDivide, PhysicalKey::Enter),
        (PhysicalKey::RightControl, PhysicalKey::RightAlt),
        (PhysicalKey::F1, PhysicalKey::K1),
        (PhysicalKey::F2, PhysicalKey::K2),
        (PhysicalKey::F10, PhysicalKey::K0),
        (PhysicalKey::F11, PhysicalKey::Minus),
        (PhysicalKey::F12, PhysicalKey::Equal),
    ];
    for (from, to) in redirects {
        assert_eq!(from.visual_key(), to, "{from:?}");
        assert!(
            find_keycap(to).is_some(),
            "{to:?} (target of {from:?}) has no keycap"
        );
        assert_eq!(to.visual_key(), to, "redirects must be idempotent");
    }
    for key in meomeo_core::input::keyboard_layout().iter().map(|c| c.key) {
        assert_eq!(key.visual_key(), key, "{key:?} must map to itself");
    }
}

// ---------------------------------------------------------------------------
// Key popups + modifier chords
// ---------------------------------------------------------------------------

#[test]
fn a_keystroke_opens_one_popup_at_the_keycap_centre() {
    let mut kb = KeyboardState::default();
    kb.push_event(down(letter_scan('A'), 0, false));

    assert_eq!(kb.popups.len(), 1, "one popup per keystroke");
    let popup = &kb.popups[0];
    assert_eq!(popup.label, "A");
    assert!(!popup.is_modifier_only);
    assert_eq!(popup.age, 0.0);

    let (kx, ky) = find_keycap(PhysicalKey::A).unwrap().desk_center();
    assert!((popup.x - kx).abs() < 1e-4);
    assert!((popup.y - (ky - 8.0)).abs() < 1e-4);

    kb.push_event(up(letter_scan('A'), 0, false));
    assert_eq!(kb.popups.len(), 1, "key up must not spawn a popup");
}

#[test]
fn popups_expire_after_065_seconds() {
    let mut kb = KeyboardState::default();
    kb.push_event(down(letter_scan('K'), 0, false));

    kb.advance_popups(0.30);
    assert_eq!(kb.popups.len(), 1, "0.30s < 0.65s must keep the popup");
    kb.advance_popups(0.34);
    assert_eq!(kb.popups.len(), 1, "0.64s still below the threshold");
    kb.advance_popups(0.02);
    assert!(kb.popups.is_empty(), "0.66s must drop the popup");
}

#[test]
fn popups_are_capped_at_six_so_fast_typing_cannot_flood_the_screen() {
    let mut kb = KeyboardState::default();
    for ch in ['A', 'S', 'D', 'F', 'G', 'H', 'J', 'K'] {
        kb.push_event(down(letter_scan(ch), 0, false));
    }
    assert_eq!(kb.popups.len(), 6);
    // The two oldest popups were evicted: the head is now 'D'.
    assert_eq!(kb.popups[0].label, "D");
    assert_eq!(kb.popups[5].label, "K");
}

#[test]
fn holding_a_modifier_then_a_letter_merges_into_one_chord_popup() {
    let mut kb = KeyboardState::default();
    kb.push_event(down(0x1D, 0, false)); // LeftControl
    assert_eq!(kb.popups.len(), 1);
    assert!(kb.popups[0].is_modifier_only);
    assert_eq!(kb.popups[0].label, "CTRL");

    kb.push_event(down(letter_scan('C'), 0, false));
    assert_eq!(kb.popups.len(), 1, "chord replaces the modifier popup");
    assert_eq!(kb.popups[0].label, "CTRL+C");
    assert!(!kb.popups[0].is_modifier_only);
}

#[test]
fn stacked_modifiers_show_the_full_prefix() {
    let mut kb = KeyboardState::default();
    kb.push_event(down(0x1D, 0, false)); // LeftControl
    kb.push_event(down(0x2A, 0, false)); // LeftShift
    kb.push_event(down(0x38, 0, false)); // LeftAlt
    assert_eq!(kb.popups.len(), 1);
    assert_eq!(kb.popups[0].label, "CTRL+ALT+SHIFT");
    assert!(kb.has_any_modifier_pressed());
    assert!(kb.is_key_pressed(PhysicalKey::LeftControl));
    assert!(kb.is_key_pressed(PhysicalKey::LeftShift));
    assert!(kb.is_key_pressed(PhysicalKey::LeftAlt));
}

#[test]
fn repeated_keydown_without_keyup_is_not_a_new_keystroke() {
    let mut kb = KeyboardState::default();
    kb.push_event(down(letter_scan('A'), 0, false));
    kb.push_event(down(letter_scan('A'), 0, false)); // auto-repeat
    assert_eq!(kb.popups.len(), 1, "auto-repeat must not spam popups");
    assert_eq!(kb.kpm.current_kpm(), 1, "auto-repeat must not inflate KPM");

    kb.push_event(up(letter_scan('A'), 0, false));
    kb.push_event(down(letter_scan('A'), 0, false));
    assert_eq!(kb.kpm.current_kpm(), 2, "a real re-press counts again");
}

#[test]
fn stuck_modifiers_are_released_by_the_timeout() {
    assert!((MODIFIER_STUCK_TIMEOUT_SECS - 2.5).abs() < 1e-6);
    let mut kb = KeyboardState::default();
    kb.push_event(down(0x1D, 0, false)); // LeftControl
    assert!(kb.is_key_pressed(PhysicalKey::LeftControl));

    kb.advance_popups(2.4);
    assert!(
        kb.is_key_pressed(PhysicalKey::LeftControl),
        "still held before the 2.5s timeout"
    );
    kb.advance_popups(0.2);
    assert!(
        !kb.is_key_pressed(PhysicalKey::LeftControl),
        "safety release after 2.5s of silence"
    );
    assert!(!kb.has_any_modifier_pressed());
}

// ---------------------------------------------------------------------------
// KPM badge
// ---------------------------------------------------------------------------

#[test]
fn kpm_counts_presses_inside_the_rolling_minute() {
    let mut kpm = KpmTracker::default();
    for _ in 0..25 {
        kpm.record_keystroke();
    }
    assert_eq!(kpm.current_kpm(), 25);

    for _ in 0..59 {
        kpm.advance(1.0);
    }
    assert_eq!(kpm.current_kpm(), 25, "still inside the 60s window");

    kpm.advance(1.0);
    assert_eq!(kpm.current_kpm(), 0, "window rolled over");

    kpm.advance(f32::NAN);
    kpm.advance(-1.0);
    kpm.advance(0.0);
    assert_eq!(kpm.current_kpm(), 0, "invalid dt must be ignored");
}

#[test]
fn kpm_buckets_age_out_one_second_at_a_time() {
    let mut kpm = KpmTracker::default();
    kpm.record_keystroke(); // bucket 0
    kpm.advance(1.0); // bucket 1 becomes current, bucket 0 still counted
    assert_eq!(kpm.current_kpm(), 1);
    kpm.record_keystroke();
    assert_eq!(kpm.current_kpm(), 2);
    for _ in 0..58 {
        kpm.advance(1.0);
    }
    assert_eq!(kpm.current_kpm(), 2, "both presses stay in the window");
}

// ---------------------------------------------------------------------------
// Snapshot hand-off to CatBrain
// ---------------------------------------------------------------------------

#[test]
fn snapshot_exposes_input_and_clears_per_tick_state() {
    let mut kb = KeyboardState::default();
    kb.push_event(InputEvent::MouseMove { dx: 3.0, dy: -4.0 });
    kb.push_event(down(letter_scan('A'), 0, false));

    let snap = kb.take_snapshot();
    assert_eq!(snap.pressed_count, 1);
    assert_eq!(snap.paw_strokes, vec![PawZone::LeftOuter]);
    assert_eq!(snap.held_left_paw, Some(PawDepth::Outer));
    assert_eq!(snap.held_right_paw, None);
    assert_eq!(snap.mouse_dx, 3.0);
    assert_eq!(snap.mouse_dy, -4.0);
    assert!(snap.wake_action);
    assert!(snap.any_activity);
    assert!(snap.had_keystroke);
    assert_eq!(snap.kpm, 1);

    let second = kb.take_snapshot();
    assert_eq!(second.mouse_dx, 0.0);
    assert_eq!(second.mouse_dy, 0.0);
    assert!(!second.wake_action, "wake_action is edge triggered");
    assert!(!second.any_activity);
    assert!(!second.had_keystroke);
    assert!(second.paw_strokes.is_empty());
    assert_eq!(second.pressed_count, 1, "the key is still physically held");
}

#[test]
fn held_paw_depth_follows_the_most_recent_key_of_each_hand() {
    let mut kb = KeyboardState::default();

    kb.push_event(down(0x2A, 0, false)); // LeftShift -> LeftOuter
    assert_eq!(kb.take_snapshot().held_left_paw, Some(PawDepth::Outer));

    kb.push_event(down(letter_scan('E'), 0, false)); // E -> LeftInner
    assert_eq!(kb.take_snapshot().held_left_paw, Some(PawDepth::Inner));

    kb.push_event(up(letter_scan('E'), 0, false));
    assert_eq!(
        kb.take_snapshot().held_left_paw,
        Some(PawDepth::Outer),
        "falls back to the still-held shift key"
    );

    kb.push_event(down(letter_scan('Y'), 0, false)); // RightInner
    assert_eq!(kb.take_snapshot().held_right_paw, Some(PawDepth::Inner));
    kb.push_event(up(letter_scan('Y'), 0, false));
    assert_eq!(kb.take_snapshot().held_right_paw, None);

    kb.push_event(up(0x2A, 0, false)); // release LeftShift
    kb.push_event(down(0x39, 0, false)); // Space
    let snap = kb.take_snapshot();
    assert!(snap.space_held);
    assert_eq!(snap.held_left_paw, None, "space is a centre paw key");
}

#[test]
fn unmapped_keys_still_wake_the_cat_and_stroke_the_centre() {
    let mut kb = KeyboardState::default();
    kb.push_event(down(0x00, 0xFF, true));
    let snap = kb.take_snapshot();
    assert_eq!(snap.paw_strokes, vec![PawZone::Center]);
    assert!(snap.had_keystroke);
    assert_eq!(snap.pressed_count, 0, "no visual keycap for an unknown key");
    assert!(snap.wake_action);

    kb.push_event(down(0x00, 0xFF, true));
    assert!(kb.take_snapshot().paw_strokes.is_empty());
}

#[test]
fn mouse_buttons_only_wake_the_cat_on_press() {
    let mut kb = KeyboardState::default();
    kb.push_event(InputEvent::MouseButton {
        btn: meomeo_core::MouseButton::Left,
        down: true,
    });
    let pressed = kb.take_snapshot();
    assert!(pressed.mouse_left_down);
    assert!(pressed.wake_action);

    kb.push_event(InputEvent::MouseButton {
        btn: meomeo_core::MouseButton::Left,
        down: false,
    });
    let released = kb.take_snapshot();
    assert!(!released.mouse_left_down);
    assert!(!released.wake_action, "release must not wake the cat");
}

// ---------------------------------------------------------------------------
// Petting detector
// ---------------------------------------------------------------------------

/// A stroke of 10px per 10ms frame == 1000 px/s, inside the petting band.
fn stroke_frames(detector: &mut PettingDetector, frames: usize) -> bool {
    let mut any_heart = false;
    for _ in 0..frames {
        any_heart |= detector.update(0.01, true, 10.0, 0.0, true).heart_trigger;
    }
    any_heart
}

#[test]
fn petting_needs_a_full_140px_stroke_before_reacting() {
    let mut detector = PettingDetector::new();
    for frame in 1..=13 {
        let out = detector.update(0.01, true, 10.0, 0.0, true);
        assert!(
            !out.active,
            "frame {frame} is only {}px of stroke",
            frame * 10
        );
        assert!(!out.heart_trigger);
    }
    let fourteenth = detector.update(0.01, true, 10.0, 0.0, true);
    assert!(fourteenth.active, "140px of stroke starts the pet reaction");
    assert!(fourteenth.heart_trigger, "first pet frame spawns a heart");
    assert!(fourteenth.chime_trigger, "first pet frame plays the chime");
}

#[test]
fn heart_is_rate_limited_but_the_pose_stays_petted() {
    let mut detector = PettingDetector::new();
    assert!(stroke_frames(&mut detector, 14));

    let next = detector.update(0.01, true, 10.0, 0.0, true);
    assert!(next.active);
    assert!(!next.heart_trigger, "0.9s heart cooldown");
    assert!(!next.chime_trigger, "3.5s chime cooldown");

    let mut intensity = 0.0;
    for _ in 0..40 {
        intensity = detector.update(0.01, true, 10.0, 0.0, true).intensity;
    }
    assert!(intensity > 0.9, "petted intensity only reached {intensity}");
}

#[test]
fn stopping_the_stroke_lets_the_pet_reaction_fade() {
    let mut detector = PettingDetector::new();
    assert!(stroke_frames(&mut detector, 14));

    let mut expired_at = None;
    for frame in 0..200 {
        if !detector.update(0.01, true, 0.0, 0.0, true).active {
            expired_at = Some(frame);
            break;
        }
    }
    let frame = expired_at.expect("pet reaction must expire after the stroke stops");
    assert!(frame > 100, "1.6s timer ended too early at frame {frame}");

    let out = detector.update(0.01, true, 0.0, 0.0, true);
    assert!(!out.active);
    assert!(!out.heart_trigger);
}

#[test]
fn fast_cursor_shakes_do_not_count_as_petting() {
    let mut detector = PettingDetector::new();
    for _ in 0..40 {
        let out = detector.update(0.01, true, 100.0, 0.0, true); // 10 000 px/s
        assert!(!out.active, "shaking too fast is hunting, not petting");
        assert_eq!(out.intensity, 0.0);
    }
}

#[test]
fn slow_drags_and_outside_hitbox_do_not_count_as_petting() {
    let mut slow = PettingDetector::new();
    for _ in 0..400 {
        assert!(!slow.update(0.01, true, 0.4, 0.0, true).active); // 40 px/s
    }

    let mut outside = PettingDetector::new();
    for _ in 0..400 {
        assert!(!outside.update(0.01, false, 10.0, 0.0, true).active);
    }
}

#[test]
fn disabling_petting_stops_the_reaction_immediately() {
    let mut detector = PettingDetector::new();
    assert!(stroke_frames(&mut detector, 14));

    for _ in 0..250 {
        let out = detector.update(0.01, true, 0.0, 0.0, false);
        assert!(!out.active, "disabled petting must never stay active");
        assert!(!out.heart_trigger);
    }
}

#[test]
fn diagonal_strokes_use_euclidean_distance() {
    // 6/8/10 triangle: 6px + 8px per frame is a 10px stroke.
    let mut detector = PettingDetector::new();
    let mut heart = false;
    for _ in 0..14 {
        heart |= detector.update(0.01, true, 6.0, 8.0, true).heart_trigger;
    }
    assert!(heart, "diagonal strokes must accumulate 140px too");
}
