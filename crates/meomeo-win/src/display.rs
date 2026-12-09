use meomeo_core::{hash_display_topology, MonitorGeometry};
use windows::Win32::Foundation::{BOOL, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
};
use windows::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;

unsafe extern "system" fn enum_monitor_proc(
    hmon: HMONITOR,
    _hdc: HDC,
    _lprc: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    let list = &mut *(lparam.0 as *mut Vec<MonitorGeometry>);
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(hmon, &mut mi).as_bool() {
        let rm = mi.rcMonitor;
        let rw = mi.rcWork;
        let is_primary = (mi.dwFlags & MONITORINFOF_PRIMARY) != 0;
        list.push((
            rm.left, rm.top, rm.right, rm.bottom, rw.left, rw.top, rw.right, rw.bottom, is_primary,
        ));
    }
    BOOL(1)
}

pub unsafe fn compute_display_topology_hash() -> String {
    let mut monitors: Vec<MonitorGeometry> = Vec::with_capacity(4);
    let _ = EnumDisplayMonitors(
        None,
        None,
        Some(enum_monitor_proc),
        LPARAM(&mut monitors as *mut Vec<MonitorGeometry> as isize),
    );
    hash_display_topology(&monitors)
}

#[cfg(test)]
mod tests {
    use meomeo_core::Rect;

    #[test]
    fn test_monitor_rect_clamp_after_display_change() {
        let work_area = Rect {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1040.0,
        };
        let (cx, cy) = work_area.clamp_window_pos(2500, 1200, 360, 320);
        assert!(cx >= 0 && cx + 360 <= 1920);
        assert!(cy >= 0 && cy + 320 <= 1040);
    }
}
