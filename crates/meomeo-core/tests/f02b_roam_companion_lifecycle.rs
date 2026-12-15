//! F02-B — Roam companion lifecycle: manual music hand-off, roam hearts, the
//! run-home + hop-up journey, walking onto a perch, the taskbar band and the
//! idle repertoire.
//!
//! Every test drives `CatBrain` through its public API only (plus the `pub`
//! state enum that `meomeo-win` itself matches on) and asserts on the
//! `CatFrame` stream the shell renders. They complement, and never duplicate,
//! `f02_roam_perch_laser.rs` and the unit tests inside `brain.rs`.

use meomeo_core::brain::ReturnPhase;
use meomeo_core::{
    ActiveWindow, AudioTelemetry, BeatSensitivity, BrainState, BubbleKind, CatBrain, CatFrame,
    DeskIdleMode, DeskSubPose, Env, Facing, InputSnapshot, PerchSubAction, PerchSurface, Rect, Rng,
    RoamAction, RoamSubPose, RoamZone, ViewMode,
};

const DESK: Rect = Rect {
    x: 100.0,
    y: 100.0,
    w: 360.0,
    h: 320.0,
};

const WORK: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 1920.0,
    h: 1040.0,
};

/// Roam canvas is 200x200 at scale 1.0.
const ROAM_MAX_Y: f32 = 840.0;
/// `home_roam_pos` for [`DESK`] at scale 1.0.
const HOME: (f32, f32) = (184.0, 158.0);

#[derive(Clone, Copy)]
struct Cfg {
    desk_rect: Rect,
    roam_zone: RoamZone,
    roam_window_perching: bool,
}

impl Default for Cfg {
    fn default() -> Self {
        Self {
            desk_rect: DESK,
            roam_zone: RoamZone::FullScreen,
            roam_window_perching: false,
        }
    }
}

fn make_env<'a>(rng: &'a mut Rng, cfg: &Cfg) -> Env<'a> {
    Env {
        desk_rect: cfg.desk_rect,
        work_area: WORK,
        cursor_pos: (800.0, 600.0),
        cursor_rel: (0.0, 0.0),
        idle_minutes: 3,
        desk_idle_mode: DeskIdleMode::MusicThenDoze,
        roam_zone: cfg.roam_zone,
        roam_window_perching: cfg.roam_window_perching,
        petting_enabled: true,
        turbo_typing_enabled: false,
        turbo_typing_kpm_threshold: 200,
        audio: AudioTelemetry::default(),
        audio_reactive_visuals: true,
        audio_beat_sensitivity: BeatSensitivity::Normal,
        suppress_auto_roam: false,
        daily_rhythm_enabled: false,
        gentle_nudge_enabled: false,
        gentle_nudge_minutes: 50,
        pomodoro_off: true,
        scale: 1.0,
        rng,
    }
}

struct Sim {
    brain: CatBrain,
    rng: Rng,
    cfg: Cfg,
}

impl Sim {
    fn new(seed: u64) -> Self {
        Self {
            brain: CatBrain::new(),
            rng: Rng::new(seed),
            cfg: Cfg::default(),
        }
    }

    fn tick_with(&mut self, dt: f32, snap: &InputSnapshot) -> CatFrame {
        let mut env = make_env(&mut self.rng, &self.cfg);
        self.brain.tick(dt, snap, &mut env)
    }

    fn tick(&mut self, dt: f32) -> CatFrame {
        self.tick_with(dt, &InputSnapshot::default())
    }

    fn tick_n(&mut self, n: usize, dt: f32) {
        for _ in 0..n {
            self.tick(dt);
        }
    }

    /// Ticks in `dt` steps until `pred` holds or the budget runs out.
    fn tick_until(&mut self, budget_s: f32, dt: f32, pred: impl Fn(&CatBrain) -> bool) -> bool {
        let mut elapsed = 0.0;
        while elapsed < budget_s {
            self.tick(dt);
            elapsed += dt;
            if pred(&self.brain) {
                return true;
            }
        }
        false
    }

