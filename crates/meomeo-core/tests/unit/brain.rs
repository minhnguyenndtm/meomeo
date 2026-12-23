use super::*;

fn test_env<'a>(rng: &'a mut Rng) -> Env<'a> {
    Env {
        desk_rect: Rect {
            x: 1200.0,
            y: 600.0,
            w: 360.0,
            h: 320.0,
        },
        work_area: Rect {
            x: 0.0,
            y: 0.0,
            w: 1920.0,
            h: 1040.0,
        },
        cursor_pos: (960.0, 540.0),
        cursor_rel: (-420.0, -220.0),
        idle_minutes: 1,
        desk_idle_mode: DeskIdleMode::MusicThenDoze,
        roam_zone: RoamZone::FullScreen,
        roam_window_perching: true,
        petting_enabled: true,
        turbo_typing_enabled: true,
        turbo_typing_kpm_threshold: 200,
        audio: AudioTelemetry::default(),
        audio_reactive_visuals: true,
        audio_beat_sensitivity: BeatSensitivity::Normal,
        suppress_auto_roam: false,
        daily_rhythm_enabled: true,
        gentle_nudge_enabled: true,
        gentle_nudge_minutes: 50,
        pomodoro_off: true,
        scale: 1.0,
        rng,
    }
}

#[test]
fn idle_triggers_leaving_and_key_returns_to_desk() {
    let mut rng = Rng::new(7);
    let mut brain = CatBrain::new();
    let snap_idle = InputSnapshot::default();

    // Advance 61 seconds without input -> should enter Leaving then Roam
    for _ in 0..610 {
        let mut env = test_env(&mut rng);
        brain.tick(0.1, &snap_idle, &mut env);
    }
    assert!(brain.is_roaming_or_transitioning());

    // Plain mouse movement alone must NOT call cat back
    let snap_mouse_only = InputSnapshot {
        mouse_dx: 12.0,
        mouse_dy: -5.0,
        any_activity: true,
        wake_action: false,
        ..Default::default()
    };
    for _ in 0..20 {
        let mut env = test_env(&mut rng);
        brain.tick(0.05, &snap_mouse_only, &mut env);
    }
    assert!(brain.is_roaming_or_transitioning());

    // A key press or click wakes the cat -> Returning -> eventually Desk
    let snap_key = InputSnapshot {
        wake_action: true,
        any_activity: true,
        pressed_count: 1,
        ..Default::default()
    };
    {
        let mut env = test_env(&mut rng);
        brain.tick(0.016, &snap_key, &mut env);
    }
    assert!(matches!(brain.state, BrainState::Returning { .. }));

    for _ in 0..400 {
        let mut env = test_env(&mut rng);
        brain.tick(0.05, &snap_idle, &mut env);
        if matches!(brain.state, BrainState::Desk(_)) {
            break;
        }
    }
    assert!(matches!(brain.state, BrainState::Desk(_)));
}

#[test]
fn walk_targets_stay_inside_work_area() {
    let mut rng = Rng::new(99);
    let mut brain = CatBrain::new();
    for _ in 0..50 {
        let mut env = test_env(&mut rng);
        brain.pick_next_roam_action(&mut env);
        if let BrainState::Roam {
            action: RoamAction::Walk { target_x, target_y },
            ..
        } = brain.state
        {
            assert!(target_x >= env.work_area.x);
            assert!(target_x <= env.work_area.x + env.work_area.w - ROAM_CANVAS_W);
            assert!(target_y >= env.work_area.y);
            assert!(target_y <= env.work_area.y + env.work_area.h - ROAM_CANVAS_H);
        }
    }
}

#[test]
fn hunting_enters_and_exits() {
    let mut rng = Rng::new(11);
    let mut brain = CatBrain::new();
    let fast = InputSnapshot {
        mouse_dx: 90.0,
        mouse_dy: 0.0,
        any_activity: true,
        ..Default::default()
    };
    for _ in 0..40 {
        let mut env = test_env(&mut rng);
        brain.tick(0.016, &fast, &mut env);
    }
    assert!(matches!(brain.state, BrainState::Desk(DeskMode::Hunting)));

    let calm = InputSnapshot::default();
    for _ in 0..120 {
        let mut env = test_env(&mut rng);
        brain.tick(0.016, &calm, &mut env);
    }
    assert!(!matches!(brain.state, BrainState::Desk(DeskMode::Hunting)));
}

#[test]
fn gaze_tracks_cursor_and_clamps_to_unit_range() {
    let mut rng = Rng::new(3);
    let mut brain = CatBrain::new();
    let snap = InputSnapshot::default();
    for _ in 0..40 {
        let mut env = test_env(&mut rng);
        env.cursor_rel = (900.0, -700.0);
        brain.tick(0.016, &snap, &mut env);
    }
    let mut env = test_env(&mut rng);
    env.cursor_rel = (900.0, -700.0);
    let frame = brain.tick(0.016, &snap, &mut env);
    assert!(frame.pose.gaze.0 > 0.9 && frame.pose.gaze.0 <= 1.0);
    assert!(frame.pose.gaze.1 < -0.9 && frame.pose.gaze.1 >= -1.0);
}

#[test]
fn hunting_faces_cursor_side() {
    let mut rng = Rng::new(5);
    let mut brain = CatBrain::new();
    let fast = InputSnapshot {
        mouse_dx: 90.0,
        mouse_dy: 0.0,
        any_activity: true,
        ..Default::default()
    };
    for _ in 0..30 {
        let mut env = test_env(&mut rng);
        env.cursor_rel = (-250.0, 0.0);
        brain.tick(0.016, &fast, &mut env);
    }
    let mut env = test_env(&mut rng);
    env.cursor_rel = (-250.0, 0.0);
    let frame_left = brain.tick(0.016, &fast, &mut env);
    assert_eq!(frame_left.pose.desk_sub, DeskSubPose::Hunting(Facing::Left));

    env.cursor_rel = (250.0, 0.0);
    let frame_right = brain.tick(0.016, &fast, &mut env);
    assert_eq!(
        frame_right.pose.desk_sub,
        DeskSubPose::Hunting(Facing::Right)
    );
}

#[test]
fn typing_uses_both_paws_regardless_of_mouse_move() {
    let mut rng = Rng::new(13);
    let mut brain = CatBrain::new();
    // Press a left-side outer key -> left paw slaps outer, right stays raised
    let left_key = InputSnapshot {
        pressed_count: 1,
        paw_strokes: vec![PawZone::LeftOuter],
        held_left_paw: Some(PawDepth::Outer),
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };
    {
        let mut env = test_env(&mut rng);
        let f1 = brain.tick(0.016, &left_key, &mut env);
        assert_eq!(f1.pose.left_paw_mode, LeftPawMode::SlapOuter);
        assert_eq!(f1.pose.right_paw_mode, RightPawMode::Raised);
    }

    // Wait for hold timer to expire, then press a right-side outer key
    let idle = InputSnapshot::default();
    for _ in 0..10 {
        let mut env = test_env(&mut rng);
        brain.tick(0.016, &idle, &mut env);
    }
    let right_key = InputSnapshot {
        pressed_count: 1,
        paw_strokes: vec![PawZone::RightOuter],
        held_right_paw: Some(PawDepth::Outer),
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };
    let mut env = test_env(&mut rng);
    let f2 = brain.tick(0.016, &right_key, &mut env);
    assert_eq!(f2.pose.left_paw_mode, LeftPawMode::Raised);
    assert_eq!(f2.pose.right_paw_mode, RightPawMode::SlapOuter);

    // Moving mouse while typing left-side inner key keeps left paw on inner keycaps
    let mouse_and_key = InputSnapshot {
        pressed_count: 1,
        paw_strokes: vec![PawZone::LeftInner],
        held_left_paw: Some(PawDepth::Inner),
        mouse_dx: 12.0,
        mouse_dy: 4.0,
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };
    let f3 = brain.tick(0.016, &mouse_and_key, &mut env);
    assert_eq!(f3.pose.left_paw_mode, LeftPawMode::SlapInner);
}

