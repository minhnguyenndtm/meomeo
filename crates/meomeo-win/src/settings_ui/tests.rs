use meomeo_core::{t, AudioSyncMode, Config, Key, Lang, PomodoroDayRecord, PomodoroPhase};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetBkMode,
    GetCurrentObject, GetDC, GetTextColor, MapWindowPoints, ReleaseDC, SelectObject, SetBkMode,
    SetTextColor, OBJ_FONT, OPAQUE,
};
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, ODT_STATIC};
use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetWindowRect, GetWindowTextW, SendMessageW, BN_CLICKED, EN_KILLFOCUS, MSG,
    WM_COMMAND, WM_DPICHANGED, WM_DRAWITEM,
};

use super::controls::{read_edit_clamped, set_text, slider_val_from_x, slider_x_from_val};
use super::theme::{rgb, scale_px, CLIENT_H_DIP, COL_MINT_BG};
use super::{
    active_hwnd, close_if_open, compute_effective_dpi, open_or_focus, switch_page,
    sync_from_snapshot, SettingsSnapshot, ID_BTN_CHECK_UPDATES, ID_BTN_POMO_SKIP,
    ID_BTN_POMO_START_PAUSE, ID_BTN_POMO_STOP, ID_ED_GENTLE_NUDGE_MINS, ID_POMO_CHART, SETTINGS,
};
use crate::tray::AppCommand;

#[test]
fn test_rgb_colorref_packing() {
    assert_eq!(rgb(0x12, 0x34, 0x56).0, 0x0056_3412);
    assert_eq!(COL_MINT_BG.0, 0x00D9_EAD6);
}

#[test]
fn test_slider_val_and_x_roundtrip() {
    assert_eq!(slider_val_from_x(0, 8, 100, 60, 150), 60);
    assert_eq!(slider_val_from_x(58, 8, 100, 60, 150), 105);
    assert_eq!(slider_val_from_x(200, 8, 100, 60, 150), 150);
    assert_eq!(slider_val_from_x(50, 8, 0, 60, 150), 60);
    assert_eq!(slider_val_from_x(50, 8, 100, 100, 100), 100);

    assert_eq!(slider_x_from_val(60, 8, 100, 60, 150), 8);
    assert_eq!(slider_x_from_val(150, 8, 100, 60, 150), 108);
    assert_eq!(slider_x_from_val(20, 8, 100, 60, 150), 8);
}

unsafe fn test_hinst() -> HINSTANCE {
    windows::Win32::System::LibraryLoader::GetModuleHandleW(None)
        .unwrap_or_default()
        .into()
}

unsafe fn dummy_cmd(_cmd: AppCommand) {}

static TEST_WIN_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn make_test_snapshot() -> SettingsSnapshot {
    SettingsSnapshot {
        cfg: Config::default(),
        custom_skin_names: vec![],
        active_custom_palette: None,
        is_portable: true,
        portable_fallback_used: false,
        today_ymd: "2026-12-12".to_string(),
        pomodoro_phase: PomodoroPhase::Off,
        pomodoro_paused: false,
        update_check_in_progress: false,
    }
}

unsafe fn read_btn_text(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let len = GetWindowTextW(hwnd, &mut buf);
    String::from_utf16_lossy(&buf[..len.max(0) as usize])
}

unsafe fn pump_test_msgs() {
    use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, PeekMessageW, PM_REMOVE};
    let mut msg = MSG::default();
    while PeekMessageW(&mut msg, HWND::default(), 0, 0, PM_REMOVE).as_bool() {
        let _ = DispatchMessageW(&msg);
    }
}

#[test]
fn test_compute_effective_dpi_clamps_small_work_area() {
    assert_eq!(compute_effective_dpi(96, 1920, 1040, 16, 39), 96);
    assert_eq!(compute_effective_dpi(120, 1920, 1040, 20, 48), 120);
    // 1366x768 @ 125% (work_h ~ 720): 610*1.25=763 overflows 720, so effective DPI scales down to fit
    let eff = compute_effective_dpi(120, 1366, 720, 20, 48);
    assert!((72..120).contains(&eff));
    assert!(scale_px(CLIENT_H_DIP, eff) + 48 <= 720 - 16);
}

