use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MapWindowPoints, MonitorFromRect, MonitorFromWindow, RedrawWindow, HFONT,
    MONITORINFO, MONITOR_DEFAULTTONEAREST, RDW_ALLCHILDREN, RDW_ERASE, RDW_INVALIDATE,
    RDW_UPDATENOW,
};
use windows::Win32::UI::Controls::SetScrollInfo;
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    BeginDeferWindowPos, DeferWindowPos, EndDeferWindowPos, GetWindowRect, IsWindow, MoveWindow,
    SendMessageW, SetWindowPos, SB_VERT, SCROLLINFO, SIF_PAGE, SIF_POS, SIF_RANGE, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOREDRAW, SWP_NOSIZE, SWP_NOZORDER, WINDOW_STYLE, WM_GETFONT, WM_SETFONT,
    WS_CAPTION, WS_CLIPCHILDREN, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU,
};

use super::theme::{scale_px, FontSlot, ThemeGdi, CLIENT_H_DIP, CLIENT_W_DIP};

pub(super) const SETTINGS_WINDOW_STYLE: WINDOW_STYLE = WINDOW_STYLE(
    WS_OVERLAPPED.0 | WS_CAPTION.0 | WS_SYSMENU.0 | WS_MINIMIZEBOX.0 | WS_CLIPCHILDREN.0,
);

#[derive(Clone, Copy)]
pub(super) struct LayoutItem {
    pub(super) hwnd: HWND,
    pub(super) x_dip: f32,
    pub(super) y_dip: f32,
    pub(super) w_dip: f32,
    pub(super) h_dip: f32,
    pub(super) font: Option<FontSlot>,
    pub(super) is_combo: bool,
    pub(super) buddy_ed: Option<HWND>,
    pub(super) is_pack_scroll: bool,
}

pub(super) struct InitialWindowGeometry {
    pub(super) raw_dpi: u32,
    pub(super) dpi: u32,
    pub(super) win_w: i32,
    pub(super) win_h: i32,
    pub(super) pos_x: i32,
    pub(super) pos_y: i32,
    pub(super) work_area: RECT,
}

pub(super) struct DpiChangeGeometry {
    pub(super) eff_dpi: u32,
    pub(super) pos_x: i32,
    pub(super) pos_y: i32,
    pub(super) win_w: i32,
    pub(super) win_h: i32,
}

pub(super) fn compute_effective_dpi(
    raw_dpi: u32,
    work_w: i32,
    work_h: i32,
    nc_w: i32,
    nc_h: i32,
) -> u32 {
    let raw = raw_dpi.max(96);
    let avail_w = (work_w - 16 - nc_w).max(320);
    let avail_h = (work_h - 16 - nc_h).max(240);
    if scale_px(CLIENT_W_DIP, raw) <= avail_w && scale_px(CLIENT_H_DIP, raw) <= avail_h {
        return raw;
    }
    let dpi_w = ((avail_w as f32 * 96.0) / CLIENT_W_DIP as f32).floor() as u32;
    let dpi_h = ((avail_h as f32 * 96.0) / CLIENT_H_DIP as f32).floor() as u32;
    dpi_w.min(dpi_h).clamp(72, raw)
}

