use meomeo_core::{t, AudioSyncMode, Config, Key, Lang, PomodoroDayRecord, PomodoroPhase};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetBkMode,
    GetCurrentObject, GetDC, GetDIBits, GetTextColor, MapWindowPoints, ReleaseDC, SelectObject,
    SetBkMode, SetTextColor, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, OBJ_FONT,
    OPAQUE,
};
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, ODT_STATIC};
use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetDlgItem, GetWindowLongW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW,
    IsWindowVisible, SendMessageW, BN_CLICKED, EN_KILLFOCUS, ES_READONLY, GWL_STYLE, MSG,
    SB_BOTTOM, WM_COMMAND, WM_DPICHANGED, WM_DRAWITEM, WM_MOUSEWHEEL, WM_VSCROLL,
};

use super::controls::{read_edit_clamped, set_text, slider_val_from_x, slider_x_from_val};
use super::theme::{rgb, scale_px, CLIENT_H_DIP, COL_MINT_BG, HEADER_H_DIP, SIDEBAR_W_DIP};
use super::{
    active_hwnd, close_if_open, compute_effective_dpi, open_or_focus, switch_page,
    sync_from_snapshot, SettingsSnapshot, ID_BTN_APP_SUB_PACK, ID_BTN_CHECK_UPDATES,
    ID_BTN_PACK_GRID, ID_BTN_PACK_MODE_ROAM, ID_BTN_POMO_SKIP, ID_BTN_POMO_START_PAUSE,
    ID_BTN_POMO_STOP, ID_CHK_PACK_ACC_BASE, ID_ED_GENTLE_NUDGE_MINS, ID_POMO_CHART, ID_SWATCH_BASE,
    SETTINGS,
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
        frame_packs: vec![],
        active_frame_pack: None,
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

#[test]
fn test_settings_appearance_swatches_bounds_and_delete_state() {
    let _lock = TEST_WIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    use windows::Win32::System::Threading::{GetCurrentProcess, GetGuiResources, GR_GDIOBJECTS};
    use windows::Win32::UI::Controls::ODT_BUTTON;

    unsafe {
        let hinst = test_hinst();
        let mut snap = make_test_snapshot();
        open_or_focus(hinst, HWND::default(), &snap, dummy_cmd);
        switch_page(1);
        pump_test_msgs();

        let (shwnd, p1, swatches, btn_save, btn_reset, btn_del, btn_reload) =
            SETTINGS.with(|cell| {
                let g = cell.borrow();
                let c = &g.as_ref().unwrap().controls;
                (
                    c.hwnd,
                    c.pages[1],
                    c.btn_swatches,
                    c.btn_skin_save_new,
                    c.btn_skin_reset,
                    c.btn_skin_delete,
                    c.btn_reload_skins,
                )
            });

        // Built-in skin: Delete & Reset disabled, Save New enabled
        assert!(IsWindowEnabled(btn_save).as_bool());
        assert!(!IsWindowEnabled(btn_reset).as_bool());
        assert!(!IsWindowEnabled(btn_del).as_bool());

        // Custom skin active: Delete enabled
        snap.custom_skin_names = vec!["sakura".to_string()];
        snap.cfg.custom_skin = Some("sakura".to_string());
        snap.active_custom_palette = Some(meomeo_core::palette_for_skin(
            meomeo_core::SkinId::Orange,
            None,
        ));
        sync_from_snapshot(&snap);
        assert!(IsWindowEnabled(btn_del).as_bool());

        // Verify bounds within pages[1] client rect
        let mut rc_p1 = RECT::default();
        GetClientRect(p1, &mut rc_p1).unwrap();
        for ctrl in swatches
            .into_iter()
            .chain([btn_save, btn_reset, btn_del, btn_reload])
        {
            let mut r = RECT::default();
            GetWindowRect(ctrl, &mut r).unwrap();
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
            let _ = MapWindowPoints(HWND::default(), p1, &mut pts);
            assert!(pts[0].x >= 0 && pts[0].y >= 0);
            assert!(pts[1].x <= rc_p1.right && pts[1].y <= rc_p1.bottom);
        }

        // Draw all 7 swatches across repeated WM_DRAWITEM and verify 0 GDI leak
        let screen_dc = GetDC(HWND::default());
        let mem_dc = CreateCompatibleDC(screen_dc);
        let bmp = CreateCompatibleBitmap(screen_dc, 64, 48);
        let old_bmp = SelectObject(mem_dc, bmp);
        let proc_handle = GetCurrentProcess();
        let gdi_before = GetGuiResources(proc_handle, GR_GDIOBJECTS);

        for _ in 0..5 {
            for (i, sw) in swatches.into_iter().enumerate() {
                let mut dis = DRAWITEMSTRUCT {
                    CtlType: ODT_BUTTON,
                    CtlID: (ID_SWATCH_BASE + i as i32) as u32,
                    hwndItem: sw,
                    hDC: mem_dc,
                    rcItem: RECT {
                        left: 0,
                        top: 0,
                        right: 50,
                        bottom: 38,
                    },
                    ..Default::default()
                };
                let res = SendMessageW(
                    shwnd,
                    WM_DRAWITEM,
                    WPARAM((ID_SWATCH_BASE + i as i32) as usize),
                    LPARAM(&mut dis as *mut DRAWITEMSTRUCT as isize),
                );
                assert_eq!(res.0, 1);
            }
        }
        let gdi_after = GetGuiResources(proc_handle, GR_GDIOBJECTS);
        assert_eq!(gdi_before, gdi_after, "swatch draw leaked GDI objects");

        let _ = SelectObject(mem_dc, old_bmp);
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(HWND::default(), screen_dc);

        close_if_open();
        pump_test_msgs();
    }
}

#[test]
fn test_settings_frame_pack_subtab_bounds_and_zero_gdi_leak() {
    let _lock = TEST_WIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    use meomeo_core::{FramePackAccessory, FramePackManifest};
    use meomeo_render::{premultiply_layer, LoadedFramePack};
    use windows::Win32::System::Threading::{GetCurrentProcess, GetGuiResources, GR_GDIOBJECTS};
    use windows::Win32::UI::Controls::ODT_BUTTON;

    unsafe {
        let hinst = test_hinst();
        let mut snap = make_test_snapshot();
        open_or_focus(hinst, HWND::default(), &snap, dummy_cmd);
        switch_page(1);
        pump_test_msgs();

        let (
            shwnd,
            p1,
            viewport,
            btn_sub_skin,
            btn_sub_pack,
            btn_del,
            btn_import,
            chk_smooth,
            btn_grid,
            btn_add_acc,
            chk0,
            ed_guide,
        ) = SETTINGS.with(|cell| {
            let g = cell.borrow();
            let c = &g.as_ref().unwrap().controls;
            (
                c.hwnd,
                c.pages[1],
                c.pack_viewport,
                c.btn_app_sub_skin,
                c.btn_app_sub_pack,
                c.btn_pack_delete,
                c.btn_pack_import_sheet,
                c.chk_pack_smooth,
                c.btn_pack_grid,
                c.btn_pack_add_acc,
                c.chk_pack_acc[0],
                c.ed_pack_guide,
            )
        });

        // Switch to Frame Pack sub-tab
        let _ = SendMessageW(
            shwnd,
            WM_COMMAND,
            WPARAM(((BN_CLICKED as usize) << 16) | (ID_BTN_APP_SUB_PACK as usize)),
            LPARAM(btn_sub_pack.0 as isize),
        );
        pump_test_msgs();

        // No pack active: delete/import/smooth/grid/add_acc disabled, guide stays enabled
        assert!(!IsWindowEnabled(btn_del).as_bool());
        assert!(!IsWindowEnabled(btn_import).as_bool());
        assert!(!IsWindowEnabled(chk_smooth).as_bool());
        assert!(!IsWindowEnabled(btn_grid).as_bool());
        assert!(!IsWindowEnabled(btn_add_acc).as_bool());
        assert!(IsWindowEnabled(ed_guide).as_bool());

        // Activate a pack with 1 desk cell, smooth 5x4, and 1 accessory
        let sheet_rgba = vec![200u8; 150 * 5 * 120 * 4 * 4];
        let desk_layer = premultiply_layer(&sheet_rgba, 750, 480);
        snap.frame_packs = vec![FramePackManifest {
            id: "pack1".to_string(),
            name: "Pack One".to_string(),
            has_desk: true,
            has_roam: false,
            has_desk_away: true,
            desk_smooth: true,
            desk_accessories: vec![FramePackAccessory {
                id: "hat".to_string(),
                name: "Party Hat".to_string(),
                file: "acc_desk_hat.png".to_string(),
                enabled: true,
            }],
            roam_accessories: vec![],
        }];
        snap.cfg.active_frame_pack = Some("pack1".to_string());
        snap.active_frame_pack = Some(LoadedFramePack {
            id: "pack1".to_string(),
            desk: Some(desk_layer),
            has_desk_away: true,
            desk_smooth: true,
            roam: None,
            desk_accessories: vec![],
            roam_accessories: vec![],
            state_hash: 42,
            source_scale: 1,
        });
        sync_from_snapshot(&snap);
        pump_test_msgs();

        assert!(IsWindowEnabled(btn_del).as_bool());
        assert!(IsWindowEnabled(btn_import).as_bool());
        assert!(IsWindowEnabled(chk_smooth).as_bool());
        assert!(IsWindowEnabled(btn_grid).as_bool());
        assert!(IsWindowEnabled(btn_add_acc).as_bool());

        let mut guide_buf = vec![0u16; 4096];
        let guide_len = GetWindowTextW(ed_guide, &mut guide_buf).max(0) as usize;
        let guide_txt = String::from_utf16_lossy(&guide_buf[..guide_len]);
        assert!(guide_txt.contains("750x480"));
        assert!(guide_txt.contains("15 HALF-BLINK"));

        // Verify pack_viewport sits strictly below pinned sub-tab buttons
        let mut rc_p1 = RECT::default();
        let mut rc_vp = RECT::default();
        GetClientRect(p1, &mut rc_p1).unwrap();
        GetClientRect(viewport, &mut rc_vp).unwrap();
        let mut sub_rc = RECT::default();
        GetWindowRect(btn_sub_pack, &mut sub_rc).unwrap();
        let mut vp_rc_scr = RECT::default();
        GetWindowRect(viewport, &mut vp_rc_scr).unwrap();
        assert!(vp_rc_scr.top >= sub_rc.bottom);

        let mut sub_skin_rect_before = RECT::default();
        let mut sub_pack_rect_before = RECT::default();
        GetWindowRect(btn_sub_skin, &mut sub_skin_rect_before).unwrap();
        GetWindowRect(btn_sub_pack, &mut sub_pack_rect_before).unwrap();

        for ctrl in [btn_del, btn_import, chk_smooth, btn_grid, btn_add_acc] {
            let mut r = RECT::default();
            GetWindowRect(ctrl, &mut r).unwrap();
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
            let _ = MapWindowPoints(HWND::default(), viewport, &mut pts);
            assert!(pts[0].x >= 0 && pts[0].y >= 0);
            assert!(pts[1].x <= rc_vp.right && pts[1].y <= rc_vp.bottom);
        }
        // chk0 sits in the scrollable Card C region (y=496..517 DIP) below the initial 506 DIP fold
        {
            let mut r = RECT::default();
            GetWindowRect(chk0, &mut r).unwrap();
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
            let _ = MapWindowPoints(HWND::default(), viewport, &mut pts);
            let max_content_h = rc_vp.bottom * 2;
            assert!(pts[0].x >= 0 && pts[1].x <= rc_vp.right);
            assert!(pts[0].y >= 0 && pts[1].y <= max_content_h);
        }

        // Helper to capture full settings client area via WM_PRINT
        let mut rc_win = RECT::default();
        GetClientRect(shwnd, &mut rc_win).unwrap();
        let cap_w = rc_win.right.max(1);
        let cap_h = rc_win.bottom.max(1);
        let capture_win = |hdc_mem: windows::Win32::Graphics::Gdi::HDC| -> Vec<u8> {
            let _ = SendMessageW(
                shwnd,
                0x0317,
                WPARAM(hdc_mem.0 as usize),
                LPARAM(0x04 | 0x08 | 0x10),
            );
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: cap_w,
                    biHeight: -cap_h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut buf = vec![0u8; (cap_w * cap_h * 4) as usize];
            let _ = GetDIBits(
                hdc_mem,
                windows::Win32::Graphics::Gdi::HBITMAP(
                    GetCurrentObject(hdc_mem, windows::Win32::Graphics::Gdi::OBJ_BITMAP).0,
                ),
                0,
                cap_h as u32,
                Some(buf.as_mut_ptr().cast()),
                &mut { bmi },
                DIB_RGB_COLORS,
            );
            buf
        };

        let screen_dc = GetDC(HWND::default());
        let win_dc = CreateCompatibleDC(screen_dc);
        let win_bmp = CreateCompatibleBitmap(screen_dc, cap_w, cap_h);
        let old_win_bmp = SelectObject(win_dc, win_bmp);

        let shot_top = capture_win(win_dc);

        // Scroll mid via WM_MOUSEWHEEL over viewport
        let vcx = (vp_rc_scr.left + vp_rc_scr.right) / 2;
        let vcy = (vp_rc_scr.top + vp_rc_scr.bottom) / 2;
        let wheel_lp = LPARAM((((vcy & 0xFFFF) << 16) | (vcx & 0xFFFF)) as isize);
        let wheel_wp = WPARAM(((-120i16 as u16) as usize) << 16);
        for _ in 0..4 {
            let _ = SendMessageW(viewport, WM_MOUSEWHEEL, wheel_wp, wheel_lp);
        }
        pump_test_msgs();
        let shot_mid = capture_win(win_dc);
        assert_ne!(
            shot_top, shot_mid,
            "WM_MOUSEWHEEL must scroll pack_viewport"
        );

        // Scroll to bottom via WM_VSCROLL SB_BOTTOM and verify Card D guide + copy buttons sit inside viewport
        let _ = SendMessageW(
            viewport,
            WM_VSCROLL,
            WPARAM(SB_BOTTOM.0 as usize),
            LPARAM(0),
        );
        pump_test_msgs();
        let shot_bot = capture_win(win_dc);
        assert_ne!(
            shot_mid, shot_bot,
            "SB_BOTTOM must reach bottom of pack_viewport"
        );

        // Sub-tab pills must remain pinned and pixel-identical across all 3 scroll positions
        let mut sub_skin_rect_after = RECT::default();
        let mut sub_pack_rect_after = RECT::default();
        GetWindowRect(btn_sub_skin, &mut sub_skin_rect_after).unwrap();
        GetWindowRect(btn_sub_pack, &mut sub_pack_rect_after).unwrap();
        assert_eq!(sub_skin_rect_before, sub_skin_rect_after);
        assert_eq!(sub_pack_rect_before, sub_pack_rect_after);

        let dpi_now = SETTINGS.with(|cell| cell.borrow().as_ref().unwrap().controls.dpi);
        let sx0 = scale_px(SIDEBAR_W_DIP + 14, dpi_now).max(0) as usize;
        let sx1 = scale_px(SIDEBAR_W_DIP + 410, dpi_now).min(cap_w) as usize;
        let sy0 = scale_px(HEADER_H_DIP + 8, dpi_now).max(0) as usize;
        let sy1 = scale_px(HEADER_H_DIP + 34, dpi_now).min(cap_h) as usize;
        for y in sy0..sy1 {
            let row_off = y * (cap_w as usize) * 4;
            assert_eq!(
                &shot_top[row_off + sx0 * 4..row_off + sx1 * 4],
                &shot_bot[row_off + sx0 * 4..row_off + sx1 * 4],
                "sub-tab strip pixels corrupted at row {y}"
            );
        }

        let _ = SelectObject(win_dc, old_win_bmp);
        let _ = DeleteObject(win_bmp);
        let _ = DeleteDC(win_dc);

        {
            let ctrl = ed_guide;
            let mut r = RECT::default();
            GetWindowRect(ctrl, &mut r).unwrap();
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
            let _ = MapWindowPoints(HWND::default(), viewport, &mut pts);
            assert!(pts[0].x >= 0 && pts[0].y >= 0);
            assert!(pts[1].x <= rc_vp.right && pts[1].y <= rc_vp.bottom);
        }

        let mem_dc = CreateCompatibleDC(screen_dc);
        let bmp = CreateCompatibleBitmap(screen_dc, 400, 180);
        let old_bmp = SelectObject(mem_dc, bmp);
        let proc_handle = GetCurrentProcess();
        let gdi_before = GetGuiResources(proc_handle, GR_GDIOBJECTS);

        for _ in 0..3 {
            let mut dis_grid = DRAWITEMSTRUCT {
                CtlType: ODT_BUTTON,
                CtlID: ID_BTN_PACK_GRID as u32,
                hwndItem: btn_grid,
                hDC: mem_dc,
                rcItem: RECT {
                    left: 0,
                    top: 0,
                    right: 392,
                    bottom: 172,
                },
                ..Default::default()
            };
            assert_eq!(
                SendMessageW(
                    shwnd,
                    WM_DRAWITEM,
                    WPARAM(ID_BTN_PACK_GRID as usize),
                    LPARAM(&mut dis_grid as *mut DRAWITEMSTRUCT as isize),
                )
                .0,
                1
            );
            let mut dis_chk = DRAWITEMSTRUCT {
                CtlType: ODT_BUTTON,
                CtlID: ID_CHK_PACK_ACC_BASE as u32,
                hwndItem: chk0,
                hDC: mem_dc,
                rcItem: RECT {
                    left: 0,
                    top: 0,
                    right: 392,
                    bottom: 21,
                },
                ..Default::default()
            };
            assert_eq!(
                SendMessageW(
                    shwnd,
                    WM_DRAWITEM,
                    WPARAM(ID_CHK_PACK_ACC_BASE as usize),
                    LPARAM(&mut dis_chk as *mut DRAWITEMSTRUCT as isize),
                )
                .0,
                1
            );
        }
        let gdi_after = GetGuiResources(proc_handle, GR_GDIOBJECTS);
        assert_eq!(
            gdi_before, gdi_after,
            "frame pack grid/acc draw leaked GDI objects"
        );

        let _ = SelectObject(mem_dc, old_bmp);
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(HWND::default(), screen_dc);

        close_if_open();
        pump_test_msgs();
    }
}

#[test]
fn test_settings_pack_guide_edit_readonly_and_mode_sync() {
    let _lock = TEST_WIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        let hinst = test_hinst();
        let mut snap = make_test_snapshot();
        snap.cfg.lang = Lang::Vi;
        open_or_focus(hinst, HWND::default(), &snap, dummy_cmd);
        switch_page(1);
        pump_test_msgs();

        let (shwnd, viewport, btn_sub_pack, btn_mode_roam, ed_guide) = SETTINGS.with(|cell| {
            let g = cell.borrow();
            let c = &g.as_ref().unwrap().controls;
            (
                c.hwnd,
                c.pack_viewport,
                c.btn_app_sub_pack,
                c.btn_pack_mode_roam,
                c.ed_pack_guide,
            )
        });

        let _ = SendMessageW(
            shwnd,
            WM_COMMAND,
            WPARAM(((BN_CLICKED as usize) << 16) | (ID_BTN_APP_SUB_PACK as usize)),
            LPARAM(btn_sub_pack.0 as isize),
        );
        pump_test_msgs();

        // Legacy Copy button IDs must not exist inside Card D
        assert!(GetDlgItem(viewport, 2257).is_err());
        assert!(GetDlgItem(viewport, 2258).is_err());
        assert!(IsWindowVisible(ed_guide).as_bool());
        assert!(IsWindowEnabled(ed_guide).as_bool());

        let style = GetWindowLongW(ed_guide, GWL_STYLE) as u32;
        assert_ne!(style & (ES_READONLY as u32), 0);

        let read_guide = |hwnd: HWND| -> String {
            let len = GetWindowTextLengthW(hwnd).max(0) as usize;
            let mut buf = vec![0u16; len + 1];
            let n = GetWindowTextW(hwnd, &mut buf).max(0) as usize;
            String::from_utf16_lossy(&buf[..n])
        };

        let desk_txt = read_guide(ed_guide);
        assert!(desk_txt.contains("\r\n"));
        assert!(desk_txt.contains("DESK SPRITE SHEET"));
        assert!(desk_txt.contains("=== APP NOTES (DO NOT PASTE TO AI) ==="));
        assert!(!desk_txt.contains("ROAM SPRITE SHEET"));

        // Switching to Roam updates the guide content
        let _ = SendMessageW(
            shwnd,
            WM_COMMAND,
            WPARAM(((BN_CLICKED as usize) << 16) | (ID_BTN_PACK_MODE_ROAM as usize)),
            LPARAM(btn_mode_roam.0 as isize),
        );
        pump_test_msgs();

        let roam_txt = read_guide(ed_guide);
        assert!(roam_txt.contains("ROAM SPRITE SHEET"));
        assert!(roam_txt.contains("=== APP NOTES (DO NOT PASTE TO AI) ==="));
        assert!(!roam_txt.contains("DESK SPRITE SHEET"));

        close_if_open();
        pump_test_msgs();
    }
}

