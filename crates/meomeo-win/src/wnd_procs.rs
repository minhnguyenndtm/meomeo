// Window procedures and roam environment builder.
// Moved verbatim from main.rs (M4.2d); desk_wnd_proc/roam_wnd_proc visibility widened to pub(super).

use super::*;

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

pub(super) unsafe extern "system" fn desk_wnd_proc(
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

/// Screen-space offset from the cursor to the scruff point of the roaming cat.
///
/// The 84x96 roam cell is drawn at `ROAM_ZOOM` 2.0 with its origin at
/// `(16.0, 4.0)` on the 200x200 roam canvas, so the scruff `(42, 20)` inside the
/// cell sits at `(100.0, 44.0)` in logical canvas coordinates. `WM_MOUSEMOVE`
/// subtracts this offset from the cursor, therefore the offset itself is the
/// scruff position (not `cursor - scruff`), which keeps the cat under the cursor
/// instead of teleporting it to `(42, 20)`.
pub(crate) fn roam_scruff_drag_offset(pscale: f32) -> (i32, i32) {
    let scale = if pscale.is_finite() && pscale > 0.0 {
        pscale
    } else {
        1.0
    };
    (
        (100.0 * scale).round() as i32,
        (44.0 * scale).round() as i32,
    )
}

pub(super) unsafe extern "system" fn roam_wnd_proc(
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
                let pscale = desk_pixel_scale(app.desk_hwnd, &app.cfg);
                app.drag_offset = roam_scruff_drag_offset(pscale);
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