pub(super) unsafe fn set_font(hwnd: HWND, font: HFONT) {
    SendMessageW(hwnd, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
}

pub(super) unsafe fn compute_initial_window_geometry(owner_hint: HWND) -> InitialWindowGeometry {
    let raw_dpi = if !owner_hint.0.is_null() && IsWindow(owner_hint).as_bool() {
        GetDpiForWindow(owner_hint).max(96)
    } else {
        96
    };
    let mut nc_rect = RECT::default();
    let _ = AdjustWindowRectExForDpi(
        &mut nc_rect,
        SETTINGS_WINDOW_STYLE,
        false,
        Default::default(),
        raw_dpi,
    );
    let nc_w = nc_rect.right - nc_rect.left;
    let nc_h = nc_rect.bottom - nc_rect.top;

    let mon = MonitorFromWindow(owner_hint, MONITOR_DEFAULTTONEAREST);
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let mut work_area = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    if GetMonitorInfoW(mon, &mut mi).as_bool() {
        work_area = mi.rcWork;
    }

    let dpi = compute_effective_dpi(
        raw_dpi,
        work_area.right - work_area.left,
        work_area.bottom - work_area.top,
        nc_w,
        nc_h,
    );
    let client_w = scale_px(CLIENT_W_DIP, dpi);
    let client_h = scale_px(CLIENT_H_DIP, dpi);
    let win_w = client_w + nc_w;
    let win_h = client_h + nc_h;

    let (mut pos_x, mut pos_y) = {
        let mut r = RECT::default();
        if !owner_hint.0.is_null() && GetWindowRect(owner_hint, &mut r).is_ok() {
            (
                r.left - win_w - scale_px(12, dpi),
                r.top - scale_px(40, dpi),
            )
        } else {
            (100, 80)
        }
    };
    if pos_x < work_area.left {
        pos_x = work_area.left + scale_px(24, dpi);
    }
    if pos_x + win_w > work_area.right {
        pos_x = (work_area.right - win_w - scale_px(16, dpi)).max(work_area.left);
    }
    pos_y = pos_y.clamp(
        work_area.top + scale_px(16, dpi),
        (work_area.bottom - win_h).max(work_area.top),
    );

    InitialWindowGeometry {
        raw_dpi,
        dpi,
        win_w,
        win_h,
        pos_x,
        pos_y,
        work_area,
    }
}

pub(super) unsafe fn adjust_dpi_after_create(
    hwnd: HWND,
    initial: &InitialWindowGeometry,
) -> (u32, i32, i32) {
    let real_raw_dpi = GetDpiForWindow(hwnd).max(96);
    let mut real_nc = RECT::default();
    let _ = AdjustWindowRectExForDpi(
        &mut real_nc,
        SETTINGS_WINDOW_STYLE,
        false,
        Default::default(),
        real_raw_dpi,
    );
    let hwnd_mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
    let mut hwnd_mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let mut work_area = initial.work_area;
    if GetMonitorInfoW(hwnd_mon, &mut hwnd_mi).as_bool() {
        work_area = hwnd_mi.rcWork;
    }
    let real_dpi = compute_effective_dpi(
        real_raw_dpi,
        work_area.right - work_area.left,
        work_area.bottom - work_area.top,
        real_nc.right - real_nc.left,
        real_nc.bottom - real_nc.top,
    );
    let client_w = scale_px(CLIENT_W_DIP, real_dpi);
    let client_h = scale_px(CLIENT_H_DIP, real_dpi);
    if real_dpi != initial.dpi || real_raw_dpi != initial.raw_dpi {
        let rw = client_w + (real_nc.right - real_nc.left);
        let rh = client_h + (real_nc.bottom - real_nc.top);
        let _ = SetWindowPos(
            hwnd,
            HWND::default(),
            0,
            0,
            rw,
            rh,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    (real_dpi, client_w, client_h)
}

pub(super) unsafe fn capture_layout_item(
    items: &mut Vec<LayoutItem>,
    ctrl: HWND,
    parent: HWND,
    real_dpi: u32,
    theme: &ThemeGdi,
    is_combo: bool,
    buddy_ed: Option<HWND>,
) {
    if ctrl.0.is_null() {
        return;
    }
    let mut rc = RECT::default();
    if GetWindowRect(ctrl, &mut rc).is_ok() {
        let mut pts = [
            POINT {
                x: rc.left,
                y: rc.top,
            },
            POINT {
                x: rc.right,
                y: rc.bottom,
            },
        ];
        let _ = MapWindowPoints(HWND::default(), parent, &mut pts);
        let f = HFONT(SendMessageW(ctrl, WM_GETFONT, WPARAM(0), LPARAM(0)).0 as *mut _);
        let inv = 96.0 / real_dpi as f32;
        items.push(LayoutItem {
            hwnd: ctrl,
            x_dip: pts[0].x as f32 * inv,
            y_dip: pts[0].y as f32 * inv,
            w_dip: (pts[1].x - pts[0].x) as f32 * inv,
            h_dip: (pts[1].y - pts[0].y) as f32 * inv,
            font: theme.slot_for(f),
            is_combo,
            buddy_ed,
            is_pack_scroll: false,
        });
    }
}

pub(super) unsafe fn apply_pack_scroll(
    viewport: HWND,
    dpi: u32,
    items: &[LayoutItem],
    scroll_dip: i32,
    content_h_dip: i32,
    view_h_dip: i32,
) {
    if viewport.0.is_null() || !IsWindow(viewport).as_bool() {
        return;
    }
    let si = SCROLLINFO {
        cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
        fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
        nMin: 0,
        nMax: (content_h_dip - 1).max(0),
        nPage: view_h_dip.max(1) as u32,
        nPos: scroll_dip.max(0),
        nTrackPos: 0,
    };
    let _ = SetScrollInfo(viewport, SB_VERT, &si, true);

    let factor = dpi as f32 / 96.0;
    let scroll_items: Vec<&LayoutItem> = items
        .iter()
        .filter(|i| i.is_pack_scroll && i.buddy_ed.is_none())
        .collect();
    if let Ok(mut hdwp) = BeginDeferWindowPos(scroll_items.len() as i32) {
        let mut ok = true;
        for item in &scroll_items {
            let x = (item.x_dip * factor).round() as i32;
            let y = ((item.y_dip - scroll_dip as f32) * factor).round() as i32;
            if let Ok(next) = DeferWindowPos(
                hdwp,
                item.hwnd,
                HWND::default(),
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW,
            ) {
                hdwp = next;
            } else {
                ok = false;
                break;
            }
        }
        if ok {
            let _ = EndDeferWindowPos(hdwp);
        } else {
            for item in &scroll_items {
                let x = (item.x_dip * factor).round() as i32;
                let y = ((item.y_dip - scroll_dip as f32) * factor).round() as i32;
                let _ = SetWindowPos(
                    item.hwnd,
                    HWND::default(),
                    x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW,
                );
            }
        }
    }
    let _ = RedrawWindow(
        viewport,
        None,
        None,
        RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW,
    );
}

pub(super) unsafe fn compute_dpi_change_geometry(
    hwnd: HWND,
    wparam: WPARAM,
    lparam: LPARAM,
) -> Option<DpiChangeGeometry> {
    let new_raw_dpi = ((wparam.0 >> 16) & 0xFFFF) as u32;
    if new_raw_dpi == 0 {
        return None;
    }
    let suggested = if lparam.0 != 0 {
        Some(*(lparam.0 as *const RECT))
    } else {
        None
    };
    let mon = if let Some(ref sr) = suggested {
        MonitorFromRect(sr, MONITOR_DEFAULTTONEAREST)
    } else {
        MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)
    };
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let wa = if GetMonitorInfoW(mon, &mut mi).as_bool() {
        mi.rcWork
    } else {
        RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        }
    };
    let mut nc_rect = RECT::default();
    let _ = AdjustWindowRectExForDpi(
        &mut nc_rect,
        SETTINGS_WINDOW_STYLE,
        false,
        Default::default(),
        new_raw_dpi,
    );
    let nc_w = nc_rect.right - nc_rect.left;
    let nc_h = nc_rect.bottom - nc_rect.top;
    let eff_dpi = compute_effective_dpi(
        new_raw_dpi,
        wa.right - wa.left,
        wa.bottom - wa.top,
        nc_w,
        nc_h,
    );
    let client_w = scale_px(CLIENT_W_DIP, eff_dpi);
    let client_h = scale_px(CLIENT_H_DIP, eff_dpi);
    let win_w = client_w + nc_w;
    let win_h = client_h + nc_h;
    let mut cur_rc = RECT::default();
    let _ = GetWindowRect(hwnd, &mut cur_rc);
    let raw_x = suggested.map(|r| r.left).unwrap_or(cur_rc.left);
    let raw_y = suggested.map(|r| r.top).unwrap_or(cur_rc.top);
    let pos_x = raw_x.clamp(wa.left, (wa.right - win_w).max(wa.left));
    let pos_y = raw_y.clamp(wa.top, (wa.bottom - win_h).max(wa.top));
    Some(DpiChangeGeometry {
        eff_dpi,
        pos_x,
        pos_y,
        win_w,
        win_h,
    })
}

pub(super) unsafe fn apply_dpi_relayout(
    hwnd: HWND,
    geom: &DpiChangeGeometry,
    layout_items: &[LayoutItem],
    new_theme: &ThemeGdi,
    pack_scroll_dip: i32,
) {
    let _ = SetWindowPos(
        hwnd,
        HWND::default(),
        geom.pos_x,
        geom.pos_y,
        geom.win_w,
        geom.win_h,
        SWP_NOZORDER | SWP_NOACTIVATE,
    );
    let factor = geom.eff_dpi as f32 / 96.0;
    for item in layout_items {
        if let Some(ed) = item.buddy_ed {
            SendMessageW(item.hwnd, 0x0469, WPARAM(ed.0 as usize), LPARAM(0));
            continue;
        }
        let scroll_off = if item.is_pack_scroll {
            pack_scroll_dip as f32
        } else {
            0.0
        };
        let x = (item.x_dip * factor).round() as i32;
        let y = ((item.y_dip - scroll_off) * factor).round() as i32;
        let w = (item.w_dip * factor).round().max(1.0) as i32;
        let h = if item.is_combo {
            scale_px(180, geom.eff_dpi)
        } else {
            (item.h_dip * factor).round().max(1.0) as i32
        };
        let _ = MoveWindow(item.hwnd, x, y, w, h, false);
        if let Some(slot) = item.font {
            set_font(item.hwnd, new_theme.font(slot));
        }
    }
}