// ---------------------------------------------------------------------------
// F07 — Settings UI: live spec-sheet preview, scene cache keys, validation copy
// ---------------------------------------------------------------------------

use meomeo_core::{
    validate_custom_skin_name, CustomPalette, DeskProp, FramePackManifest, HeadAccessory,
    KeyboardTheme, RgbLedMode, SkinId, SkinNameError,
};
use meomeo_render::Renderer;

use super::spec_sheet::{render_cat_preview_bgra, PreviewVisualKey};
use super::{active_pack_is_smooth, skin_name_error_to_key};

// `PreviewVisualKey` intentionally has no `Debug` impl, so compare it with
// explicit helpers instead of assert_eq!/assert_ne!.
fn assert_same_key(a: PreviewVisualKey, b: PreviewVisualKey, msg: &str) {
    assert!(a == b, "{msg}");
}

fn assert_diff_key(a: PreviewVisualKey, b: PreviewVisualKey, msg: &str) {
    assert!(a != b, "{msg}");
}

fn test_palette() -> CustomPalette {
    CustomPalette {
        outline: [12, 12, 14],
        fur_dark: [18, 58, 132],
        fur_mid: [42, 112, 196],
        fur_light: [206, 228, 252],
        eye_dark: [8, 36, 88],
        eye_mid: [38, 120, 214],
        eye_bright: [238, 248, 255],
    }
}