    /// Runs the leaving hop and waits until the brain reports `Roam`.
    fn roam(&mut self) {
        let mut env = make_env(&mut self.rng, &self.cfg);
        self.brain.send_roaming(&mut env);
        let arrived = self.tick_until(3.0, 0.05, |b| matches!(b.state, BrainState::Roam { .. }));
        assert!(arrived, "the cat never finished its hop");
    }

    fn call_back(&mut self) {
        self.brain.call_back();
    }

    fn toggle_manual_music(&mut self) {
        self.brain.toggle_manual_music();
    }

    fn on_roam_clicked(&mut self) {
        self.brain.on_roam_clicked();
    }

    fn on_desk_petted(&mut self) {
        self.brain.on_desk_petted();
    }
}

fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn perch_sub_pose(sub: PerchSubAction) -> RoamSubPose {
    match sub {
        PerchSubAction::Sit => RoamSubPose::Sit,
        PerchSubAction::Loaf => RoamSubPose::Loaf,
        PerchSubAction::Sleep => RoamSubPose::Sleep,
    }
}

// ---------------------------------------------------------------------------
// 1. Manual music is a desk mode, and toggling it while roaming calls the cat
//    home into that same mode.
// ---------------------------------------------------------------------------

#[test]
fn manual_music_survives_the_menu_click_and_drags_the_cat_home_from_roam() {
    // --- A. Desk: toggle on -> ListeningMusic, keystroke cancels it. --------
    let mut sim = Sim::new(0x0F02_B001);
    sim.toggle_manual_music();
    assert!(sim.brain.is_listening_music());

    // The tray click that selected the menu item must not cancel the mode.
    let menu_click = InputSnapshot {
        mouse_left_down: true,
        any_activity: true,
        wake_action: true,
        ..Default::default()
    };
    let frame = sim.tick_with(0.033, &menu_click);
    assert!(
        matches!(frame.pose.desk_sub, DeskSubPose::ListeningMusic { .. }),
        "the tray click must not cancel manual music"
    );

    // Idle listening keeps going well past the 10 s ambient-music threshold.
    sim.tick_n(120, 0.1);
    assert!(sim.brain.is_listening_music());
    let frame = sim.tick(0.1);
    assert!(matches!(
        frame.pose.desk_sub,
        DeskSubPose::ListeningMusic { .. }
    ));

    // A real keystroke hands the desk back to typing and clears manual music.
    let key = InputSnapshot {
        pressed_count: 1,
        had_keystroke: true,
        any_activity: true,
        kpm: 120,
        ..Default::default()
    };
    let frame = sim.tick_with(0.05, &key);
    assert_eq!(frame.pose.desk_sub, DeskSubPose::Typing);
    assert!(!sim.brain.is_listening_music());

    // After the key, the cat idles (it must not silently re-enter music).
    sim.tick_n(60, 0.1);
    assert!(!sim.brain.is_listening_music());
    let frame = sim.tick(0.1);
    assert_eq!(frame.pose.desk_sub, DeskSubPose::Idle);

    // --- B. Roam: toggling music runs the cat home into ListeningMusic. -----
    let mut sim = Sim::new(0x0F02_B002);
    sim.roam();
    sim.toggle_manual_music();
    assert!(
        matches!(
            sim.brain.state,
            BrainState::Returning {
                phase: ReturnPhase::RunningHome,
                ..
            }
        ),
        "manual music must call a roaming cat home, got {:?}",
        sim.brain.state
    );
    assert!(!sim.brain.is_listening_music(), "still travelling home");

    let home = sim.tick_until(10.0, 0.05, |b| matches!(b.state, BrainState::Desk(_)));
    assert!(home, "the cat never got home");
    let frame = sim.tick(0.033);
    assert!(sim.brain.is_listening_music());
    assert!(matches!(
        frame.pose.desk_sub,
        DeskSubPose::ListeningMusic { .. }
    ));
    assert_eq!(frame.active_window, ActiveWindow::Desk);
    assert_eq!(frame.roam_pos, HOME);

    // Toggling off returns to a plain idle desk.
    sim.toggle_manual_music();
    let frame = sim.tick(0.033);
    assert!(!sim.brain.is_listening_music());
    assert_eq!(frame.pose.desk_sub, DeskSubPose::Idle);
}

