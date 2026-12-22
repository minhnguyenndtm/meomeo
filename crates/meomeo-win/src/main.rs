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

    struct AppState {
        cfg: Config,
        brain: CatBrain,
        kb: KeyboardState,
        rng: Rng,
        hinst: HINSTANCE,
        desk_hwnd: HWND,
        roam_hwnd: HWND,
        desk_x: i32,
        desk_y: i32,
        last_tick: Instant,
        timer_ms: u32,
        roam_visible: bool,
        rgb_phase: f32,
        hidden_by_fullscreen: bool,
        battery_saver: bool,
        last_fs_check: Instant,
        last_power_check: Instant,
        last_perch_scan: Instant,
        last_local_time_sync: Instant,
        audio_monitor: AudioMonitorHandle,
        pomodoro: PomodoroTimer,
        custom_skins: Vec<(String, CustomPalette)>,
        frame_packs: Vec<FramePackManifest>,
        active_frame_pack: Option<LoadedFramePack>,
        desk_hidden_for_roam_pack: bool,

        // Drag tracking
        dragging_desk: bool,
        desk_drag_moved: bool,
        desk_drag_start_cursor: (i32, i32),
        drag_offset: (i32, i32),
        dragging_roam: bool,
        roam_drag_moved: bool,
        roam_drag_start_cursor: (i32, i32),
        config_saved_on_exit: bool,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct RoamVisualKey {
        pos: (i32, i32),
        alpha: u8,
        pscale_bits: u32,
        facing_left: bool,
        roam_sub: u8,
        anim_frame: u8,
        skin: SkinId,
        custom_palette: Option<CustomPalette>,
        head_accessory: HeadAccessory,
        bubble: BubbleKind,
        bubble_step: i32,
        petted_q: u8,
        pounce_q: u8,
        frame_pack_hash: u64,
    }

    impl RoamVisualKey {
        #[allow(clippy::too_many_arguments)]
        fn from_state(
            pos: (i32, i32),
            alpha: u8,
            pscale: f32,
            pose: &Pose,
            skin: SkinId,
            custom_palette: Option<CustomPalette>,
            head_accessory: HeadAccessory,
            bubble: BubbleKind,
            bubble_phase: f32,
            frame_pack_hash: u64,
        ) -> Self {
            let (col, row) = meomeo_render::roam_sprite_cell(pose);
            let roam_sub = pose.roam_sub as u8;
            let anim_frame = (row * 6 + col) as u8;
            let bubble_step = if bubble == BubbleKind::None {
                0
            } else {
                (bubble_phase * 20.0).round() as i32
            };
            let petted_q = if pose.petted_intensity > 0.35 {
                (pose.petted_intensity.clamp(0.0, 1.0) * 16.0).round() as u8
            } else {
                0
            };
            let pounce_q = if matches!(pose.roam_sub, RoamSubPose::Pounce) {
                (pose.pounce_arc.clamp(0.0, 1.0) * 28.0).round() as u8
            } else {
                0
            };
            Self {
                pos,
                alpha,
                pscale_bits: pscale.to_bits(),
                facing_left: matches!(pose.view, ViewMode::Side(Facing::Left)),
                roam_sub,
                anim_frame,
                skin,
                custom_palette,
                head_accessory,
                bubble,
                bubble_step,
                petted_q,
                pounce_q,
                frame_pack_hash,
            }
        }
    }

    struct DeskRenderJob {
        pos: (i32, i32),
        pose: Pose,
        popups: Vec<KeyPopup>,
        skin: SkinId,
        draw_cat: bool,
        bubble: BubbleKind,
        bubble_phase: f32,
        pscale: f32,
        opts: DeskRenderOpts,
        key: DeskVisualKey,
    }

    struct RoamRenderJob {
        pos: (i32, i32),
        pose: Pose,
        skin: SkinId,
        custom_palette: Option<CustomPalette>,
        head_accessory: HeadAccessory,
        bubble: BubbleKind,
        bubble_phase: f32,
        pscale: f32,
        key: RoamVisualKey,
    }

    enum LaserAction {
        Hide,
        Move(i32, i32),
    }

    struct RenderBatch {
        desk_hwnd: HWND,
        desk_job: Option<DeskRenderJob>,
        desk_show: Option<bool>,
        roam_hwnd: HWND,
        roam_job: Option<RoamRenderJob>,
        roam_show: Option<bool>,
        alpha: u8,
        force_render: bool,
        new_timer_ms: Option<u32>,
        balloon: Option<(&'static str, &'static str)>,
        chime: Option<ChimeKind>,
        sync_settings: Option<SettingsSnapshot>,
        laser_action: Option<LaserAction>,
        laser_temp_hide: Option<bool>,
    }

    struct RenderContext {
        renderer: Renderer,
        desk_surface: LayeredSurface,
        roam_surface: LayeredSurface,
        last_desk_key: Option<DeskVisualKey>,
        last_roam_key: Option<RoamVisualKey>,
    }

    impl RenderContext {
        fn new() -> Self {
            Self {
                renderer: Renderer::new(),
                desk_surface: LayeredSurface::new(),
                roam_surface: LayeredSurface::new(),
                last_desk_key: None,
                last_roam_key: None,
            }
        }
    }

    struct CommandEffects {
        click_through: Option<(HWND, HWND, bool)>,
        tray_tip: Option<(HWND, &'static str)>,
        spawn_update: Option<(isize, Lang)>,
        open_settings: Option<(HINSTANCE, HWND, SettingsSnapshot)>,
        sync_settings: Option<SettingsSnapshot>,
        open_skins_folder: bool,
        balloon: Option<(HWND, &'static str, &'static str)>,
        invalidate_atlas: bool,
        update_frame_pack: Option<Option<LoadedFramePack>>,
        laser_toggle: Option<(bool, HINSTANCE, HWND, i32, i32)>,
        apply_hotkeys: Option<(HWND, HotkeyConfig)>,
        suspend_hotkeys: Option<HWND>,
        resume_hotkeys: Option<HWND>,
        hotkey_status: Option<Key>,
        quit: Option<HWND>,
        need_render: bool,
    }

    thread_local! {
        static APP: RefCell<Option<AppState>> = const { RefCell::new(None) };
        static RENDER_CTX: RefCell<Option<RenderContext>> = const { RefCell::new(None) };
    }

    fn try_with_app<R>(f: impl FnOnce(&mut AppState) -> R) -> Option<R> {
        APP.with(|cell| {
            let mut guard = cell.try_borrow_mut().ok()?;
            guard.as_mut().map(f)
        })
    }

    fn release_render_context() {
        RENDER_CTX.with(|cell| {
            if let Ok(mut guard) = cell.try_borrow_mut() {
                *guard = None;
            }
        });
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

    fn build_settings_snapshot(app: &AppState) -> SettingsSnapshot {
        let dp = data_paths();
        let mut cfg = app.cfg.clone();
        cfg.hotkeys = hotkeys::current_effective();
        SettingsSnapshot {
            cfg,
            custom_skin_names: app.custom_skins.iter().map(|(n, _)| n.clone()).collect(),
            active_custom_palette: active_custom_palette(app),
            frame_packs: app.frame_packs.clone(),
            active_frame_pack: app.active_frame_pack.clone(),
            is_portable: dp.is_portable,
            portable_fallback_used: dp.portable_fallback_used,
            today_ymd: local_date_yyyy_mm_dd(),
            pomodoro_phase: app.pomodoro.phase,
            pomodoro_paused: app.pomodoro.is_paused(),
            update_check_in_progress: updater::is_update_check_in_progress(),
        }
    }

    fn reload_frame_packs_in_app(app: &mut AppState) -> Option<LoadedFramePack> {
        let paths = data_paths();
        app.frame_packs = list_frame_packs(paths);
        let loaded = app
            .cfg
            .active_frame_pack
            .as_deref()
            .and_then(|id| load_frame_pack_assets(paths, id));
        if loaded.is_none() && app.cfg.active_frame_pack.is_some() {
            app.cfg.active_frame_pack = None;
        }
        app.active_frame_pack = loaded.clone();
        loaded
    }

    unsafe fn build_render_batch(app: &mut AppState, mut force_render: bool) -> RenderBatch {
        let now = Instant::now();
        let dt = (now - app.last_tick).as_secs_f32().clamp(0.005, 0.1);
        app.last_tick = now;

        let pomo_ev = app.pomodoro.tick(dt);

        let mut desk_show = None;
        let mut laser_temp_hide = None;
        if app.cfg.auto_hide_fullscreen {
            if !app.dragging_desk
                && !app.dragging_roam
                && now.duration_since(app.last_fs_check).as_millis() >= FULLSCREEN_CHECK_INTERVAL_MS
            {
                app.last_fs_check = now;
                let fs = is_fullscreen_app_active(app.desk_hwnd, app.roam_hwnd);
                if fs != app.hidden_by_fullscreen {
                    app.hidden_by_fullscreen = fs;
                    desk_show = Some(!fs);
                    laser_temp_hide = Some(fs);
                    if !fs {
                        force_render = true;
                    }
                }
            }
        } else if app.hidden_by_fullscreen {
            app.hidden_by_fullscreen = false;
            desk_show = Some(true);
            laser_temp_hide = Some(false);
            force_render = true;
        }

        if app.hidden_by_fullscreen {
            let mut balloon = None;
            let mut chime = None;
            match pomo_ev {
                PomodoroEvent::FocusComplete {
                    next_phase,
                    focus_mins,
                    ..
                } => {
                    let today = local_date_yyyy_mm_dd();
                    app.cfg.record_pomodoro_focus_complete(&today, focus_mins);
                    save_config(&app.cfg);
                    app.brain.on_desk_petted();
                    let body_key = if next_phase == PomodoroPhase::LongBreak {
                        Key::PomodoroLongBreakBody
                    } else {
                        Key::PomodoroShortBreakBody
                    };
                    balloon = Some((
                        t(app.cfg.lang, Key::PomodoroFocusDoneTitle),
                        t(app.cfg.lang, body_key),
                    ));
                    if !app.cfg.mute_all_sounds && app.cfg.pomodoro_sound_enabled {
                        chime = Some(ChimeKind::FocusComplete);
                    }
                }
                PomodoroEvent::BreakComplete {
                    auto_started_focus, ..
                } => {
                    app.brain.call_back();
                    let body_key = if auto_started_focus {
                        Key::PomodoroBreakDoneAutoBody
                    } else {
                        Key::PomodoroBreakDoneBody
                    };
                    balloon = Some((
                        t(app.cfg.lang, Key::PomodoroBreakDoneTitle),
                        t(app.cfg.lang, body_key),
                    ));
                    if !app.cfg.mute_all_sounds && app.cfg.pomodoro_sound_enabled {
                        chime = Some(ChimeKind::BreakComplete);
                    }
                }
                PomodoroEvent::None => {}
            }
            let sync_settings = if crate::should_sync_settings_on_pomo_event(pomo_ev) {
                Some(build_settings_snapshot(app))
            } else {
                None
            };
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
                desk_job: None,
                desk_show,
                roam_hwnd: app.roam_hwnd,
                roam_job: None,
                roam_show,
                alpha: 255,
                force_render,
                new_timer_ms,
                balloon,
                chime,
                sync_settings,
                laser_action: None,
                laser_temp_hide,
            };
        }

        sync_win32_modifiers(&mut app.kb);
        app.kb.advance_popups(dt);
        let snap = app.kb.take_snapshot();

        let audio = if app.cfg.audio_sync_mode != AudioSyncMode::Off {
            app.audio_monitor.telemetry()
        } else {
            AudioTelemetry::default()
        };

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
            roam_window_perching: app.cfg.roam_window_perching,
            petting_enabled: app.cfg.petting_enabled && !app.cfg.full_click_through,
            turbo_typing_enabled: app.cfg.turbo_typing_enabled,
            turbo_typing_kpm_threshold: app.cfg.turbo_typing_kpm_threshold,
            audio,
            audio_reactive_visuals: app.cfg.audio_reactive_visuals,
            audio_beat_sensitivity: app.cfg.audio_beat_sensitivity,
            suppress_auto_roam: app.pomodoro.is_focusing_active(),
            daily_rhythm_enabled: app.cfg.daily_rhythm_enabled,
            gentle_nudge_enabled: app.cfg.gentle_nudge_enabled,
            gentle_nudge_minutes: app.cfg.gentle_nudge_minutes,
            pomodoro_off: app.pomodoro.phase == PomodoroPhase::Off,
            scale: pscale,
            rng: &mut app.rng,
        };

        let mut laser_action = None;
        if app.brain.is_laser_active() {
            let esc_down = app.kb.is_key_pressed(PhysicalKey::Escape) || GetAsyncKeyState(0x1B) < 0;
            if esc_down {
                app.brain.set_laser_active(false, &mut env);
                laser_action = Some(LaserAction::Hide);
            } else {
                app.brain
                    .update_laser_pos((cursor.x as f32, cursor.y as f32));
                laser_action = Some(LaserAction::Move(cursor.x, cursor.y));
            }
        }

        let mut balloon = None;
        let mut chime = None;
        match pomo_ev {
            PomodoroEvent::FocusComplete {
                next_phase,
                focus_mins,
                ..
            } => {
                let today = local_date_yyyy_mm_dd();
                app.cfg.record_pomodoro_focus_complete(&today, focus_mins);
                save_config(&app.cfg);
                app.brain.on_desk_petted();
                app.brain.send_roaming(&mut env);
                let body_key = if next_phase == PomodoroPhase::LongBreak {
                    Key::PomodoroLongBreakBody
                } else {
                    Key::PomodoroShortBreakBody
                };
                balloon = Some((
                    t(app.cfg.lang, Key::PomodoroFocusDoneTitle),
                    t(app.cfg.lang, body_key),
                ));
                if !app.cfg.mute_all_sounds && app.cfg.pomodoro_sound_enabled {
                    chime = Some(ChimeKind::FocusComplete);
                }
            }
            PomodoroEvent::BreakComplete {
                auto_started_focus, ..
            } => {
                app.brain.call_back();
                let body_key = if auto_started_focus {
                    Key::PomodoroBreakDoneAutoBody
                } else {
                    Key::PomodoroBreakDoneBody
                };
                balloon = Some((
                    t(app.cfg.lang, Key::PomodoroBreakDoneTitle),
                    t(app.cfg.lang, body_key),
                ));
                if !app.cfg.mute_all_sounds && app.cfg.pomodoro_sound_enabled {
                    chime = Some(ChimeKind::BreakComplete);
                }
            }
            PomodoroEvent::None => {}
        }

        let frame = app.brain.tick(dt, &snap, &mut env);
        if frame.pose.petting_chime_trigger
            && !app.cfg.mute_all_sounds
            && app.cfg.petting_sound_enabled
            && chime.is_none()
        {
            chime = Some(ChimeKind::SoftPurr);
        }
        let sync_settings = if crate::should_sync_settings_on_pomo_event(pomo_ev) {
            Some(build_settings_snapshot(app))
        } else {
            None
        };
        let custom_palette = active_custom_palette(app);

        if matches!(
            app.cfg.rgb_led_mode,
            RgbLedMode::RainbowWave | RgbLedMode::Breathing
        ) {
            let mut rgb_speed = if matches!(frame.pose.desk_sub, DeskSubPose::ListeningMusic { .. })
            {
                3.4 + frame.pose.audio_energy * 2.2
            } else if snap.pressed_count > 0 {
                3.8
            } else {
                0.9
            };
            if frame.pose.turbo_typing {
                rgb_speed *= 1.8;
            }
            if app.battery_saver {
                rgb_speed *= 0.5;
            }
            app.rgb_phase = (app.rgb_phase + dt * rgb_speed).rem_euclid(4.0);
        }
        let frame_pack_hash = app.active_frame_pack.as_ref().map_or(0, |p| p.state_hash);
        let desk_opts = DeskRenderOpts {
            show_key_popups: app.cfg.show_key_popups,
            show_kpm_badge: app.cfg.show_kpm_badge,
            kpm: app.kb.kpm.current_kpm(),
            rgb_phase: app.rgb_phase,
            keyboard_theme: app.cfg.keyboard_theme,
            rgb_led_mode: app.cfg.rgb_led_mode,
            desk_flip_horizontal: app.cfg.desk_flip_horizontal,
            head_accessory: app.cfg.head_accessory,
            desk_prop: app.cfg.desk_prop,
            custom_palette,
            pomodoro_hud: app.pomodoro.hud(),
            frame_pack_hash,
        };
        let alpha = (app.cfg.opacity * 255.0).round().clamp(102.0, 255.0) as u8;

        let should_hide_for_roam = app
            .active_frame_pack
            .as_ref()
            .is_some_and(|p| p.desk.is_some() && !p.has_desk_away)
            && frame.active_window != ActiveWindow::Desk;
        if should_hide_for_roam != app.desk_hidden_for_roam_pack {
            app.desk_hidden_for_roam_pack = should_hide_for_roam;
            desk_show = Some(!should_hide_for_roam);
            if !should_hide_for_roam {
                force_render = true;
            }
        } else if should_hide_for_roam && desk_show == Some(true) {
            desk_show = None;
        }

        let draw_cat_on_desk = frame.active_window == ActiveWindow::Desk;
        let desk_pos = (app.desk_x, app.desk_y);
        let desk_job = if should_hide_for_roam {
            None
        } else {
            let desk_key = DeskVisualKey::from_state(
                desk_pos,
                alpha,
                pscale,
                draw_cat_on_desk,
                &frame.pose,
                app.cfg.skin,
                frame.bubble,
                frame.bubble_phase,
                &desk_opts,
                app.kb.popups.is_empty(),
            );
            let popups = if desk_opts.show_key_popups && !app.kb.popups.is_empty() {
                app.kb.popups.clone()
            } else {
                Vec::new()
            };
            Some(DeskRenderJob {
                pos: desk_pos,
                pose: frame.pose,
                popups,
                skin: app.cfg.skin,
                draw_cat: draw_cat_on_desk,
                bubble: frame.bubble,
                bubble_phase: frame.bubble_phase,
                pscale,
                opts: desk_opts,
                key: desk_key,
            })
        };

        let mut roam_job = None;
        let mut roam_show = None;
        if frame.active_window == ActiveWindow::Roam {
            let rx = frame.roam_pos.0.round() as i32;
            let ry = frame.roam_pos.1.round() as i32;
            let roam_key = RoamVisualKey::from_state(
                (rx, ry),
                alpha,
                pscale,
                &frame.pose,
                app.cfg.skin,
                custom_palette,
                app.cfg.head_accessory,
                frame.bubble,
                frame.bubble_phase,
                frame_pack_hash,
            );
            roam_job = Some(RoamRenderJob {
                pos: (rx, ry),
                pose: frame.pose,
                skin: app.cfg.skin,
                custom_palette,
                head_accessory: app.cfg.head_accessory,
                bubble: frame.bubble,
                bubble_phase: frame.bubble_phase,
                pscale,
                key: roam_key,
            });
            if !app.roam_visible {
                app.roam_visible = true;
                roam_show = Some(true);
                force_render = true;
            }
        } else if app.roam_visible {
            app.roam_visible = false;
            roam_show = Some(false);
        }

        let is_static_roam = frame.active_window == ActiveWindow::Roam
            && matches!(
                frame.pose.roam_sub,
                RoamSubPose::Sleep | RoamSubPose::Loaf | RoamSubPose::Sit
            )
            && frame.bubble != BubbleKind::Heart;
        let is_static_desk = frame.active_window == ActiveWindow::Desk
            && matches!(frame.pose.desk_sub, DeskSubPose::Dozing)
            && frame.bubble != BubbleKind::Heart;

        // Adaptive timer throttling: 16ms active, 100ms static, 33ms calm (scaled when Battery Saver is active)
        let desired_ms = crate::compute_desired_timer_ms(
            frame.high_activity,
            !app.kb.popups.is_empty(),
            is_static_desk || is_static_roam,
            app.battery_saver,
        );
        let new_timer_ms = if desired_ms != app.timer_ms {
            app.timer_ms = desired_ms;
            Some(desired_ms)
        } else {
            None
        };

        RenderBatch {
            desk_hwnd: app.desk_hwnd,
            desk_job,
            desk_show,
            roam_hwnd: app.roam_hwnd,
            roam_job,
            roam_show,
            alpha,
            force_render,
            new_timer_ms,
            balloon,
            chime,
            sync_settings,
            laser_action,
            laser_temp_hide,
        }
    }

    struct PendingPresent {
        hwnd: HWND,
        surface: LayeredSurface,
        size: (i32, i32),
        pos: (i32, i32),
        alpha: u8,
    }

    unsafe fn apply_render_batch(batch: RenderBatch) {
        let mut desk_pending: Option<PendingPresent> = None;
        let mut roam_pending: Option<PendingPresent> = None;
        RENDER_CTX.with(|cell| {
            let Ok(mut guard) = cell.try_borrow_mut() else {
                return;
            };
            let ctx = guard.get_or_insert_with(RenderContext::new);

            if let Some(job) = batch.desk_job {
                let dirty = batch.force_render
                    || job.key.has_popups
                    || ctx.last_desk_key.as_ref() != Some(&job.key);
                if dirty {
                    if let Some(pm) = ctx.renderer.render_desk_with_popups(
                        &job.pose,
                        &job.popups,
                        job.skin,
                        job.draw_cat,
                        job.bubble,
                        job.bubble_phase,
                        job.pscale,
                        &job.opts,
                    ) {
                        // Take the surface out so no RENDER_CTX borrow is held
                        // across the synchronous UpdateLayeredWindow call.
                        let mut surf = std::mem::take(&mut ctx.desk_surface);
                        if let Some(size) = surf.prepare_pixmap(batch.desk_hwnd, pm) {
                            ctx.last_desk_key = Some(job.key);
                            desk_pending = Some(PendingPresent {
                                hwnd: batch.desk_hwnd,
                                surface: surf,
                                size,
                                pos: job.pos,
                                alpha: batch.alpha,
                            });
                        } else {
                            ctx.desk_surface = surf;
                        }
                    }
                }
            }

            if let Some(job) = batch.roam_job {
                let dirty = batch.force_render || ctx.last_roam_key.as_ref() != Some(&job.key);
                if dirty {
                    if let Some(pm) = ctx.renderer.render_roam(
                        &job.pose,
                        job.skin,
                        job.custom_palette.as_ref(),
                        job.head_accessory,
                        job.bubble,
                        job.bubble_phase,
                        job.pscale,
                    ) {
                        let mut surf = std::mem::take(&mut ctx.roam_surface);
                        if let Some(size) = surf.prepare_pixmap(batch.roam_hwnd, pm) {
                            ctx.last_roam_key = Some(job.key);
                            roam_pending = Some(PendingPresent {
                                hwnd: batch.roam_hwnd,
                                surface: surf,
                                size,
                                pos: job.pos,
                                alpha: batch.alpha,
                            });
                        } else {
                            ctx.roam_surface = surf;
                        }
                    }
                }
            } else if batch.roam_show == Some(false) {
                ctx.last_roam_key = None;
            }
        });

        // Commit outside the borrow; a re-entrant frame may have replaced the
        // context, so only refill a slot that is still empty.
        for (desk, pending) in [(true, desk_pending), (false, roam_pending)] {
            let Some(mut p) = pending else { continue };
            p.surface
                .commit_present(p.hwnd, p.size, Some(p.pos), p.alpha);
            let surface = std::mem::take(&mut p.surface);
            RENDER_CTX.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(ctx) = guard.as_mut() {
                        let slot = if desk {
                            &mut ctx.desk_surface
                        } else {
                            &mut ctx.roam_surface
                        };
                        if !slot.is_allocated() {
                            *slot = surface;
                        }
                    }
                }
            });
        }

        if let Some(show) = batch.desk_show {
            if !batch.desk_hwnd.0.is_null() && IsWindow(batch.desk_hwnd).as_bool() {
                let cmd = if show { SW_SHOWNOACTIVATE } else { SW_HIDE };
                let _ = ShowWindow(batch.desk_hwnd, cmd);
                if show {
                    let _ = SetWindowPos(
                        batch.desk_hwnd,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
            }
        }
        if let Some(show) = batch.roam_show {
            if !batch.roam_hwnd.0.is_null() && IsWindow(batch.roam_hwnd).as_bool() {
                let cmd = if show { SW_SHOWNOACTIVATE } else { SW_HIDE };
                let _ = ShowWindow(batch.roam_hwnd, cmd);
                if show {
                    let _ = SetWindowPos(
                        batch.roam_hwnd,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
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
        if let Some(chime) = batch.chime {
            play_chime_async(chime);
        }
        if let Some(snap) = batch.sync_settings {
            if settings_ui::active_hwnd().is_some() {
                settings_ui::sync_from_snapshot(&snap);
            }
        }
        if let Some(hidden) = batch.laser_temp_hide {
            laser::set_temp_hidden(hidden);
        }
        match batch.laser_action {
            Some(LaserAction::Hide) => laser::hide(),
            Some(LaserAction::Move(x, y)) => laser::move_to(x, y),
            None => {}
        }
    }

    unsafe fn tick_and_render() {
        tick_and_render_with_force(false);
    }

    unsafe fn tick_and_render_with_force(force_render: bool) {
        let need_power_check =
            try_with_app(|app| app.last_power_check.elapsed().as_secs() >= 5).unwrap_or(false);
        if need_power_check {
            let bs = is_battery_saver_active();
            try_with_app(|app| {
                app.battery_saver = bs;
                app.last_power_check = Instant::now();
            });
        }

        let need_time_sync =
            try_with_app(|app| app.last_local_time_sync.elapsed().as_secs() >= 30).unwrap_or(false);
        if need_time_sync {
            let (ymd, hour) = local_date_and_hour();
            let sync_snap = try_with_app(|app| {
                app.last_local_time_sync = Instant::now();
                app.brain.set_local_date_and_hour(&ymd, hour);
                if app.cfg.sync_pomodoro_stats_date(&ymd) {
                    save_config(&app.cfg);
                    Some(build_settings_snapshot(app))
                } else {
                    None
                }
            })
            .flatten();
            if let Some(snap) = sync_snap {
                if settings_ui::active_hwnd().is_some() {
                    settings_ui::sync_from_snapshot(&snap);
                }
            }
        }

        let scan_targets = try_with_app(|app| {
            if !app.hidden_by_fullscreen
                && app.cfg.roam_window_perching
                && app.brain.is_roaming_or_transitioning()
                && app.last_perch_scan.elapsed().as_millis() >= 250
            {
                app.last_perch_scan = Instant::now();
                Some((app.desk_hwnd, app.roam_hwnd))
            } else {
                None
            }
        })
        .flatten();

        if let Some((desk_hwnd, roam_hwnd)) = scan_targets {
            let mut exclude = Vec::with_capacity(4);
            exclude.push(desk_hwnd);
            exclude.push(roam_hwnd);
            if let Some(sh) = settings_ui::active_hwnd() {
                exclude.push(sh);
            }
            if let Some(lh) = laser::active_hwnd() {
                exclude.push(lh);
            }
            let surfaces = window_perch::scan_perch_surfaces(&exclude);
            try_with_app(|app| {
                app.brain.sync_perch_surfaces(&surfaces);
            });
        }

        if let Some(batch) = try_with_app(|app| build_render_batch(app, force_render)) {
            apply_render_batch(batch);
        }
    }

    unsafe fn apply_command(app: &mut AppState, cmd: AppCommand) -> CommandEffects {
        let mut eff = CommandEffects {
            click_through: None,
            tray_tip: None,
            spawn_update: None,
            open_settings: None,
            sync_settings: None,
            open_skins_folder: false,
            balloon: None,
            invalidate_atlas: false,
            update_frame_pack: None,
            laser_toggle: None,
            apply_hotkeys: None,
            suspend_hotkeys: None,
            resume_hotkeys: None,
            hotkey_status: None,
            quit: None,
            need_render: true,
        };
        let mut scale_changed = false;
        let mut skip_save = false;
        match cmd {
            AppCommand::OpenSettings => {
                app.custom_skins = load_custom_skins();
                let loaded = reload_frame_packs_in_app(app);
                eff.update_frame_pack = Some(loaded);
                let today = local_date_yyyy_mm_dd();
                let _ = app.cfg.sync_pomodoro_stats_date(&today);
                eff.open_settings = Some((app.hinst, app.desk_hwnd, build_settings_snapshot(app)));
                eff.need_render = false;
            }
            AppCommand::ToggleRoam => {
                if app.brain.is_roaming_or_transitioning() {
                    app.brain.call_back();
                } else {
                    app.kb.wake_action = false;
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
                        roam_window_perching: app.cfg.roam_window_perching,
                        petting_enabled: app.cfg.petting_enabled && !app.cfg.full_click_through,
                        turbo_typing_enabled: app.cfg.turbo_typing_enabled,
                        turbo_typing_kpm_threshold: app.cfg.turbo_typing_kpm_threshold,
                        audio: AudioTelemetry::default(),
                        audio_reactive_visuals: app.cfg.audio_reactive_visuals,
                        audio_beat_sensitivity: app.cfg.audio_beat_sensitivity,
                        suppress_auto_roam: app.pomodoro.is_focusing_active(),
                        daily_rhythm_enabled: app.cfg.daily_rhythm_enabled,
                        gentle_nudge_enabled: app.cfg.gentle_nudge_enabled,
                        gentle_nudge_minutes: app.cfg.gentle_nudge_minutes,
                        pomodoro_off: app.pomodoro.phase == PomodoroPhase::Off,
                        scale: pscale,
                        rng: &mut app.rng,
                    };
                    app.brain.send_roaming(&mut env);
                }
            }
            AppCommand::ToggleMusic => app.brain.toggle_manual_music(),
            AppCommand::ToggleLaserPointer => {
                let target = !app.brain.is_laser_active();
                let pscale = desk_pixel_scale(app.desk_hwnd, &app.cfg);
                let desk_w = DESK_CANVAS_W * pscale;
                let desk_h = DESK_CANVAS_H * pscale;
                let mut cursor = POINT::default();
                let _ = GetCursorPos(&mut cursor);
                let wa = work_area_at_point(cursor.x, cursor.y);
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
                    roam_window_perching: app.cfg.roam_window_perching,
                    petting_enabled: app.cfg.petting_enabled && !app.cfg.full_click_through,
                    turbo_typing_enabled: app.cfg.turbo_typing_enabled,
                    turbo_typing_kpm_threshold: app.cfg.turbo_typing_kpm_threshold,
                    audio: AudioTelemetry::default(),
                    audio_reactive_visuals: app.cfg.audio_reactive_visuals,
                    audio_beat_sensitivity: app.cfg.audio_beat_sensitivity,
                    suppress_auto_roam: app.pomodoro.is_focusing_active(),
                    daily_rhythm_enabled: app.cfg.daily_rhythm_enabled,
                    gentle_nudge_enabled: app.cfg.gentle_nudge_enabled,
                    gentle_nudge_minutes: app.cfg.gentle_nudge_minutes,
                    pomodoro_off: app.pomodoro.phase == PomodoroPhase::Off,
                    scale: pscale,
                    rng: &mut app.rng,
                };
                app.brain.set_laser_active(target, &mut env);
                eff.laser_toggle = Some((target, app.hinst, app.desk_hwnd, cursor.x, cursor.y));
            }
            AppCommand::ToggleWindowPerching => {
                app.cfg.roam_window_perching = !app.cfg.roam_window_perching;
            }
            AppCommand::TogglePetting => {
                app.cfg.petting_enabled = !app.cfg.petting_enabled;
            }
            AppCommand::TogglePettingSound => {
                app.cfg.petting_sound_enabled = !app.cfg.petting_sound_enabled;
            }
            AppCommand::ToggleTurboTyping => {
                app.cfg.turbo_typing_enabled = !app.cfg.turbo_typing_enabled;
            }
            AppCommand::SetTurboKpmThreshold(val) => {
                app.cfg.turbo_typing_kpm_threshold = val.clamp(100, 500);
            }
            AppCommand::SetAudioSyncMode(mode) => {
                app.cfg.audio_sync_mode = mode;
                app.audio_monitor.set_mode(mode);
            }
            AppCommand::ToggleAudioReactiveVisuals => {
                app.cfg.audio_reactive_visuals = !app.cfg.audio_reactive_visuals;
            }
            AppCommand::SetBeatSensitivity(sens) => {
                app.cfg.audio_beat_sensitivity = sens;
            }
            AppCommand::PomodoroStartOrTogglePause => {
                let today = local_date_yyyy_mm_dd();
                app.cfg.sync_pomodoro_stats_date(&today);
                if app.pomodoro.is_active() {
                    app.pomodoro.toggle_pause();
                } else {
                    app.pomodoro.start(&app.cfg);
                }
            }
            AppCommand::PomodoroSkipPhase => {
                app.pomodoro.skip_phase();
                if app.pomodoro.phase == PomodoroPhase::Focus {
                    app.brain.call_back();
                }
            }
            AppCommand::PomodoroStop => {
                app.pomodoro.stop();
            }
            AppCommand::PomodoroSetPreset(preset) => {
                let (focus, brk, long_brk) = preset.durations();
                app.cfg.pomodoro_focus_mins = focus;
                app.cfg.pomodoro_break_mins = brk;
                app.cfg.pomodoro_long_break_mins = long_brk;
                app.pomodoro.sync_config(&app.cfg);
            }
            AppCommand::SetPomodoroCustom {
                focus,
                short_break,
                long_break,
                sessions,
            } => {
                app.cfg.pomodoro_focus_mins = focus;
                app.cfg.pomodoro_break_mins = short_break;
                app.cfg.pomodoro_long_break_mins = long_break;
                app.cfg.pomodoro_sessions_before_long_break = sessions;
                app.cfg.sanitize();
                app.pomodoro.sync_config(&app.cfg);
            }
            AppCommand::TogglePomodoroAutoRepeat => {
                app.cfg.pomodoro_auto_repeat = !app.cfg.pomodoro_auto_repeat;
                app.pomodoro.sync_config(&app.cfg);
            }
            AppCommand::TogglePomodoroSound => {
                app.cfg.pomodoro_sound_enabled = !app.cfg.pomodoro_sound_enabled;
            }
            AppCommand::SetScale(scale) => {
                app.cfg.scale = scale;
                scale_changed = true;
            }
            AppCommand::SetScaleLive(scale) => {
                app.cfg.scale = scale;
                scale_changed = true;
                skip_save = true;
            }
            AppCommand::SetOpacity(opacity) => app.cfg.opacity = opacity,
            AppCommand::SetOpacityLive(opacity) => {
                app.cfg.opacity = opacity;
                skip_save = true;
            }
            AppCommand::SetIdleMinutes(mins) => app.cfg.idle_minutes = mins,
            AppCommand::SetDeskIdleMode(mode) => app.cfg.desk_idle_mode = mode,
            AppCommand::SetSkin(skin) => {
                app.cfg.skin = skin;
                app.cfg.custom_skin = None;
                app.cfg.active_frame_pack = None;
                app.active_frame_pack = None;
                eff.update_frame_pack = Some(None);
            }
            AppCommand::ClearCustomSkin => {
                app.cfg.custom_skin = None;
                app.cfg.active_frame_pack = None;
                app.active_frame_pack = None;
                eff.update_frame_pack = Some(None);
            }
            AppCommand::SelectCustomSkin(idx) => {
                if let Some((name, _)) = app.custom_skins.get(idx) {
                    app.cfg.custom_skin = Some(name.clone());
                    app.cfg.active_frame_pack = None;
                    app.active_frame_pack = None;
                    eff.update_frame_pack = Some(None);
                }
            }
            AppCommand::SaveCustomSkin(name, palette) => {
                match save_custom_skin(data_paths(), &name, &palette) {
                    Ok(_) => {
                        app.custom_skins = load_custom_skins();
                        let clean = name.trim();
                        if let Some((saved_name, _)) = app
                            .custom_skins
                            .iter()
                            .find(|(n, _)| n.eq_ignore_ascii_case(clean))
                        {
                            app.cfg.custom_skin = Some(saved_name.clone());
                        }
                        app.cfg.active_frame_pack = None;
                        app.active_frame_pack = None;
                        eff.update_frame_pack = Some(None);
                        eff.invalidate_atlas = true;
                    }
                    Err(_) => {
                        eff.need_render = false;
                        skip_save = true;
                    }
                }
            }
            AppCommand::DeleteCustomSkin(name) => {
                if delete_custom_skin(data_paths(), &name).is_ok() {
                    app.custom_skins = load_custom_skins();
                    if app.cfg.custom_skin.as_deref() == Some(name.as_str()) {
                        app.cfg.custom_skin = None;
                        app.cfg.skin = SkinId::Black;
                    }
                    eff.invalidate_atlas = true;
                } else {
                    eff.need_render = false;
                    skip_save = true;
                }
            }
            AppCommand::SelectFramePack(pack_id) => {
                app.cfg.active_frame_pack = pack_id;
                let loaded = reload_frame_packs_in_app(app);
                eff.update_frame_pack = Some(loaded);
            }
            AppCommand::SelectFramePackIndex(idx) => {
                if let Some(pack) = app.frame_packs.get(idx) {
                    app.cfg.active_frame_pack = Some(pack.id.clone());
                    let loaded = reload_frame_packs_in_app(app);
                    eff.update_frame_pack = Some(loaded);
                }
            }
            AppCommand::CreateFramePack(name) => {
                if let Ok(created) = create_frame_pack(data_paths(), &name) {
                    app.cfg.active_frame_pack = Some(created.id);
                    let loaded = reload_frame_packs_in_app(app);
                    eff.update_frame_pack = Some(loaded);
                } else {
                    eff.need_render = false;
                    skip_save = true;
                }
            }
            AppCommand::RenameFramePack(pack_id, new_name) => {
                if rename_frame_pack(data_paths(), &pack_id, &new_name).is_ok() {
                    let loaded = reload_frame_packs_in_app(app);
                    eff.update_frame_pack = Some(loaded);
                } else {
                    eff.need_render = false;
                    skip_save = true;
                }
            }
            AppCommand::DuplicateFramePack(pack_id, new_name) => {
                if let Ok(created) = duplicate_frame_pack(data_paths(), &pack_id, &new_name) {
                    app.cfg.active_frame_pack = Some(created.id);
                    let loaded = reload_frame_packs_in_app(app);
                    eff.update_frame_pack = Some(loaded);
                } else {
                    eff.need_render = false;
                    skip_save = true;
                }
            }
            AppCommand::DeleteFramePack(pack_id) => {
                if delete_frame_pack(data_paths(), &pack_id).is_ok() {
                    if app.cfg.active_frame_pack.as_deref() == Some(pack_id.as_str()) {
                        app.cfg.active_frame_pack = None;
                    }
                    let loaded = reload_frame_packs_in_app(app);
                    eff.update_frame_pack = Some(loaded);
                } else {
                    eff.need_render = false;
                    skip_save = true;
                }
            }
            AppCommand::ReloadFramePacks => {
                let loaded = reload_frame_packs_in_app(app);
                eff.update_frame_pack = Some(loaded);
            }
            AppCommand::ImportFramePackSheet(pack_id, mode, bytes) => {
                if import_pack_sheet(data_paths(), &pack_id, mode, &bytes).is_ok() {
                    let loaded = reload_frame_packs_in_app(app);
                    eff.update_frame_pack = Some(loaded);
                } else {
                    eff.need_render = false;
                    skip_save = true;
                }
            }
            AppCommand::ImportFramePackCell(pack_id, mode, cell_idx, bytes) => {
                if import_pack_single_cell(data_paths(), &pack_id, mode, cell_idx, &bytes).is_ok() {
                    let loaded = reload_frame_packs_in_app(app);
                    eff.update_frame_pack = Some(loaded);
                } else {
                    eff.need_render = false;
                    skip_save = true;
                }
            }
            AppCommand::ImportFramePackAccessory(pack_id, mode, name, bytes) => {
                if import_pack_accessory(data_paths(), &pack_id, mode, &name, &bytes).is_ok() {
                    let loaded = reload_frame_packs_in_app(app);
                    eff.update_frame_pack = Some(loaded);
                } else {
                    eff.need_render = false;
                    skip_save = true;
                }
            }
            AppCommand::ToggleFramePackAccessory(pack_id, mode, acc_id) => {
                if toggle_pack_accessory(data_paths(), &pack_id, mode, &acc_id).is_ok() {
                    let loaded = reload_frame_packs_in_app(app);
                    eff.update_frame_pack = Some(loaded);
                } else {
                    eff.need_render = false;
                    skip_save = true;
                }
            }
            AppCommand::SetFramePackDeskSmooth(pack_id, smooth) => {
                if set_frame_pack_desk_smooth(data_paths(), &pack_id, smooth).is_ok() {
                    let loaded = reload_frame_packs_in_app(app);
                    eff.update_frame_pack = Some(loaded);
                } else {
                    eff.need_render = false;
                    skip_save = true;
                }
            }
            AppCommand::DeleteFramePackAccessory(pack_id, mode, acc_id) => {
                if delete_pack_accessory(data_paths(), &pack_id, mode, &acc_id).is_ok() {
                    let loaded = reload_frame_packs_in_app(app);
                    eff.update_frame_pack = Some(loaded);
                } else {
                    eff.need_render = false;
                    skip_save = true;
                }
            }
            AppCommand::SetHeadAccessory(acc) => app.cfg.head_accessory = acc,
            AppCommand::SetDeskProp(prop) => app.cfg.desk_prop = prop,
            AppCommand::SetRoamZone(zone) => app.cfg.roam_zone = zone,
            AppCommand::SetLang(lang) => {
                app.cfg.lang = lang;
                eff.tray_tip = Some((app.desk_hwnd, t(app.cfg.lang, Key::AppTitle)));
            }
            AppCommand::ToggleAutoHideFullscreen => {
                app.cfg.auto_hide_fullscreen = !app.cfg.auto_hide_fullscreen;
                if !app.cfg.auto_hide_fullscreen {
                    app.last_fs_check = Instant::now();
                }
            }
            AppCommand::ToggleShowKeyPopups => {
                app.cfg.show_key_popups = !app.cfg.show_key_popups;
            }
            AppCommand::ToggleShowKpmBadge => app.cfg.show_kpm_badge = !app.cfg.show_kpm_badge,
            AppCommand::SetKeyboardTheme(theme) => app.cfg.keyboard_theme = theme,
            AppCommand::SetRgbLedMode(mode) => app.cfg.rgb_led_mode = mode,
            AppCommand::ToggleDeskFlipHorizontal => {
                app.cfg.desk_flip_horizontal = !app.cfg.desk_flip_horizontal;
            }
            AppCommand::ToggleDailyRhythm => {
                app.cfg.daily_rhythm_enabled = !app.cfg.daily_rhythm_enabled;
            }
            AppCommand::ToggleGentleNudge => {
                app.cfg.gentle_nudge_enabled = !app.cfg.gentle_nudge_enabled;
            }
            AppCommand::SetGentleNudgeMinutes(mins) => {
                app.cfg.gentle_nudge_minutes = mins.clamp(15, 180);
            }
            AppCommand::SetHotkey(action, binding) => {
                if let Some(b) = binding {
                    let norm = b.normalized();
                    if !norm.is_valid() {
                        eff.hotkey_status = Some(Key::HotkeyErrNeedModifier);
                        eff.need_render = false;
                        skip_save = true;
                    } else if app.cfg.hotkeys.find_duplicate(action, norm).is_some() {
                        eff.hotkey_status = Some(Key::HotkeyErrDuplicate);
                        eff.need_render = false;
                        skip_save = true;
                    } else {
                        app.cfg.hotkeys.set(action, Some(norm));
                        eff.apply_hotkeys = Some((app.desk_hwnd, app.cfg.hotkeys.clone()));
                        eff.need_render = false;
                    }
                } else {
                    app.cfg.hotkeys.set(action, None);
                    eff.apply_hotkeys = Some((app.desk_hwnd, app.cfg.hotkeys.clone()));
                    eff.need_render = false;
                }
            }
            AppCommand::ResetHotkeys => {
                app.cfg.hotkeys = HotkeyConfig::default();
                eff.apply_hotkeys = Some((app.desk_hwnd, app.cfg.hotkeys.clone()));
                eff.need_render = false;
            }
            AppCommand::SuspendHotkeys => {
                eff.suspend_hotkeys = Some(app.desk_hwnd);
                eff.need_render = false;
                skip_save = true;
            }
            AppCommand::ResumeHotkeys => {
                eff.resume_hotkeys = Some(app.desk_hwnd);
                eff.need_render = false;
                skip_save = true;
            }
            AppCommand::ResetPosition => {
                let pscale = desk_pixel_scale(app.desk_hwnd, &app.cfg);
                let desk_w = (DESK_CANVAS_W * pscale).round().max(1.0) as i32;
                let desk_h = (DESK_CANVAS_H * pscale).round().max(1.0) as i32;
                let (dx, dy) = default_desk_pos(desk_w, desk_h);
                app.desk_x = dx;
                app.desk_y = dy;
                app.cfg.desk_pos = None;
                let hash = compute_display_topology_hash();
                app.cfg.desk_pos_by_display.remove(&hash);
            }
            AppCommand::ToggleFullClickThrough => {
                app.cfg.full_click_through = !app.cfg.full_click_through;
                eff.click_through =
                    Some((app.desk_hwnd, app.roam_hwnd, app.cfg.full_click_through));
            }
            AppCommand::ToggleMuteAllSounds => {
                app.cfg.mute_all_sounds = !app.cfg.mute_all_sounds;
            }
            AppCommand::ToggleLaunchAtLogin => {
                let target = !app.cfg.launch_at_login;
                if set_launch_at_login(target) {
                    app.cfg.launch_at_login = target;
                }
            }
            AppCommand::ToggleAutoUpdateCheck => {
                app.cfg.auto_update_check = !app.cfg.auto_update_check;
            }
            AppCommand::OpenSkinsFolder => {
                eff.open_skins_folder = true;
                eff.need_render = false;
                skip_save = true;
            }
            AppCommand::CreateSkinTemplate => {
                if let Ok((_, created)) = create_skin_template() {
                    if created {
                        eff.balloon = Some((
                            app.desk_hwnd,
                            t(app.cfg.lang, Key::SkinTemplateCreatedTitle),
                            t(app.cfg.lang, Key::SkinTemplateCreatedBody),
                        ));
                    }
                }
                eff.open_skins_folder = true;
                eff.need_render = false;
                skip_save = true;
            }
            AppCommand::ReloadCustomSkins => {
                app.custom_skins = load_custom_skins();
                if let Some(ref active_name) = app.cfg.custom_skin {
                    if !app.custom_skins.iter().any(|(n, _)| n == active_name) {
                        app.cfg.custom_skin = None;
                    }
                }
                eff.invalidate_atlas = true;
            }
            AppCommand::CheckUpdates => {
                eff.spawn_update = Some((app.desk_hwnd.0 as isize, app.cfg.lang));
            }
            AppCommand::Quit => {
                eff.quit = Some(app.desk_hwnd);
                eff.need_render = false;
                return eff;
            }
        }

        app.cfg.sanitize();
        if scale_changed && clamp_desk_pos_in_app(app) && app.cfg.desk_pos.is_some() {
            app.cfg.desk_pos = Some(ScreenPos {
                x: app.desk_x,
                y: app.desk_y,
            });
        }
        if !skip_save {
            save_config(&app.cfg);
        }
        if eff.open_settings.is_none() && settings_ui::active_hwnd().is_some() {
            eff.sync_settings = Some(build_settings_snapshot(app));
        }
        eff
    }

    unsafe fn dispatch_command(cmd: AppCommand) {
        let Some(effects) = try_with_app(|app| apply_command(app, cmd)) else {
            return;
        };
        if let Some(desk_hwnd) = effects.quit {
            if !desk_hwnd.0.is_null() && IsWindow(desk_hwnd).as_bool() {
                let _ = DestroyWindow(desk_hwnd);
            } else {
                PostQuitMessage(0);
            }
            return;
        }
        if let Some((active, hinst, owner, cx, cy)) = effects.laser_toggle {
            if active {
                laser::show(hinst, owner, cx, cy);
            } else {
                laser::hide();
            }
        }
        if effects.invalidate_atlas {
            RENDER_CTX.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(ctx) = guard.as_mut() {
                        ctx.renderer.invalidate_atlas_cache();
                    }
                }
            });
        }
        if let Some(pack_opt) = effects.update_frame_pack {
            RENDER_CTX.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    let ctx = guard.get_or_insert_with(RenderContext::new);
                    ctx.renderer.set_frame_pack(pack_opt);
                    ctx.last_desk_key = None;
                    ctx.last_roam_key = None;
                }
            });
        }
        if let Some((desk, roam, ct)) = effects.click_through {
            set_click_through(desk, ct);
            set_click_through(roam, ct);
        }
        if let Some((hwnd, tip)) = effects.tray_tip {
            update_tray_tip(hwnd, tip);
        }
        if effects.open_skins_folder {
            open_skins_folder();
        }
        if let Some((hwnd, title, body)) = effects.balloon {
            show_tray_balloon(hwnd, title, body);
        }
        if let Some(hwnd) = effects.suspend_hotkeys {
            hotkeys::suspend_all(hwnd);
        }
        if let Some(hwnd) = effects.resume_hotkeys {
            let report = hotkeys::resume_all(hwnd);
            if !report.failed_actions.is_empty() {
                let snap = try_with_app(|app| build_settings_snapshot(app));
                if let Some(snap) = snap {
                    if settings_ui::active_hwnd().is_some() {
                        settings_ui::sync_from_snapshot(&snap);
                        settings_ui::set_hotkey_status(Some(Key::HotkeyErrConflict));
                    }
                }
            }
        }
        if let Some((hwnd, desired)) = effects.apply_hotkeys {
            let report = hotkeys::apply_hotkeys(hwnd, &desired);
            if !report.failed_actions.is_empty() {
                let rolled_snap = try_with_app(|app| {
                    app.cfg.hotkeys = report.effective;
                    app.cfg.sanitize();
                    save_config(&app.cfg);
                    build_settings_snapshot(app)
                });
                if let Some(snap) = rolled_snap {
                    if settings_ui::active_hwnd().is_some() {
                        settings_ui::sync_from_snapshot(&snap);
                        settings_ui::set_hotkey_status(Some(Key::HotkeyErrConflict));
                    }
                }
                return;
            }
        }
        if let Some(key) = effects.hotkey_status {
            if settings_ui::active_hwnd().is_some() {
                settings_ui::set_hotkey_status(Some(key));
            }
        }
        if let Some((hwnd_raw, lang)) = effects.spawn_update {
            updater::spawn_update_check(hwnd_raw, lang, true);
        }
        if let Some((hinst, owner, snap)) = effects.open_settings {
            settings_ui::open_or_focus(hinst, owner, &snap, dispatch_command);
        } else if effects.spawn_update.is_some() {
            if settings_ui::active_hwnd().is_some() {
                if let Some(snap) = try_with_app(|app| build_settings_snapshot(app)) {
                    settings_ui::sync_from_snapshot(&snap);
                }
            }
        } else if let Some(snap) = effects.sync_settings {
            settings_ui::sync_from_snapshot(&snap);
        }
        if effects.need_render {
            tick_and_render_with_force(true);
        }
    }

    fn build_pomo_menu_state(app: &mut AppState) -> PomodoroMenuState {
        let today = local_date_yyyy_mm_dd();
        if app.cfg.sync_pomodoro_stats_date(&today) {
            save_config(&app.cfg);
        }
        PomodoroMenuState {
            phase: app.pomodoro.phase,
            paused: app.pomodoro.is_paused(),
            status_line: app.pomodoro.tray_summary(
                app.cfg.lang,
                app.cfg.pomodoro_completed_today,
                app.cfg.pomodoro_focus_mins_today,
                app.cfg.pomodoro_current_streak,
                app.cfg.pomodoro_best_streak,
            ),
        }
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

    #[allow(clippy::too_many_arguments)]
    unsafe fn open_context_menu(
        owner_hwnd: HWND,
        cfg: &Config,
        roaming: bool,
        music: bool,
        laser_active: bool,
        pomo: &PomodoroMenuState,
        cskins: &[(String, CustomPalette)],
        packs: &[FramePackManifest],
    ) {
        show_context_menu(
            owner_hwnd,
            cfg,
            roaming,
            music,
            laser_active,
            pomo,
            cskins,
            packs,
        );
        let _ = try_with_app(|app| {
            app.kb.wake_action = false;
            app.brain.suppress_roam_wake(0.25);
        });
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