#[test]
fn test_settings_window_lifecycle_and_pages() {
    let _lock = TEST_WIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    use windows::Win32::System::Threading::{GetCurrentProcess, GetGuiResources, GR_GDIOBJECTS};

    unsafe {
        let hinst = test_hinst();
        let mut snap = make_test_snapshot();

        // Warm up once so OS one-time GDI caches stabilize
        open_or_focus(hinst, HWND::default(), &snap, dummy_cmd);
        pump_test_msgs();
        close_if_open();
        pump_test_msgs();

        let proc_handle = GetCurrentProcess();
        let gdi_baseline = GetGuiResources(proc_handle, GR_GDIOBJECTS);

        for cycle in 0..10 {
            open_or_focus(hinst, HWND::default(), &snap, dummy_cmd);
            let shwnd = active_hwnd().expect("settings hwnd");
            if cycle == 0 {
                for p in 0..5 {
                    switch_page(p);
                    sync_from_snapshot(&snap);
                    pump_test_msgs();
                }
                // Verify dependent controls disable/enable cleanly (F04.2)
                snap.cfg.petting_enabled = false;
                snap.cfg.audio_sync_mode = AudioSyncMode::Off;
                snap.pomodoro_phase = PomodoroPhase::Focus;
                snap.update_check_in_progress = true;
                sync_from_snapshot(&snap);
                SETTINGS.with(|cell| {
                    let guard = cell.borrow();
                    let s = guard.as_ref().unwrap();
                    assert!(!IsWindowEnabled(s.controls.chk_petting_sound).as_bool());
                    assert!(!IsWindowEnabled(s.controls.chk_beat_visuals).as_bool());
                    assert!(!IsWindowEnabled(s.controls.cb_beat_sens).as_bool());
                    assert!(!IsWindowEnabled(s.controls.btn_check_updates).as_bool());
                    assert!(IsWindowEnabled(s.controls.btn_pomo_skip).as_bool());
                    assert!(IsWindowEnabled(s.controls.btn_pomo_stop).as_bool());
                });
                // Verify EN_KILLFOCUS clamps out-of-range numeric text (F04.2)
                let (p0, ed_nudge) = SETTINGS.with(|cell| {
                    let guard = cell.borrow();
                    let s = guard.as_ref().unwrap();
                    (s.controls.pages[0], s.controls.ed_gentle_nudge_mins)
                });
                set_text(ed_nudge, "999");
                let _ = SendMessageW(
                    p0,
                    WM_COMMAND,
                    WPARAM(((EN_KILLFOCUS as usize) << 16) | (ID_ED_GENTLE_NUDGE_MINS as usize)),
                    LPARAM(ed_nudge.0 as isize),
                );
                assert_eq!(read_edit_clamped(ed_nudge, 15, 180, 0), 180);
            }
            // Exercise dynamic WM_DPICHANGED across 144 -> 96 -> 120 DPI (F04.1)
            for dpi_val in [144usize, 96, 120] {
                let r = RECT {
                    left: 40,
                    top: 40,
                    right: 960,
                    bottom: 700,
                };
                let _ = SendMessageW(
                    shwnd,
                    WM_DPICHANGED,
                    WPARAM((dpi_val << 16) | dpi_val),
                    LPARAM(&r as *const RECT as isize),
                );
            }
            pump_test_msgs();
            close_if_open();
            pump_test_msgs();
            assert!(active_hwnd().is_none());
        }

        let gdi_after = GetGuiResources(proc_handle, GR_GDIOBJECTS);
        assert_eq!(
            gdi_after, gdi_baseline,
            "GDI object leak detected across 10 DPI+page cycles: before={gdi_baseline}, after={gdi_after}"
        );
    }
}

