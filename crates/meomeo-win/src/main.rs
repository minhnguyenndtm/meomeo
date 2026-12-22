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

    unsafe fn is_cursor_on_roam_or_settings(roam_hwnd: HWND, dragging_roam: bool) -> bool {
        if dragging_roam {
            return true;
        }
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_err() {
            return false;
        }
        let under = WindowFromPoint(pt);
        if under.0.is_null() {
            return false;
        }
        if !roam_hwnd.0.is_null() && under == roam_hwnd {
            return true;
        }
        if let Some(sh) = settings_ui::active_hwnd() {
            if under == sh || IsChild(sh, under).as_bool() {
                return true;
            }
        }
        false
    }

    unsafe extern "system" fn desk_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let wake_msg = WAKE_MSG.load(Ordering::Relaxed);
        if wake_msg != 0 && msg == wake_msg {
            let menu_info = try_with_app(|app| {
                app.cfg.full_click_through = false;
                app.custom_skins = load_custom_skins();
                let pomo = build_pomo_menu_state(app);
                save_config(&app.cfg);
                (
                    app.desk_hwnd,
                    app.roam_hwnd,
                    app.cfg.clone(),
                    app.brain.is_roaming_or_transitioning(),
                    app.brain.is_listening_music(),
                    app.brain.is_laser_active(),
                    pomo,
                    app.custom_skins.clone(),
                    app.frame_packs.clone(),
                    build_settings_snapshot(app),
                )
            });
            if let Some((
                desk_hwnd,
                roam_hwnd,
                cfg,
                roaming,
                music,
                laser_active,
                pomo,
                cskins,
                packs,
                snap,
            )) = menu_info
            {
                set_click_through(desk_hwnd, false);
                set_click_through(roam_hwnd, false);
                if settings_ui::active_hwnd().is_some() {
                    settings_ui::sync_from_snapshot(&snap);
                }
                open_context_menu(
                    hwnd,
                    &cfg,
                    roaming,
                    music,
                    laser_active,
                    &pomo,
                    &cskins,
                    &packs,
                );
            }
            return LRESULT(0);
        }

        let taskbar_msg = TASKBAR_CREATED_MSG.load(Ordering::Relaxed);
        if taskbar_msg != 0 && msg == taskbar_msg {
            let icon_info = try_with_app(|app| (app.hinst, t(app.cfg.lang, Key::AppTitle)));
            if let Some((hinst, tip)) = icon_info {
                add_tray_icon(hwnd, hinst, tip);
            }
            return LRESULT(0);
        }

        match msg {
            WM_INPUT => {
                let wake_timer = try_with_app(|app| {
                    let had_wake = app.kb.wake_action;
                    let mouse_wake = handle_raw_input(lparam, &mut app.kb);
                    if mouse_wake
                        && !had_wake
                        && app.brain.is_roaming_or_transitioning()
                        && is_cursor_on_roam_or_settings(app.roam_hwnd, app.dragging_roam)
                    {
                        app.kb.wake_action = false;
                    }
                    let wake_ms = if app.battery_saver { 33u32 } else { 16u32 };
                    if !app.hidden_by_fullscreen && app.timer_ms > wake_ms && app.kb.any_activity {
                        app.timer_ms = wake_ms;
                        Some((app.desk_hwnd, wake_ms))
                    } else {
                        None
                    }
                })
                .flatten();
                if let Some((desk_hwnd, ms)) = wake_timer {
                    if !desk_hwnd.0.is_null() && IsWindow(desk_hwnd).as_bool() {
                        SetTimer(desk_hwnd, TIMER_ID, ms, None);
                    }
                }
                LRESULT(0)
            }
            WM_TIMER => {
                tick_and_render();
                LRESULT(0)
            }
            updater::WM_APP_UPDATE_STATE_CHANGED => {
                if settings_ui::active_hwnd().is_some() {
                    if let Some(snap) = try_with_app(|app| build_settings_snapshot(app)) {
                        settings_ui::sync_from_snapshot(&snap);
                    }
                }
                LRESULT(0)
            }
            WM_HOTKEY => {
                match hotkeys::action_for_hotkey_id(wparam.0 as i32) {
                    Some(HotkeyAction::ToggleClickThrough) => {
                        let menu_info = try_with_app(|app| {
                            app.cfg.full_click_through = !app.cfg.full_click_through;
                            app.custom_skins = load_custom_skins();
                            let pomo = build_pomo_menu_state(app);
                            save_config(&app.cfg);
                            (
                                app.desk_hwnd,
                                app.roam_hwnd,
                                app.cfg.full_click_through,
                                app.cfg.clone(),
                                app.brain.is_roaming_or_transitioning(),
                                app.brain.is_listening_music(),
                                app.brain.is_laser_active(),
                                pomo,
                                app.custom_skins.clone(),
                                app.frame_packs.clone(),
                                build_settings_snapshot(app),
                            )
                        });
                        if let Some((
                            desk_hwnd,
                            roam_hwnd,
                            ct,
                            cfg,
                            roaming,
                            music,
                            laser_active,
                            pomo,
                            cskins,
                            packs,
                            snap,
                        )) = menu_info
                        {
                            set_click_through(desk_hwnd, ct);
                            set_click_through(roam_hwnd, ct);
                            if settings_ui::active_hwnd().is_some() {
                                settings_ui::sync_from_snapshot(&snap);
                            }
                            if !ct {
                                open_context_menu(
                                    hwnd,
                                    &cfg,
                                    roaming,
                                    music,
                                    laser_active,
                                    &pomo,
                                    &cskins,
                                    &packs,
                                );
                            }
                        }
                    }
                    Some(HotkeyAction::PomodoroStartPause) => {
                        dispatch_command(AppCommand::PomodoroStartOrTogglePause);
                    }
                    Some(HotkeyAction::ToggleDeskRoam) => {
                        dispatch_command(AppCommand::ToggleRoam);
                    }
                    Some(HotkeyAction::ToggleLaserPointer) => {
                        dispatch_command(AppCommand::ToggleLaserPointer);
                    }
                    None => {}
                }
                LRESULT(0)
            }
            WM_TRAYICON => {
                let mouse_msg = (lparam.0 & 0xFFFF) as u32;
                if mouse_msg == WM_RBUTTONUP || mouse_msg == WM_LBUTTONUP {
                    let menu_info = try_with_app(|app| {
                        app.custom_skins = load_custom_skins();
                        app.frame_packs = list_frame_packs(data_paths());
                        let pomo = build_pomo_menu_state(app);
                        (
                            app.cfg.clone(),
                            app.brain.is_roaming_or_transitioning(),
                            app.brain.is_listening_music(),
                            app.brain.is_laser_active(),
                            pomo,
                            app.custom_skins.clone(),
                            app.frame_packs.clone(),
                        )
                    });
                    if let Some((cfg, roaming, music, laser_active, pomo, cskins, packs)) =
                        menu_info
                    {
                        open_context_menu(
                            hwnd,
                            &cfg,
                            roaming,
                            music,
                            laser_active,
                            &pomo,
                            &cskins,
                            &packs,
                        );
                    }
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                try_with_app(|app| {
                    app.dragging_desk = true;
                    app.desk_drag_moved = false;
                    app.desk_drag_start_cursor = (pt.x, pt.y);
                    app.drag_offset = (pt.x - app.desk_x, pt.y - app.desk_y);
                });
                SetCapture(hwnd);
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                let need_render = try_with_app(|app| {
                    if app.dragging_desk {
                        let dist = (pt.x - app.desk_drag_start_cursor.0).abs()
                            + (pt.y - app.desk_drag_start_cursor.1).abs();
                        if dist > 4 {
                            app.desk_drag_moved = true;
                            app.desk_x = pt.x - app.drag_offset.0;
                            app.desk_y = pt.y - app.drag_offset.1;
                            return true;
                        }
                    }
                    false
                })
                .unwrap_or(false);
                if need_render {
                    tick_and_render();
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let topo_hash = compute_display_topology_hash();
                let (was_dragging, should_render) = try_with_app(|app| {
                    let d = app.dragging_desk;
                    let mut should_render = false;
                    if d {
                        app.dragging_desk = false;
                        if app.desk_drag_moved {
                            should_render = clamp_desk_pos_in_app(app);
                            let pos = ScreenPos {
                                x: app.desk_x,
                                y: app.desk_y,
                            };
                            app.cfg.desk_pos = Some(pos);
                            app.cfg.desk_pos_by_display.insert(topo_hash, pos);
                            app.cfg.sanitize();
                            save_config(&app.cfg);
                        } else if app.cfg.petting_enabled {
                            app.brain.on_desk_petted();
                            should_render = true;
                        }
                    }
                    (d, should_render)
                })
                .unwrap_or((false, false));
                if was_dragging {
                    let _ = ReleaseCapture();
                    if should_render {
                        tick_and_render();
                    }
                }
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                try_with_app(|app| {
                    app.dragging_desk = false;
                    app.desk_drag_moved = false;
                });
                LRESULT(0)
            }
            WM_DISPLAYCHANGE => {
                let topo_hash = compute_display_topology_hash();
                let moved = try_with_app(|app| {
                    let target = app
                        .cfg
                        .desk_pos_by_display
                        .get(&topo_hash)
                        .copied()
                        .or(app.cfg.desk_pos);
                    let mut changed = false;
                    if let Some(pos) = target {
                        if pos.x != app.desk_x || pos.y != app.desk_y {
                            app.desk_x = pos.x;
                            app.desk_y = pos.y;
                            changed = true;
                        }
                    }
                    if clamp_desk_pos_in_app(app) {
                        changed = true;
                    }
                    if changed && app.cfg.desk_pos.is_some() {
                        app.cfg.desk_pos = Some(ScreenPos {
                            x: app.desk_x,
                            y: app.desk_y,
                        });
                        save_config(&app.cfg);
                    }
                    if changed {
                        Some((app.desk_hwnd, app.desk_x, app.desk_y))
                    } else {
                        None
                    }
                })
                .flatten();
                if let Some((desk_hwnd, dx, dy)) = moved {
                    let _ = SetWindowPos(
                        desk_hwnd,
                        HWND_TOPMOST,
                        dx,
                        dy,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                    tick_and_render_with_force(true);
                }
                LRESULT(0)
            }
            WM_DPICHANGED => {
                let suggested_pos = if lparam.0 != 0 {
                    let r = &*(lparam.0 as *const RECT);
                    Some((r.left, r.top))
                } else {
                    None
                };
                let moved = try_with_app(|app| {
                    if app.dragging_desk {
                        return None;
                    }
                    if let Some((sx, sy)) = suggested_pos {
                        app.desk_x = sx;
                        app.desk_y = sy;
                    }
                    let _ = clamp_desk_pos_in_app(app);
                    if app.cfg.desk_pos.is_some() {
                        app.cfg.desk_pos = Some(ScreenPos {
                            x: app.desk_x,
                            y: app.desk_y,
                        });
                        save_config(&app.cfg);
                    }
                    Some((app.desk_hwnd, app.desk_x, app.desk_y))
                })
                .flatten();
                if let Some((desk_hwnd, dx, dy)) = moved {
                    let _ = SetWindowPos(
                        desk_hwnd,
                        HWND_TOPMOST,
                        dx,
                        dy,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
                tick_and_render_with_force(true);
                LRESULT(0)
            }
            WM_RBUTTONDOWN => {
                try_with_app(|app| {
                    app.kb.wake_action = false;
                    app.brain.suppress_roam_wake(0.25);
                });
                LRESULT(0)
            }
            WM_RBUTTONUP => {
                let menu_info = try_with_app(|app| {
                    app.custom_skins = load_custom_skins();
                    app.frame_packs = list_frame_packs(data_paths());
                    let pomo = build_pomo_menu_state(app);
                    (
                        app.cfg.clone(),
                        app.brain.is_roaming_or_transitioning(),
                        app.brain.is_listening_music(),
                        app.brain.is_laser_active(),
                        pomo,
                        app.custom_skins.clone(),
                        app.frame_packs.clone(),
                    )
                });
                if let Some((cfg, roaming, music, laser_active, pomo, cskins, packs)) = menu_info {
                    open_context_menu(
                        hwnd,
                        &cfg,
                        roaming,
                        music,
                        laser_active,
                        &pomo,
                        &cskins,
                        &packs,
                    );
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                let id = (wparam.0 & 0xFFFF) as u16;
                if let Some(cmd) = AppCommand::from_menu_id(id) {
                    dispatch_command(cmd);
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                try_with_app(|app| {
                    if !app.config_saved_on_exit {
                        app.config_saved_on_exit = true;
                        save_config(&app.cfg);
                    }
                });
                laser::hide();
                settings_ui::close_if_open();
                let _ = KillTimer(hwnd, TIMER_ID);
                hotkeys::unregister_all(hwnd);
                remove_tray_icon(hwnd);
                release_render_context();
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    unsafe fn build_roam_env<'a>(
        desk_hwnd: HWND,
        desk_x: i32,
        desk_y: i32,
        cfg: &Config,
        pomodoro: &PomodoroTimer,
        rng: &'a mut Rng,
        pt: POINT,
    ) -> Env<'a> {
        let pscale = desk_pixel_scale(desk_hwnd, cfg);
        let desk_w = DESK_CANVAS_W * pscale;
        let desk_h = DESK_CANVAS_H * pscale;
        let wa = work_area_at_point(pt.x, pt.y);
        let cursor_rel = (
            pt.x as f32 - (desk_x as f32 + desk_w * 0.5),
            pt.y as f32 - (desk_y as f32 + desk_h * 0.5),
        );
        Env {
            desk_rect: Rect {
                x: desk_x as f32,
                y: desk_y as f32,
                w: desk_w,
                h: desk_h,
            },
            work_area: wa,
            cursor_pos: (pt.x as f32, pt.y as f32),
            cursor_rel,
            idle_minutes: cfg.idle_minutes,
            desk_idle_mode: cfg.desk_idle_mode,
            roam_zone: cfg.roam_zone,
            roam_window_perching: cfg.roam_window_perching,
            petting_enabled: cfg.petting_enabled && !cfg.full_click_through,
            turbo_typing_enabled: cfg.turbo_typing_enabled,
            turbo_typing_kpm_threshold: cfg.turbo_typing_kpm_threshold,
            audio: AudioTelemetry::default(),
            audio_reactive_visuals: cfg.audio_reactive_visuals,
            audio_beat_sensitivity: cfg.audio_beat_sensitivity,
            suppress_auto_roam: pomodoro.is_focusing_active(),
            daily_rhythm_enabled: cfg.daily_rhythm_enabled,
            gentle_nudge_enabled: cfg.gentle_nudge_enabled,
            gentle_nudge_minutes: cfg.gentle_nudge_minutes,
            pomodoro_off: pomodoro.phase == PomodoroPhase::Off,
            scale: pscale,
            rng,
        }
    }

    unsafe extern "system" fn roam_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_LBUTTONDOWN => {
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                try_with_app(|app| {
                    app.dragging_roam = true;
                    app.roam_drag_moved = false;
                    app.roam_drag_start_cursor = (pt.x, pt.y);
                    app.kb.wake_action = false;
                    app.brain.suppress_roam_wake(0.15);
                    app.drag_offset = (pt.x - 42, pt.y - 20);
                });
                SetCapture(hwnd);
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let mut pt = POINT::default();
                let _ = GetCursorPos(&mut pt);
                let need_render = try_with_app(|app| {
                    if app.dragging_roam {
                        let dist = (pt.x - app.roam_drag_start_cursor.0).abs()
                            + (pt.y - app.roam_drag_start_cursor.1).abs();
                        if dist > 4 {
                            if !app.roam_drag_moved {
                                app.roam_drag_moved = true;
                                app.brain.start_drag_roam();
                            }
                            let env = build_roam_env(
                                app.desk_hwnd,
                                app.desk_x,
                                app.desk_y,
                                &app.cfg,
                                &app.pomodoro,
                                &mut app.rng,
                                pt,
                            );
                            app.brain.move_drag_roam(
                                (pt.x - app.drag_offset.0) as f32,
                                (pt.y - app.drag_offset.1) as f32,
                                &env,
                            );
                            return true;
                        }
                    }
                    false
                })
                .unwrap_or(false);
                if need_render {
                    tick_and_render();
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let was_dragging = try_with_app(|app| {
                    let d = app.dragging_roam;
                    if d {
                        app.dragging_roam = false;
                        app.kb.wake_action = false;
                        app.brain.suppress_roam_wake(0.15);
                        if app.roam_drag_moved {
                            app.roam_drag_moved = false;
                            let mut pt = POINT::default();
                            let _ = GetCursorPos(&mut pt);
                            let mut env = build_roam_env(
                                app.desk_hwnd,
                                app.desk_x,
                                app.desk_y,
                                &app.cfg,
                                &app.pomodoro,
                                &mut app.rng,
                                pt,
                            );
                            app.brain.end_drag_roam(&mut env);
                        } else {
                            app.brain.on_roam_clicked();
                        }
                    }
                    d
                })
                .unwrap_or(false);
                if was_dragging {
                    let _ = ReleaseCapture();
                    tick_and_render();
                }
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                let need_render = try_with_app(|app| {
                    if !app.dragging_roam {
                        return false;
                    }
                    app.dragging_roam = false;
                    let moved = std::mem::take(&mut app.roam_drag_moved);
                    if moved {
                        let mut pt = POINT::default();
                        let _ = GetCursorPos(&mut pt);
                        let mut env = build_roam_env(
                            app.desk_hwnd,
                            app.desk_x,
                            app.desk_y,
                            &app.cfg,
                            &app.pomodoro,
                            &mut app.rng,
                            pt,
                        );
                        app.brain.end_drag_roam(&mut env);
                        true
                    } else {
                        false
                    }
                })
                .unwrap_or(false);
                if need_render {
                    tick_and_render();
                }
                LRESULT(0)
            }
            WM_RBUTTONDOWN => {
                try_with_app(|app| {
                    app.kb.wake_action = false;
                    app.brain.suppress_roam_wake(0.25);
                });
                LRESULT(0)
            }
            WM_RBUTTONUP => {
                let menu_info = try_with_app(|app| {
                    app.custom_skins = load_custom_skins();
                    app.frame_packs = list_frame_packs(data_paths());
                    let pomo = build_pomo_menu_state(app);
                    (
                        app.desk_hwnd,
                        app.cfg.clone(),
                        app.brain.is_roaming_or_transitioning(),
                        app.brain.is_listening_music(),
                        app.brain.is_laser_active(),
                        pomo,
                        app.custom_skins.clone(),
                        app.frame_packs.clone(),
                    )
                });
                if let Some((desk_hwnd, cfg, roaming, music, laser_active, pomo, cskins, packs)) =
                    menu_info
                {
                    open_context_menu(
                        desk_hwnd,
                        &cfg,
                        roaming,
                        music,
                        laser_active,
                        &pomo,
                        &cskins,
                        &packs,
                    );
                }
                LRESULT(0)
            }
            WM_DPICHANGED => {
                tick_and_render_with_force(true);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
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
#[path = "../tests/unit/main.rs"]
mod tests;