#[test]
fn test_spec_preview_is_opaque_and_deterministic() {
    use super::spec_sheet::PreviewPosePreset;
    let snap = make_test_snapshot();
    let mut renderer = Renderer::new();
    let (first, w, h) =
        render_cat_preview_bgra(&mut renderer, &snap, None, PreviewPosePreset::Idle);
    assert_eq!((w, h), (360, 320), "desk canvas size");
    assert_eq!(first.len(), (w as usize) * (h as usize) * 4);
    // The preview composites the cat over a mint background, so it must be opaque.
    assert!(
        first.as_chunks::<4>().0.iter().all(|px| px[3] == 255),
        "spec preview must never contain transparent pixels"
    );
    // BGRA mint background: [0xEA, 0xF4, 0xE8].
    let background: [u8; 4] = [0xEA, 0xF4, 0xE8, 255];
    assert!(
        first.as_chunks::<4>().0.iter().any(|px| *px != background),
        "the preview must actually draw the cat"
    );
    let (second, w2, h2) =
        render_cat_preview_bgra(&mut renderer, &snap, None, PreviewPosePreset::Idle);
    assert_eq!((w2, h2), (w, h));
    assert_eq!(first, second, "identical snapshots must render identically");
}

#[test]
fn test_spec_preview_reacts_to_palette_skin_and_flip() {
    use super::spec_sheet::PreviewPosePreset;
    let mut snap = make_test_snapshot();
    let mut renderer = Renderer::new();
    let base = render_cat_preview_bgra(&mut renderer, &snap, None, PreviewPosePreset::Idle).0;

    // A custom palette must repaint the fur instead of reusing the cached atlas.
    let palette = test_palette();
    let tinted =
        render_cat_preview_bgra(&mut renderer, &snap, Some(palette), PreviewPosePreset::Idle).0;
    assert_ne!(base, tinted, "custom palette must change the preview");
    assert_eq!(
        tinted,
        render_cat_preview_bgra(&mut renderer, &snap, Some(palette), PreviewPosePreset::Idle).0,
        "palette preview must be stable across renders"
    );

    // A built-in skin change repaints the fur when no custom palette overrides it.
    snap.cfg.skin = SkinId::Orange;
    let orange = render_cat_preview_bgra(&mut renderer, &snap, None, PreviewPosePreset::Idle).0;
    assert_ne!(base, orange, "skin colour must change the preview");
    snap.cfg.skin = SkinId::Black;
    assert_eq!(
        base,
        render_cat_preview_bgra(&mut renderer, &snap, None, PreviewPosePreset::Idle).0,
        "switching back must restore the original preview"
    );

    // Horizontal flip is an involution: flipping twice restores the original.
    snap.cfg.desk_flip_horizontal = true;
    let flipped =
        render_cat_preview_bgra(&mut renderer, &snap, Some(palette), PreviewPosePreset::Idle).0;
    assert_ne!(flipped, tinted, "flip must change the preview");
    snap.cfg.desk_flip_horizontal = false;
    assert_eq!(
        render_cat_preview_bgra(&mut renderer, &snap, Some(palette), PreviewPosePreset::Idle).0,
        tinted,
        "un-flipping must restore the original preview"
    );
}

