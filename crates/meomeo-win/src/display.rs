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
#[path = "../tests/unit/display.rs"]
mod tests;