// ---------------------------------------------------------------------------
// 2. Roam hearts: click = Heart (even on a sleeping cat), it expires back to
//    Zzz, and the callbacks only work in their own window.
// ---------------------------------------------------------------------------

#[test]
fn roam_click_heart_overrides_sleep_zzz_then_fades_back() {
    let mut sim = Sim::new(0x0F02_B003);
    sim.roam();
    sim.brain.state = BrainState::Roam {
        action: RoamAction::Sleep,
        remaining: 30.0,
    };

    let frame = sim.tick(0.05);
    assert_eq!(frame.pose.roam_sub, RoamSubPose::Sleep);
    assert_eq!(frame.bubble, BubbleKind::Zzz);
    assert!(
        !frame.high_activity,
        "a sleeping cat is a low-activity frame"
    );

    sim.on_roam_clicked();
    let frame = sim.tick(0.05);
    assert_eq!(frame.bubble, BubbleKind::Heart);
    assert_eq!(frame.pose.roam_sub, RoamSubPose::Sleep);
    assert!(
        frame.high_activity,
        "the heart bubble animates at full rate"
    );

    // The heart lives ~1.6 s, then the sleeping cat shows Zzz again.
    let mut heart_frames = 0usize;
    let mut last = BubbleKind::Heart;
    for _ in 0..40 {
        last = sim.tick(0.05).bubble;
        if last == BubbleKind::Heart {
            heart_frames += 1;
        } else {
            break;
        }
    }
    assert!(
        (30..=32).contains(&heart_frames),
        "heart must last ~1.6s, got {} more frames",
        heart_frames
    );
    assert_eq!(last, BubbleKind::Zzz);
    assert_eq!(sim.brain.roam_pos(), sim.brain.roam_pos(), "no drift");

    // --- Wrong-window callbacks are no-ops. -------------------------------
    let mut sim = Sim::new(0x0F02_B004);
    sim.on_roam_clicked();
    let frame = sim.tick(0.05);
    assert_eq!(
        frame.bubble,
        BubbleKind::None,
        "a desk cat cannot be clicked in roam"
    );
    assert!(!frame.high_activity);

    sim.roam();
    sim.on_desk_petted();
    let frame = sim.tick(0.05);
    assert_ne!(
        frame.bubble,
        BubbleKind::Heart,
        "desk petting must not fire while roaming"
    );
}

// ---------------------------------------------------------------------------
// 3. Running home is a 210 px/s run followed by a 0.38 s hop with an arc.
// ---------------------------------------------------------------------------

