#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "windows")]
mod audio_sync;
#[cfg(target_os = "windows")]
mod config_io;
#[cfg(target_os = "windows")]
mod layered;
#[cfg(target_os = "windows")]
mod raw_input;
#[cfg(target_os = "windows")]
mod tray;
#[cfg(target_os = "windows")]
mod updater;

#[cfg(target_os = "windows")]
mod win_app {
    use std::cell::RefCell;
    use std::fs::{create_dir_all, OpenOptions};
    use std::io::Write;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::Arc;
    use std::time::{Instant, SystemTime, UNIX_EPOCH};

    use meomeo_core::brain::{DESK_CANVAS_H, DESK_CANVAS_W, ROAM_CANVAS_H, ROAM_CANVAS_W};
    use meomeo_core::{
        t, ActiveWindow, CatBrain, Config, CustomPalette, DeskIdleMode, DeskProp, DeskSubPose, Env,
        HeadAccessory, Key, KeyboardState, Lang, PomodoroEvent, PomodoroTimer, Rect, Rng, RoamZone,
        ScreenPos, SkinId,
    };
    use meomeo_render::{render_desk, render_roam, DeskRenderOpts};
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{
        CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, WPARAM,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::HiDpi::{
        SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, ReleaseCapture, SetCapture, UnregisterHotKey, MOD_ALT, MOD_CONTROL,
        MOD_NOREPEAT, MOD_SHIFT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, FindWindowW, GetCursorPos, GetMessageW,
        IsWindow, KillTimer, PostMessageW, PostQuitMessage, RegisterClassExW,
        RegisterWindowMessageW, SetTimer, ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW,
        MSG, SW_HIDE, SW_SHOWNOACTIVATE, WM_COMMAND, WM_DESTROY, WM_DISPLAYCHANGE, WM_HOTKEY,
        WM_INPUT, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_RBUTTONUP, WM_TIMER, WNDCLASSEXW,
        WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };

    use crate::audio_sync::spawn_audio_monitor;
    use crate::config_io::{
        cleanup_old_exe, crash_log_path, load_config, load_custom_skins, save_config,
        set_launch_at_login,
    };
    use crate::layered::{
        clamp_pos_to_nearest_monitor, default_desk_pos, is_fullscreen_app_active,
        set_click_through, update_layered_pixmap, window_dpi_scale, work_area_at_point,
    };
    use crate::raw_input::{handle_raw_input, register_raw_input, sync_win32_modifiers};
    use crate::tray::{
        add_tray_icon, remove_tray_icon, show_context_menu, show_tray_balloon, update_tray_tip,
        CMD_ACC_BEANIE, CMD_ACC_BOW, CMD_ACC_GLASSES, CMD_ACC_NONE, CMD_AUTO_HIDE_FULLSCREEN,
        CMD_CHECK_UPDATES, CMD_CUSTOM_SKIN_BASE, CMD_CUSTOM_SKIN_NONE, CMD_FULL_CLICK_THROUGH,
        CMD_IDLE_1, CMD_IDLE_10, CMD_IDLE_3, CMD_IDLE_5, CMD_IDLE_MODE_DOZE_ONLY,
        CMD_IDLE_MODE_MUSIC_DOZE, CMD_IDLE_MODE_MUSIC_ONLY, CMD_IDLE_NEVER, CMD_LANG_EN,
        CMD_LANG_VI, CMD_LAUNCH_AT_LOGIN, CMD_OPACITY_100, CMD_OPACITY_50, CMD_OPACITY_70,
        CMD_OPACITY_85, CMD_PROP_COFFEE, CMD_PROP_NONE, CMD_PROP_PLANT, CMD_QUIT,
        CMD_RESET_POSITION, CMD_RGB_PULSE, CMD_ROAM_ZONE_FULL, CMD_ROAM_ZONE_TASKBAR,
        CMD_SHOW_KEY_POPUPS, CMD_SHOW_KPM_BADGE, CMD_SIZE_100, CMD_SIZE_125, CMD_SIZE_150,
        CMD_SIZE_60, CMD_SIZE_80, CMD_SKIN_BLACK, CMD_SKIN_CALICO, CMD_SKIN_GREY, CMD_SKIN_ORANGE,
        CMD_SKIN_SIAMESE, CMD_SKIN_TUXEDO, CMD_SKIN_WHITE, CMD_SYNC_SYSTEM_AUDIO, CMD_TOGGLE_MUSIC,
        CMD_TOGGLE_POMODORO, CMD_TOGGLE_ROAM, WM_TRAYICON,
    };
    use crate::updater;

    const DESK_CLASS: PCWSTR = w!("MeoMeoDeskWindow");
    const ROAM_CLASS: PCWSTR = w!("MeoMeoRoamWindow");
    const HOTKEY_ID: i32 = 1;
    const TIMER_ID: usize = 1;

    static WAKE_MSG: AtomicU32 = AtomicU32::new(0);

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
            let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
                *s
            } else if let Some(s) = info.payload().downcast_ref::<String>() {
                s.as_str()
            } else {
                "<non-string panic>"
            };
            let path = crash_log_path();
            if let Some(parent) = path.parent() {
                let _ = create_dir_all(parent);
            }
            if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
                let _ = writeln!(
                    file,
                    "[unix={ts}] [v{}] panic at {loc}: {msg}",
                    env!("CARGO_PKG_VERSION")
                );
            }
        }));
    }

    struct AppState {
        cfg: Config,
        brain: CatBrain,
        kb: KeyboardState,
        rng: Rng,
        desk_hwnd: HWND,
        roam_hwnd: HWND,
        desk_x: i32,
        desk_y: i32,
        last_tick: Instant,
        timer_ms: u32,
        roam_visible: bool,
        rgb_phase: f32,
        hidden_by_fullscreen: bool,
        last_fs_check: Instant,
        audio_sync_enabled: Arc<AtomicBool>,
        audio_active: Arc<AtomicBool>,
        pomodoro: PomodoroTimer,
        custom_skins: Vec<(String, CustomPalette)>,

        // Drag tracking
        dragging_desk: bool,
        desk_drag_moved: bool,
        desk_drag_start_cursor: (i32, i32),
        drag_offset: (i32, i32),
        dragging_roam: bool,
        roam_drag_moved: bool,
        roam_drag_start_cursor: (i32, i32),
    }

    struct RenderBatch {
        desk_hwnd: HWND,
        desk_pos: (i32, i32),
        desk_pm: Option<tiny_skia::Pixmap>,
        desk_show: Option<bool>,
        roam_hwnd: HWND,
        roam_pm: Option<(tiny_skia::Pixmap, i32, i32)>,
        roam_show: Option<bool>,
        alpha: u8,
        new_timer_ms: Option<u32>,
        balloon: Option<(&'static str, &'static str)>,
    }

    struct CommandEffects {
        click_through: Option<(HWND, HWND, bool)>,
        tray_tip: Option<(HWND, &'static str)>,
        spawn_update: Option<(isize, Lang)>,
        quit: bool,
        need_render: bool,
    }

    thread_local! {
        static APP: RefCell<Option<AppState>> = const { RefCell::new(None) };
    }

    fn try_with_app<R>(f: impl FnOnce(&mut AppState) -> R) -> Option<R> {
        APP.with(|cell| {
            let mut guard = cell.try_borrow_mut().ok()?;
            guard.as_mut().map(f)
        })
    }

    unsafe fn desk_pixel_scale(hwnd: HWND, cfg: &Config) -> f32 {
        cfg.scale * window_dpi_scale(hwnd)
    }

    unsafe fn clamp_desk_pos_in_app(app: &mut AppState) -> bool {
        let pscale = desk_pixel_scale(app.desk_hwnd, &app.cfg);
        let desk_w = (DESK_CANVAS_W * pscale).round().max(1.0) as i32;
        let desk_h = (DESK_CANVAS_H * pscale).round().max(1.0) as i32;
        let (cx, cy) = clamp_pos_to_nearest_monitor(app.desk_x, app.desk_y, desk_w, desk_h);
        if cx != app.desk_x || cy != app.desk_y {
            app.desk_x = cx;
            app.desk_y = cy;
            true
        } else {
            false
        }
    }

    fn active_custom_palette(app: &AppState) -> Option<CustomPalette> {
        let name = app.cfg.custom_skin.as_deref()?;
        app.custom_skins
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, pal)| *pal)
    }

    unsafe fn build_render_batch(app: &mut AppState) -> RenderBatch {
        let now = Instant::now();
        let dt = (now - app.last_tick).as_secs_f32().clamp(0.005, 0.1);
        app.last_tick = now;

        let mut desk_show = None;
        if app.cfg.auto_hide_fullscreen {
            if now.duration_since(app.last_fs_check).as_millis() >= 500 {
                app.last_fs_check = now;
                let fs = is_fullscreen_app_active(app.desk_hwnd, app.roam_hwnd);
                if fs != app.hidden_by_fullscreen {
                    app.hidden_by_fullscreen = fs;
                    desk_show = Some(!fs);
                }
            }
        } else if app.hidden_by_fullscreen {
            app.hidden_by_fullscreen = false;
            desk_show = Some(true);
        }

        if app.hidden_by_fullscreen {
            let roam_show = if app.roam_visible {
                app.roam_visible = false;
                Some(false)
            } else {
                None
            };
            let new_timer_ms = if app.timer_ms != 500 {
                app.timer_ms = 500;
                Some(500)
            } else {
                None
            };
            return RenderBatch {
                desk_hwnd: app.desk_hwnd,
                desk_pos: (app.desk_x, app.desk_y),
                desk_pm: None,
                desk_show,
                roam_hwnd: app.roam_hwnd,
                roam_pm: None,
                roam_show,
                alpha: 255,
                new_timer_ms,
                balloon: None,
            };
        }

        sync_win32_modifiers(&mut app.kb);
        app.kb.advance_popups(dt);
        let snap = app.kb.take_snapshot();

        let pomo_ev = app.pomodoro.tick(dt);
        let system_audio_active =
            app.cfg.sync_system_audio && app.audio_active.load(Ordering::Relaxed);

        let pscale = desk_pixel_scale(app.desk_hwnd, &app.cfg);
        let desk_w = DESK_CANVAS_W * pscale;
        let desk_h = DESK_CANVAS_H * pscale;

        let mut cursor = POINT::default();
        let _ = GetCursorPos(&mut cursor);

        let wa = work_area_at_point(
            app.desk_x + (desk_w * 0.5) as i32,
            app.desk_y + (desk_h * 0.5) as i32,
        );

        let cursor_rel = (
            cursor.x as f32 - (app.desk_x as f32 + desk_w * 0.5),
            cursor.y as f32 - (app.desk_y as f32 + desk_h * 0.5),
        );
        let mut env = Env {
            desk_rect: Rect {
                x: app.desk_x as f32,
                y: app.desk_y as f32,
                w: desk_w,
                h: desk_h,
            },
            work_area: wa,
            cursor_pos: (cursor.x as f32, cursor.y as f32),
            cursor_rel,
            idle_minutes: app.cfg.idle_minutes,
            desk_idle_mode: app.cfg.desk_idle_mode,
            roam_zone: app.cfg.roam_zone,
            system_audio_active,
            suppress_auto_roam: app.pomodoro.is_focusing(),
            scale: pscale,
            rng: &mut app.rng,
        };

        let mut balloon = None;
        match pomo_ev {
            PomodoroEvent::FocusComplete => {
                app.brain.send_roaming(&mut env);
                balloon = Some((
                    t(app.cfg.lang, Key::PomodoroFocusDoneTitle),
                    t(app.cfg.lang, Key::PomodoroFocusDoneBody),
                ));
            }
            PomodoroEvent::BreakComplete => {
                app.brain.call_back();
                balloon = Some((
                    t(app.cfg.lang, Key::PomodoroBreakDoneTitle),
                    t(app.cfg.lang, Key::PomodoroBreakDoneBody),
                ));
            }
            PomodoroEvent::None => {}
        }

        let frame = app.brain.tick(dt, &snap, &mut env);
        let custom_palette = active_custom_palette(app);

        if app.cfg.rgb_keyboard_pulse {
            let rgb_speed = if snap.pressed_count > 0
                || matches!(frame.pose.desk_sub, DeskSubPose::ListeningMusic { .. })
            {
                3.8
            } else {
                0.9
            };
            app.rgb_phase = (app.rgb_phase + dt * rgb_speed).rem_euclid(4.0);
        }
        let desk_opts = DeskRenderOpts {
            show_key_popups: app.cfg.show_key_popups,
            show_kpm_badge: app.cfg.show_kpm_badge,
            kpm: app.kb.kpm.current_kpm(),
            rgb_phase: app.rgb_phase,
            rgb_pulse: app.cfg.rgb_keyboard_pulse,
            head_accessory: app.cfg.head_accessory,
            desk_prop: app.cfg.desk_prop,
            custom_palette,
            pomodoro_bar: app.pomodoro.status_bar(),
        };
        let alpha = (app.cfg.opacity * 255.0).round().clamp(102.0, 255.0) as u8;

        let draw_cat_on_desk = frame.active_window == ActiveWindow::Desk;
        let desk_pm = render_desk(
            &frame.pose,
            &app.kb,
            app.cfg.skin,
            draw_cat_on_desk,
            frame.bubble,
            frame.bubble_phase,
            pscale,
            &desk_opts,
        );

        let mut roam_pm = None;
        let mut roam_show = None;
        if frame.active_window == ActiveWindow::Roam {
            let rx = frame.roam_pos.0.round() as i32;
            let ry = frame.roam_pos.1.round() as i32;
            if let Some(rpm) = render_roam(
                &frame.pose,
                app.cfg.skin,
                custom_palette.as_ref(),
                frame.bubble,
                frame.bubble_phase,
                pscale,
            ) {
                roam_pm = Some((rpm, rx, ry));
            }
            if !app.roam_visible {
                app.roam_visible = true;
                roam_show = Some(true);
            }
        } else if app.roam_visible {
            app.roam_visible = false;
            roam_show = Some(false);
        }

        // Adaptive timer throttling: 16ms active, 33ms calm/music, 100ms dozing/sleeping
        let desired_ms = if frame.high_activity {
            16
        } else if frame.pose.eye_open < 0.25
            && !matches!(frame.pose.desk_sub, DeskSubPose::ListeningMusic { .. })
        {
            100
        } else {
            33
        };
        let new_timer_ms = if desired_ms != app.timer_ms {
            app.timer_ms = desired_ms;
            Some(desired_ms)
        } else {
            None
        };

        RenderBatch {
            desk_hwnd: app.desk_hwnd,
            desk_pos: (app.desk_x, app.desk_y),
            desk_pm,
            desk_show,
            roam_hwnd: app.roam_hwnd,
            roam_pm,
            roam_show,
            alpha,
            new_timer_ms,
            balloon,
        }
    }

    unsafe fn apply_render_batch(batch: RenderBatch) {
        if let Some(pm) = batch.desk_pm {
            update_layered_pixmap(batch.desk_hwnd, &pm, Some(batch.desk_pos), batch.alpha);
        }
        if let Some(show) = batch.desk_show {
            if !batch.desk_hwnd.0.is_null() && IsWindow(batch.desk_hwnd).as_bool() {
                let cmd = if show { SW_SHOWNOACTIVATE } else { SW_HIDE };
                let _ = ShowWindow(batch.desk_hwnd, cmd);
            }
        }
        if let Some((rpm, rx, ry)) = batch.roam_pm {
            update_layered_pixmap(batch.roam_hwnd, &rpm, Some((rx, ry)), batch.alpha);
        }
        if let Some(show) = batch.roam_show {
            if !batch.roam_hwnd.0.is_null() && IsWindow(batch.roam_hwnd).as_bool() {
                let cmd = if show { SW_SHOWNOACTIVATE } else { SW_HIDE };
                let _ = ShowWindow(batch.roam_hwnd, cmd);
            }
        }
        if let Some(ms) = batch.new_timer_ms {
            if !batch.desk_hwnd.0.is_null() && IsWindow(batch.desk_hwnd).as_bool() {
                SetTimer(batch.desk_hwnd, TIMER_ID, ms, None);
            }
        }
        if let Some((title, body)) = batch.balloon {
            show_tray_balloon(batch.desk_hwnd, title, body);
        }
    }

    unsafe fn tick_and_render() {
        if let Some(batch) = try_with_app(|app| build_render_batch(app)) {
            apply_render_batch(batch);
        }
    }

    unsafe fn handle_command(cmd: u16) {
        let effects = try_with_app(|app| {
            let mut eff = CommandEffects {
                click_through: None,
                tray_tip: None,
                spawn_update: None,
                quit: false,
                need_render: true,
            };
            match cmd {
                CMD_TOGGLE_ROAM => {
                    if app.brain.is_roaming_or_transitioning() {
                        app.brain.call_back();
                    } else {
                        let pscale = desk_pixel_scale(app.desk_hwnd, &app.cfg);
                        let desk_w = DESK_CANVAS_W * pscale;
                        let desk_h = DESK_CANVAS_H * pscale;
                        let wa = work_area_at_point(app.desk_x, app.desk_y);
                        let mut cursor = POINT::default();
                        let _ = GetCursorPos(&mut cursor);
                        let cursor_rel = (
                            cursor.x as f32 - (app.desk_x as f32 + desk_w * 0.5),
                            cursor.y as f32 - (app.desk_y as f32 + desk_h * 0.5),
                        );
                        let mut env = Env {
                            desk_rect: Rect {
                                x: app.desk_x as f32,
                                y: app.desk_y as f32,
                                w: desk_w,
                                h: desk_h,
                            },
                            work_area: wa,
                            cursor_pos: (cursor.x as f32, cursor.y as f32),
                            cursor_rel,
                            idle_minutes: app.cfg.idle_minutes,
                            desk_idle_mode: app.cfg.desk_idle_mode,
                            roam_zone: app.cfg.roam_zone,
                            system_audio_active: false,
                            suppress_auto_roam: app.pomodoro.is_focusing(),
                            scale: pscale,
                            rng: &mut app.rng,
                        };
                        app.brain.send_roaming(&mut env);
                    }
                }
                CMD_TOGGLE_MUSIC => app.brain.toggle_manual_music(),
                CMD_SYNC_SYSTEM_AUDIO => {
                    app.cfg.sync_system_audio = !app.cfg.sync_system_audio;
                    app.audio_sync_enabled
                        .store(app.cfg.sync_system_audio, Ordering::Relaxed);
                }
                CMD_TOGGLE_POMODORO => {
                    if app.pomodoro.is_active() {
                        app.pomodoro.stop();
                    } else {
                        app.pomodoro
                            .start(app.cfg.pomodoro_focus_mins, app.cfg.pomodoro_break_mins);
                    }
                }
                CMD_SIZE_60 => app.cfg.scale = 0.60,
                CMD_SIZE_80 => app.cfg.scale = 0.80,
                CMD_SIZE_100 => app.cfg.scale = 1.00,
                CMD_SIZE_125 => app.cfg.scale = 1.25,
                CMD_SIZE_150 => app.cfg.scale = 1.50,
                CMD_OPACITY_100 => app.cfg.opacity = 1.00,
                CMD_OPACITY_85 => app.cfg.opacity = 0.85,
                CMD_OPACITY_70 => app.cfg.opacity = 0.70,
                CMD_OPACITY_50 => app.cfg.opacity = 0.50,
                CMD_AUTO_HIDE_FULLSCREEN => {
                    app.cfg.auto_hide_fullscreen = !app.cfg.auto_hide_fullscreen;
                    if !app.cfg.auto_hide_fullscreen {
                        app.last_fs_check = Instant::now();
                    }
                }
                CMD_SHOW_KEY_POPUPS => app.cfg.show_key_popups = !app.cfg.show_key_popups,
                CMD_SHOW_KPM_BADGE => app.cfg.show_kpm_badge = !app.cfg.show_kpm_badge,
                CMD_RGB_PULSE => app.cfg.rgb_keyboard_pulse = !app.cfg.rgb_keyboard_pulse,
                CMD_RESET_POSITION => {
                    let pscale = desk_pixel_scale(app.desk_hwnd, &app.cfg);
                    let desk_w = (DESK_CANVAS_W * pscale).round().max(1.0) as i32;
                    let desk_h = (DESK_CANVAS_H * pscale).round().max(1.0) as i32;
                    let (dx, dy) = default_desk_pos(desk_w, desk_h);
                    app.desk_x = dx;
                    app.desk_y = dy;
                    app.cfg.desk_pos = None;
                }
                CMD_IDLE_1 => app.cfg.idle_minutes = 1,
                CMD_IDLE_3 => app.cfg.idle_minutes = 3,
                CMD_IDLE_5 => app.cfg.idle_minutes = 5,
                CMD_IDLE_10 => app.cfg.idle_minutes = 10,
                CMD_IDLE_NEVER => app.cfg.idle_minutes = 0,
                CMD_IDLE_MODE_MUSIC_DOZE => {
                    app.cfg.desk_idle_mode = DeskIdleMode::MusicThenDoze;
                }
                CMD_IDLE_MODE_MUSIC_ONLY => {
                    app.cfg.desk_idle_mode = DeskIdleMode::MusicOnly;
                }
                CMD_IDLE_MODE_DOZE_ONLY => {
                    app.cfg.desk_idle_mode = DeskIdleMode::DozeOnly;
                }
                CMD_SKIN_BLACK => {
                    app.cfg.skin = SkinId::Black;
                    app.cfg.custom_skin = None;
                }
                CMD_SKIN_ORANGE => {
                    app.cfg.skin = SkinId::Orange;
                    app.cfg.custom_skin = None;
                }
                CMD_SKIN_WHITE => {
                    app.cfg.skin = SkinId::White;
                    app.cfg.custom_skin = None;
                }
                CMD_SKIN_GREY => {
                    app.cfg.skin = SkinId::Grey;
                    app.cfg.custom_skin = None;
                }
                CMD_SKIN_TUXEDO => {
                    app.cfg.skin = SkinId::Tuxedo;
                    app.cfg.custom_skin = None;
                }
                CMD_SKIN_SIAMESE => {
                    app.cfg.skin = SkinId::Siamese;
                    app.cfg.custom_skin = None;
                }
                CMD_SKIN_CALICO => {
                    app.cfg.skin = SkinId::Calico;
                    app.cfg.custom_skin = None;
                }
                CMD_CUSTOM_SKIN_NONE => {
                    app.cfg.custom_skin = None;
                }
                id if (CMD_CUSTOM_SKIN_BASE..CMD_CUSTOM_SKIN_BASE + 16).contains(&id) => {
                    let idx = (id - CMD_CUSTOM_SKIN_BASE) as usize;
                    if let Some((name, _)) = app.custom_skins.get(idx) {
                        app.cfg.custom_skin = Some(name.clone());
                    }
                }
                CMD_ACC_NONE => app.cfg.head_accessory = HeadAccessory::None,
                CMD_ACC_GLASSES => app.cfg.head_accessory = HeadAccessory::Glasses,
                CMD_ACC_BEANIE => app.cfg.head_accessory = HeadAccessory::Beanie,
                CMD_ACC_BOW => app.cfg.head_accessory = HeadAccessory::Bow,
                CMD_PROP_NONE => app.cfg.desk_prop = DeskProp::None,
                CMD_PROP_COFFEE => app.cfg.desk_prop = DeskProp::CoffeeMug,
                CMD_PROP_PLANT => app.cfg.desk_prop = DeskProp::MiniPlant,
                CMD_ROAM_ZONE_FULL => app.cfg.roam_zone = RoamZone::FullScreen,
                CMD_ROAM_ZONE_TASKBAR => app.cfg.roam_zone = RoamZone::TaskbarEdge,
                CMD_LANG_VI => {
                    app.cfg.lang = Lang::Vi;
                    eff.tray_tip = Some((app.desk_hwnd, t(app.cfg.lang, Key::AppTitle)));
                }
                CMD_LANG_EN => {
                    app.cfg.lang = Lang::En;
                    eff.tray_tip = Some((app.desk_hwnd, t(app.cfg.lang, Key::AppTitle)));
                }
                CMD_FULL_CLICK_THROUGH => {
                    app.cfg.full_click_through = !app.cfg.full_click_through;
                    eff.click_through =
                        Some((app.desk_hwnd, app.roam_hwnd, app.cfg.full_click_through));
                }
                CMD_LAUNCH_AT_LOGIN => {
                    let target = !app.cfg.launch_at_login;
                    if set_launch_at_login(target) {
                        app.cfg.launch_at_login = target;
                    }
                }
                CMD_CHECK_UPDATES => {
                    eff.spawn_update = Some((app.desk_hwnd.0 as isize, app.cfg.lang));
                }
                CMD_QUIT => {
                    save_config(&app.cfg);
                    eff.quit = true;
                    eff.need_render = false;
                    return eff;
                }
                _ => {
                    eff.need_render = false;
                    return eff;
                }
            }
            app.cfg.clamp();
            if matches!(
                cmd,
                CMD_SIZE_60 | CMD_SIZE_80 | CMD_SIZE_100 | CMD_SIZE_125 | CMD_SIZE_150
            ) && clamp_desk_pos_in_app(app)
                && app.cfg.desk_pos.is_some()
            {
                app.cfg.desk_pos = Some(ScreenPos {
                    x: app.desk_x,
                    y: app.desk_y,
                });
            }
            save_config(&app.cfg);
            eff
        });

        let Some(effects) = effects else {
            return;
        };
        if effects.quit {
            PostQuitMessage(0);
            return;
        }
        if let Some((desk, roam, ct)) = effects.click_through {
            set_click_through(desk, ct);
            set_click_through(roam, ct);
        }
        if let Some((hwnd, tip)) = effects.tray_tip {
            update_tray_tip(hwnd, tip);
        }
        if let Some((hwnd_raw, lang)) = effects.spawn_update {
            updater::spawn_update_check(hwnd_raw, lang, true);
        }
        if effects.need_render {
            tick_and_render();
        }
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
                save_config(&app.cfg);
                (
                    app.desk_hwnd,
                    app.roam_hwnd,
                    app.cfg.clone(),
                    app.brain.is_roaming_or_transitioning(),
                    app.brain.is_listening_music(),
                    app.pomodoro.is_active(),
                    app.custom_skins.clone(),
                )
            });
            if let Some((desk_hwnd, roam_hwnd, cfg, roaming, music, pomo, cskins)) = menu_info {
                set_click_through(desk_hwnd, false);
                set_click_through(roam_hwnd, false);
                show_context_menu(hwnd, &cfg, roaming, music, pomo, &cskins);
            }
            return LRESULT(0);
        }

        match msg {
            WM_INPUT => {
                try_with_app(|app| {
                    handle_raw_input(lparam, &mut app.kb);
                });
                LRESULT(0)
            }
            WM_TIMER => {
                tick_and_render();
                LRESULT(0)
            }
            WM_HOTKEY => {
                if wparam.0 as i32 == HOTKEY_ID {
                    let menu_info = try_with_app(|app| {
                        app.cfg.full_click_through = !app.cfg.full_click_through;
                        app.custom_skins = load_custom_skins();
                        save_config(&app.cfg);
                        (
                            app.desk_hwnd,
                            app.roam_hwnd,
                            app.cfg.full_click_through,
                            app.cfg.clone(),
                            app.brain.is_roaming_or_transitioning(),
                            app.brain.is_listening_music(),
                            app.pomodoro.is_active(),
                            app.custom_skins.clone(),
                        )
                    });
                    if let Some((desk_hwnd, roam_hwnd, ct, cfg, roaming, music, pomo, cskins)) =
                        menu_info
                    {
                        set_click_through(desk_hwnd, ct);
                        set_click_through(roam_hwnd, ct);
                        show_context_menu(hwnd, &cfg, roaming, music, pomo, &cskins);
                    }
                }
                LRESULT(0)
            }
            WM_TRAYICON => {
                let mouse_msg = (lparam.0 & 0xFFFF) as u32;
                if mouse_msg == WM_RBUTTONUP || mouse_msg == WM_LBUTTONUP {
                    let menu_info = try_with_app(|app| {
                        app.custom_skins = load_custom_skins();
                        (
                            app.cfg.clone(),
                            app.brain.is_roaming_or_transitioning(),
                            app.brain.is_listening_music(),
                            app.pomodoro.is_active(),
                            app.custom_skins.clone(),
                        )
                    });
                    if let Some((cfg, roaming, music, pomo, cskins)) = menu_info {
                        show_context_menu(hwnd, &cfg, roaming, music, pomo, &cskins);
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
                let (was_dragging, should_render) = try_with_app(|app| {
                    let d = app.dragging_desk;
                    let mut should_render = false;
                    if d {
                        app.dragging_desk = false;
                        if app.desk_drag_moved {
                            should_render = clamp_desk_pos_in_app(app);
                            app.cfg.desk_pos = Some(ScreenPos {
                                x: app.desk_x,
                                y: app.desk_y,
                            });
                            save_config(&app.cfg);
                        } else {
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
            WM_DISPLAYCHANGE => {
                let moved = try_with_app(|app| {
                    let changed = clamp_desk_pos_in_app(app);
                    if changed && app.cfg.desk_pos.is_some() {
                        app.cfg.desk_pos = Some(ScreenPos {
                            x: app.desk_x,
                            y: app.desk_y,
                        });
                        save_config(&app.cfg);
                    }
                    changed
                })
                .unwrap_or(false);
                if moved {
                    tick_and_render();
                }
                LRESULT(0)
            }
            WM_RBUTTONUP => {
                let menu_info = try_with_app(|app| {
                    app.custom_skins = load_custom_skins();
                    (
                        app.cfg.clone(),
                        app.brain.is_roaming_or_transitioning(),
                        app.brain.is_listening_music(),
                        app.pomodoro.is_active(),
                        app.custom_skins.clone(),
                    )
                });
                if let Some((cfg, roaming, music, pomo, cskins)) = menu_info {
                    show_context_menu(hwnd, &cfg, roaming, music, pomo, &cskins);
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                let cmd = (wparam.0 & 0xFFFF) as u16;
                handle_command(cmd);
                LRESULT(0)
            }
            WM_DESTROY => {
                let _ = KillTimer(hwnd, TIMER_ID);
                let _ = UnregisterHotKey(hwnd, HOTKEY_ID);
                remove_tray_icon(hwnd);
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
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
                    let pscale = desk_pixel_scale(app.desk_hwnd, &app.cfg);
                    let desk_w = DESK_CANVAS_W * pscale;
                    let desk_h = DESK_CANVAS_H * pscale;
                    let wa = work_area_at_point(pt.x, pt.y);
                    let cursor_rel = (
                        pt.x as f32 - (app.desk_x as f32 + desk_w * 0.5),
                        pt.y as f32 - (app.desk_y as f32 + desk_h * 0.5),
                    );
                    let mut env = Env {
                        desk_rect: Rect {
                            x: app.desk_x as f32,
                            y: app.desk_y as f32,
                            w: desk_w,
                            h: desk_h,
                        },
                        work_area: wa,
                        cursor_pos: (pt.x as f32, pt.y as f32),
                        cursor_rel,
                        idle_minutes: app.cfg.idle_minutes,
                        desk_idle_mode: app.cfg.desk_idle_mode,
                        roam_zone: app.cfg.roam_zone,
                        system_audio_active: false,
                        suppress_auto_roam: app.pomodoro.is_focusing(),
                        scale: pscale,
                        rng: &mut app.rng,
                    };
                    let snap = app.kb.take_snapshot();
                    let cur_frame = app.brain.tick(0.001, &snap, &mut env);
                    app.drag_offset = (
                        pt.x - cur_frame.roam_pos.0.round() as i32,
                        pt.y - cur_frame.roam_pos.1.round() as i32,
                    );
                });
                SetCapture(hwnd);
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
                            let pscale = desk_pixel_scale(app.desk_hwnd, &app.cfg);
                            let desk_w = DESK_CANVAS_W * pscale;
                            let desk_h = DESK_CANVAS_H * pscale;
                            let wa = work_area_at_point(pt.x, pt.y);
                            let cursor_rel = (
                                pt.x as f32 - (app.desk_x as f32 + desk_w * 0.5),
                                pt.y as f32 - (app.desk_y as f32 + desk_h * 0.5),
                            );
                            let env = Env {
                                desk_rect: Rect {
                                    x: app.desk_x as f32,
                                    y: app.desk_y as f32,
                                    w: desk_w,
                                    h: desk_h,
                                },
                                work_area: wa,
                                cursor_pos: (pt.x as f32, pt.y as f32),
                                cursor_rel,
                                idle_minutes: app.cfg.idle_minutes,
                                desk_idle_mode: app.cfg.desk_idle_mode,
                                roam_zone: app.cfg.roam_zone,
                                system_audio_active: false,
                                suppress_auto_roam: app.pomodoro.is_focusing(),
                                scale: pscale,
                                rng: &mut app.rng,
                            };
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
                        if app.roam_drag_moved {
                            let mut pt = POINT::default();
                            let _ = GetCursorPos(&mut pt);
                            let pscale = desk_pixel_scale(app.desk_hwnd, &app.cfg);
                            let desk_w = DESK_CANVAS_W * pscale;
                            let desk_h = DESK_CANVAS_H * pscale;
                            let wa = work_area_at_point(pt.x, pt.y);
                            let cursor_rel = (
                                pt.x as f32 - (app.desk_x as f32 + desk_w * 0.5),
                                pt.y as f32 - (app.desk_y as f32 + desk_h * 0.5),
                            );
                            let mut env = Env {
                                desk_rect: Rect {
                                    x: app.desk_x as f32,
                                    y: app.desk_y as f32,
                                    w: desk_w,
                                    h: desk_h,
                                },
                                work_area: wa,
                                cursor_pos: (pt.x as f32, pt.y as f32),
                                cursor_rel,
                                idle_minutes: app.cfg.idle_minutes,
                                desk_idle_mode: app.cfg.desk_idle_mode,
                                roam_zone: app.cfg.roam_zone,
                                system_audio_active: false,
                                suppress_auto_roam: app.pomodoro.is_focusing(),
                                scale: pscale,
                                rng: &mut app.rng,
                            };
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
            WM_RBUTTONUP => {
                let menu_info = try_with_app(|app| {
                    app.custom_skins = load_custom_skins();
                    (
                        app.desk_hwnd,
                        app.cfg.clone(),
                        app.brain.is_roaming_or_transitioning(),
                        app.brain.is_listening_music(),
                        app.pomodoro.is_active(),
                        app.custom_skins.clone(),
                    )
                });
                if let Some((desk_hwnd, cfg, roaming, music, pomo, cskins)) = menu_info {
                    show_context_menu(desk_hwnd, &cfg, roaming, music, pomo, &cskins);
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    pub fn run() {
        install_panic_hook();
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            cleanup_old_exe();

            let wake_msg = RegisterWindowMessageW(w!("MeoMeo.WakeMenu"));
            WAKE_MSG.store(wake_msg, Ordering::Relaxed);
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

            let mut cfg = load_config();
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
            let (raw_desk_x, raw_desk_y) = cfg
                .desk_pos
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
            let _ = RegisterHotKey(
                desk_hwnd,
                HOTKEY_ID,
                MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
                b'M' as u32,
            );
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

            let audio_sync_enabled = Arc::new(AtomicBool::new(cfg.sync_system_audio));
            let audio_active = spawn_audio_monitor(Arc::clone(&audio_sync_enabled));
            let custom_skins = load_custom_skins();

            APP.with(|cell| {
                *cell.borrow_mut() = Some(AppState {
                    cfg,
                    brain: CatBrain::new(),
                    kb: KeyboardState::default(),
                    rng: Rng::new(0x5EED_CAFE_BABE_1234),
                    desk_hwnd,
                    roam_hwnd,
                    desk_x,
                    desk_y,
                    last_tick: Instant::now(),
                    timer_ms: 33,
                    roam_visible: false,
                    rgb_phase: 0.0,
                    hidden_by_fullscreen: false,
                    last_fs_check: Instant::now(),
                    audio_sync_enabled,
                    audio_active,
                    pomodoro: PomodoroTimer::default(),
                    custom_skins,
                    dragging_desk: false,
                    desk_drag_moved: false,
                    desk_drag_start_cursor: (0, 0),
                    drag_offset: (0, 0),
                    dragging_roam: false,
                    roam_drag_moved: false,
                    roam_drag_start_cursor: (0, 0),
                });
            });

            tick_and_render();
            let _ = ShowWindow(desk_hwnd, SW_SHOWNOACTIVATE);
            SetTimer(desk_hwnd, TIMER_ID, 33, None);
            if let Some(lang) = auto_check_lang {
                updater::spawn_update_check(desk_hwnd.0 as isize, lang, false);
            }

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

fn main() {
    #[cfg(target_os = "windows")]
    win_app::run();
}