#[test]
fn test_preview_visual_key_tracks_every_visual_input() {
    use super::spec_sheet::PreviewPosePreset;
    let pose = PreviewPosePreset::Idle;
    let mut snap = make_test_snapshot();
    let base = PreviewVisualKey::from_snap_with_palette(&snap, None, pose);
    assert_same_key(
        base,
        PreviewVisualKey::from_snap_with_palette(&snap, None, pose),
        "the key must be a pure function of the snapshot",
    );

    snap.cfg.head_accessory = HeadAccessory::Glasses;
    assert_diff_key(
        base,
        PreviewVisualKey::from_snap_with_palette(&snap, None, pose),
        "visual setting must change the key",
    );
    snap.cfg.head_accessory = HeadAccessory::None;

    snap.cfg.desk_prop = DeskProp::CoffeeMug;
    assert_diff_key(
        base,
        PreviewVisualKey::from_snap_with_palette(&snap, None, pose),
        "visual setting must change the key",
    );
    snap.cfg.desk_prop = DeskProp::None;

    snap.cfg.keyboard_theme = KeyboardTheme::Pastel;
    assert_diff_key(
        base,
        PreviewVisualKey::from_snap_with_palette(&snap, None, pose),
        "visual setting must change the key",
    );
    snap.cfg.keyboard_theme = KeyboardTheme::Dark;

    snap.cfg.rgb_led_mode = RgbLedMode::Breathing;
    assert_diff_key(
        base,
        PreviewVisualKey::from_snap_with_palette(&snap, None, pose),
        "visual setting must change the key",
    );
    snap.cfg.rgb_led_mode = RgbLedMode::RainbowWave;

    snap.cfg.desk_flip_horizontal = true;
    assert_diff_key(
        base,
        PreviewVisualKey::from_snap_with_palette(&snap, None, pose),
        "visual setting must change the key",
    );
    snap.cfg.desk_flip_horizontal = false;

    snap.cfg.skin = SkinId::White;
    assert_diff_key(
        base,
        PreviewVisualKey::from_snap_with_palette(&snap, None, pose),
        "visual setting must change the key",
    );
    snap.cfg.skin = SkinId::Black;

    // An explicit override wins over the palette already active in the snapshot,
    // and defaulting to the active palette yields the same key.
    let palette = test_palette();
    snap.active_custom_palette = Some(palette);
    let with_active = PreviewVisualKey::from_snap_with_palette(&snap, None, pose);
    assert_same_key(
        with_active,
        PreviewVisualKey::from_snap_with_palette(&snap, Some(palette), pose),
        "an override equal to the active palette must not change the key",
    );
    let mut other = palette;
    other.fur_mid = [200, 40, 40];
    assert_diff_key(
        with_active,
        PreviewVisualKey::from_snap_with_palette(&snap, Some(other), pose),
        "a different override palette must change the key",
    );
    assert_diff_key(base, with_active, "adding a custom palette changes the key");
}

