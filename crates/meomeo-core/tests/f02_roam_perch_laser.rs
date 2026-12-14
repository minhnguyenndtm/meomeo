//! F02 — Roaming window, work-area bounds, window perching and the laser pointer.
//!
//! These tests drive `CatBrain` only through its public API, observing the
//! `CatFrame` stream the Windows shell would render.

use meomeo_core::brain::ReturnPhase;
use meomeo_core::{
    ActiveWindow, AudioTelemetry, BeatSensitivity, BrainState, CatBrain, CatFrame, DeskIdleMode,
    Env, Facing, InputSnapshot, PerchSubAction, PerchSurface, Rect, Rng, RoamAction, RoamZone,
    ViewMode,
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

/// Roam canvas is 200x200, so the bottom-most valid y is `1040 - 200`.
const ROAM_MAX_Y: f32 = 840.0;
const ROAM_MAX_X: f32 = 1720.0;
/// `home_roam_pos` for [`DESK`] at scale 1.0.
const HOME: (f32, f32) = (184.0, 158.0);
/// `jump_land_pos` for [`DESK`] inside [`WORK`] at scale 1.0.
const LAND: (f32, f32) = (256.0, 212.0);

#[derive(Clone, Copy)]
struct Cfg {
    desk_rect: Rect,
    work_area: Rect,
    idle_minutes: u32,
    roam_zone: RoamZone,
    roam_window_perching: bool,
    suppress_auto_roam: bool,
    desk_idle_mode: DeskIdleMode,
    scale: f32,
}

impl Default for Cfg {
    fn default() -> Self {
        Self {
            desk_rect: DESK,
            work_area: WORK,
            idle_minutes: 3,
            roam_zone: RoamZone::FullScreen,
            roam_window_perching: false,
            suppress_auto_roam: false,
            desk_idle_mode: DeskIdleMode::MusicThenDoze,
            scale: 1.0,
        }
    }
}

fn make_env<'a>(rng: &'a mut Rng, cfg: &Cfg) -> Env<'a> {
    Env {
        desk_rect: cfg.desk_rect,
        work_area: cfg.work_area,
        cursor_pos: (800.0, 600.0),
        cursor_rel: (0.0, 0.0),
        idle_minutes: cfg.idle_minutes,
        desk_idle_mode: cfg.desk_idle_mode,
        roam_zone: cfg.roam_zone,
        roam_window_perching: cfg.roam_window_perching,
        petting_enabled: true,
        turbo_typing_enabled: false,
        turbo_typing_kpm_threshold: 200,
        audio: AudioTelemetry::default(),
        audio_reactive_visuals: true,
        audio_beat_sensitivity: BeatSensitivity::Normal,
        suppress_auto_roam: cfg.suppress_auto_roam,
        daily_rhythm_enabled: false,
        gentle_nudge_enabled: false,
        gentle_nudge_minutes: 50,
        pomodoro_off: true,
        scale: cfg.scale,
        rng,
    }
}

struct Sim {
    brain: CatBrain,
    rng: Rng,
    cfg: Cfg,
}

