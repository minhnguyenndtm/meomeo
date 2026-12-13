use std::sync::atomic::{AtomicBool, Ordering};

use meomeo_core::{InputEvent, KeyboardState, MouseButton, PhysicalKey};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_RCONTROL, VK_RMENU, VK_RSHIFT,
    VK_RWIN,
};
use windows::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, MOUSE_MOVE_ABSOLUTE, RAWINPUT,
    RAWINPUTDEVICE, RAWINPUTHEADER, RIDEV_INPUTSINK, RID_INPUT, RIM_TYPEKEYBOARD, RIM_TYPEMOUSE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    RI_KEY_BREAK, RI_KEY_E0, RI_MOUSE_LEFT_BUTTON_DOWN, RI_MOUSE_LEFT_BUTTON_UP,
    RI_MOUSE_MIDDLE_BUTTON_DOWN, RI_MOUSE_MIDDLE_BUTTON_UP, RI_MOUSE_RIGHT_BUTTON_DOWN,
    RI_MOUSE_RIGHT_BUTTON_UP, RI_MOUSE_WHEEL,
};

#[allow(clippy::declare_interior_mutable_const)]
const ATOMIC_FALSE: AtomicBool = AtomicBool::new(false);
static SAW_RAW_VK: [AtomicBool; 256] = [ATOMIC_FALSE; 256];
static LAST_POLL_DOWN: [AtomicBool; 256] = [ATOMIC_FALSE; 256];

const POLL_CHORD_KEYS: &[(u16, PhysicalKey, u16, bool)] = &[
    (0x09, PhysicalKey::Tab, 0x0F, false),
    (0x1B, PhysicalKey::Escape, 0x01, false),
    (0x20, PhysicalKey::Space, 0x39, false),
    (0x0D, PhysicalKey::Enter, 0x1C, false),
    (0x08, PhysicalKey::Backspace, 0x0E, false),
    (0x2D, PhysicalKey::Insert, 0x52, true),
    (0x2E, PhysicalKey::Delete, 0x53, true),
    (0x24, PhysicalKey::Home, 0x47, true),
    (0x23, PhysicalKey::End, 0x4F, true),
    (0x21, PhysicalKey::PageUp, 0x49, true),
    (0x22, PhysicalKey::PageDown, 0x51, true),
    (0x30, PhysicalKey::K0, 0x0B, false),
    (0x31, PhysicalKey::K1, 0x02, false),
    (0x32, PhysicalKey::K2, 0x03, false),
    (0x33, PhysicalKey::K3, 0x04, false),
    (0x34, PhysicalKey::K4, 0x05, false),
    (0x35, PhysicalKey::K5, 0x06, false),
    (0x36, PhysicalKey::K6, 0x07, false),
    (0x37, PhysicalKey::K7, 0x08, false),
    (0x38, PhysicalKey::K8, 0x09, false),
    (0x39, PhysicalKey::K9, 0x0A, false),
    (0x41, PhysicalKey::A, 0x1E, false),
    (0x42, PhysicalKey::B, 0x30, false),
    (0x43, PhysicalKey::C, 0x2E, false),
    (0x44, PhysicalKey::D, 0x20, false),
    (0x45, PhysicalKey::E, 0x12, false),
    (0x46, PhysicalKey::F, 0x21, false),
    (0x47, PhysicalKey::G, 0x22, false),
    (0x48, PhysicalKey::H, 0x23, false),
    (0x49, PhysicalKey::I, 0x17, false),
    (0x4A, PhysicalKey::J, 0x24, false),
    (0x4B, PhysicalKey::K, 0x25, false),
    (0x4C, PhysicalKey::L, 0x26, false),
    (0x4D, PhysicalKey::M, 0x32, false),
    (0x4E, PhysicalKey::N, 0x31, false),
    (0x4F, PhysicalKey::O, 0x18, false),
    (0x50, PhysicalKey::P, 0x19, false),
    (0x51, PhysicalKey::Q, 0x10, false),
    (0x52, PhysicalKey::R, 0x13, false),
    (0x53, PhysicalKey::S, 0x1F, false),
    (0x54, PhysicalKey::T, 0x14, false),
    (0x55, PhysicalKey::U, 0x16, false),
    (0x56, PhysicalKey::V, 0x2F, false),
    (0x57, PhysicalKey::W, 0x11, false),
    (0x58, PhysicalKey::X, 0x2D, false),
    (0x59, PhysicalKey::Y, 0x15, false),
    (0x5A, PhysicalKey::Z, 0x2C, false),
    (0x70, PhysicalKey::F1, 0x3B, false),
    (0x71, PhysicalKey::F2, 0x3C, false),
    (0x72, PhysicalKey::F3, 0x3D, false),
    (0x73, PhysicalKey::F4, 0x3E, false),
    (0x74, PhysicalKey::F5, 0x3F, false),
    (0x75, PhysicalKey::F6, 0x40, false),
    (0x76, PhysicalKey::F7, 0x41, false),
    (0x77, PhysicalKey::F8, 0x42, false),
    (0x78, PhysicalKey::F9, 0x43, false),
    (0x79, PhysicalKey::F10, 0x44, false),
    (0x7A, PhysicalKey::F11, 0x57, false),
    (0x7B, PhysicalKey::F12, 0x58, false),
    (0x25, PhysicalKey::ArrowLeft, 0x4B, true),
    (0x26, PhysicalKey::ArrowUp, 0x48, true),
    (0x27, PhysicalKey::ArrowRight, 0x4D, true),
    (0x28, PhysicalKey::ArrowDown, 0x50, true),
    (0xBD, PhysicalKey::Minus, 0x0C, false),
    (0xBB, PhysicalKey::Equal, 0x0D, false),
    (0xDB, PhysicalKey::LeftBracket, 0x1A, false),
    (0xDD, PhysicalKey::RightBracket, 0x1B, false),
    (0xDC, PhysicalKey::Backslash, 0x2B, false),
    (0xBA, PhysicalKey::Semicolon, 0x27, false),
    (0xDE, PhysicalKey::Quote, 0x28, false),
    (0xBC, PhysicalKey::Comma, 0x33, false),
    (0xBE, PhysicalKey::Period, 0x34, false),
    (0xBF, PhysicalKey::Slash, 0x35, false),
    (0xC0, PhysicalKey::Grave, 0x29, false),
];