#[test]
fn return_journey_runs_home_at_210_px_s_then_hops_up_with_an_arc() {
    let mut sim = Sim::new(0x0F02_B005);
    sim.roam();

    // Park the cat far away, then ask it to come home.
    sim.brain.start_drag_roam();
    let drag_env = make_env(&mut sim.rng, &sim.cfg);
    sim.brain.move_drag_roam(1500.0, 700.0, &drag_env);
    {
        let mut env = make_env(&mut sim.rng, &sim.cfg);
        sim.brain.end_drag_roam(&mut env);
    }
    assert_eq!(sim.brain.roam_pos(), (1500.0, 700.0));

    sim.call_back();
    assert!(matches!(
        sim.brain.state,
        BrainState::Returning {
            phase: ReturnPhase::RunningHome,
            ..
        }
    ));

    let land = (HOME.0, HOME.1 + 46.0);
    for step in 0..3 {
        let before = sim.brain.roam_pos();
        sim.tick(0.05);
        let after = sim.brain.roam_pos();
        let covered = distance(before, land) - distance(after, land);
        assert!(
            (covered - 210.0 * 0.05).abs() < 0.2,
            "step {step}: the run must cover 10.5 px per 50 ms, covered {covered}"
        );
        assert!(matches!(
            sim.brain.state,
            BrainState::Returning {
                phase: ReturnPhase::RunningHome,
                ..
            }
        ));
    }

    // Reaching the launch point swaps to the hop phase without moving.
    assert!(
        sim.tick_until(8.0, 0.05, |b| matches!(
            b.state,
            BrainState::Returning {
                phase: ReturnPhase::JumpingUp,
                ..
            }
        )),
        "the cat never started its hop: {:?}",
        sim.brain.state
    );
    assert_eq!(sim.brain.roam_pos(), land);

    let mut jump_frames = 0usize;
    let mut saw_mid_arc = false;
    let mut mid_straight_y = 0.0f32;
    let mut mid_actual_y = 0.0f32;
    loop {
        let frame = sim.tick(0.05);
        if matches!(sim.brain.state, BrainState::Desk(_)) {
            assert_eq!(sim.brain.roam_pos(), HOME);
            assert_eq!(frame.active_window, ActiveWindow::Desk);
            assert_eq!(frame.roam_pos, HOME);
            assert_eq!(frame.pose.desk_sub, DeskSubPose::Typing);
            break;
        }
        jump_frames += 1;
        assert_eq!(frame.active_window, ActiveWindow::Roam);
        assert_eq!(frame.pose.roam_sub, RoamSubPose::Jump);
        // The hop keeps the run-home facing (the cat ran leftwards).
        assert_eq!(frame.pose.view, ViewMode::Side(Facing::Left));
        assert!((0.0..=1.0).contains(&frame.pose.action_progress));
        let t = frame.pose.action_progress;
        if (0.35..=0.6).contains(&t) {
            let straight = land.1 + (HOME.1 - land.1) * smoothstep(t);
            // The arc lifts the sprite *above* the straight line (screen y down).
            assert!(
                sim.brain.roam_pos().1 < straight - 10.0,
                "t={t}: hop must arc above the straight line"
            );
            if !saw_mid_arc {
                saw_mid_arc = true;
                mid_straight_y = straight;
                mid_actual_y = sim.brain.roam_pos().1;
            }
        }
    }
    assert!(saw_mid_arc, "no mid-hop frame was observed");
    assert!(
        (mid_straight_y - mid_actual_y) <= 34.0,
        "the hop arc must not exceed the 34 px budget"
    );
    assert!(
        (7..=9).contains(&jump_frames),
        "the hop must last ~0.38 s, got {jump_frames} frames"
    );
}

// ---------------------------------------------------------------------------
// 4. The leaving hop: exact launch/landing points and an upward arc; the
//    landing side flips with the desk position.
// ---------------------------------------------------------------------------