#[test]
fn idle_enters_music_after_ten_seconds_and_exits_on_key_or_hunting() {
    let mut rng = Rng::new(21);
    let mut brain = CatBrain::new();
    let snap_idle = InputSnapshot::default();
    for _ in 0..105 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        brain.tick(0.1, &snap_idle, &mut env);
    }
    assert!(matches!(
        brain.state,
        BrainState::Desk(DeskMode::ListeningMusic)
    ));

    // Key press exits ListeningMusic immediately
    let snap_key = InputSnapshot {
        pressed_count: 1,
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };
    let mut env = test_env(&mut rng);
    env.idle_minutes = 5;
    let frame = brain.tick(0.016, &snap_key, &mut env);
    assert_eq!(frame.pose.desk_sub, DeskSubPose::Typing);
    assert_eq!(frame.bubble, BubbleKind::None);

    // Return to music then trigger Hunting
    for _ in 0..105 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        brain.tick(0.1, &snap_idle, &mut env);
    }
    assert!(brain.is_listening_music());

    let fast = InputSnapshot {
        mouse_dx: 90.0,
        mouse_dy: 0.0,
        any_activity: true,
        ..Default::default()
    };
    for _ in 0..25 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        brain.tick(0.016, &fast, &mut env);
    }
    assert!(matches!(brain.state, BrainState::Desk(DeskMode::Hunting)));
}

#[test]
fn desk_idle_modes_control_music_and_doze_transitions() {
    let snap_idle = InputSnapshot::default();

    // MusicThenDoze: 10s -> Music, 45s -> Dozing
    let mut rng = Rng::new(31);
    let mut b1 = CatBrain::new();
    for _ in 0..460 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        env.desk_idle_mode = DeskIdleMode::MusicThenDoze;
        b1.tick(0.1, &snap_idle, &mut env);
    }
    assert!(matches!(b1.state, BrainState::Desk(DeskMode::Dozing)));

    // MusicOnly: stays ListeningMusic even past 45s
    let mut b2 = CatBrain::new();
    for _ in 0..500 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        env.desk_idle_mode = DeskIdleMode::MusicOnly;
        b2.tick(0.1, &snap_idle, &mut env);
    }
    assert!(matches!(
        b2.state,
        BrainState::Desk(DeskMode::ListeningMusic)
    ));

    // DozeOnly: skips music at 10s, dozes at 25s
    let mut b3 = CatBrain::new();
    for _ in 0..120 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        env.desk_idle_mode = DeskIdleMode::DozeOnly;
        b3.tick(0.1, &snap_idle, &mut env);
    }
    assert!(matches!(b3.state, BrainState::Desk(DeskMode::Idle)));
    for _ in 0..150 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        env.desk_idle_mode = DeskIdleMode::DozeOnly;
        b3.tick(0.1, &snap_idle, &mut env);
    }
    assert!(matches!(b3.state, BrainState::Desk(DeskMode::Dozing)));
}

#[test]
fn manual_music_toggle_enters_and_exits_cleanly() {
    let mut rng = Rng::new(41);
    let mut brain = CatBrain::new();
    brain.toggle_manual_music();
    assert!(brain.is_listening_music());

    // Clicking menu shouldn't immediately cancel during grace window
    let menu_click = InputSnapshot {
        mouse_left_down: true,
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };
    let mut env = test_env(&mut rng);
    let f1 = brain.tick(0.033, &menu_click, &mut env);
    assert!(matches!(
        f1.pose.desk_sub,
        DeskSubPose::ListeningMusic { .. }
    ));

    // Second toggle exits music back to Idle
    brain.toggle_manual_music();
    assert!(!brain.is_listening_music());
    assert!(matches!(brain.state, BrainState::Desk(DeskMode::Idle)));
}

#[test]
fn clamp_window_pos_keeps_window_visible_on_primary_and_negative_monitors() {
    let primary = Rect {
        x: 0.0,
        y: 0.0,
        w: 1920.0,
        h: 1040.0,
    };
    assert_eq!(primary.clamp_window_pos(2400, 900, 360, 320), (1560, 720));
    assert_eq!(primary.clamp_window_pos(-120, -40, 360, 320), (0, 0));
    assert_eq!(primary.clamp_window_pos(800, 400, 360, 320), (800, 400));

    // Secondary monitor to the left of primary (negative coordinates)
    let left_mon = Rect {
        x: -1920.0,
        y: 0.0,
        w: 1920.0,
        h: 1040.0,
    };
    assert_eq!(
        left_mon.clamp_window_pos(-2100, 200, 360, 320),
        (-1920, 200)
    );
    assert_eq!(left_mon.clamp_window_pos(-100, 900, 360, 320), (-360, 720));

    // Window larger than work area falls back to top-left
    let tiny = Rect {
        x: 100.0,
        y: 50.0,
        w: 200.0,
        h: 200.0,
    };
    assert_eq!(tiny.clamp_window_pos(500, 500, 360, 320), (100, 50));
}

#[test]
fn taskbar_edge_roam_stays_on_bottom_band() {
    let mut rng = Rng::new(77);
    let mut brain = CatBrain::new();
    for _ in 0..40 {
        let mut env = test_env(&mut rng);
        env.roam_zone = RoamZone::TaskbarEdge;
        brain.pick_next_roam_action(&mut env);
        if let BrainState::Roam {
            action: RoamAction::Walk { target_y, .. },
            ..
        } = brain.state
        {
            let expected_y = env.work_area.y + env.work_area.h - ROAM_CANVAS_H;
            assert!((target_y - expected_y).abs() < 1e-3);
        }
    }
}

#[test]
fn desk_petting_shows_heart_bubble() {
    let mut rng = Rng::new(88);
    let mut brain = CatBrain::new();
    brain.on_desk_petted();
    let mut env = test_env(&mut rng);
    let frame = brain.tick(0.016, &InputSnapshot::default(), &mut env);
    assert_eq!(frame.bubble, BubbleKind::Heart);
    assert!(frame.high_activity);
}