pub unsafe fn register_raw_input(hwnd: HWND) -> bool {
    let devices = [
        RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: 0x06, // Keyboard
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        },
        RAWINPUTDEVICE {
            usUsagePage: 0x01,
            usUsage: 0x02, // Mouse
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        },
    ];
    RegisterRawInputDevices(&devices, std::mem::size_of::<RAWINPUTDEVICE>() as u32).is_ok()
}

/// Decodes `WM_INPUT` strictly in local memory without ever storing or logging keystrokes.
/// Returns `true` when this event produced a mouse-button down or wheel wake signal.
pub unsafe fn handle_raw_input(lparam: LPARAM, kb: &mut KeyboardState) -> bool {
    if lparam.0 == 0 {
        return false;
    }
    let mut size: u32 = 0;
    let header_size = std::mem::size_of::<RAWINPUTHEADER>() as u32;
    let hraw = HRAWINPUT(lparam.0 as *mut core::ffi::c_void);
    if GetRawInputData(hraw, RID_INPUT, None, &mut size, header_size) == u32::MAX
        || size < header_size
        || size > 65_536
    {
        return false;
    }

    let mut raw = RAWINPUT::default();
    let mut heap_buf: Vec<u64> = Vec::new();
    let ptr: *const RAWINPUT = if (size as usize) <= std::mem::size_of::<RAWINPUT>() {
        let mut got = size;
        let ret = GetRawInputData(
            hraw,
            RID_INPUT,
            Some(&mut raw as *mut RAWINPUT as *mut core::ffi::c_void),
            &mut got,
            header_size,
        );
        if ret == u32::MAX || ret < header_size {
            return false;
        }
        &raw as *const RAWINPUT
    } else {
        let words = (size as usize).div_ceil(std::mem::size_of::<u64>());
        heap_buf.resize(words, 0);
        let mut got = size;
        let ret = GetRawInputData(
            hraw,
            RID_INPUT,
            Some(heap_buf.as_mut_ptr() as *mut core::ffi::c_void),
            &mut got,
            header_size,
        );
        if ret == u32::MAX || ret < header_size {
            return false;
        }
        heap_buf.as_ptr() as *const RAWINPUT
    };

    let raw_ref = &*ptr;
    match raw_ref.header.dwType {
        t if t == RIM_TYPEKEYBOARD.0 => {
            let k = raw_ref.data.keyboard;
            if k.VKey == 0xFF || (k.MakeCode == 0 && k.VKey == 0) {
                return false;
            }
            if (k.VKey as usize) < SAW_RAW_VK.len() {
                SAW_RAW_VK[k.VKey as usize].store(true, Ordering::Relaxed);
            }
            let flags = k.Flags;
            let is_up = (flags & RI_KEY_BREAK as u16) != 0;
            let extended = (flags & RI_KEY_E0 as u16) != 0;
            if is_up {
                kb.push_event(InputEvent::KeyUp {
                    scan: k.MakeCode,
                    vk: k.VKey,
                    extended,
                });
            } else {
                kb.push_event(InputEvent::KeyDown {
                    scan: k.MakeCode,
                    vk: k.VKey,
                    extended,
                });
            }
            false
        }
        t if t == RIM_TYPEMOUSE.0 => {
            let m = raw_ref.data.mouse;
            if (m.usFlags.0 & MOUSE_MOVE_ABSOLUTE.0) == 0 && (m.lLastX != 0 || m.lLastY != 0) {
                kb.push_event(InputEvent::MouseMove {
                    dx: m.lLastX as f32,
                    dy: m.lLastY as f32,
                });
            }
            let bf = m.Anonymous.Anonymous.usButtonFlags as u32;
            let mut mouse_wake = false;
            if (bf & RI_MOUSE_LEFT_BUTTON_DOWN) != 0 {
                mouse_wake = true;
                kb.push_event(InputEvent::MouseButton {
                    btn: MouseButton::Left,
                    down: true,
                });
            }
            if (bf & RI_MOUSE_LEFT_BUTTON_UP) != 0 {
                kb.push_event(InputEvent::MouseButton {
                    btn: MouseButton::Left,
                    down: false,
                });
            }
            if (bf & RI_MOUSE_RIGHT_BUTTON_DOWN) != 0 {
                mouse_wake = true;
                kb.push_event(InputEvent::MouseButton {
                    btn: MouseButton::Right,
                    down: true,
                });
            }
            if (bf & RI_MOUSE_RIGHT_BUTTON_UP) != 0 {
                kb.push_event(InputEvent::MouseButton {
                    btn: MouseButton::Right,
                    down: false,
                });
            }
            if (bf & RI_MOUSE_MIDDLE_BUTTON_DOWN) != 0 {
                mouse_wake = true;
                kb.push_event(InputEvent::MouseButton {
                    btn: MouseButton::Middle,
                    down: true,
                });
            }
            if (bf & RI_MOUSE_MIDDLE_BUTTON_UP) != 0 {
                kb.push_event(InputEvent::MouseButton {
                    btn: MouseButton::Middle,
                    down: false,
                });
            }
            if (bf & RI_MOUSE_WHEEL) != 0 {
                mouse_wake = true;
                kb.push_event(InputEvent::Wheel);
            }
            mouse_wake
        }
        _ => false,
    }
}

