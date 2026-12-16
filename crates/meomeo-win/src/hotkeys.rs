use std::cell::RefCell;

use meomeo_core::{HotkeyAction, HotkeyBinding, HotkeyConfig};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT, MOD_WIN,
};

pub const HOTKEY_ID_CLICK_THROUGH: i32 = 1;
pub const HOTKEY_ID_POMODORO: i32 = 2;
pub const HOTKEY_ID_DESK_ROAM: i32 = 3;
pub const HOTKEY_ID_LASER: i32 = 4;

pub const fn hotkey_id_for_action(action: HotkeyAction) -> i32 {
    match action {
        HotkeyAction::ToggleClickThrough => HOTKEY_ID_CLICK_THROUGH,
        HotkeyAction::PomodoroStartPause => HOTKEY_ID_POMODORO,
        HotkeyAction::ToggleDeskRoam => HOTKEY_ID_DESK_ROAM,
        HotkeyAction::ToggleLaserPointer => HOTKEY_ID_LASER,
    }
}

pub const fn action_for_hotkey_id(id: i32) -> Option<HotkeyAction> {
    match id {
        HOTKEY_ID_CLICK_THROUGH => Some(HotkeyAction::ToggleClickThrough),
        HOTKEY_ID_POMODORO => Some(HotkeyAction::PomodoroStartPause),
        HOTKEY_ID_DESK_ROAM => Some(HotkeyAction::ToggleDeskRoam),
        HOTKEY_ID_LASER => Some(HotkeyAction::ToggleLaserPointer),
        _ => None,
    }
}

fn to_win32_mods(modifiers: u32) -> HOT_KEY_MODIFIERS {
    let mut m = MOD_NOREPEAT;
    if (modifiers & HotkeyBinding::MOD_ALT) != 0 {
        m |= MOD_ALT;
    }
    if (modifiers & HotkeyBinding::MOD_CTRL) != 0 {
        m |= MOD_CONTROL;
    }
    if (modifiers & HotkeyBinding::MOD_SHIFT) != 0 {
        m |= MOD_SHIFT;
    }
    if (modifiers & HotkeyBinding::MOD_WIN) != 0 {
        m |= MOD_WIN;
    }
    m
}

#[derive(Debug, Clone)]
pub struct HotkeyApplyReport {
    pub effective: HotkeyConfig,
    pub failed_actions: Vec<HotkeyAction>,
}

#[derive(Default)]
struct HotkeyManager {
    registered: [Option<HotkeyBinding>; 4],
    suspended: bool,
}

thread_local! {
    static HOTKEYS: RefCell<HotkeyManager> = RefCell::new(HotkeyManager::default());
}

unsafe fn register_slot(
    hwnd: HWND,
    action: HotkeyAction,
    binding: HotkeyBinding,
) -> Result<(), u32> {
    let id = hotkey_id_for_action(action);
    match RegisterHotKey(hwnd, id, to_win32_mods(binding.modifiers), binding.vk) {
        Ok(()) => Ok(()),
        Err(err) => Err(err.code().0 as u32),
    }
}

unsafe fn unregister_slot(hwnd: HWND, action: HotkeyAction) {
    let _ = UnregisterHotKey(hwnd, hotkey_id_for_action(action));
}

fn slots_to_config(slots: &[Option<HotkeyBinding>; 4]) -> HotkeyConfig {
    let mut cfg = HotkeyConfig::default();
    for action in HotkeyAction::ALL {
        cfg.set(action, slots[action.index()]);
    }
    cfg
}

pub fn current_effective() -> HotkeyConfig {
    HOTKEYS.with(|cell| slots_to_config(&cell.borrow().registered))
}

pub unsafe fn apply_hotkeys(hwnd: HWND, desired: &HotkeyConfig) -> HotkeyApplyReport {
    let mut prev = HOTKEYS.with(|cell| cell.borrow().registered);
    let suspended = HOTKEYS.with(|cell| cell.borrow().suspended);

    let mut failed_actions = Vec::new();
    let mut effective_slots = prev;

    for action in HotkeyAction::ALL {
        let idx = action.index();
        let target = desired.get(action).map(HotkeyBinding::normalized);
        if target == prev[idx] {
            continue;
        }
        if !suspended && prev[idx].is_some() {
            unregister_slot(hwnd, action);
        }
        if let Some(binding) = target {
            if suspended {
                effective_slots[idx] = Some(binding);
            } else {
                match register_slot(hwnd, action, binding) {
                    Ok(()) => {
                        effective_slots[idx] = Some(binding);
                    }
                    Err(_code) => {
                        failed_actions.push(action);
                        if let Some(old_b) = prev[idx] {
                            if register_slot(hwnd, action, old_b).is_ok() {
                                effective_slots[idx] = Some(old_b);
                            } else {
                                effective_slots[idx] = None;
                            }
                        } else {
                            effective_slots[idx] = None;
                        }
                    }
                }
            }
        } else {
            effective_slots[idx] = None;
        }
        prev[idx] = effective_slots[idx];
    }

    HOTKEYS.with(|cell| {
        cell.borrow_mut().registered = effective_slots;
    });

    let effective = slots_to_config(&effective_slots);

    HotkeyApplyReport {
        effective,
        failed_actions,
    }
}

pub unsafe fn suspend_all(hwnd: HWND) {
    let (already_suspended, slots) = HOTKEYS.with(|cell| {
        let mut mgr = cell.borrow_mut();
        let was = mgr.suspended;
        mgr.suspended = true;
        (was, mgr.registered)
    });
    if already_suspended {
        return;
    }
    for action in HotkeyAction::ALL {
        if slots[action.index()].is_some() {
            unregister_slot(hwnd, action);
        }
    }
}

pub unsafe fn resume_all(hwnd: HWND) -> HotkeyApplyReport {
    let (was_suspended, slots) = HOTKEYS.with(|cell| {
        let mut mgr = cell.borrow_mut();
        let was = mgr.suspended;
        mgr.suspended = false;
        (was, mgr.registered)
    });
    let mut updated = slots;
    let mut failed_actions = Vec::new();
    if was_suspended {
        for action in HotkeyAction::ALL {
            let idx = action.index();
            if let Some(binding) = slots[idx] {
                if register_slot(hwnd, action, binding).is_err() {
                    updated[idx] = None;
                    failed_actions.push(action);
                }
            }
        }
        HOTKEYS.with(|cell| {
            cell.borrow_mut().registered = updated;
        });
    }
    HotkeyApplyReport {
        effective: slots_to_config(&updated),
        failed_actions,
    }
}

pub unsafe fn unregister_all(hwnd: HWND) {
    let slots = HOTKEYS.with(|cell| {
        let mut mgr = cell.borrow_mut();
        mgr.suspended = false;
        let prev = mgr.registered;
        mgr.registered = [None; 4];
        prev
    });
    for action in HotkeyAction::ALL {
        if slots[action.index()].is_some() {
            unregister_slot(hwnd, action);
        }
    }
}

#[cfg(test)]
#[path = "../tests/unit/hotkeys.rs"]
mod tests;