#[test]
fn system_audio_triggers_listening_music_and_suppress_roam_blocks_leaving() {
    let mut rng = Rng::new(91);
    let mut brain = CatBrain::new();
    let snap_idle = InputSnapshot::default();

    // System audio active -> enters ListeningMusic within 2s, and suppress_auto_roam prevents leaving
    for _ in 0..700 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 1;
        env.audio = AudioTelemetry {
            is_active: true,
            smtc_playing: false,
            peak_level: 0.25,
            source_kind: crate::audio::AudioSourceKind::PeakMeter,
            seq: 1,
        };
        env.suppress_auto_roam = true;
        brain.tick(0.1, &snap_idle, &mut env);
    }
    assert!(matches!(
        brain.state,
        BrainState::Desk(DeskMode::ListeningMusic)
    ));

    // Audio stops -> returns to Idle when below 10s idle threshold
    brain.desk_action_idle_s = 0.0;
    let mut env = test_env(&mut rng);
    env.audio = AudioTelemetry::default();
    env.suppress_auto_roam = true;
    brain.tick(0.033, &snap_idle, &mut env);
    assert!(matches!(brain.state, BrainState::Desk(DeskMode::Idle)));
}

#[test]
fn taskbar_edge_clamps_drag_to_bottom_work_area() {
    let mut rng = Rng::new(105);
    let mut brain = CatBrain::new();
    {
        let mut env = test_env(&mut rng);
        env.roam_zone = RoamZone::TaskbarEdge;
        brain.send_roaming(&mut env);
        for _ in 0..20 {
            brain.tick(0.05, &InputSnapshot::default(), &mut env);
        }
    }
    let mut env = test_env(&mut rng);
    env.roam_zone = RoamZone::TaskbarEdge;
    brain.start_drag_roam();
    brain.move_drag_roam(-500.0, 10.0, &env);
    let frame = brain.tick(0.016, &InputSnapshot::default(), &mut env);
    let expected_y = env.work_area.y + env.work_area.h - ROAM_CANVAS_H;
    assert!((frame.roam_pos.0 - env.work_area.x).abs() < 1e-3);
    assert!((frame.roam_pos.1 - expected_y).abs() < 1e-3);
}

#[test]
fn reactive_visuals_disabled_zeroes_audio_pose_fields() {
    let mut rng = Rng::new(111);
    let mut brain = CatBrain::new();
    brain.toggle_manual_music();
    let snap = InputSnapshot::default();
    let mut env = test_env(&mut rng);
    env.audio = AudioTelemetry {
        is_active: true,
        smtc_playing: true,
        peak_level: 0.9,
        source_kind: crate::audio::AudioSourceKind::SmtcMedia,
        seq: 1,
    };
    env.audio_reactive_visuals = false;
    let frame = brain.tick(0.033, &snap, &mut env);
    assert_eq!(frame.pose.audio_energy, 0.0);
    assert_eq!(frame.pose.audio_beat_pulse, 0.0);
    assert_eq!(frame.bubble, BubbleKind::MusicNote);
}

#[test]
fn turbo_typing_activates_after_four_seconds_and_uses_hysteresis() {
    let mut rng = Rng::new(201);
    let mut brain = CatBrain::new();
    let high_snap = InputSnapshot {
        kpm: 210,
        had_keystroke: true,
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };

    // Below 4.0s -> not turbo yet
    for _ in 0..35 {
        let mut env = test_env(&mut rng);
        let f = brain.tick(0.1, &high_snap, &mut env);
        assert!(!f.pose.turbo_typing);
    }

    // Cross 4.0s -> turbo activates
    let mut active = false;
    for _ in 0..10 {
        let mut env = test_env(&mut rng);
        let f = brain.tick(0.1, &high_snap, &mut env);
        if f.pose.turbo_typing {
            active = true;
            break;
        }
    }
    assert!(active);

    // Drop KPM to 170 (>= 150 hysteresis floor) with ongoing keystrokes -> stays active
    let mid_snap = InputSnapshot {
        kpm: 170,
        had_keystroke: true,
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };
    let mut env = test_env(&mut rng);
    let f_mid = brain.tick(0.1, &mid_snap, &mut env);
    assert!(f_mid.pose.turbo_typing);

    // Drop KPM below 150 -> turns off
    let low_snap = InputSnapshot {
        kpm: 140,
        had_keystroke: true,
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };
    let f_low = brain.tick(0.1, &low_snap, &mut env);
    assert!(!f_low.pose.turbo_typing);

    // Re-enable and verify idle > 2.0s turns off
    for _ in 0..45 {
        let mut env = test_env(&mut rng);
        brain.tick(0.1, &high_snap, &mut env);
    }
    assert!(brain.turbo_active);
    let idle_snap = InputSnapshot {
        kpm: 210,
        ..Default::default()
    };
    for _ in 0..22 {
        let mut env = test_env(&mut rng);
        brain.tick(0.1, &idle_snap, &mut env);
    }
    assert!(!brain.turbo_active);
}

#[test]
fn window_perching_selects_valid_surface_and_exits_when_window_moves_or_vanishes() {
    let mut rng = Rng::new(301);
    let mut brain = CatBrain::new();
    let surf = PerchSurface {
        id: 42,
        left: 300,
        right: 900,
        top: 400,
    };
    brain.sync_perch_surfaces(&[surf]);

    let mut entered_perch = false;
    for _ in 0..40 {
        let mut env = test_env(&mut rng);
        brain.pick_next_roam_action(&mut env);
        if matches!(
            brain.state,
            BrainState::Roam {
                action: RoamAction::MovingToPerch { perch_id: 42, .. },
                ..
            }
        ) {
            entered_perch = true;
            break;
        }
    }
    assert!(entered_perch);

    // Force directly into Perched and verify sync_perch_surfaces reactions
    brain.state = BrainState::Roam {
        action: RoamAction::Perched {
            perch_id: 42,
            anchor_x: 600.0,
            anchor_y: 400.0,
            sub_action: PerchSubAction::Sit,
            remaining: 8.0,
        },
        remaining: 8.0,
    };

    // Small jitter <= 12px keeps perch
    brain.sync_perch_surfaces(&[PerchSurface {
        id: 42,
        left: 300,
        right: 900,
        top: 408,
    }]);
    assert!(matches!(
        brain.state,
        BrainState::Roam {
            action: RoamAction::Perched { .. },
            ..
        }
    ));

    // Vertical move > 12px breaks perch
    brain.sync_perch_surfaces(&[PerchSurface {
        id: 42,
        left: 300,
        right: 900,
        top: 460,
    }]);
    assert!(!matches!(
        brain.state,
        BrainState::Roam {
            action: RoamAction::Perched { .. },
            ..
        }
    ));

    // Horizontal slide out of bounds breaks perch
    brain.state = BrainState::Roam {
        action: RoamAction::Perched {
            perch_id: 42,
            anchor_x: 600.0,
            anchor_y: 400.0,
            sub_action: PerchSubAction::Loaf,
            remaining: 8.0,
        },
        remaining: 8.0,
    };
    brain.sync_perch_surfaces(&[PerchSurface {
        id: 42,
        left: 700,
        right: 1200,
        top: 400,
    }]);
    assert!(!matches!(
        brain.state,
        BrainState::Roam {
            action: RoamAction::Perched { .. },
            ..
        }
    ));

    // Missing surface breaks perch
    brain.state = BrainState::Roam {
        action: RoamAction::Perched {
            perch_id: 42,
            anchor_x: 600.0,
            anchor_y: 400.0,
            sub_action: PerchSubAction::Sleep,
            remaining: 8.0,
        },
        remaining: 8.0,
    };
    brain.sync_perch_surfaces(&[]);
    assert!(!matches!(
        brain.state,
        BrainState::Roam {
            action: RoamAction::Perched { .. },
            ..
        }
    ));
}

