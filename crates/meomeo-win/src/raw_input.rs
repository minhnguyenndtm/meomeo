use meomeo_core::{InputEvent, KeyboardState, MouseButton};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, MOUSE_MOVE_ABSOLUTE, RAWINPUT,
    RAWINPUTDEVICE, RAWINPUTHEADER, RIDEV_INPUTSINK, RID_INPUT, RIM_TYPEKEYBOARD, RIM_TYPEMOUSE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    RI_KEY_BREAK, RI_KEY_E0, RI_MOUSE_LEFT_BUTTON_DOWN, RI_MOUSE_LEFT_BUTTON_UP,
    RI_MOUSE_MIDDLE_BUTTON_DOWN, RI_MOUSE_MIDDLE_BUTTON_UP, RI_MOUSE_RIGHT_BUTTON_DOWN,
    RI_MOUSE_RIGHT_BUTTON_UP, RI_MOUSE_WHEEL,
};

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
pub unsafe fn handle_raw_input(lparam: LPARAM, kb: &mut KeyboardState) {
    let mut size: u32 = 0;
    let header_size = std::mem::size_of::<RAWINPUTHEADER>() as u32;
    let hraw = HRAWINPUT(lparam.0 as *mut core::ffi::c_void);
    if GetRawInputData(hraw, RID_INPUT, None, &mut size, header_size) == u32::MAX || size == 0 {
        return;
    }

    let mut raw = RAWINPUT::default();
    let mut buf: Vec<u8>;
    let ptr: *mut RAWINPUT = if (size as usize) <= std::mem::size_of::<RAWINPUT>() {
        &mut raw as *mut RAWINPUT
    } else {
        buf = vec![0u8; size as usize];
        if GetRawInputData(
            hraw,
            RID_INPUT,
            Some(buf.as_mut_ptr() as *mut core::ffi::c_void),
            &mut size,
            header_size,
        ) == u32::MAX
        {
            return;
        }
        buf.as_ptr() as *mut RAWINPUT
    };

    if (size as usize) <= std::mem::size_of::<RAWINPUT>()
        && GetRawInputData(
            hraw,
            RID_INPUT,
            Some(ptr as *mut core::ffi::c_void),
            &mut size,
            header_size,
        ) == u32::MAX
    {
        return;
    }

    let raw_ref = &*ptr;
    match raw_ref.header.dwType {
        t if t == RIM_TYPEKEYBOARD.0 => {
            let k = raw_ref.data.keyboard;
            if k.VKey == 0xFF {
                return;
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
            if (bf & RI_MOUSE_LEFT_BUTTON_DOWN) != 0 {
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
                kb.push_event(InputEvent::Wheel);
            }
        }
        _ => {}
    }
}