#[test]
fn test_skin_name_errors_have_distinct_localized_messages() {
    let many: Vec<String> = (0..meomeo_core::MAX_CUSTOM_SKINS)
        .map(|i| format!("skin{i}"))
        .collect();
    let cases: [(SkinNameError, &str); 8] = [
        (SkinNameError::Empty, "   "),
        (SkinNameError::TooLong, ""),
        (SkinNameError::StartsWithUnderscore, "_hidden"),
        (SkinNameError::PathTraversal, "a/../b"),
        (SkinNameError::InvalidChars, "na?me"),
        (SkinNameError::ReservedDeviceName, "CON"),
        (SkinNameError::DuplicateName, "skin1"),
        (SkinNameError::TooManySkins, "fresh"),
    ];
    // `PathTraversal` and `InvalidChars` deliberately share the "invalid
    // characters" copy, so the contract is: eight error kinds -> seven messages.
    let expected_keys: [(SkinNameError, Key); 8] = [
        (SkinNameError::Empty, Key::SkinErrEmpty),
        (SkinNameError::TooLong, Key::SkinErrTooLong),
        (SkinNameError::StartsWithUnderscore, Key::SkinErrUnderscore),
        (SkinNameError::PathTraversal, Key::SkinErrInvalidChars),
        (SkinNameError::InvalidChars, Key::SkinErrInvalidChars),
        (SkinNameError::ReservedDeviceName, Key::SkinErrReservedName),
        (SkinNameError::DuplicateName, Key::SkinErrDuplicate),
        (SkinNameError::TooManySkins, Key::SkinErrTooMany),
    ];
    let mut messages = Vec::new();
    for (expected, raw) in cases {
        let name = if matches!(expected, SkinNameError::TooLong) {
            "x".repeat(meomeo_core::MAX_CUSTOM_SKIN_NAME_LEN + 1)
        } else {
            raw.to_string()
        };
        let existing: &[String] = match expected {
            SkinNameError::DuplicateName | SkinNameError::TooManySkins => &many,
            _ => &[],
        };
        let err = match validate_custom_skin_name(&name, existing) {
            Ok(slug) => panic!("{name:?} was accepted as {slug:?}"),
            Err(err) => err,
        };
        assert_eq!(err, expected, "wrong error for {name:?}");
        let key = skin_name_error_to_key(err);
        let (_, expected_key) = expected_keys
            .iter()
            .find(|(kind, _)| *kind == expected)
            .expect("every error kind is listed");
        assert_eq!(key, *expected_key, "unexpected copy for {name:?}");
        if !messages.contains(&key) {
            messages.push(key);
        }
        for lang in [Lang::Vi, Lang::En] {
            assert!(
                !t(lang, key).trim().is_empty(),
                "{key:?} has no {lang:?} copy"
            );
        }
    }
    assert_eq!(
        messages.len(),
        7,
        "eight error kinds collapse to seven messages"
    );
    // Duplicate names reuse the duplicate message, which must differ from the rest.
    let dup = validate_custom_skin_name("skin1", &many).expect_err("duplicate name");
    assert_eq!(dup, SkinNameError::DuplicateName);
    assert_ne!(skin_name_error_to_key(dup), Key::SkinErrInvalidChars);
}

