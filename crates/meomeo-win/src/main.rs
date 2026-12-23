#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "windows")]
mod audio_sync;
#[cfg(target_os = "windows")]
mod chime;
#[cfg(target_os = "windows")]
mod config_io;
#[cfg(target_os = "windows")]
mod display;
#[cfg(target_os = "windows")]
mod hotkeys;
#[cfg(target_os = "windows")]
mod laser;
#[cfg(target_os = "windows")]
mod layered;
#[cfg(target_os = "windows")]
mod raw_input;
#[cfg(target_os = "windows")]
mod settings_ui;
#[cfg(target_os = "windows")]
mod tray;
#[cfg(target_os = "windows")]
mod updater;
#[cfg(target_os = "windows")]
mod window_perch;

#[cfg(target_os = "windows")]
mod win_app {
    use std::cell::RefCell;
    use std::fs::{create_dir_all, OpenOptions};
    use std::io::Write;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::{Instant, SystemTime, UNIX_EPOCH};

    use meomeo_core::brain::{DESK_CANVAS_H, DESK_CANVAS_W, ROAM_CANVAS_H, ROAM_CANVAS_W};
    use meomeo_core::pose::{RoamSubPose, ViewMode};
    use meomeo_core::{
        t, ActiveWindow, AudioSyncMode, AudioTelemetry, BubbleKind, CatBrain, Config,
        CustomPalette, DeskSubPose, Env, Facing, FramePackManifest, HeadAccessory, HotkeyAction,
        HotkeyConfig, Key, KeyPopup, KeyboardState, Lang, PhysicalKey, PomodoroEvent,
        PomodoroPhase, PomodoroTimer, Pose, Rect, RgbLedMode, Rng, ScreenPos, SkinId,
    };
    use meomeo_render::{DeskRenderOpts, DeskVisualKey, LoadedFramePack, Renderer};
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{
        CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HINSTANCE, HWND, LPARAM, LRESULT, POINT,
        RECT, WPARAM,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::HiDpi::{
        SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, ReleaseCapture, SetCapture,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW,
        GetCursorPos, GetMessageW, IsChild, IsDialogMessageW, IsWindow, KillTimer, PostMessageW,
        PostQuitMessage, RegisterClassExW, RegisterWindowMessageW, SetTimer, SetWindowPos,
        ShowWindow, TranslateMessage, WindowFromPoint, CS_HREDRAW, CS_VREDRAW, HWND_TOPMOST, MSG,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE, SW_SHOWNOACTIVATE, WM_CAPTURECHANGED,
        WM_COMMAND, WM_DESTROY, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_HOTKEY, WM_INPUT,
        WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_TIMER,
        WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };

    use crate::audio_sync::{spawn_audio_monitor, AudioMonitorHandle};
    use crate::chime::{play_chime_async, ChimeKind};
    use crate::config_io::{
        cleanup_old_exe, crash_log_path, create_frame_pack, create_skin_template, data_paths,
        delete_custom_skin, delete_frame_pack, delete_pack_accessory, duplicate_frame_pack,
        import_pack_accessory, import_pack_sheet, import_pack_single_cell, init_data_paths,
        list_frame_packs, load_config_with_status, load_custom_skins, load_frame_pack_assets,
        local_date_and_hour, local_date_yyyy_mm_dd, open_skins_folder, rename_frame_pack,
        save_config, save_custom_skin, set_frame_pack_desk_smooth, set_launch_at_login,
        toggle_pack_accessory,
    };
    use crate::display::compute_display_topology_hash;
    use crate::hotkeys;
    use crate::layered::{
        clamp_pos_to_nearest_monitor, default_desk_pos, is_battery_saver_active,
        is_fullscreen_app_active, set_click_through, window_dpi_scale, work_area_at_point,
        LayeredSurface,
    };
    use crate::raw_input::{handle_raw_input, register_raw_input, sync_win32_modifiers};
    use crate::settings_ui::{self, SettingsSnapshot};
    use crate::tray::{
        add_tray_icon, remove_tray_icon, show_context_menu, show_tray_balloon, update_tray_tip,
        AppCommand, PomodoroMenuState, WM_TRAYICON,
    };
    use crate::updater;
    use crate::{laser, window_perch};

    #[path = "../app_state.rs"]
    mod app_state;
    use app_state::*;
    #[path = "../render_loop.rs"]
    mod render_loop;
    use render_loop::*;
    #[path = "../commands.rs"]
    mod commands;
    use commands::*;
    #[path = "../wnd_procs.rs"]
    pub(crate) mod wnd_procs;
    use wnd_procs::*;

    const DESK_CLASS: PCWSTR = w!("MeoMeoDeskWindow");
    const ROAM_CLASS: PCWSTR = w!("MeoMeoRoamWindow");
    const TIMER_ID: usize = 1;
    const FULLSCREEN_CHECK_INTERVAL_MS: u128 = 400;

    static WAKE_MSG: AtomicU32 = AtomicU32::new(0);
    static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);