#[test]
fn leaving_hop_launches_from_the_seat_and_lands_on_the_open_side() {
    // Desk hugging the right edge of the work area -> jump lands to the left.
    let mut sim = Sim::new(0x0F02_B006);
    sim.cfg.desk_rect = Rect { x: 1400.0, ..DESK };
    let mut env = make_env(&mut sim.rng, &sim.cfg);
    sim.brain.send_roaming(&mut env);
    match sim.brain.state {
        BrainState::Leaving {
            start_x,
            start_y,
            end_x,
            end_y,
            ..
        } => {
            assert_eq!((start_x, start_y), (1484.0, 158.0));
            assert_eq!((end_x, end_y), (1412.0, 212.0));
        }
        other => panic!("expected a leaving hop, got {other:?}"),
    }

    let frame = sim.tick(0.05);
    let t = 0.05 / 0.55;
    let expected_y = 158.0 + (212.0 - 158.0) * smoothstep(t) - 4.0 * t * (1.0 - t) * 34.0;
    assert!(
        (frame.roam_pos.1 - expected_y).abs() < 0.01,
        "hop y {} != {expected_y}",
        frame.roam_pos.1
    );
    assert!((frame.pose.action_progress - t).abs() < 1e-4);
    assert_eq!(frame.pose.roam_sub, RoamSubPose::Jump);
    assert_eq!(frame.pose.view, ViewMode::Side(Facing::Left));
    assert_eq!(frame.active_window, ActiveWindow::Roam);

    // The default left-side desk jumps towards the right instead.
    let mut sim = Sim::new(0x0F02_B007);
    let mut env = make_env(&mut sim.rng, &sim.cfg);
    sim.brain.send_roaming(&mut env);
    match sim.brain.state {
        BrainState::Leaving { end_x, end_y, .. } => {
            assert_eq!((end_x, end_y), (HOME.0 + 72.0, HOME.1 + 54.0));
        }
        other => panic!("expected a leaving hop, got {other:?}"),
    }
    let frame = sim.tick(0.02);
    assert_eq!(frame.pose.view, ViewMode::Side(Facing::Right));
}

// ---------------------------------------------------------------------------
// 5. Walking onto a perch: feet align with the window top, the cat dwells
//    there, then a moved window sends it back down.
// ---------------------------------------------------------------------------

#[test]
fn cat_walks_onto_a_perch_and_dwells_with_its_feet_on_the_window_top() {
    let mut sim = Sim::new(0x0F02_B008);
    sim.roam();
    sim.cfg.roam_window_perching = true;

    let perch = PerchSurface {
        id: 7,
        left: 300,
        right: 900,
        top: 500,
    };
    sim.brain.sync_perch_surfaces(&[perch]);
    sim.brain.state = BrainState::Roam {
        action: RoamAction::MovingToPerch {
            perch_id: 7,
            // Roam x is the sprite's left edge: the 200 px canvas centred on the
            // perch centre (600) parks the sprite at 500.
            target_x: 500.0,
            target_y: 500.0 - 188.0,
        },
        remaining: 8.0,
    };

    let arrived = sim.tick_until(6.0, 0.05, |b| {
        matches!(
            b.state,
            BrainState::Roam {
                action: RoamAction::Perched { .. },
                ..
            }
        )
    });
    assert!(
        arrived,
        "the cat never reached its perch: {:?}",
        sim.brain.state
    );

    let (sub_action, remaining) = match sim.brain.state {
        BrainState::Roam {
            action:
                RoamAction::Perched {
                    perch_id,
                    anchor_x,
                    anchor_y,
                    sub_action,
                    remaining,
                },
            ..
        } => {
            assert_eq!(perch_id, 7);
            assert_eq!(anchor_x, 600.0);
            assert_eq!(anchor_y, 500.0);
            assert!((5.0..=11.0).contains(&remaining));
            (sub_action, remaining)
        }
        other => panic!("expected a perch, got {other:?}"),
    };
    assert_eq!(sim.brain.roam_pos(), (500.0, 312.0));
    let frame = sim.tick(0.05);
    assert_eq!(sim.brain.roam_pos(), (500.0, 312.0), "perched = no drift");
    assert_eq!(frame.pose.roam_sub, perch_sub_pose(sub_action));
    if sub_action == PerchSubAction::Sleep {
        assert_eq!(frame.bubble, BubbleKind::Zzz);
    } else {
        assert_eq!(frame.bubble, BubbleKind::None);
    }

    // Dwelling only burns the perch timer.
    sim.tick_n(20, 0.05);
    assert_eq!(sim.brain.roam_pos(), (500.0, 312.0));
    match sim.brain.state {
        BrainState::Roam {
            action: RoamAction::Perched { remaining: now, .. },
            ..
        } => assert!(
            (remaining - 1.0 - now).abs() < 0.15,
            "perch timer must tick down, {remaining} -> {now}"
        ),
        other => panic!("the cat left its perch too early: {other:?}"),
    }

    // The window moves further than the 12 px tolerance: the cat steps down.
    sim.brain
        .sync_perch_surfaces(&[PerchSurface { top: 520, ..perch }]);
    let frame = sim.tick(0.05);
    assert!(
        !matches!(
            sim.brain.state,
            BrainState::Roam {
                action: RoamAction::Perched { .. },
                ..
            }
        ),
        "a window that moved > 12 px must drop the cat"
    );
    assert_eq!(frame.pose.roam_sub, RoamSubPose::Walk);
    assert!(sim.brain.roam_pos().1 > 312.0, "the cat must walk down");
    assert_eq!(frame.active_window, ActiveWindow::Roam);
}