#[test]
fn test_active_pack_is_smooth_follows_the_manifest() {
    let smooth = FramePackManifest {
        id: "smooth".to_string(),
        name: "Smooth Pack".to_string(),
        has_desk: true,
        has_roam: false,
        has_desk_away: false,
        desk_smooth: true,
        ..FramePackManifest::default()
    };
    let hard = FramePackManifest {
        id: "hard".to_string(),
        name: "Hard Pack".to_string(),
        desk_smooth: false,
        ..smooth.clone()
    };
    let mut cfg = Config::default();
    assert!(!active_pack_is_smooth(
        &cfg,
        &[smooth.clone(), hard.clone()]
    ));

    cfg.active_frame_pack = Some("smooth".to_string());
    assert!(active_pack_is_smooth(&cfg, &[smooth.clone(), hard.clone()]));
    // A smooth id without any matching manifest is not smooth.
    assert!(!active_pack_is_smooth(&cfg, &[]));

    cfg.active_frame_pack = Some("hard".to_string());
    assert!(!active_pack_is_smooth(
        &cfg,
        &[smooth.clone(), hard.clone()]
    ));
    // Unknown / deleted pack ids fall back to the built-in 5x3 layout.
    cfg.active_frame_pack = Some("gone".to_string());
    assert!(!active_pack_is_smooth(&cfg, &[smooth, hard]));
}

