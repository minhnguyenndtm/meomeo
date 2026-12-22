use std::ptr::null_mut;

use meomeo_core::brain::{DESK_CANVAS_H, DESK_CANVAS_W};
use meomeo_core::Rect;
use meomeo_render::rgba_to_bgra;
use tiny_skia::Pixmap;
use windows::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetMonitorInfoW,
    MonitorFromPoint, MonitorFromWindow, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ, MONITORINFO,
    MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, IsIconic, IsWindow,
    IsZoomed, SetWindowLongPtrW, SetWindowPos, UpdateLayeredWindow, GWL_EXSTYLE, GWL_STYLE,
    HWND_TOPMOST, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, ULW_ALPHA, WS_CAPTION,
    WS_EX_TRANSPARENT,
};

/// Cached GDI DIB surface for `UpdateLayeredWindow` to avoid per-frame DC/DIB allocations.
pub struct LayeredSurface {
    mem_dc: HDC,
    bitmap: HBITMAP,
    prev_obj: HGDIOBJ,
    bits: *mut u8,
    width: i32,
    height: i32,
}

impl Default for LayeredSurface {
    fn default() -> Self {
        Self::new()
    }
}

impl LayeredSurface {
    pub const fn new() -> Self {
        Self {
            mem_dc: HDC(null_mut()),
            bitmap: HBITMAP(null_mut()),
            prev_obj: HGDIOBJ(null_mut()),
            bits: null_mut(),
            width: 0,
            height: 0,
        }
    }

    pub fn release(&mut self) {
        unsafe {
            if !self.mem_dc.is_invalid() {
                if !self.prev_obj.0.is_null() {
                    SelectObject(self.mem_dc, self.prev_obj);
                    self.prev_obj = HGDIOBJ(null_mut());
                }
                if !self.bitmap.0.is_null() {
                    let _ = DeleteObject(self.bitmap);
                    self.bitmap = HBITMAP(null_mut());
                }
                let _ = DeleteDC(self.mem_dc);
                self.mem_dc = HDC(null_mut());
            } else if !self.bitmap.0.is_null() {
                let _ = DeleteObject(self.bitmap);
                self.bitmap = HBITMAP(null_mut());
            }
        }
        self.bits = null_mut();
        self.width = 0;
        self.height = 0;
    }

    unsafe fn ensure_size(&mut self, w: i32, h: i32) -> bool {
        if w <= 0 || h <= 0 {
            return false;
        }
        if !self.mem_dc.is_invalid()
            && !self.bitmap.0.is_null()
            && !self.bits.is_null()
            && self.width == w
            && self.height == h
        {
            return true;
        }

        self.release();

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

        let mem_dc = CreateCompatibleDC(None);
        if mem_dc.is_invalid() {
            return false;
        }

        let mut bits: *mut core::ffi::c_void = null_mut();
        let Ok(hbmp) = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            let _ = DeleteDC(mem_dc);
            return false;
        };
        if bits.is_null() {
            let _ = DeleteObject(hbmp);
            let _ = DeleteDC(mem_dc);
            return false;
        }

        let prev_obj = SelectObject(mem_dc, hbmp);
        self.mem_dc = mem_dc;
        self.bitmap = hbmp;
        self.prev_obj = prev_obj;
        self.bits = bits as *mut u8;
        self.width = w;
        self.height = h;
        true
    }

    pub(crate) fn is_allocated(&self) -> bool {
        !self.mem_dc.is_invalid() && !self.bitmap.0.is_null() && !self.bits.is_null()
    }

    /// Copies `pixmap` into the cached DIB and returns its size on success.
    /// Split from `commit_present` so callers can drop their state borrow
    /// across the synchronous `UpdateLayeredWindow` call.
    pub(crate) unsafe fn prepare_pixmap(
        &mut self,
        hwnd: HWND,
        pixmap: &Pixmap,
    ) -> Option<(i32, i32)> {
        if hwnd.0.is_null() || !IsWindow(hwnd).as_bool() {
            return None;
        }
        let w = pixmap.width() as i32;
        let h = pixmap.height() as i32;
        if w <= 0 || h <= 0 {
            return None;
        }
        let byte_len = (w as usize).checked_mul(h as usize)?.checked_mul(4)?;
        if pixmap.data().len() < byte_len || !self.ensure_size(w, h) {
            return None;
        }

        let dst_slice = std::slice::from_raw_parts_mut(self.bits, byte_len);
        rgba_to_bgra(pixmap.data(), dst_slice);
        Some((w, h))
    }

    pub(crate) unsafe fn commit_present(
        &self,
        hwnd: HWND,
        size: (i32, i32),
        dst_pos: Option<(i32, i32)>,
        alpha: u8,
    ) {
        if hwnd.0.is_null() || !IsWindow(hwnd).as_bool() || !self.is_allocated() {
            return;
        }
        let src_pt = POINT { x: 0, y: 0 };
        let dst_size = SIZE {
            cx: size.0,
            cy: size.1,
        };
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
            self.mem_dc,
            Some(&src_pt),
            None,
            Some(&blend),
            ULW_ALPHA,
        );
    }

    pub unsafe fn present(
        &mut self,
        hwnd: HWND,
        pixmap: &Pixmap,
        dst_pos: Option<(i32, i32)>,
        alpha: u8,
    ) {
        let Some(size) = self.prepare_pixmap(hwnd, pixmap) else {
            return;
        };
        self.commit_present(hwnd, size, dst_pos, alpha);
    }
}

impl Drop for LayeredSurface {
    fn drop(&mut self) {
        self.release();
    }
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

pub(crate) fn is_fullscreen_window_candidate(
    class_name: &str,
    style: u32,
    is_zoomed: bool,
    win_rect: RECT,
    mon_rect: RECT,
) -> bool {
    if matches!(
        class_name,
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "MultitaskingViewFrame"
            | "TaskListThumbnailWnd"
            | "ForegroundStaging"
            | "XamlExplorerHostIslandWindow"
            | "NotifyIconOverflowWindow"
            | "TopLevelWindowForOverflowXamlIsland"
            | "Windows.UI.Core.CoreWindow"
    ) {
        return false;
    }

    // Maximized desktop windows with a standard title bar cover the entire monitor when the taskbar auto-hides.
    if is_zoomed && (style & WS_CAPTION.0) == WS_CAPTION.0 {
        return false;
    }

    win_rect.left <= mon_rect.left
        && win_rect.top <= mon_rect.top
        && win_rect.right >= mon_rect.right
        && win_rect.bottom >= mon_rect.bottom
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
    let cls = if len > 0 {
        String::from_utf16_lossy(&class_buf[..len as usize])
    } else {
        String::new()
    };
    let style = GetWindowLongPtrW(fg, GWL_STYLE) as u32;
    let is_zoomed = IsZoomed(fg).as_bool();

    let mut wr = RECT::default();
    let got_rect = DwmGetWindowAttribute(
        fg,
        DWMWA_EXTENDED_FRAME_BOUNDS,
        (&mut wr as *mut RECT).cast(),
        std::mem::size_of::<RECT>() as u32,
    )
    .is_ok()
        || GetWindowRect(fg, &mut wr).is_ok();
    if !got_rect {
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
    is_fullscreen_window_candidate(&cls, style, is_zoomed, wr, mi.rcMonitor)
}

pub unsafe fn is_battery_saver_active() -> bool {
    let mut status = SYSTEM_POWER_STATUS::default();
    GetSystemPowerStatus(&mut status).is_ok() && status.SystemStatusFlag == 1
}

#[cfg(test)]
#[path = "../tests/unit/layered.rs"]
mod tests;