    fn install_panic_hook() {
        std::panic::set_hook(Box::new(|info| {
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let loc = info
                .location()
                .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
                .unwrap_or_else(|| "unknown".to_string());
            let path = crash_log_path();
            if let Some(parent) = path.parent() {
                let _ = create_dir_all(parent);
            }
            if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
                let _ = writeln!(
                    file,
                    "{}",
                    crate::format_crash_log_line(ts, env!("CARGO_PKG_VERSION"), &loc)
                );
            }
        }));
    }

    pub fn run() {
        let _ = init_data_paths();
        install_panic_hook();
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            settings_ui::init_common_controls();
            cleanup_old_exe();

            let wake_msg = RegisterWindowMessageW(w!("MeoMeo.WakeMenu"));
            WAKE_MSG.store(wake_msg, Ordering::Relaxed);
            TASKBAR_CREATED_MSG.store(
                RegisterWindowMessageW(w!("TaskbarCreated")),
                Ordering::Relaxed,
            );
            let is_updated = std::env::args().any(|a| a == "--updated");
            let max_tries = if is_updated { 50 } else { 1 };
            let mut mutex_handle = None;
            for attempt in 0..max_tries {
                let h = CreateMutexW(None, false, w!("Local\\MeoMeo.SingleInstance"));
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    if let Ok(existing_h) = h {
                        let _ = CloseHandle(existing_h);
                    }
                    if attempt + 1 < max_tries {
                        std::thread::sleep(std::time::Duration::from_millis(100));
                        continue;
                    }
                    if let Ok(existing) = FindWindowW(DESK_CLASS, None) {
                        if !existing.0.is_null() {
                            let _ = PostMessageW(existing, wake_msg, WPARAM(0), LPARAM(0));
                        }
                    }
                    return;
                }
                mutex_handle = h.ok();
                break;
            }
            let _mutex = mutex_handle;

            let loaded = load_config_with_status();
            let mut cfg = loaded.cfg;
            let show_first_run = loaded.is_first_run;
            let recovered_from_backup = loaded.recovered_from_backup;
            let Ok(hinst) = GetModuleHandleW(None) else {
                return;
            };

            let wc_desk = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(desk_wnd_proc),
                hInstance: hinst.into(),
                lpszClassName: DESK_CLASS,
                ..Default::default()
            };
            RegisterClassExW(&wc_desk);

            let wc_roam = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(roam_wnd_proc),
                hInstance: hinst.into(),
                lpszClassName: ROAM_CLASS,
                ..Default::default()
            };
            RegisterClassExW(&wc_roam);

            let wa = work_area_at_point(0, 0);
            let default_x = (wa.x + wa.w - DESK_CANVAS_W - 32.0).max(wa.x) as i32;
            let default_y = (wa.y + wa.h - DESK_CANVAS_H - 8.0).max(wa.y) as i32;
            let startup_topo = compute_display_topology_hash();
            let (raw_desk_x, raw_desk_y) = cfg
                .desk_pos_by_display
                .get(&startup_topo)
                .copied()
                .or(cfg.desk_pos)
                .map(|p| (p.x, p.y))
                .unwrap_or((default_x, default_y));

            let Ok(desk_hwnd) = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                DESK_CLASS,
                w!("MeoMeo"),
                WS_POPUP,
                raw_desk_x,
                raw_desk_y,
                DESK_CANVAS_W as i32,
                DESK_CANVAS_H as i32,
                None,
                None,
                hinst,
                None,
            ) else {
                return;
            };

            let init_pscale = desk_pixel_scale(desk_hwnd, &cfg);
            let init_desk_w = (DESK_CANVAS_W * init_pscale).round().max(1.0) as i32;
            let init_desk_h = (DESK_CANVAS_H * init_pscale).round().max(1.0) as i32;
            let (desk_x, desk_y) =
                clamp_pos_to_nearest_monitor(raw_desk_x, raw_desk_y, init_desk_w, init_desk_h);
            if cfg.desk_pos.is_some() && (desk_x != raw_desk_x || desk_y != raw_desk_y) {
                cfg.desk_pos = Some(ScreenPos {
                    x: desk_x,
                    y: desk_y,
                });
                save_config(&cfg);
            }

            let Ok(roam_hwnd) = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                ROAM_CLASS,
                w!("MeoMeo Roam"),
                WS_POPUP,
                desk_x,
                desk_y,
                ROAM_CANVAS_W as i32,
                ROAM_CANVAS_H as i32,
                None,
                None,
                hinst,
                None,
            ) else {
                return;
            };

            if cfg.full_click_through {
                set_click_through(desk_hwnd, true);
                set_click_through(roam_hwnd, true);
            }

            let _ = register_raw_input(desk_hwnd);
            let hk_report = hotkeys::apply_hotkeys(desk_hwnd, &cfg.hotkeys);
            let had_hk_startup_conflict = !hk_report.failed_actions.is_empty();
            // Keep cfg.hotkeys intact so disk config.toml is never overwritten on exit; Settings UI reads live hotkeys::current_effective().
            add_tray_icon(desk_hwnd, hinst.into(), t(cfg.lang, Key::AppTitle));

            let today = updater::today_epoch_days();
            let auto_check_lang =
                if cfg.auto_update_check && today > cfg.last_update_check_epoch_days {
                    cfg.last_update_check_epoch_days = today;
                    save_config(&cfg);
                    Some(cfg.lang)
                } else {
                    None
                };

            let (local_today, local_hour) = local_date_and_hour();
            if cfg.sync_pomodoro_stats_date(&local_today) {
                save_config(&cfg);
            }

            let audio_monitor = spawn_audio_monitor(cfg.audio_sync_mode);
            let mut pomodoro = PomodoroTimer::default();
            pomodoro.sync_config(&cfg);
            let custom_skins = load_custom_skins();
            let frame_packs = list_frame_packs(data_paths());
            let active_frame_pack = cfg
                .active_frame_pack
                .as_deref()
                .and_then(|id| load_frame_pack_assets(data_paths(), id));
            if active_frame_pack.is_none() && cfg.active_frame_pack.is_some() {
                cfg.active_frame_pack = None;
                save_config(&cfg);
            }
            RENDER_CTX.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    let ctx = guard.get_or_insert_with(RenderContext::new);
                    ctx.renderer.set_frame_pack(active_frame_pack.clone());
                }
            });
            let mut brain = CatBrain::new();
            brain.set_local_date_and_hour(&local_today, local_hour);
            let initial_battery_saver = is_battery_saver_active();

            let session_nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let session_seed = crate::make_session_seed(session_nanos, std::process::id());

            APP.with(|cell| {
                *cell.borrow_mut() = Some(AppState {
                    cfg,
                    brain,
                    kb: KeyboardState::default(),
                    rng: Rng::new(session_seed),
                    hinst: hinst.into(),
                    desk_hwnd,
                    roam_hwnd,
                    desk_x,
                    desk_y,
                    last_tick: Instant::now(),
                    timer_ms: 33,
                    roam_visible: false,
                    rgb_phase: 0.0,
                    hidden_by_fullscreen: false,
                    battery_saver: initial_battery_saver,
                    last_fs_check: Instant::now(),
                    last_power_check: Instant::now(),
                    last_perch_scan: Instant::now(),
                    last_local_time_sync: Instant::now(),
                    audio_monitor,
                    pomodoro,
                    custom_skins,
                    frame_packs,
                    active_frame_pack,
                    desk_hidden_for_roam_pack: false,
                    dragging_desk: false,
                    desk_drag_moved: false,
                    desk_drag_start_cursor: (0, 0),
                    drag_offset: (0, 0),
                    dragging_roam: false,
                    roam_drag_moved: false,
                    roam_drag_start_cursor: (0, 0),
                    config_saved_on_exit: false,
                });
            });

            tick_and_render_with_force(true);
            let _ = ShowWindow(desk_hwnd, SW_SHOWNOACTIVATE);
            SetTimer(desk_hwnd, TIMER_ID, 33, None);
            if show_first_run {
                let first_run_info = try_with_app(|app| {
                    app.cfg.first_run_seen = true;
                    save_config(&app.cfg);
                    app.cfg.lang
                });
                if let Some(lang) = first_run_info {
                    show_tray_balloon(
                        desk_hwnd,
                        t(lang, Key::FirstRunTitle),
                        t(lang, Key::FirstRunBody),
                    );
                }
            } else if recovered_from_backup {
                if let Some(lang) = try_with_app(|app| app.cfg.lang) {
                    show_tray_balloon(
                        desk_hwnd,
                        t(lang, Key::ConfigRecoveredTitle),
                        t(lang, Key::ConfigRecoveredBody),
                    );
                }
            } else if had_hk_startup_conflict {
                if let Some(lang) = try_with_app(|app| app.cfg.lang) {
                    show_tray_balloon(
                        desk_hwnd,
                        t(lang, Key::HotkeyStartupConflictTitle),
                        t(lang, Key::HotkeyStartupConflictBody),
                    );
                }
            }
            if let Some(lang) = auto_check_lang {
                updater::spawn_update_check(desk_hwnd.0 as isize, lang, false);
            }

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                if settings_ui::try_handle_hotkey_recording_msg(&msg) {
                    continue;
                }
                if let Some(shwnd) = settings_ui::active_hwnd() {
                    if (msg.hwnd == shwnd || IsChild(shwnd, msg.hwnd).as_bool())
                        && IsDialogMessageW(shwnd, &msg).as_bool()
                    {
                        continue;
                    }
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            release_render_context();
        }
    }
}

