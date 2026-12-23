// Render loop: batch build/apply and tick orchestration.
// Moved verbatim from main.rs (M4.2b); visibility widened to pub(super).

use super::*;

pub(super) unsafe fn build_render_batch(app: &mut AppState, mut force_render: bool) -> RenderBatch {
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
        let mut rgb_speed = if matches!(frame.pose.desk_sub, DeskSubPose::ListeningMusic { .. }) {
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

pub(super) unsafe fn apply_render_batch(batch: RenderBatch) {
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

pub(super) unsafe fn tick_and_render() {
    tick_and_render_with_force(false);
}

pub(super) unsafe fn tick_and_render_with_force(force_render: bool) {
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