#[test]
fn laser_pointer_leaves_desk_chases_pounces_and_stops_cleanly() {
    let mut rng = Rng::new(401);
    let mut brain = CatBrain::new();
    let snap_idle = InputSnapshot::default();

    {
        let mut env = test_env(&mut rng);
        env.cursor_pos = (600.0, 500.0);
        brain.set_laser_active(true, &mut env);
    }
    assert!(brain.is_laser_active());
    assert!(matches!(brain.state, BrainState::Leaving { .. }));

    // Finish Leaving -> enters ChaseLaser
    for _ in 0..40 {
        let mut env = test_env(&mut rng);
        env.cursor_pos = (400.0, 500.0);
        brain.update_laser_pos(env.cursor_pos);
        brain.tick(0.05, &snap_idle, &mut env);
        if matches!(
            brain.state,
            BrainState::Roam {
                action: RoamAction::ChaseLaser,
                ..
            }
        ) {
            break;
        }
    }
    assert!(matches!(
        brain.state,
        BrainState::Roam {
            action: RoamAction::ChaseLaser,
            ..
        }
    ));

    // Run toward laser until distance < 55px triggers Pounce
    let mut saw_pounce = false;
    for _ in 0..160 {
        let mut env = test_env(&mut rng);
        env.cursor_pos = (400.0, 500.0);
        brain.update_laser_pos(env.cursor_pos);
        let f = brain.tick(0.033, &snap_idle, &mut env);
        if matches!(f.pose.roam_sub, RoamSubPose::Pounce) {
            saw_pounce = true;
            break;
        }
    }
    assert!(saw_pounce);

    // Turn off laser -> exits cleanly to Sit
    {
        let mut env = test_env(&mut rng);
        brain.set_laser_active(false, &mut env);
    }
    assert!(!brain.is_laser_active());
    assert!(matches!(
        brain.state,
        BrainState::Roam {
            action: RoamAction::Sit,
            ..
        }
    ));
}

#[test]
fn desk_cursor_petting_triggers_intensity_and_heart() {
    let mut rng = Rng::new(501);
    let mut brain = CatBrain::new();
    let snap = InputSnapshot::default();

    // Sweep cursor back and forth over desk cat head hitbox (x: 1314..1446, y: 696..796)
    let mut peak = 0.0f32;
    let mut saw_heart = false;
    for i in 0..40 {
        let mut env = test_env(&mut rng);
        let offset = if i % 2 == 0 { 12.0 } else { -12.0 };
        env.cursor_pos = (1380.0 + offset, 740.0);
        let f = brain.tick(0.02, &snap, &mut env);
        peak = peak.max(f.pose.petted_intensity);
        if f.bubble == BubbleKind::Heart {
            saw_heart = true;
        }
    }
    assert!(peak > 0.35, "expected petting intensity > 0.35, got {peak}");
    assert!(saw_heart);
}

#[test]
fn left_and_right_keys_activate_only_matching_paw_even_on_quick_tap() {
    use crate::input::{InputEvent, KeyboardState};

    let mut rng = Rng::new(601);
    let mut brain = CatBrain::new();
    let mut kb = KeyboardState::default();

    // Quick tap on left inner key 'E' (KeyDown + KeyUp within one tick)
    kb.push_event(InputEvent::KeyDown {
        scan: 0x12,
        vk: b'E' as u16,
        extended: false,
    });
    kb.push_event(InputEvent::KeyUp {
        scan: 0x12,
        vk: b'E' as u16,
        extended: false,
    });
    let snap_left = kb.take_snapshot();
    let mut env = test_env(&mut rng);
    let f_left = brain.tick(0.016, &snap_left, &mut env);
    assert_eq!(f_left.pose.left_paw_mode, LeftPawMode::SlapInner);
    assert_eq!(f_left.pose.right_paw_mode, RightPawMode::Raised);

    // Let hold timer expire
    for _ in 0..10 {
        let mut env = test_env(&mut rng);
        brain.tick(0.016, &InputSnapshot::default(), &mut env);
    }

    // Quick tap on right outer key 'Home' (POLL_CHORD_KEYS style)
    kb.push_event(InputEvent::KeyDown {
        scan: 0x47,
        vk: 0x24,
        extended: true,
    });
    kb.push_event(InputEvent::KeyUp {
        scan: 0x47,
        vk: 0x24,
        extended: true,
    });
    let snap_right = kb.take_snapshot();
    let mut env = test_env(&mut rng);
    let f_right = brain.tick(0.016, &snap_right, &mut env);
    assert_eq!(f_right.pose.left_paw_mode, LeftPawMode::Raised);
    assert_eq!(f_right.pose.right_paw_mode, RightPawMode::SlapOuter);
}

#[test]
fn space_alternates_evenly_and_prefers_longer_resting_paw() {
    use crate::input::{InputEvent, KeyboardState};

    let mut rng = Rng::new(602);
    let mut brain = CatBrain::new();
    let mut kb = KeyboardState::default();

    let mut left_hits = 0usize;
    let mut right_hits = 0usize;
    for _ in 0..10 {
        kb.push_event(InputEvent::KeyDown {
            scan: 0x39,
            vk: 0x20,
            extended: false,
        });
        kb.push_event(InputEvent::KeyUp {
            scan: 0x39,
            vk: 0x20,
            extended: false,
        });
        let snap = kb.take_snapshot();
        let mut env = test_env(&mut rng);
        let f = brain.tick(0.016, &snap, &mut env);
        match (f.pose.left_paw_mode, f.pose.right_paw_mode) {
            (LeftPawMode::SlapInner, RightPawMode::Raised) => left_hits += 1,
            (LeftPawMode::Raised, RightPawMode::SlapInner) => right_hits += 1,
            other => panic!("unexpected paw modes on Space tap: {other:?}"),
        }
        for _ in 0..10 {
            let mut env = test_env(&mut rng);
            brain.tick(0.016, &InputSnapshot::default(), &mut env);
        }
    }
    assert_eq!(left_hits, 5);
    assert_eq!(right_hits, 5);

    // Hold Space across several ticks -> stays on the same chosen paw without flip-flopping
    kb.push_event(InputEvent::KeyDown {
        scan: 0x39,
        vk: 0x20,
        extended: false,
    });
    let first_snap = kb.take_snapshot();
    let mut env = test_env(&mut rng);
    let first = brain.tick(0.016, &first_snap, &mut env);
    let held_is_left = first.pose.left_paw_mode == LeftPawMode::SlapInner;
    for _ in 0..5 {
        let hold_snap = kb.take_snapshot();
        let mut env = test_env(&mut rng);
        let f = brain.tick(0.016, &hold_snap, &mut env);
        if held_is_left {
            assert_eq!(f.pose.left_paw_mode, LeftPawMode::SlapInner);
            assert_eq!(f.pose.right_paw_mode, RightPawMode::Raised);
        } else {
            assert_eq!(f.pose.left_paw_mode, LeftPawMode::Raised);
            assert_eq!(f.pose.right_paw_mode, RightPawMode::SlapInner);
        }
    }
    kb.push_event(InputEvent::KeyUp {
        scan: 0x39,
        vk: 0x20,
        extended: false,
    });
    let _ = kb.take_snapshot();
    for _ in 0..10 {
        let mut env = test_env(&mut rng);
        brain.tick(0.016, &InputSnapshot::default(), &mut env);
    }

    // After a left-side burst, Space chooses the longer-resting right paw
    kb.push_event(InputEvent::KeyDown {
        scan: 0x1E,
        vk: b'A' as u16,
        extended: false,
    });
    kb.push_event(InputEvent::KeyUp {
        scan: 0x1E,
        vk: b'A' as u16,
        extended: false,
    });
    let burst_snap = kb.take_snapshot();
    {
        let mut env = test_env(&mut rng);
        brain.tick(0.016, &burst_snap, &mut env);
    }
    for _ in 0..10 {
        let mut env = test_env(&mut rng);
        brain.tick(0.016, &InputSnapshot::default(), &mut env);
    }

    kb.push_event(InputEvent::KeyDown {
        scan: 0x39,
        vk: 0x20,
        extended: false,
    });
    kb.push_event(InputEvent::KeyUp {
        scan: 0x39,
        vk: 0x20,
        extended: false,
    });
    let space_after_left = kb.take_snapshot();
    let mut env = test_env(&mut rng);
    let f_after = brain.tick(0.016, &space_after_left, &mut env);
    assert_eq!(f_after.pose.left_paw_mode, LeftPawMode::Raised);
    assert_eq!(f_after.pose.right_paw_mode, RightPawMode::SlapInner);
}