unsafe fn poll_os_chord_key(
    kb: &mut KeyboardState,
    vk: u16,
    pk: PhysicalKey,
    scan: u16,
    extended: bool,
) {
    let idx = vk as usize;
    if idx >= SAW_RAW_VK.len() {
        return;
    }
    let state = GetAsyncKeyState(vk as i32);
    let is_down = state < 0;
    let was_pressed = (state & 1) != 0;
    let raw_seen = SAW_RAW_VK[idx].swap(false, Ordering::Relaxed);
    let prev_down = LAST_POLL_DOWN[idx].swap(is_down, Ordering::Relaxed);

    if !raw_seen && kb.has_any_modifier_pressed() {
        if (is_down && !prev_down) || (was_pressed && !kb.is_key_pressed(pk)) {
            kb.push_event(InputEvent::KeyDown { scan, vk, extended });
            if !is_down {
                kb.push_event(InputEvent::KeyUp { scan, vk, extended });
            }
        } else if !is_down && prev_down && kb.is_key_pressed(pk) {
            kb.push_event(InputEvent::KeyUp { scan, vk, extended });
        }
    } else if !is_down && prev_down && !raw_seen && kb.is_key_pressed(pk) {
        kb.push_event(InputEvent::KeyUp { scan, vk, extended });
    }
}

/// Clears any stuck modifier keys whose `KeyUp` was missed across window/UAC switches,
/// and detects chords on any standard key even when Windows Shell swallows `WM_INPUT`.
pub unsafe fn sync_win32_modifiers(kb: &mut KeyboardState) {
    for &(vk, pk, scan, extended) in POLL_CHORD_KEYS {
        poll_os_chord_key(kb, vk, pk, scan, extended);
    }

    if kb.has_any_modifier_pressed() {
        let checks = [
            (VK_LCONTROL, PhysicalKey::LeftControl),
            (VK_RCONTROL, PhysicalKey::RightControl),
            (VK_LMENU, PhysicalKey::LeftAlt),
            (VK_RMENU, PhysicalKey::RightAlt),
            (VK_LSHIFT, PhysicalKey::LeftShift),
            (VK_RSHIFT, PhysicalKey::RightShift),
            (VK_LWIN, PhysicalKey::LeftWin),
            (VK_RWIN, PhysicalKey::RightWin),
        ];
        for (vk, pk) in checks {
            if GetAsyncKeyState(vk.0 as i32) < 0 {
                kb.refresh_modifier(pk);
            } else {
                kb.release_key(pk);
            }
        }
    }
}