#[test]
fn test_settings_pomodoro_buttons_sync_states() {
    let _lock = TEST_WIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        let hinst = test_hinst();
        let mut snap = make_test_snapshot();
        snap.cfg.lang = Lang::En;
        open_or_focus(hinst, HWND::default(), &snap, dummy_cmd);
        switch_page(3);

        let (btn_start, btn_skip, btn_stop) = SETTINGS.with(|cell| {
            let guard = cell.borrow();
            let c = &guard.as_ref().unwrap().controls;
            (c.btn_pomo_start_pause, c.btn_pomo_skip, c.btn_pomo_stop)
        });

        // Off: Start enabled, Skip/Stop disabled
        assert_eq!(
            read_btn_text(btn_start),
            t(Lang::En, Key::SettingsPomoStart)
        );
        assert!(IsWindowEnabled(btn_start).as_bool());
        assert!(!IsWindowEnabled(btn_skip).as_bool());
        assert!(!IsWindowEnabled(btn_stop).as_bool());

        // Focus running: Pause + Skip/Stop enabled
        snap.pomodoro_phase = PomodoroPhase::Focus;
        snap.pomodoro_paused = false;
        sync_from_snapshot(&snap);
        assert_eq!(read_btn_text(btn_start), t(Lang::En, Key::PomodoroPause));
        assert!(IsWindowEnabled(btn_start).as_bool());
        assert!(IsWindowEnabled(btn_skip).as_bool());
        assert!(IsWindowEnabled(btn_stop).as_bool());

        // ShortBreak paused: Resume + Skip/Stop enabled
        snap.pomodoro_phase = PomodoroPhase::ShortBreak;
        snap.pomodoro_paused = true;
        sync_from_snapshot(&snap);
        assert_eq!(read_btn_text(btn_start), t(Lang::En, Key::PomodoroResume));
        assert!(IsWindowEnabled(btn_start).as_bool());
        assert!(IsWindowEnabled(btn_skip).as_bool());
        assert!(IsWindowEnabled(btn_stop).as_bool());

        close_if_open();
        pump_test_msgs();
    }
}

#[test]
fn test_settings_check_updates_button_sync_state() {
    let _lock = TEST_WIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        let hinst = test_hinst();
        let mut snap = make_test_snapshot();
        snap.cfg.lang = Lang::Vi;
        open_or_focus(hinst, HWND::default(), &snap, dummy_cmd);

        let btn = SETTINGS.with(|cell| cell.borrow().as_ref().unwrap().controls.btn_check_updates);

        assert_eq!(read_btn_text(btn), t(Lang::Vi, Key::CheckForUpdates));
        assert!(IsWindowEnabled(btn).as_bool());

        snap.update_check_in_progress = true;
        sync_from_snapshot(&snap);
        assert_eq!(
            read_btn_text(btn),
            t(Lang::Vi, Key::SettingsCheckingUpdates)
        );
        assert!(!IsWindowEnabled(btn).as_bool());

        snap.update_check_in_progress = false;
        sync_from_snapshot(&snap);
        assert_eq!(read_btn_text(btn), t(Lang::Vi, Key::CheckForUpdates));
        assert!(IsWindowEnabled(btn).as_bool());

        close_if_open();
        pump_test_msgs();
    }
}