#[test]
fn simultaneous_two_side_chord_activates_both_paws_independently() {
    use crate::input::{InputEvent, KeyboardState};

    let mut rng = Rng::new(603);
    let mut brain = CatBrain::new();
    let mut kb = KeyboardState::default();

    // Hold LeftControl + tap 'K' (RightInner) in the same frame
    kb.push_event(InputEvent::KeyDown {
        scan: 0x1D,
        vk: 0xA2,
        extended: false,
    });
    kb.push_event(InputEvent::KeyDown {
        scan: 0x25,
        vk: b'K' as u16,
        extended: false,
    });
    let snap1 = kb.take_snapshot();
    let mut env = test_env(&mut rng);
    let f1 = brain.tick(0.016, &snap1, &mut env);
    assert_eq!(f1.pose.left_paw_mode, LeftPawMode::SlapOuter);
    assert_eq!(f1.pose.right_paw_mode, RightPawMode::SlapInner);

    // Release 'K' while LeftControl stays held -> right paw raises after cooldown, left stays down
    kb.push_event(InputEvent::KeyUp {
        scan: 0x25,
        vk: b'K' as u16,
        extended: false,
    });
    for _ in 0..10 {
        let snap = kb.take_snapshot();
        let mut env = test_env(&mut rng);
        brain.tick(0.016, &snap, &mut env);
    }
    let snap2 = kb.take_snapshot();
    let mut env = test_env(&mut rng);
    let f2 = brain.tick(0.016, &snap2, &mut env);
    assert_eq!(f2.pose.left_paw_mode, LeftPawMode::SlapOuter);
    assert_eq!(f2.pose.right_paw_mode, RightPawMode::Raised);
}

#[test]
fn left_and_right_paws_have_identical_hold_and_raise_timing() {
    fn count_slap_ticks(zone: PawZone) -> usize {
        let mut rng = Rng::new(604);
        let mut brain = CatBrain::new();
        let tap = InputSnapshot {
            paw_strokes: vec![zone],
            any_activity: true,
            wake_action: true,
            ..Default::default()
        };
        let mut env = test_env(&mut rng);
        let f0 = brain.tick(0.016, &tap, &mut env);
        let mut ticks = 0usize;
        if f0.pose.left_paw_mode != LeftPawMode::Raised
            || f0.pose.right_paw_mode != RightPawMode::Raised
        {
            ticks += 1;
        }
        for _ in 0..30 {
            let mut env = test_env(&mut rng);
            let f = brain.tick(0.016, &InputSnapshot::default(), &mut env);
            if f.pose.left_paw_mode != LeftPawMode::Raised
                || f.pose.right_paw_mode != RightPawMode::Raised
            {
                ticks += 1;
            } else {
                break;
            }
        }
        ticks
    }

    let lo = count_slap_ticks(PawZone::LeftOuter);
    let ro = count_slap_ticks(PawZone::RightOuter);
    let li = count_slap_ticks(PawZone::LeftInner);
    let ri = count_slap_ticks(PawZone::RightInner);
    assert!(lo > 0);
    assert_eq!(lo, ro);
    assert_eq!(lo, li);
    assert_eq!(li, ri);
}

#[test]
fn paw_slap_passes_through_mid_before_raising() {
    let mut rng = Rng::new(605);
    let mut brain = CatBrain::new();
    let tap = InputSnapshot {
        paw_strokes: vec![PawZone::LeftOuter, PawZone::RightInner],
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };
    let mut env = test_env(&mut rng);
    let f0 = brain.tick(0.016, &tap, &mut env);
    assert_eq!(f0.pose.left_paw_mode, LeftPawMode::SlapOuter);
    assert_eq!(f0.pose.right_paw_mode, RightPawMode::SlapInner);

    let mut saw_mid = false;
    let mut saw_raised = false;
    for _ in 0..15 {
        let mut env = test_env(&mut rng);
        let f = brain.tick(0.016, &InputSnapshot::default(), &mut env);
        if f.pose.left_paw_mode == LeftPawMode::Mid && f.pose.right_paw_mode == RightPawMode::Mid {
            saw_mid = true;
        }
        if f.pose.left_paw_mode == LeftPawMode::Raised
            && f.pose.right_paw_mode == RightPawMode::Raised
        {
            saw_raised = true;
            break;
        }
    }
    assert!(saw_mid, "expected symmetrical Mid transition frame");
    assert!(saw_raised, "expected paws to return to Raised");
}

#[test]
fn reactive_flash_spikes_on_keystroke_and_decays_to_zero() {
    let mut rng = Rng::new(777);
    let mut brain = CatBrain::new();
    let tap = InputSnapshot {
        had_keystroke: true,
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };
    let mut env = test_env(&mut rng);
    let f0 = brain.tick(0.016, &tap, &mut env);
    assert!((f0.pose.reactive_flash - 1.0).abs() < 1e-4);

    let mut last_flash = f0.pose.reactive_flash;
    for _ in 0..20 {
        let mut env = test_env(&mut rng);
        let f = brain.tick(0.03, &InputSnapshot::default(), &mut env);
        last_flash = f.pose.reactive_flash;
    }
    assert!(last_flash < 1e-4);
}