impl Sim {
    fn new() -> Self {
        Self {
            brain: CatBrain::new(),
            rng: Rng::new(0x0F02_5EED),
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

    fn wake(&mut self, dt: f32) -> CatFrame {
        let snap = InputSnapshot {
            wake_action: true,
            any_activity: true,
            ..Default::default()
        };
        self.tick_with(dt, &snap)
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

    /// Same as [`Self::tick_until`], but every step reports user activity that
    /// asks the cat to come home.
    fn tick_until_wake(
        &mut self,
        budget_s: f32,
        dt: f32,
        pred: impl Fn(&CatBrain) -> bool,
    ) -> bool {
        let mut elapsed = 0.0;
        while elapsed < budget_s {
            self.wake(dt);
            elapsed += dt;
            if pred(&self.brain) {
                return true;
            }
        }
        false
    }

    fn send_roaming(&mut self) {
        let mut env = make_env(&mut self.rng, &self.cfg);
        self.brain.send_roaming(&mut env);
    }

    fn set_laser(&mut self, active: bool) {
        let mut env = make_env(&mut self.rng, &self.cfg);
        self.brain.set_laser_active(active, &mut env);
    }

    fn move_drag(&mut self, x: f32, y: f32) {
        let env = make_env(&mut self.rng, &self.cfg);
        self.brain.move_drag_roam(x, y, &env);
    }

    fn end_drag(&mut self) {
        let mut env = make_env(&mut self.rng, &self.cfg);
        self.brain.end_drag_roam(&mut env);
    }

    fn sync_perches(&mut self, surfaces: &[PerchSurface]) {
        self.brain.sync_perch_surfaces(surfaces);
    }

    fn roam(&mut self) {
        self.send_roaming();
        let arrived = self.tick_until(3.0, 0.05, |b| matches!(b.state, BrainState::Roam { .. }));
        assert!(
            arrived,
            "the cat never finished its hop: {:?}",
            self.brain.state
        );
        // Let the wake grace window lapse so wake tests start from neutral.
        self.tick_n(16, 0.05);
    }

    fn back_to_desk(&mut self) {
        self.brain.call_back();
        let arrived = self.tick_until(6.0, 0.05, |b| matches!(b.state, BrainState::Desk(_)));
        assert!(arrived, "the cat never came home: {:?}", self.brain.state);
    }
}

fn perch(id: u64, left: i32, right: i32, top: i32) -> PerchSurface {
    PerchSurface {
        id,
        left,
        right,
        top,
    }
}

fn assert_inside_work_area(pos: (f32, f32)) {
    assert!(
        (0.0..=ROAM_MAX_X).contains(&pos.0),
        "roam x {} escaped the work area",
        pos.0
    );
    assert!(
        (0.0..=ROAM_MAX_Y).contains(&pos.1),
        "roam y {} escaped the work area",
        pos.1
    );
}

// ---------------------------------------------------------------- Rect bounds

#[test]
fn rect_center_is_the_midpoint_of_the_rectangle() {
    let r = Rect {
        x: 10.0,
        y: 20.0,
        w: 100.0,
        h: 50.0,
    };
    assert_eq!(r.center(), (60.0, 45.0));
    assert_eq!(
        Rect {
            x: -40.0,
            y: -8.0,
            w: 8.0,
            h: 16.0
        }
        .center(),
        (-36.0, 0.0)
    );
}

#[test]
fn clamp_window_pos_keeps_the_window_fully_inside_the_work_area() {
    assert_eq!(WORK.clamp_window_pos(5000, 5000, 360, 320), (1560, 720));
    assert_eq!(WORK.clamp_window_pos(-500, -500, 360, 320), (0, 0));
    assert_eq!(WORK.clamp_window_pos(400, 300, 360, 320), (400, 300));
    // Exactly touching the right/bottom edges is still inside.
    assert_eq!(WORK.clamp_window_pos(1560, 720, 360, 320), (1560, 720));
}

#[test]
fn clamp_window_pos_supports_negative_monitor_origins() {
    let left_monitor = Rect {
        x: -1920.0,
        y: -240.0,
        w: 1920.0,
        h: 1080.0,
    };
    assert_eq!(left_monitor.clamp_window_pos(0, 0, 360, 320), (-360, 0));
    assert_eq!(
        left_monitor.clamp_window_pos(-9999, -9999, 360, 320),
        (-1920, -240)
    );
}

#[test]
fn clamp_window_pos_pins_to_the_origin_when_the_window_is_larger_than_the_area() {
    let tiny = Rect {
        x: 10.0,
        y: 20.0,
        w: 100.0,
        h: 100.0,
    };
    assert_eq!(tiny.clamp_window_pos(500, 500, 360, 320), (10, 20));
    assert_eq!(tiny.clamp_window_pos(-500, -500, 360, 320), (10, 20));
}

#[test]
fn clamp_window_pos_treats_a_zero_sized_window_as_one_pixel() {
    assert_eq!(WORK.clamp_window_pos(5000, 5000, 0, 0), (1919, 1039));
    assert_eq!(WORK.clamp_window_pos(5000, 5000, -50, -50), (1919, 1039));
}

// ------------------------------------------------------------- Roam lifecycle

#[test]
fn send_roaming_moves_the_cat_into_the_roam_window() {
    let mut sim = Sim::new();
    assert!(matches!(sim.brain.state, BrainState::Desk(_)));
    assert!(!sim.brain.is_roaming_or_transitioning());

    sim.send_roaming();
    assert!(
        matches!(sim.brain.state, BrainState::Leaving { .. }),
        "expected a hop animation, got {:?}",
        sim.brain.state
    );
    assert!(sim.brain.is_roaming_or_transitioning());

    let frame = sim.tick(0.05);
    assert_eq!(frame.active_window, ActiveWindow::Roam);
    assert!(frame.high_activity, "a jumping cat counts as high activity");
    assert_ne!(frame.roam_pos, HOME, "the cat must have left its seat");
}

#[test]
fn the_leaving_arc_lifts_the_cat_above_its_straight_path() {
    let mut sim = Sim::new();
    sim.send_roaming();
    assert_eq!(sim.brain.roam_pos(), HOME);

    let mut min_y = f32::INFINITY;
    for _ in 0..11 {
        sim.tick(0.05);
        min_y = min_y.min(sim.brain.roam_pos().1);
    }
    assert!(
        min_y < HOME.1 - 10.0,
        "the hop arc should lift the cat, min y was {min_y}"
    );
}

#[test]
fn the_cat_lands_inside_the_work_area_after_hopping_off_the_desk() {
    let mut sim = Sim::new();
    sim.send_roaming();
    sim.tick_until(2.0, 0.05, |b| matches!(b.state, BrainState::Roam { .. }));

    let pos = sim.brain.roam_pos();
    assert_inside_work_area(pos);
    assert!(
        (pos.0 - LAND.0).abs() < 0.5 && (pos.1 - LAND.1).abs() < 0.5,
        "expected to land at {LAND:?}, got {pos:?}"
    );
}

#[test]
fn send_roaming_is_a_no_op_while_already_away() {
    let mut sim = Sim::new();
    sim.roam();
    let before = sim.brain.state;
    sim.send_roaming();
    assert_eq!(sim.brain.state, before, "already roaming: no new hop");
}

#[test]
fn auto_roam_waits_for_the_configured_idle_minutes() {
    let mut sim = Sim::new();
    sim.cfg.idle_minutes = 3;

    sim.tick_n(1700, 0.1); // 170 s of idle
    assert!(
        matches!(sim.brain.state, BrainState::Desk(_)),
        "the cat must stay for the full 3 minutes, got {:?}",
        sim.brain.state
    );

    let left = sim.tick_until(20.0, 0.1, |b| matches!(b.state, BrainState::Leaving { .. }));
    assert!(left, "the cat never started roaming after 3 idle minutes");
}

#[test]
fn idle_minutes_zero_disables_automatic_roaming() {
    let mut sim = Sim::new();
    sim.cfg.idle_minutes = 0;
    sim.tick_n(6000, 0.1); // 10 minutes
    assert!(
        matches!(sim.brain.state, BrainState::Desk(_)),
        "idle_minutes = 0 means never roam, got {:?}",
        sim.brain.state
    );
}

#[test]
fn suppress_auto_roam_keeps_a_focusing_cat_at_the_desk() {
    let mut sim = Sim::new();
    sim.cfg.idle_minutes = 1;
    sim.cfg.suppress_auto_roam = true;
    sim.tick_n(1500, 0.1); // 2.5 minutes
    assert!(
        matches!(sim.brain.state, BrainState::Desk(_)),
        "Pomodoro focus must pin the cat to the desk, got {:?}",
        sim.brain.state
    );
}

#[test]
fn taskbar_roam_zone_lands_on_the_bottom_edge() {
    let mut sim = Sim::new();
    sim.cfg.roam_zone = RoamZone::TaskbarEdge;
    sim.send_roaming();
    sim.tick_until(2.0, 0.05, |b| matches!(b.state, BrainState::Roam { .. }));

    let pos = sim.brain.roam_pos();
    assert!(
        (pos.1 - ROAM_MAX_Y).abs() < 0.5,
        "taskbar roam must sit on y = {ROAM_MAX_Y}, got {pos:?}"
    );
}

#[test]
fn wake_input_runs_the_cat_home_to_the_desk() {
    let mut sim = Sim::new();
    sim.roam();

    sim.wake(0.05);
    assert!(
        matches!(sim.brain.state, BrainState::Returning { .. }),
        "input must recall the cat, got {:?}",
        sim.brain.state
    );

    let home = sim.tick_until(6.0, 0.05, |b| matches!(b.state, BrainState::Desk(_)));
    assert!(
        home,
        "the cat never reached the desk: {:?}",
        sim.brain.state
    );
}

#[test]
fn call_back_aborts_the_leaving_hop() {
    let mut sim = Sim::new();
    sim.send_roaming();
    sim.tick_n(4, 0.05);
    assert!(matches!(sim.brain.state, BrainState::Leaving { .. }));

    sim.brain.call_back();
    assert!(matches!(
        sim.brain.state,
        BrainState::Returning {
            phase: ReturnPhase::RunningHome,
            ..
        }
    ));
    assert!(sim.tick_until(6.0, 0.05, |b| matches!(b.state, BrainState::Desk(_))));
}

#[test]
fn home_position_is_restored_after_a_full_round_trip() {
    let mut sim = Sim::new();
    sim.roam();
    assert_inside_work_area(sim.brain.roam_pos());

    sim.back_to_desk();
    assert_eq!(
        sim.brain.roam_pos(),
        HOME,
        "the cat must settle back on its seat"
    );
    let frame = sim.tick(0.05);
    assert_eq!(frame.active_window, ActiveWindow::Desk);
    assert_eq!(frame.roam_pos, HOME);
}

// ------------------------------------------------------------------ Roam motion

#[test]
fn walk_moves_toward_the_target_at_ninety_five_pixels_per_second() {
    let mut sim = Sim::new();
    sim.roam();
    let start = sim.brain.roam_pos();

    sim.brain.state = BrainState::Roam {
        action: RoamAction::Walk {
            target_x: start.0 + 300.0,
            target_y: start.1,
        },
        remaining: 10.0,
    };
    sim.tick(0.05);
    let moved = sim.brain.roam_pos().0 - start.0;
    assert!(
        (moved - 95.0 * 0.05).abs() < 0.5,
        "expected one 95 px/s step, moved {moved}"
    );
}

#[test]
fn walking_facing_follows_the_target() {
    let mut sim = Sim::new();
    sim.roam();
    let start = sim.brain.roam_pos();

    sim.brain.state = BrainState::Roam {
        action: RoamAction::Walk {
            target_x: start.0 + 400.0,
            target_y: start.1,
        },
        remaining: 10.0,
    };
    let frame = sim.tick(0.05);
    assert_eq!(frame.pose.view, ViewMode::Side(Facing::Right));

    sim.brain.state = BrainState::Roam {
        action: RoamAction::Walk {
            target_x: start.0 - 400.0,
            target_y: start.1,
        },
        remaining: 10.0,
    };
    let frame = sim.tick(0.05);
    assert_eq!(frame.pose.view, ViewMode::Side(Facing::Left));
}

#[test]
fn idle_roam_actions_do_not_drift() {
    let mut sim = Sim::new();
    sim.roam();
    sim.brain.state = BrainState::Roam {
        action: RoamAction::Sit,
        remaining: 5.0,
    };
    let pos = sim.brain.roam_pos();
    sim.tick_n(20, 0.05);
    assert_eq!(sim.brain.roam_pos(), pos, "sitting must not move the cat");
    assert!(matches!(
        sim.brain.state,
        BrainState::Roam {
            action: RoamAction::Sit,
            ..
        }
    ));
}

#[test]
fn drag_roam_clamps_to_the_work_area() {
    let mut sim = Sim::new();
    sim.roam();
    sim.brain.start_drag_roam();

    sim.move_drag(-500.0, -500.0);
    assert_eq!(sim.brain.roam_pos(), (0.0, 0.0));

    sim.move_drag(9999.0, 9999.0);
    assert_eq!(sim.brain.roam_pos(), (ROAM_MAX_X, ROAM_MAX_Y));
}

#[test]
fn drag_roam_pins_to_the_taskbar_edge() {
    let mut sim = Sim::new();
    sim.cfg.roam_zone = RoamZone::TaskbarEdge;
    sim.roam();
    sim.brain.start_drag_roam();

    sim.move_drag(800.0, 0.0);
    assert_eq!(sim.brain.roam_pos(), (800.0, ROAM_MAX_Y));
}

#[test]
fn ending_a_drag_hands_control_back_to_the_brain() {
    let mut sim = Sim::new();
    sim.roam();
    sim.brain.start_drag_roam();
    assert!(matches!(
        sim.brain.state,
        BrainState::Roam {
            action: RoamAction::Dragged,
            ..
        }
    ));

    sim.move_drag(700.0, 400.0);
    sim.end_drag();
    assert!(
        !matches!(
            sim.brain.state,
            BrainState::Roam {
                action: RoamAction::Dragged,
                ..
            }
        ),
        "releasing the mouse must resume normal roaming, got {:?}",
        sim.brain.state
    );
}

#[test]
fn suppress_roam_wake_ignores_input_for_the_grace_window() {
    let mut sim = Sim::new();
    sim.roam();

    sim.brain.suppress_roam_wake(0.5);
    for _ in 0..8 {
        sim.wake(0.05);
        assert!(
            !matches!(sim.brain.state, BrainState::Returning { .. }),
            "input inside the grace window must be ignored"
        );
    }

    let recalled = sim.tick_until_wake(1.0, 0.05, |b| {
        matches!(b.state, BrainState::Returning { .. })
    });
    assert!(recalled, "input after the grace window must recall the cat");
}

#[test]
fn input_right_after_being_sent_roaming_does_not_recall_the_cat() {
    let mut sim = Sim::new();
    sim.send_roaming();
    for _ in 0..11 {
        sim.wake(0.05);
        assert!(
            !matches!(sim.brain.state, BrainState::Returning { .. }),
            "the hop grace window must swallow the input that triggered it"
        );
    }
}

// --------------------------------------------------------------- Laser pointer

#[test]
fn laser_pointer_pulls_the_cat_out_of_the_desk() {
    let mut sim = Sim::new();
    sim.set_laser(true);
    assert!(sim.brain.is_laser_active());
    assert!(matches!(sim.brain.state, BrainState::Leaving { .. }));

    let chasing = sim.tick_until(3.0, 0.05, |b| {
        matches!(
            b.state,
            BrainState::Roam {
                action: RoamAction::ChaseLaser,
                ..
            }
        )
    });
    assert!(
        chasing,
        "laser must end in a chase, got {:?}",
        sim.brain.state
    );
}

#[test]
fn laser_pointer_off_settles_the_cat_without_waking() {
    let mut sim = Sim::new();
    sim.set_laser(true);
    sim.tick_until(3.0, 0.05, |b| {
        b.is_laser_active() && matches!(b.state, BrainState::Roam { .. })
    });
    sim.set_laser(false);
    assert!(!sim.brain.is_laser_active());
    assert!(matches!(
        sim.brain.state,
        BrainState::Roam {
            action: RoamAction::Sit,
            ..
        }
    ));

    for _ in 0..8 {
        sim.wake(0.05);
        assert!(
            !matches!(sim.brain.state, BrainState::Returning { .. }),
            "the settle grace must delay the recall"
        );
    }
    assert!(sim.tick_until_wake(1.0, 0.05, |b| matches!(
        b.state,
        BrainState::Returning { .. }
    )));
}

#[test]
fn laser_chase_ignores_wake_input() {
    let mut sim = Sim::new();
    sim.set_laser(true);
    sim.tick_until(3.0, 0.05, |b| {
        b.is_laser_active() && matches!(b.state, BrainState::Roam { .. })
    });

    for _ in 0..20 {
        sim.wake(0.05);
        assert!(
            matches!(
                sim.brain.state,
                BrainState::Roam {
                    action: RoamAction::ChaseLaser,
                    ..
                }
            ),
            "the cat is hypnotised by the laser and must not go home"
        );
    }
}

#[test]
fn the_cat_pounces_when_the_laser_comes_close() {
    let mut sim = Sim::new();
    sim.set_laser(true);
    sim.tick_until(3.0, 0.05, |b| {
        matches!(
            b.state,
            BrainState::Roam {
                action: RoamAction::ChaseLaser,
                ..
            }
        )
    });

    // Put the dot exactly on the cat's feet: tx/ty both collapse onto it.
    let pos = sim.brain.roam_pos();
    sim.brain.update_laser_pos((pos.0 + 100.0, pos.1 + 140.0));
    let frame = sim.tick(0.05);
    assert!(
        matches!(
            sim.brain.state,
            BrainState::Roam {
                action: RoamAction::Pounce { .. },
                ..
            }
        ),
        "a dot under the nose must trigger a pounce, got {:?}",
        sim.brain.state
    );
    assert!(frame.pose.pounce_arc >= 0.0);
}

#[test]
fn pounce_cooldown_prevents_immediate_repeats() {
    let mut sim = Sim::new();
    sim.set_laser(true);
    sim.tick_until(3.0, 0.05, |b| {
        matches!(
            b.state,
            BrainState::Roam {
                action: RoamAction::ChaseLaser,
                ..
            }
        )
    });
    let pos = sim.brain.roam_pos();
    sim.brain.update_laser_pos((pos.0 + 100.0, pos.1 + 140.0));
    sim.tick(0.05);

    // Finish the current pounce, then hold the dot still for half a second.
    assert!(sim.tick_until(1.0, 0.05, |b| {
        !matches!(
            b.state,
            BrainState::Roam {
                action: RoamAction::Pounce { .. },
                ..
            }
        )
    }));
    sim.brain.update_laser_pos((
        sim.brain.roam_pos().0 + 100.0,
        sim.brain.roam_pos().1 + 140.0,
    ));
    for _ in 0..10 {
        sim.tick(0.05);
        assert!(
            !matches!(
                sim.brain.state,
                BrainState::Roam {
                    action: RoamAction::Pounce { .. },
                    ..
                }
            ),
            "1.2 s pounce cooldown must block immediate repeats"
        );
    }

    let pounced_again = sim.tick_until(2.0, 0.05, |b| {
        matches!(
            b.state,
            BrainState::Roam {
                action: RoamAction::Pounce { .. },
                ..
            }
        )
    });
    assert!(
        pounced_again,
        "the cat should pounce again once the cooldown lapsed"
    );
}

// ------------------------------------------------------------------- Perching

#[test]
fn perch_sync_keeps_a_cat_on_a_still_valid_window() {
    let mut sim = Sim::new();
    sim.cfg.roam_window_perching = true;
    sim.roam();
    sim.tick(0.05); // prime last_work_area / last_scale

    let surface = perch(7, 400, 800, 400);
    sim.sync_perches(&[surface]);
    sim.brain.state = BrainState::Roam {
        action: RoamAction::Perched {
            perch_id: 7,
            anchor_x: 600.0,
            anchor_y: 400.0,
            sub_action: PerchSubAction::Sit,
            remaining: 6.0,
        },
        remaining: 6.0,
    };

    sim.sync_perches(&[surface]);
    assert!(
        matches!(
            sim.brain.state,
            BrainState::Roam {
                action: RoamAction::Perched { perch_id: 7, .. },
                ..
            }
        ),
        "an unchanged window must not dislodge the cat, got {:?}",
        sim.brain.state
    );

    sim.tick(0.05);
    assert!(matches!(
        sim.brain.state,
        BrainState::Roam {
            action: RoamAction::Perched { .. },
            ..
        }
    ));
}

#[test]
fn perch_sync_drops_a_cat_whose_window_disappeared() {
    let mut sim = Sim::new();
    sim.cfg.roam_window_perching = true;
    sim.roam();
    sim.tick(0.05);

    sim.brain.state = BrainState::Roam {
        action: RoamAction::Perched {
            perch_id: 7,
            anchor_x: 600.0,
            anchor_y: 400.0,
            sub_action: PerchSubAction::Loaf,
            remaining: 6.0,
        },
        remaining: 6.0,
    };
    sim.sync_perches(&[perch(7, 400, 800, 400)]);
    sim.sync_perches(&[]);

    match sim.brain.state {
        BrainState::Roam {
            action: RoamAction::Walk { target_x, target_y },
            ..
        } => {
            assert_inside_work_area((target_x, target_y));
            assert!(
                target_y >= sim.brain.roam_pos().1,
                "the cat should climb down from the vanished window"
            );
        }
        other => panic!("expected a walk back down, got {other:?}"),
    }
}

#[test]
fn syncing_a_different_perch_set_releases_the_old_window() {
    let mut sim = Sim::new();
    sim.cfg.roam_window_perching = true;
    sim.roam();
    sim.tick(0.05);

    sim.brain.state = BrainState::Roam {
        action: RoamAction::Perched {
            perch_id: 7,
            anchor_x: 600.0,
            anchor_y: 400.0,
            sub_action: PerchSubAction::Sleep,
            remaining: 6.0,
        },
        remaining: 6.0,
    };
    sim.sync_perches(&[perch(7, 400, 800, 400)]);
    sim.sync_perches(&[perch(9, 900, 1400, 500)]);

    assert!(
        !matches!(
            sim.brain.state,
            BrainState::Roam {
                action: RoamAction::Perched { .. },
                ..
            }
        ),
        "perches are replaced, not merged, so window 7 is gone"
    );
}

#[test]
fn disabling_window_perching_takes_the_cat_off_its_perch() {
    let mut sim = Sim::new();
    sim.cfg.roam_window_perching = true;
    sim.roam();
    sim.tick(0.05);
    sim.sync_perches(&[perch(7, 400, 800, 400)]);
    sim.brain.state = BrainState::Roam {
        action: RoamAction::Perched {
            perch_id: 7,
            anchor_x: 600.0,
            anchor_y: 400.0,
            sub_action: PerchSubAction::Sit,
            remaining: 6.0,
        },
        remaining: 6.0,
    };

    sim.cfg.roam_window_perching = false;
    sim.tick(0.05);
    assert!(
        !matches!(
            sim.brain.state,
            BrainState::Roam {
                action: RoamAction::Perched { .. },
                ..
            }
        ),
        "turning the feature off must end the perch, got {:?}",
        sim.brain.state
    );
}

#[test]
fn narrow_windows_are_not_used_as_perches() {
    let mut sim = Sim::new();
    sim.cfg.roam_window_perching = true;
    sim.roam();
    sim.tick(0.05);

    // 100 px wide < the 220 px minimum perch width.
    let narrow = perch(11, 500, 600, 400);
    sim.sync_perches(&[narrow]);
    let pos = sim.brain.roam_pos();
    sim.brain.state = BrainState::Roam {
        action: RoamAction::MovingToPerch {
            perch_id: 11,
            target_x: pos.0,
            target_y: pos.1,
        },
        remaining: 3.0,
    };

    sim.tick(0.05);
    assert!(
        !matches!(
            sim.brain.state,
            BrainState::Roam {
                action: RoamAction::Perched { .. },
                ..
            }
        ),
        "narrow windows cannot hold a cat, got {:?}",
        sim.brain.state
    );
}
