use std::ptr::null_mut;

use meomeo_core::brain::{DESK_CANVAS_H, DESK_CANVAS_W};
use meomeo_core::Rect;
use meomeo_render::rgba_to_bgra;
use tiny_skia::Pixmap;
use windows::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetMonitorInfoW,
    MonitorFromPoint, MonitorFromWindow, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, IsIconic, IsWindow,
    SetWindowLongPtrW, SetWindowPos, UpdateLayeredWindow, GWL_EXSTYLE, HWND_TOPMOST,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, ULW_ALPHA, WS_EX_TRANSPARENT,
};

pub unsafe fn update_layered_pixmap(
    hwnd: HWND,
    pixmap: &Pixmap,
    dst_pos: Option<(i32, i32)>,
    alpha: u8,
) {
    if hwnd.0.is_null() || !IsWindow(hwnd).as_bool() {
        return;
    }
    let w = pixmap.width() as i32;
    let h = pixmap.height() as i32;
    if w <= 0 || h <= 0 {
        return;
    }
    let Some(byte_len) = (w as usize)
        .checked_mul(h as usize)
        .and_then(|n| n.checked_mul(4))
    else {
        return;
    };
    if pixmap.data().len() < byte_len {
        return;
    }

    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let mut bits: *mut core::ffi::c_void = null_mut();
    let mem_dc = CreateCompatibleDC(None);
    if mem_dc.is_invalid() {
        return;
    }
    let Ok(hbmp) = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
        let _ = DeleteDC(mem_dc);
        return;
    };
    if bits.is_null() {
        let _ = DeleteObject(hbmp);
        let _ = DeleteDC(mem_dc);
        return;
    }

    let dst_slice = std::slice::from_raw_parts_mut(bits as *mut u8, byte_len);
    rgba_to_bgra(pixmap.data(), dst_slice);

    let old = SelectObject(mem_dc, hbmp);
    let src_pt = POINT { x: 0, y: 0 };
    let dst_size = SIZE { cx: w, cy: h };
    let ppt_dst = dst_pos.map(|(x, y)| POINT { x, y });
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        BlendFlags: 0,
        SourceConstantAlpha: alpha,
        AlphaFormat: AC_SRC_ALPHA as u8,
    };

    let _ = UpdateLayeredWindow(
        hwnd,
        None,
        ppt_dst.as_ref().map(|p| p as *const POINT),
        Some(&dst_size),
        mem_dc,
        Some(&src_pt),
        None,
        Some(&blend),
        ULW_ALPHA,
    );

    SelectObject(mem_dc, old);
    let _ = DeleteObject(hbmp);
    let _ = DeleteDC(mem_dc);
}

pub unsafe fn set_click_through(hwnd: HWND, transparent: bool) {
    if hwnd.0.is_null() || !IsWindow(hwnd).as_bool() {
        return;
    }
    let cur = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
    let next = if transparent {
        cur | (WS_EX_TRANSPARENT.0 as isize)
    } else {
        cur & !(WS_EX_TRANSPARENT.0 as isize)
    };
    if next != cur {
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

pub unsafe fn window_dpi_scale(hwnd: HWND) -> f32 {
    if hwnd.0.is_null() || !IsWindow(hwnd).as_bool() {
        return 1.0;
    }
    let dpi = GetDpiForWindow(hwnd);
    if dpi == 0 {
        1.0
    } else {
        dpi as f32 / 96.0
    }
}

pub unsafe fn work_area_at_point(x: i32, y: i32) -> Rect {
    let hmon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(hmon, &mut mi).as_bool() {
        let r: RECT = mi.rcWork;
        if r.right > r.left && r.bottom > r.top {
            return Rect {
                x: r.left as f32,
                y: r.top as f32,
                w: (r.right - r.left) as f32,
                h: (r.bottom - r.top) as f32,
            };
        }
    }
    Rect {
        x: 0.0,
        y: 0.0,
        w: 1920.0,
        h: 1040.0,
    }
}

pub unsafe fn clamp_pos_to_nearest_monitor(x: i32, y: i32, w: i32, h: i32) -> (i32, i32) {
    let cx = x.saturating_add(w / 2);
    let cy = y.saturating_add(h / 2);
    let wa = work_area_at_point(cx, cy);
    wa.clamp_window_pos(x, y, w, h)
}

pub unsafe fn default_desk_pos(desk_w: i32, desk_h: i32) -> (i32, i32) {
    let wa = work_area_at_point(0, 0);
    let raw_x = (wa.x + wa.w - desk_w.max(DESK_CANVAS_W as i32) as f32 - 32.0).round() as i32;
    let raw_y = (wa.y + wa.h - desk_h.max(DESK_CANVAS_H as i32) as f32 - 8.0).round() as i32;
    wa.clamp_window_pos(raw_x, raw_y, desk_w, desk_h)
}

pub unsafe fn is_fullscreen_app_active(desk_hwnd: HWND, roam_hwnd: HWND) -> bool {
    if let Ok(state) = SHQueryUserNotificationState() {
        if state == QUNS_RUNNING_D3D_FULL_SCREEN || state == QUNS_PRESENTATION_MODE {
            return true;
        }
    }

    let fg = GetForegroundWindow();
    if fg.0.is_null() || fg == desk_hwnd || fg == roam_hwnd || !IsWindow(fg).as_bool() {
        return false;
    }
    if IsIconic(fg).as_bool() {
        return false;
    }

    let mut class_buf = [0u16; 64];
    let len = GetClassNameW(fg, &mut class_buf);
    if len > 0 {
        let cls = String::from_utf16_lossy(&class_buf[..len as usize]);
        if matches!(
            cls.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return false;
        }
    }

    let mut wr = RECT::default();
    if GetWindowRect(fg, &mut wr).is_err() {
        return false;
    }
    let hmon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if !GetMonitorInfoW(hmon, &mut mi).as_bool() {
        return false;
    }
    let mr = mi.rcMonitor;
    wr.left <= mr.left && wr.top <= mr.top && wr.right >= mr.right && wr.bottom >= mr.bottom
}