pub(crate) fn make_session_seed(time_nanos: u128, pid: u32) -> u64 {
    let lo = time_nanos as u64;
    let hi = ((time_nanos >> 64) as u64).rotate_left(17);
    let pid_mix = (pid as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let seed = lo ^ hi ^ pid_mix;
    if seed == 0 {
        0x5EED_CAFE_BABE_1234
    } else {
        seed
    }
}

pub(crate) fn should_sync_settings_on_pomo_event(ev: meomeo_core::PomodoroEvent) -> bool {
    matches!(
        ev,
        meomeo_core::PomodoroEvent::FocusComplete { .. }
            | meomeo_core::PomodoroEvent::BreakComplete { .. }
    )
}

/// One crash.log line. The panic message is redacted on purpose: payloads can
/// embed user input, so only timestamp, version and location are kept.
pub(crate) fn format_crash_log_line(ts: u64, version: &str, loc: &str) -> String {
    format!("[unix={ts}] [v{version}] panic at {loc}: <redacted>")
}

pub(crate) fn compute_desired_timer_ms(
    high_activity: bool,
    has_popups: bool,
    is_static: bool,
    battery_saver: bool,
) -> u32 {
    if battery_saver {
        if high_activity || has_popups {
            33
        } else if is_static {
            200
        } else {
            66
        }
    } else if high_activity || has_popups {
        16
    } else if is_static {
        100
    } else {
        33
    }
}

fn main() {
    #[cfg(target_os = "windows")]
    win_app::run();
}

#[cfg(all(test, target_os = "windows"))]
pub(crate) use win_app::wnd_procs;

#[cfg(all(test, target_os = "windows"))]
#[path = "../tests/unit/main.rs"]
mod tests;
