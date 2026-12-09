use meomeo_core::PerchSurface;
use windows::Win32::Foundation::{BOOL, FALSE, HWND, LPARAM, RECT, TRUE};
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromRect, MONITORINFO, MONITOR_DEFAULTTONULL,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowLongPtrW, GetWindowRect, IsIconic, IsWindowVisible, GWL_EXSTYLE,
    WS_EX_TOOLWINDOW,
};

const MAX_PERCH_SURFACES: usize = 32;

struct PerchScanCtx {
    exclude: Vec<isize>,
    out: Vec<PerchSurface>,
}

unsafe extern "system" fn enum_perch_windows_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam.0 as *mut PerchScanCtx);
    if ctx.out.len() >= MAX_PERCH_SURFACES {
        return FALSE;
    }
    if hwnd.0.is_null() || ctx.exclude.contains(&(hwnd.0 as isize)) {
        return TRUE;
    }
    if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
        return TRUE;
    }

    let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
    if (ex_style & WS_EX_TOOLWINDOW.0) != 0 {
        return TRUE;
    }

    let mut cloaked: u32 = 0;
    if DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED,
        (&mut cloaked as *mut u32).cast(),
        std::mem::size_of::<u32>() as u32,
    )
    .is_ok()
        && cloaked != 0
    {
        return TRUE;
    }

    let mut rect = RECT::default();
    let got_rect = DwmGetWindowAttribute(
        hwnd,
        DWMWA_EXTENDED_FRAME_BOUNDS,
        (&mut rect as *mut RECT).cast(),
        std::mem::size_of::<RECT>() as u32,
    )
    .is_ok()
        || GetWindowRect(hwnd, &mut rect).is_ok();
    if !got_rect {
        return TRUE;
    }

    if rect.right - rect.left < 220 || rect.bottom - rect.top < 80 {
        return TRUE;
    }

    let hmon = MonitorFromRect(&rect, MONITOR_DEFAULTTONULL);
    if hmon.is_invalid() {
        return TRUE;
    }
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if !GetMonitorInfoW(hmon, &mut mi).as_bool() {
        return TRUE;
    }

    if rect.top < mi.rcWork.top + 60 || rect.top >= mi.rcWork.bottom - 20 {
        return TRUE;
    }

    ctx.out.push(PerchSurface {
        id: hwnd.0 as usize as u64,
        left: rect.left,
        right: rect.right,
        top: rect.top,
    });
    TRUE
}

/// Scans top-level visible non-cloaked windows strictly by geometry and HWND identity.
/// Privacy guarantee: never reads window titles, process IDs, or executable names.
pub unsafe fn scan_perch_surfaces(exclude_hwnds: &[HWND]) -> Vec<PerchSurface> {
    let mut ctx = PerchScanCtx {
        exclude: exclude_hwnds
            .iter()
            .filter(|h| !h.0.is_null())
            .map(|h| h.0 as isize)
            .collect(),
        out: Vec::with_capacity(16),
    };
    let _ = EnumWindows(
        Some(enum_perch_windows_proc),
        LPARAM(&mut ctx as *mut PerchScanCtx as isize),
    );
    ctx.out
}