#[test]
fn test_settings_new_buttons_layout_bounds() {
    let _lock = TEST_WIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        let hinst = test_hinst();
        let snap = make_test_snapshot();
        open_or_focus(hinst, HWND::default(), &snap, dummy_cmd);
        let shwnd = active_hwnd().expect("settings hwnd");

        let check_bounds_for_dpi = || {
            let (p0, p3, btn_upd, btn_start, btn_skip, btn_stop, chart) = SETTINGS.with(|cell| {
                let g = cell.borrow();
                let c = &g.as_ref().unwrap().controls;
                (
                    c.pages[0],
                    c.pages[3],
                    c.btn_check_updates,
                    c.btn_pomo_start_pause,
                    c.btn_pomo_skip,
                    c.btn_pomo_stop,
                    c.ctrl_pomo_chart,
                )
            });
            let rect_in_parent = |child: HWND, parent: HWND| -> RECT {
                let mut r = RECT::default();
                GetWindowRect(child, &mut r).unwrap();
                let mut pts = [
                    POINT {
                        x: r.left,
                        y: r.top,
                    },
                    POINT {
                        x: r.right,
                        y: r.bottom,
                    },
                ];
                let _ = MapWindowPoints(HWND::default(), parent, &mut pts);
                RECT {
                    left: pts[0].x,
                    top: pts[0].y,
                    right: pts[1].x,
                    bottom: pts[1].y,
                }
            };
            let mut rc_p0 = RECT::default();
            let mut rc_p3 = RECT::default();
            GetClientRect(p0, &mut rc_p0).unwrap();
            GetClientRect(p3, &mut rc_p3).unwrap();

            let r_upd = rect_in_parent(btn_upd, p0);
            assert!(r_upd.left >= 0 && r_upd.top >= 0);
            assert!(r_upd.right <= rc_p0.right && r_upd.bottom <= rc_p0.bottom);

            let r_start = rect_in_parent(btn_start, p3);
            let r_skip = rect_in_parent(btn_skip, p3);
            let r_stop = rect_in_parent(btn_stop, p3);
            let r_chart = rect_in_parent(chart, p3);
            for r in [r_start, r_skip, r_stop, r_chart] {
                assert!(r.left >= 0 && r.top >= 0);
                assert!(r.right <= rc_p3.right && r.bottom <= rc_p3.bottom);
            }
            assert!(r_start.right < r_skip.left);
            assert!(r_skip.right < r_stop.left);
            assert!(r_stop.bottom < r_chart.top);
        };

        // Check at initial DPI and clamped 120 DPI on 1366x768 work area
        check_bounds_for_dpi();
        let eff_1366 = compute_effective_dpi(120, 1366, 720, 20, 48);
        let r = RECT {
            left: 0,
            top: 0,
            right: 920,
            bottom: 610,
        };
        let _ = SendMessageW(
            shwnd,
            WM_DPICHANGED,
            WPARAM(((eff_1366 as usize) << 16) | (eff_1366 as usize)),
            LPARAM(&r as *const RECT as isize),
        );
        pump_test_msgs();
        check_bounds_for_dpi();

        close_if_open();
        pump_test_msgs();
    }
}

#[test]
fn test_settings_disabled_buttons_ignore_wm_command() {
    let _lock = TEST_WIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    static RECORDED: std::sync::Mutex<Vec<AppCommand>> = std::sync::Mutex::new(Vec::new());
    unsafe fn record_cmd(cmd: AppCommand) {
        RECORDED.lock().unwrap().push(cmd);
    }

    unsafe {
        let hinst = test_hinst();
        RECORDED.lock().unwrap().clear();
        let mut snap = make_test_snapshot();
        open_or_focus(hinst, HWND::default(), &snap, record_cmd);

        let (shwnd, btn_upd, btn_start, btn_skip, btn_stop) = SETTINGS.with(|cell| {
            let g = cell.borrow();
            let c = &g.as_ref().unwrap().controls;
            (
                c.hwnd,
                c.btn_check_updates,
                c.btn_pomo_start_pause,
                c.btn_pomo_skip,
                c.btn_pomo_stop,
            )
        });

        // Off: Skip and Stop are disabled and must NOT emit commands
        let _ = SendMessageW(
            shwnd,
            WM_COMMAND,
            WPARAM(((BN_CLICKED as usize) << 16) | (ID_BTN_POMO_SKIP as usize)),
            LPARAM(btn_skip.0 as isize),
        );
        let _ = SendMessageW(
            shwnd,
            WM_COMMAND,
            WPARAM(((BN_CLICKED as usize) << 16) | (ID_BTN_POMO_STOP as usize)),
            LPARAM(btn_stop.0 as isize),
        );
        assert!(RECORDED.lock().unwrap().is_empty());

        // Start button IS enabled and emits PomodoroStartOrTogglePause
        let _ = SendMessageW(
            shwnd,
            WM_COMMAND,
            WPARAM(((BN_CLICKED as usize) << 16) | (ID_BTN_POMO_START_PAUSE as usize)),
            LPARAM(btn_start.0 as isize),
        );
        // Active + Update in flight: Check Updates disabled (ignored), Skip/Stop enabled (emitted)
        snap.pomodoro_phase = PomodoroPhase::Focus;
        snap.update_check_in_progress = true;
        sync_from_snapshot(&snap);
        let _ = SendMessageW(
            shwnd,
            WM_COMMAND,
            WPARAM(((BN_CLICKED as usize) << 16) | (ID_BTN_CHECK_UPDATES as usize)),
            LPARAM(btn_upd.0 as isize),
        );
        let _ = SendMessageW(
            shwnd,
            WM_COMMAND,
            WPARAM(((BN_CLICKED as usize) << 16) | (ID_BTN_POMO_SKIP as usize)),
            LPARAM(btn_skip.0 as isize),
        );
        let _ = SendMessageW(
            shwnd,
            WM_COMMAND,
            WPARAM(((BN_CLICKED as usize) << 16) | (ID_BTN_POMO_STOP as usize)),
            LPARAM(btn_stop.0 as isize),
        );

        let cmds = RECORDED.lock().unwrap().clone();
        assert_eq!(
            cmds,
            vec![
                AppCommand::PomodoroStartOrTogglePause,
                AppCommand::PomodoroSkipPhase,
                AppCommand::PomodoroStop,
            ]
        );

        close_if_open();
        pump_test_msgs();
    }
}