#[test]
fn test_reactive_flash_trigger_and_decay() {
    let mut rng = Rng::new(901);
    let mut brain = CatBrain::new();
    let tap = InputSnapshot {
        had_keystroke: true,
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };
    let mut env = test_env(&mut rng);
    let first = brain.tick(0.016, &tap, &mut env);
    assert!((first.pose.reactive_flash - 1.0).abs() < 1e-4);

    let mut prev = first.pose.reactive_flash;
    for _ in 0..60 {
        let mut env = test_env(&mut rng);
        let f = brain.tick(0.016, &InputSnapshot::default(), &mut env);
        let cur = f.pose.reactive_flash;
        assert!(cur.is_finite() && (0.0..=1.0).contains(&cur));
        assert!(cur <= prev + 1e-6);
        prev = cur;
    }
    assert!(prev <= 1e-4);
}

#[test]
fn test_desk_flip_inverts_gaze_and_hunting() {
    let mut rng = Rng::new(902);
    let mut brain = CatBrain::new();
    let mut env = test_env(&mut rng);
    let right_cursor = (env.desk_rect.x + 420.0, env.desk_rect.y + 160.0);
    env.cursor_pos = right_cursor;
    env.cursor_rel = (240.0, 0.0);
    let shake = InputSnapshot {
        mouse_dx: 90.0,
        mouse_dy: 0.0,
        any_activity: true,
        ..Default::default()
    };
    let mut frame = brain.tick(0.016, &shake, &mut env);
    for _ in 0..25 {
        let mut env = test_env(&mut rng);
        env.cursor_pos = right_cursor;
        env.cursor_rel = (240.0, 0.0);
        frame = brain.tick(0.016, &shake, &mut env);
    }
    assert_eq!(frame.pose.desk_sub, DeskSubPose::Hunting(Facing::Right));
    assert!(frame.pose.gaze.0 > 0.1);

    let flipped_pose = frame.pose.for_desk_render(true);
    assert_eq!(flipped_pose.desk_sub, DeskSubPose::Hunting(Facing::Left));
    assert!(flipped_pose.gaze.0 < -0.1);
    assert!((flipped_pose.gaze.0 + frame.pose.gaze.0).abs() < 1e-6);
}

#[test]
fn test_toggle_laser_from_desk_transitions_roam() {
    let mut rng = Rng::new(903);
    let mut brain = CatBrain::new();
    assert!(matches!(brain.state, BrainState::Desk(_)));

    let mut env = test_env(&mut rng);
    brain.set_laser_active(true, &mut env);
    assert!(brain.is_laser_active());
    assert!(matches!(brain.state, BrainState::Leaving { .. }));

    for _ in 0..45 {
        let mut env = test_env(&mut rng);
        let _ = brain.tick(0.016, &InputSnapshot::default(), &mut env);
    }
    assert!(matches!(
        brain.state,
        BrainState::Roam {
            action: RoamAction::ChaseLaser,
            ..
        }
    ));
}

#[test]
fn daily_rhythm_morning_stretch() {
    let mut rng = Rng::new(950);
    let mut brain = CatBrain::new();
    brain.set_local_date_and_hour("2026-12-09", 8);

    let snap_idle = InputSnapshot::default();
    let mut env = test_env(&mut rng);
    env.idle_minutes = 5;
    let f0 = brain.tick(0.05, &snap_idle, &mut env);
    assert!(matches!(
        f0.pose.desk_sub,
        DeskSubPose::MorningStretch { .. }
    ));

    // Finishes naturally after 2.4s
    for _ in 0..30 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        brain.tick(0.1, &snap_idle, &mut env);
    }
    assert!(matches!(brain.state, BrainState::Desk(DeskMode::Idle)));

    // Does not repeat on same day
    let mut env = test_env(&mut rng);
    env.idle_minutes = 5;
    let f_again = brain.tick(0.1, &snap_idle, &mut env);
    assert!(!matches!(
        f_again.pose.desk_sub,
        DeskSubPose::MorningStretch { .. }
    ));

    // New day morning stretch is cancelled immediately on keystroke
    brain.set_local_date_and_hour("2026-12-10", 8);
    let mut env = test_env(&mut rng);
    env.idle_minutes = 5;
    let f_next = brain.tick(0.05, &snap_idle, &mut env);
    assert!(matches!(
        f_next.pose.desk_sub,
        DeskSubPose::MorningStretch { .. }
    ));

    let snap_key = InputSnapshot {
        pressed_count: 1,
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };
    let mut env = test_env(&mut rng);
    env.idle_minutes = 5;
    let f_cancel = brain.tick(0.016, &snap_key, &mut env);
    assert_eq!(f_cancel.pose.desk_sub, DeskSubPose::Typing);
}

#[test]
fn daily_rhythm_late_night_yawn_and_doze() {
    let mut rng = Rng::new(951);
    let snap_idle = InputSnapshot::default();

    // Late night at 23:00 with DozeOnly: enters Yawn around 4s and Dozing around 15s (shorter than 25s)
    let mut brain = CatBrain::new();
    brain.set_local_date_and_hour("2026-12-09", 23);
    let mut saw_yawn = false;
    for _ in 0..160 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        env.desk_idle_mode = DeskIdleMode::DozeOnly;
        let f = brain.tick(0.1, &snap_idle, &mut env);
        if matches!(f.pose.desk_sub, DeskSubPose::Yawn { .. }) {
            saw_yawn = true;
        }
    }
    assert!(saw_yawn, "expected late-night yawn before dozing");
    assert!(matches!(brain.state, BrainState::Desk(DeskMode::Dozing)));

    // Late night at 02:00 during Pomodoro Focus (suppress_auto_roam = true): must NOT enter Dozing
    let mut focus_brain = CatBrain::new();
    focus_brain.set_local_date_and_hour("2026-12-10", 2);
    for _ in 0..300 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        env.desk_idle_mode = DeskIdleMode::DozeOnly;
        env.suppress_auto_roam = true;
        focus_brain.tick(0.1, &snap_idle, &mut env);
    }
    assert!(!matches!(
        focus_brain.state,
        BrainState::Desk(DeskMode::Dozing)
    ));
}

