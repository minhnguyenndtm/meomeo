use super::*;

/// Every action must own one stable Win32 hotkey id, and ids must be unique
/// so `WM_HOTKEY` can be routed back to the right action.
#[test]
fn test_hotkey_ids_round_trip_for_every_action() {
    let mut ids = Vec::new();
    for action in HotkeyAction::ALL {
        let id = hotkey_id_for_action(action);
        assert!(
            (HOTKEY_ID_CLICK_THROUGH..=HOTKEY_ID_LASER).contains(&id),
            "{action:?} got out-of-range id {id}"
        );
        assert_eq!(action_for_hotkey_id(id), Some(action), "id {id}");
        assert!(!ids.contains(&id), "duplicate hotkey id {id}");
        ids.push(id);
    }
    ids.sort_unstable();
    assert_eq!(
        ids,
        vec![
            HOTKEY_ID_CLICK_THROUGH,
            HOTKEY_ID_POMODORO,
            HOTKEY_ID_DESK_ROAM,
            HOTKEY_ID_LASER
        ]
    );
    for unknown in [0, -1, 5, 0x7000] {
        assert_eq!(action_for_hotkey_id(unknown), None, "id {unknown}");
    }
}

/// The core bitmask uses the Win32 MOD_* bit values verbatim; `to_win32_mods`
/// must translate them faithfully and always add MOD_NOREPEAT.
#[test]
fn test_to_win32_mods_maps_every_modifier_bit() {
    assert_eq!(to_win32_mods(0).0, MOD_NOREPEAT.0);
    assert_eq!(
        to_win32_mods(HotkeyBinding::MOD_ALT).0,
        (MOD_NOREPEAT | MOD_ALT).0
    );
    assert_eq!(
        to_win32_mods(HotkeyBinding::MOD_CTRL).0,
        (MOD_NOREPEAT | MOD_CONTROL).0
    );
    assert_eq!(
        to_win32_mods(HotkeyBinding::MOD_SHIFT).0,
        (MOD_NOREPEAT | MOD_SHIFT).0
    );
    assert_eq!(
        to_win32_mods(HotkeyBinding::MOD_WIN).0,
        (MOD_NOREPEAT | MOD_WIN).0
    );
    let all = HotkeyBinding::MOD_ALT
        | HotkeyBinding::MOD_CTRL
        | HotkeyBinding::MOD_SHIFT
        | HotkeyBinding::MOD_WIN;
    let mapped = to_win32_mods(all);
    for flag in [MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN] {
        assert_eq!(mapped.0 & flag.0, flag.0, "missing {flag:?}");
    }
    // Bits outside MOD_MASK are ignored, never forwarded to RegisterHotKey.
    assert_eq!(
        to_win32_mods(0xF0 | HotkeyBinding::MOD_ALT).0,
        (MOD_NOREPEAT | MOD_ALT).0
    );
}

/// `slots_to_config` is the inverse of `apply_hotkeys`' slot bookkeeping.
#[test]
fn test_slots_to_config_copies_each_slot() {
    let ctrl_alt_m = HotkeyBinding {
        modifiers: HotkeyBinding::MOD_CTRL | HotkeyBinding::MOD_ALT,
        vk: 0x4D,
    };
    let shift_f2 = HotkeyBinding {
        modifiers: HotkeyBinding::MOD_SHIFT,
        vk: 0x71,
    };
    let slots = [Some(ctrl_alt_m), None, Some(shift_f2), None];
    let cfg = slots_to_config(&slots);
    assert_eq!(cfg.get(HotkeyAction::ToggleClickThrough), Some(ctrl_alt_m));
    assert_eq!(cfg.get(HotkeyAction::PomodoroStartPause), None);
    assert_eq!(cfg.get(HotkeyAction::ToggleDeskRoam), Some(shift_f2));
    assert_eq!(cfg.get(HotkeyAction::ToggleLaserPointer), None);

    // Empty slots override the built-in default binding.
    let empty = slots_to_config(&[None; 4]);
    for action in HotkeyAction::ALL {
        assert_eq!(empty.get(action), None, "{action:?} should be unbound");
    }

    // Stray high bits are preserved verbatim here; normalization happens when
    // the binding is applied, not when the effective config is reported.
    let dirty = HotkeyBinding {
        modifiers: 0xF0 | HotkeyBinding::MOD_CTRL,
        vk: 0x4D,
    };
    let cfg = slots_to_config(&[Some(dirty), None, None, None]);
    assert_eq!(
        cfg.get(HotkeyAction::ToggleClickThrough),
        Some(dirty),
        "slots_to_config must not silently rewrite bindings"
    );
}

/// A fresh thread must start with no registered hotkeys, so the global state
/// never leaks between the main window and tests.
#[test]
fn test_current_effective_starts_unbound() {
    let effective = current_effective();
    for action in HotkeyAction::ALL {
        assert_eq!(effective.get(action), None, "{action:?}");
    }
}