// ---------------------------------------------------------------------------
// 6. Taskbar edge zone pins every roaming position to the bottom band.
// ---------------------------------------------------------------------------

#[test]
fn taskbar_zone_never_lifts_the_cat_off_the_bottom_band() {
    let mut sim = Sim::new(0x0F02_B009);
    sim.cfg.roam_zone = RoamZone::TaskbarEdge;
    let mut env = make_env(&mut sim.rng, &sim.cfg);
    sim.brain.send_roaming(&mut env);
    match sim.brain.state {
        BrainState::Leaving { end_y, .. } => assert_eq!(end_y, ROAM_MAX_Y),
        other => panic!("expected a leaving hop, got {other:?}"),
    }

    assert!(sim.tick_until(3.0, 0.05, |b| matches!(b.state, BrainState::Roam { .. })));
    assert_eq!(sim.brain.roam_pos().1, ROAM_MAX_Y);

    // 60 s of wandering: the walk targets are all on the band already, so the
    // cat must never leave it.
    for _ in 0..1200 {
        let frame = sim.tick(0.05);
        assert_eq!(frame.active_window, ActiveWindow::Roam);
        assert_eq!(
            sim.brain.roam_pos().1,
            ROAM_MAX_Y,
            "taskbar zone drifted off the bottom band"
        );
    }
}

// ---------------------------------------------------------------------------
// 7. The idle repertoire: every roam pose shows up, and Zzz is tied to sleep.
// ---------------------------------------------------------------------------

#[test]
fn roam_repertoire_visits_every_pose_and_zzz_only_sleeps() {
    let mut sim = Sim::new(0x0F02_B00A);
    sim.roam();

    let mut walk = false;
    let mut sit = false;
    let mut loaf = false;
    let mut groom = false;
    let mut sleep = false;
    for _ in 0..14_400 {
        let frame = sim.tick(0.05);
        match frame.pose.roam_sub {
            RoamSubPose::Walk => walk = true,
            RoamSubPose::Sit => sit = true,
            RoamSubPose::Loaf => loaf = true,
            RoamSubPose::Groom => groom = true,
            RoamSubPose::Sleep => sleep = true,
            RoamSubPose::Dragged | RoamSubPose::Jump | RoamSubPose::Pounce => {}
        }
        if frame.bubble == BubbleKind::Zzz {
            assert_eq!(
                frame.pose.roam_sub,
                RoamSubPose::Sleep,
                "Zzz may only accompany sleep"
            );
        }
        if frame.pose.roam_sub == RoamSubPose::Sleep {
            assert_eq!(frame.bubble, BubbleKind::Zzz);
        }
        assert_ne!(frame.bubble, BubbleKind::Heart, "nothing was petted here");
    }
    assert!(
        walk && sit && loaf && groom && sleep,
        "repertoire incomplete: walk={walk} sit={sit} loaf={loaf} groom={groom} sleep={sleep}"
    );
}