#[test]
fn gentle_nudge_trigger_and_reset() {
    let mut rng = Rng::new(952);
    let mut brain = CatBrain::new();
    let snap_work = InputSnapshot {
        had_keystroke: true,
        pressed_count: 1,
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };

    // Work 15 minutes (15 * 60 = 900s) -> triggers Gentle Nudge
    let mut triggered = false;
    for _ in 0..9050 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        env.gentle_nudge_minutes = 15;
        env.pomodoro_off = true;
        let f = brain.tick(0.1, &snap_work, &mut env);
        if f.bubble == BubbleKind::WaterDrop && f.pose.nudge_pulse > 0.0 {
            triggered = true;
            break;
        }
    }
    assert!(triggered, "expected WaterDrop + nudge_pulse after 15 min");

    // Wait 12.5s -> nudge expires
    for _ in 0..130 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        env.gentle_nudge_minutes = 15;
        env.pomodoro_off = true;
        let _ = brain.tick(0.1, &snap_work, &mut env);
    }
    let mut env = test_env(&mut rng);
    env.idle_minutes = 5;
    env.gentle_nudge_minutes = 15;
    env.pomodoro_off = true;
    let f_after = brain.tick(0.1, &snap_work, &mut env);
    assert_ne!(f_after.bubble, BubbleKind::WaterDrop);
    assert!((f_after.pose.nudge_pulse - 0.0).abs() < 1e-6);

    // Accumulate 10 minutes then rest >= 120s -> counter resets (won't trigger after 6 more min)
    for _ in 0..6000 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 10;
        env.gentle_nudge_minutes = 15;
        brain.tick(0.1, &snap_work, &mut env);
    }
    let snap_idle = InputSnapshot::default();
    for _ in 0..1250 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 10;
        env.gentle_nudge_minutes = 15;
        brain.tick(0.1, &snap_idle, &mut env);
    }
    for _ in 0..3600 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 10;
        env.gentle_nudge_minutes = 15;
        let f = brain.tick(0.1, &snap_work, &mut env);
        assert_ne!(f.bubble, BubbleKind::WaterDrop);
    }

    // When Pomodoro is active (pomodoro_off = false), Gentle Nudge must NOT trigger
    let mut pomo_brain = CatBrain::new();
    for _ in 0..9500 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        env.gentle_nudge_minutes = 15;
        env.pomodoro_off = false;
        let f = pomo_brain.tick(0.1, &snap_work, &mut env);
        assert_ne!(f.bubble, BubbleKind::WaterDrop);
    }
}

#[test]
fn send_roaming_grace_ignores_trigger_wake_action_then_allows_return() {
    let mut rng = Rng::new(71);
    let mut brain = CatBrain::new();
    let mut env = test_env(&mut rng);
    brain.send_roaming(&mut env);
    assert!(matches!(brain.state, BrainState::Leaving { .. }));

    let snap_wake = InputSnapshot {
        wake_action: true,
        any_activity: true,
        ..InputSnapshot::default()
    };
    brain.tick(0.05, &snap_wake, &mut env);
    assert!(matches!(brain.state, BrainState::Leaving { .. }));

    let snap_idle = InputSnapshot::default();
    for _ in 0..20 {
        brain.tick(0.05, &snap_idle, &mut env);
    }
    assert!(matches!(brain.state, BrainState::Roam { .. }));

    brain.tick(0.05, &snap_wake, &mut env);
    assert!(matches!(brain.state, BrainState::Returning { .. }));
}

#[test]
fn dragged_roam_ignores_wake_action() {
    let mut rng = Rng::new(72);
    let mut brain = CatBrain::new();
    let mut env = test_env(&mut rng);
    brain.send_roaming(&mut env);
    for _ in 0..20 {
        brain.tick(0.05, &InputSnapshot::default(), &mut env);
    }
    brain.start_drag_roam();
    let snap_wake = InputSnapshot {
        wake_action: true,
        mouse_left_down: true,
        any_activity: true,
        ..InputSnapshot::default()
    };
    brain.tick(0.05, &snap_wake, &mut env);
    assert!(matches!(
        brain.state,
        BrainState::Roam {
            action: RoamAction::Dragged,
            ..
        }
    ));
}

#[test]
fn stopping_laser_keeps_cat_in_roam_despite_esc_wake_action() {
    let mut rng = Rng::new(73);
    let mut brain = CatBrain::new();
    let mut env = test_env(&mut rng);
    brain.set_laser_active(true, &mut env);
    for _ in 0..20 {
        brain.tick(0.05, &InputSnapshot::default(), &mut env);
    }
    brain.set_laser_active(false, &mut env);
    let snap_esc = InputSnapshot {
        wake_action: true,
        any_activity: true,
        ..InputSnapshot::default()
    };
    brain.tick(0.016, &snap_esc, &mut env);
    assert!(matches!(
        brain.state,
        BrainState::Roam {
            action: RoamAction::Sit,
            ..
        }
    ));
}

#[test]
fn active_system_audio_blocks_auto_roam() {
    let mut rng = Rng::new(74);
    let mut brain = CatBrain::new();
    let snap_idle = InputSnapshot::default();
    for _ in 0..700 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 1;
        env.suppress_auto_roam = false;
        env.audio = AudioTelemetry {
            is_active: true,
            smtc_playing: false,
            peak_level: 0.25,
            source_kind: crate::audio::AudioSourceKind::PeakMeter,
            seq: 1,
        };
        brain.tick(0.1, &snap_idle, &mut env);
    }
    assert!(matches!(
        brain.state,
        BrainState::Desk(DeskMode::ListeningMusic)
    ));
}

#[test]
fn gentle_nudge_waterdrop_overrides_music_note_and_keeps_listening() {
    let mut rng = Rng::new(953);
    let mut brain = CatBrain::new();
    let snap_work = InputSnapshot {
        had_keystroke: true,
        pressed_count: 1,
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };
    let snap_idle = InputSnapshot::default();

    // Work 14m55s (895s < 900s), then toggle ListeningMusic before nudge fires
    for _ in 0..8950 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        env.gentle_nudge_minutes = 15;
        env.pomodoro_off = true;
        brain.tick(0.1, &snap_work, &mut env);
    }
    brain.toggle_manual_music();
    let mut env = test_env(&mut rng);
    env.idle_minutes = 5;
    env.gentle_nudge_minutes = 15;
    env.pomodoro_off = true;
    let f_music = brain.tick(0.1, &snap_idle, &mut env);
    assert!(matches!(
        f_music.pose.desk_sub,
        DeskSubPose::ListeningMusic { .. }
    ));
    assert_eq!(f_music.bubble, BubbleKind::MusicNote);

    // Advance until Gentle Nudge triggers while still ListeningMusic
    let mut triggered = false;
    for _ in 0..100 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        env.gentle_nudge_minutes = 15;
        env.pomodoro_off = true;
        let f = brain.tick(0.1, &snap_idle, &mut env);
        if f.pose.nudge_pulse > 0.0 {
            assert!(matches!(
                f.pose.desk_sub,
                DeskSubPose::ListeningMusic { .. }
            ));
            assert_eq!(f.bubble, BubbleKind::WaterDrop);
            triggered = true;
            break;
        }
    }
    assert!(triggered, "expected Gentle Nudge during ListeningMusic");

    // WaterDrop stays active over the 12s nudge window and does not interrupt ListeningMusic
    for _ in 0..110 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        env.gentle_nudge_minutes = 15;
        env.pomodoro_off = true;
        let f = brain.tick(0.1, &snap_idle, &mut env);
        assert!(matches!(
            f.pose.desk_sub,
            DeskSubPose::ListeningMusic { .. }
        ));
        assert_eq!(f.bubble, BubbleKind::WaterDrop);
    }

    // Heart petting bubble still takes highest priority over WaterDrop
    brain.on_desk_petted();
    let mut env = test_env(&mut rng);
    env.idle_minutes = 5;
    env.gentle_nudge_minutes = 15;
    env.pomodoro_off = true;
    let f_pet = brain.tick(0.1, &snap_idle, &mut env);
    assert!(matches!(
        f_pet.pose.desk_sub,
        DeskSubPose::ListeningMusic { .. }
    ));
    assert_eq!(f_pet.bubble, BubbleKind::Heart);
}