#[test]
fn test_settings_pomo_chart_gdi_draw_and_restore() {
    let _lock = TEST_WIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        let hinst = test_hinst();
        let mut snap = make_test_snapshot();
        snap.cfg.lang = Lang::Vi;
        open_or_focus(hinst, HWND::default(), &snap, dummy_cmd);
        switch_page(3);
        pump_test_msgs();

        let (shwnd, chart_hwnd, layout_w, layout_h) = SETTINGS.with(|cell| {
            let g = cell.borrow();
            let s = g.as_ref().unwrap();
            let layout = s.pomo_chart_layout.as_ref().expect("chart layout");
            assert!(!s.pomo_chart_bgra.is_empty());
            (
                s.controls.hwnd,
                s.controls.ctrl_pomo_chart,
                layout.width as i32,
                layout.height as i32,
            )
        });

        let screen_dc = GetDC(HWND::default());
        let mem_dc = CreateCompatibleDC(screen_dc);
        let bmp = CreateCompatibleBitmap(screen_dc, layout_w.max(1), layout_h.max(1));
        let old_bmp = SelectObject(mem_dc, bmp);

        let sentinel_col = rgb(0x12, 0x34, 0x56);
        let _ = SetBkMode(mem_dc, OPAQUE);
        let _ = SetTextColor(mem_dc, sentinel_col);
        let sentinel_font = GetCurrentObject(mem_dc, OBJ_FONT);

        let mut dis = DRAWITEMSTRUCT {
            CtlType: ODT_STATIC,
            CtlID: ID_POMO_CHART as u32,
            hwndItem: chart_hwnd,
            hDC: mem_dc,
            rcItem: RECT {
                left: 0,
                top: 0,
                right: layout_w,
                bottom: layout_h,
            },
            ..Default::default()
        };

        // Empty chart draw (Vi)
        let res_empty = SendMessageW(
            shwnd,
            WM_DRAWITEM,
            WPARAM(ID_POMO_CHART as usize),
            LPARAM(&mut dis as *mut DRAWITEMSTRUCT as isize),
        );
        assert_eq!(res_empty.0, 1);
        assert_eq!(GetCurrentObject(mem_dc, OBJ_FONT), sentinel_font);
        assert_eq!(GetTextColor(mem_dc), sentinel_col);
        assert_eq!(GetBkMode(mem_dc), OPAQUE.0 as i32);

        // Non-empty chart draw (Vi + En)
        snap.cfg.pomodoro_history = vec![PomodoroDayRecord {
            date: snap.today_ymd.clone(),
            sessions: 4,
            focus_minutes: 100,
        }];
        for lang in [Lang::Vi, Lang::En] {
            snap.cfg.lang = lang;
            sync_from_snapshot(&snap);
            let res = SendMessageW(
                shwnd,
                WM_DRAWITEM,
                WPARAM(ID_POMO_CHART as usize),
                LPARAM(&mut dis as *mut DRAWITEMSTRUCT as isize),
            );
            assert_eq!(res.0, 1);
            assert_eq!(GetCurrentObject(mem_dc, OBJ_FONT), sentinel_font);
            assert_eq!(GetTextColor(mem_dc), sentinel_col);
            assert_eq!(GetBkMode(mem_dc), OPAQUE.0 as i32);
        }

        let _ = SelectObject(mem_dc, old_bmp);
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(HWND::default(), screen_dc);

        close_if_open();
        pump_test_msgs();
    }
}