#[test]
fn test_spec_pose_preset_keys_and_i18n() {
    use super::spec_sheet::{PreviewPosePreset, PreviewVisualKey};

    assert_eq!(PreviewPosePreset::from_index(0), PreviewPosePreset::Idle);
    assert_eq!(PreviewPosePreset::from_index(1), PreviewPosePreset::Typing);
    assert_eq!(PreviewPosePreset::from_index(2), PreviewPosePreset::Music);
    assert_eq!(PreviewPosePreset::from_index(3), PreviewPosePreset::Roam);
    assert_eq!(PreviewPosePreset::from_index(99), PreviewPosePreset::Idle);

    let snap = make_test_snapshot();
    let keys: Vec<PreviewVisualKey> = PreviewPosePreset::ALL
        .into_iter()
        .map(|preset| PreviewVisualKey::from_snap_with_palette(&snap, None, preset))
        .collect();
    for i in 0..keys.len() {
        for j in (i + 1)..keys.len() {
            assert!(
                keys[i] != keys[j],
                "PreviewVisualKey must differ for pose presets {i} and {j}"
            );
        }
    }

    for key in [
        Key::SpecPoseIdle,
        Key::SpecPoseTyping,
        Key::SpecPoseMusic,
        Key::SpecPoseRoam,
    ] {
        for lang in [Lang::Vi, Lang::En] {
            assert!(!t(lang, key).trim().is_empty(), "{key:?} empty in {lang:?}");
        }
    }
}