#[test]
fn gentle_nudge_returns_to_music_note_after_expiry() {
    let mut rng = Rng::new(954);
    let mut brain = CatBrain::new();
    let snap_work = InputSnapshot {
        had_keystroke: true,
        pressed_count: 1,
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };
    let snap_idle = InputSnapshot::default();

    for _ in 0..8980 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        env.gentle_nudge_minutes = 15;
        env.pomodoro_off = true;
        brain.tick(0.1, &snap_work, &mut env);
    }
    brain.toggle_manual_music();

    let mut entered_nudge = false;
    for _ in 0..60 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        env.gentle_nudge_minutes = 15;
        env.pomodoro_off = true;
        let f = brain.tick(0.1, &snap_idle, &mut env);
        if f.bubble == BubbleKind::WaterDrop {
            entered_nudge = true;
            break;
        }
    }
    assert!(entered_nudge, "expected WaterDrop during ListeningMusic");

    // Tick across the 12s nudge window and confirm immediate return to MusicNote on expiry
    let mut returned_to_music = false;
    for step in 0..130 {
        let mut env = test_env(&mut rng);
        env.idle_minutes = 5;
        env.gentle_nudge_minutes = 15;
        env.pomodoro_off = true;
        let f = brain.tick(0.1, &snap_idle, &mut env);
        assert!(matches!(
            f.pose.desk_sub,
            DeskSubPose::ListeningMusic { .. }
        ));
        if step >= 118 && f.bubble != BubbleKind::WaterDrop {
            assert_eq!(f.bubble, BubbleKind::MusicNote);
            assert!((f.pose.nudge_pulse - 0.0).abs() < 1e-6);
            returned_to_music = true;
            break;
        }
    }
    assert!(
        returned_to_music,
        "expected bubble to return to MusicNote immediately after 12s nudge"
    );
}

#[test]
fn fast_alternating_typing_switches_pack_typing_between_left_and_right() {
    let mut rng = Rng::new(711);
    let mut brain = CatBrain::new();
    let left_tap = InputSnapshot {
        paw_strokes: vec![PawZone::LeftOuter],
        pressed_count: 1,
        any_activity: true,
        wake_action: true,
        had_keystroke: true,
        ..Default::default()
    };
    let right_tap = InputSnapshot {
        paw_strokes: vec![PawZone::RightOuter],
        pressed_count: 1,
        any_activity: true,
        wake_action: true,
        had_keystroke: true,
        ..Default::default()
    };
    let idle = InputSnapshot::default();

    let mut env = test_env(&mut rng);
    let f1 = brain.tick(0.016, &left_tap, &mut env);
    assert_eq!(f1.pose.left_paw_mode, LeftPawMode::SlapOuter);
    assert_eq!(f1.pose.right_paw_mode, RightPawMode::Raised);

    for _ in 0..3 {
        let mut env = test_env(&mut rng);
        brain.tick(0.016, &idle, &mut env);
    }

    // Left paw is still inside its 0.12s slap window when Right hits (64ms later)
    let mut env = test_env(&mut rng);
    let f2 = brain.tick(0.016, &right_tap, &mut env);
    assert_eq!(f2.pose.pack_typing, PackTypingPose::Right);

    for _ in 0..3 {
        let mut env = test_env(&mut rng);
        brain.tick(0.016, &idle, &mut env);
    }

    let mut env = test_env(&mut rng);
    let f3 = brain.tick(0.016, &left_tap, &mut env);
    assert_eq!(f3.pose.pack_typing, PackTypingPose::Left);
}

#[test]
fn fast_same_hand_typing_triggers_pack_rebound_and_returns_down() {
    let mut rng = Rng::new(712);
    let mut brain = CatBrain::new();
    let left_tap = InputSnapshot {
        paw_strokes: vec![PawZone::LeftOuter],
        pressed_count: 1,
        any_activity: true,
        wake_action: true,
        had_keystroke: true,
        ..Default::default()
    };
    let idle = InputSnapshot::default();

    let mut env = test_env(&mut rng);
    let f0 = brain.tick(0.016, &left_tap, &mut env);
    assert_eq!(f0.pose.pack_typing, PackTypingPose::Auto);

    for _ in 0..3 {
        let mut env = test_env(&mut rng);
        brain.tick(0.016, &idle, &mut env);
    }

    // Second stroke on the same side after >= 32ms enters brief Rebound then returns to Auto
    let mut env = test_env(&mut rng);
    let f_rebound = brain.tick(0.016, &left_tap, &mut env);
    assert_eq!(f_rebound.pose.pack_typing, PackTypingPose::Rebound);

    for _ in 0..3 {
        let mut env = test_env(&mut rng);
        brain.tick(0.016, &idle, &mut env);
    }
    let mut env = test_env(&mut rng);
    let f_down = brain.tick(0.016, &idle, &mut env);
    assert_eq!(f_down.pose.pack_typing, PackTypingPose::Auto);
    assert_ne!(f_down.pose.left_paw_mode, LeftPawMode::Raised);
}

#[test]
fn non_finite_and_non_positive_dt_is_rejected_without_state_mutation() {
    let mut rng = Rng::new(801);
    let mut brain = CatBrain::new();
    let snap_idle = InputSnapshot::default();

    // Prime state so we can verify it is left untouched by a bad dt tick.
    brain.desk_action_idle_s = 5.0;
    brain.bubble_phase = 3.0;

    for dt in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.0, -1.5] {
        let mut env = test_env(&mut rng);
        let frame = brain.tick(dt, &snap_idle, &mut env);
        assert_eq!(frame.active_window, ActiveWindow::Desk);
        assert_eq!(frame.roam_pos, (brain.roam_x, brain.roam_y));
        assert_eq!(frame.bubble, BubbleKind::None);
        assert!(!frame.high_activity);
        assert_eq!(frame.bubble_phase, brain.bubble_phase);
    }

    // State must remain exactly as it was before the bad-dt ticks.
    assert_eq!(brain.desk_action_idle_s, 5.0);
    assert_eq!(brain.bubble_phase, 3.0);

    // A normal dt still ticks state forward after a bad-dt tick.
    let mut env = test_env(&mut rng);
    let frame = brain.tick(0.016, &snap_idle, &mut env);
    assert_ne!(frame.bubble_phase, 3.0);
}

#[test]
fn simultaneous_left_and_right_chord_sets_pack_typing_both_and_flip_mirrors() {
    let mut rng = Rng::new(713);
    let mut brain = CatBrain::new();
    let chord = InputSnapshot {
        paw_strokes: vec![PawZone::LeftInner, PawZone::RightInner],
        pressed_count: 2,
        any_activity: true,
        wake_action: true,
        had_keystroke: true,
        ..Default::default()
    };
    let mut env = test_env(&mut rng);
    let f = brain.tick(0.016, &chord, &mut env);
    assert_eq!(f.pose.pack_typing, PackTypingPose::Both);

    let mut pose_l = Pose {
        pack_typing: PackTypingPose::Left,
        ..Pose::default()
    };
    assert_eq!(
        pose_l.for_desk_render(true).pack_typing,
        PackTypingPose::Right
    );
    pose_l.pack_typing = PackTypingPose::Right;
    assert_eq!(
        pose_l.for_desk_render(true).pack_typing,
        PackTypingPose::Left
    );
}
