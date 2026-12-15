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
    use meomeo_core::{hash_display_topology, MonitorGeometry, Rect};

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

    #[test]
    fn clamp_window_pos_handles_off_origin_and_oversized_windows() {
        // Secondary monitor to the LEFT of the primary: x in [-1920, -360], y in [0, 720].
        let left = Rect {
            x: -1920.0,
            y: 0.0,
            w: 1920.0,
            h: 1040.0,
        };
        assert_eq!(left.clamp_window_pos(-2400, 300, 360, 320), (-1920, 300));
        assert_eq!(left.clamp_window_pos(-50, 900, 360, 320), (-360, 720));
        // A window already inside an offset monitor is left untouched.
        assert_eq!(left.clamp_window_pos(-1500, 400, 360, 320), (-1500, 400));
        // The exact bottom-right boundary is still inside; one pixel past snaps back.
        assert_eq!(left.clamp_window_pos(-360, 720, 360, 320), (-360, 720));
        assert_eq!(left.clamp_window_pos(-359, 721, 360, 320), (-360, 720));

        // Secondary monitor ABOVE the primary: y in [-1080, -360].
        let above = Rect {
            x: 0.0,
            y: -1080.0,
            w: 1920.0,
            h: 1040.0,
        };
        assert_eq!(above.clamp_window_pos(100, -2000, 360, 320), (100, -1080));
        assert_eq!(
            above.clamp_window_pos(10_000, -100, 360, 320),
            (1_560, -360)
        );

        // A window larger than the work area falls back to the work-area origin.
        let tiny = Rect {
            x: 100.0,
            y: 50.0,
            w: 200.0,
            h: 200.0,
        };
        assert_eq!(tiny.clamp_window_pos(500, 500, 400, 400), (100, 50));
        assert_eq!(tiny.clamp_window_pos(0, 0, 400, 400), (100, 50));
    }

    #[test]
    fn topology_hash_is_order_invariant_and_detects_layout_changes() {
        let primary: MonitorGeometry = (0, 0, 1920, 1080, 0, 0, 1920, 1040, true);
        let left: MonitorGeometry = (-1920, 0, 0, 1080, -1920, 0, 0, 1040, false);
        let above: MonitorGeometry = (0, -1080, 1920, 0, 0, -1080, 1920, -40, false);

        let base = hash_display_topology(&[primary, left, above]);
        // A stable 16-character lowercase hex digest identifies the topology.
        assert_eq!(base.len(), 16);
        assert!(
            base.chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
            "hash {base} is not lowercase hex"
        );
        // Monitor enumeration order must not change the digest.
        assert_eq!(base, hash_display_topology(&[above, primary, left]));
        assert_eq!(base, hash_display_topology(&[left, above, primary]));
        assert_eq!(base, hash_display_topology(&[primary, left, above]));

        // Resolution, origin and primary-flag changes must each be detected.
        let wider: MonitorGeometry = (0, 0, 2560, 1080, 0, 0, 2560, 1040, true);
        let moved: MonitorGeometry = (1920, 0, 3840, 1080, 1920, 0, 3840, 1040, false);
        let not_primary: MonitorGeometry = (0, 0, 1920, 1080, 0, 0, 1920, 1040, false);
        assert_ne!(base, hash_display_topology(&[wider, left, above]));
        assert_ne!(base, hash_display_topology(&[primary, moved, above]));
        assert_ne!(base, hash_display_topology(&[not_primary, left, above]));

        // Monitor count changes are part of the topology identity too.
        assert_ne!(base, hash_display_topology(&[primary, left]));
        assert_ne!(
            base,
            hash_display_topology(&[primary, primary, left, above])
        );
    }
}