#[test]
fn test_spec_preview_renders_all_pose_presets_cleanly_and_distinctly() {
    use super::spec_sheet::PreviewPosePreset;

    let snap = make_test_snapshot();
    let mut renderer = Renderer::new();

    let renders: Vec<(Vec<u8>, u32, u32)> = PreviewPosePreset::ALL
        .into_iter()
        .map(|preset| render_cat_preview_bgra(&mut renderer, &snap, None, preset))
        .collect();
    assert_eq!(renders.len(), 4, "all four pose presets must be rendered");

    // BGRA mint background used by the preview canvas.
    let background: [u8; 4] = [0xEA, 0xF4, 0xE8, 255];
    for (idx, (bgra, w, h)) in renders.iter().enumerate() {
        assert!(*w > 0, "preset {idx} returned an empty width");
        assert!(*h > 0, "preset {idx} returned an empty height");
        assert_eq!(
            bgra.len(),
            (*w as usize) * (*h as usize) * 4,
            "preset {idx} buffer size must match its dimensions"
        );
        assert!(
            bgra.as_chunks::<4>().0.iter().any(|px| *px != background),
            "preset {idx} must draw the cat over the background"
        );
    }

    let idle = renders[0].0.as_slice();
    let typing = renders[1].0.as_slice();
    let music = renders[2].0.as_slice();
    let roam = renders[3].0.as_slice();
    assert_ne!(idle, typing, "Idle and Typing previews must differ");
    assert_ne!(idle, music, "Idle and Music previews must differ");
    assert_ne!(idle, roam, "Idle and Roam previews must differ");
    assert_ne!(roam, music, "Roam and Music previews must differ");
}

#[test]
fn test_wm_ncdestroy_uses_try_borrow_mut_not_panicking_borrow_mut() {
    let src = include_str!("../../src/settings_ui/mod.rs");
    let start = src
        .find("WM_NCDESTROY =>")
        .expect("settings UI must handle WM_NCDESTROY");
    // A panicking `borrow_mut()` here would unwind inside a window procedure, so
    // the teardown path must use `try_borrow_mut()` instead. Inspect a bounded
    // window right after the match arm to keep the assertion focused.
    let window: String = src[start..].chars().take(600).collect();
    assert!(
        window.contains("try_borrow_mut()"),
        "WM_NCDESTROY must take the settings state with try_borrow_mut()"
    );
    assert!(
        !window.contains(".borrow_mut()"),
        "WM_NCDESTROY must not call the panicking borrow_mut()"
    );
}
