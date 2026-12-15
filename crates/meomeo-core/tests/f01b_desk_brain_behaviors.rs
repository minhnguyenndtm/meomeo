//! F01-B — Daily Rhythm (MorningStretch / late-night Yawn) and Gentle Nudge
//! behaviours of `CatBrain`, plus the desk bubble priority order.
//!
//! These tests only use the public `meomeo-core` API, so they pin the contract
//! that `meomeo-win` (clock + settings plumbing) and `meomeo-render` (posa and
//! bubble drawing) rely on. They complement — they never duplicate — the unit
//! tests that already live in `crates/meomeo-core/src/brain.rs`.

use meomeo_core::{
    AudioTelemetry, BeatSensitivity, BrainState, BubbleKind, CatBrain, DeskIdleMode, DeskSubPose,
    Env, Facing, InputSnapshot, Rect, Rng, RoamZone,
};

/// Frame step used by the long behavioural runs (the brain clamps to 0.1).
const DT: f32 = 0.1;

fn base_env<'a>(rng: &'a mut Rng) -> Env<'a> {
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
        idle_minutes: 5,
        desk_idle_mode: DeskIdleMode::MusicThenDoze,
        roam_zone: RoamZone::FullScreen,
        roam_window_perching: false,
        petting_enabled: true,
        turbo_typing_enabled: true,
        turbo_typing_kpm_threshold: 200,
        audio: AudioTelemetry::default(),
        audio_reactive_visuals: false,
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

fn idle_snapshot() -> InputSnapshot {
    InputSnapshot::default()
}

fn work_snapshot() -> InputSnapshot {
    InputSnapshot {
        pressed_count: 1,
        had_keystroke: true,
        any_activity: true,
        wake_action: true,
        ..InputSnapshot::default()
    }
}

/// Gentle Nudge knobs applied to every frame of a run.
#[derive(Clone, Copy)]
struct NudgeOpts {
    minutes: u16,
    enabled: bool,
    pomodoro_off: bool,
}

const NUDGE_ON: NudgeOpts = NudgeOpts {
    minutes: 15,
    enabled: true,
    pomodoro_off: true,
};

/// Runs `ticks` frames and returns how many frames showed an active nudge.
fn run_ticks(
    brain: &mut CatBrain,
    rng: &mut Rng,
    snap: &InputSnapshot,
    dt: f32,
    ticks: usize,
    opts: NudgeOpts,
) -> usize {
    let mut nudge_frames = 0usize;
    for _ in 0..ticks {
        let mut env = base_env(rng);
        env.gentle_nudge_minutes = opts.minutes;
        env.gentle_nudge_enabled = opts.enabled;
        env.pomodoro_off = opts.pomodoro_off;
        let frame = brain.tick(dt, snap, &mut env);
        if frame.bubble == BubbleKind::WaterDrop || frame.pose.nudge_pulse > 0.0 {
            nudge_frames += 1;
        }
    }
    nudge_frames
}

/// Drives `ticks` idle frames at `date`/`hour` and reports
/// `(stretch_runs, stretch_frames, first_elapsed_s)`.
fn run_morning(
    brain: &mut CatBrain,
    rng: &mut Rng,
    date: &str,
    hour: u8,
    ticks: usize,
) -> (usize, usize, Option<f32>) {
    brain.set_local_date_and_hour(date, hour);
    let snap = idle_snapshot();
    let mut runs = 0usize;
    let mut frames = 0usize;
    let mut first_elapsed = None;
    let mut in_run = false;
    for _ in 0..ticks {
        let mut env = base_env(rng);
        let frame = brain.tick(DT, &snap, &mut env);
        let elapsed = match frame.pose.desk_sub {
            DeskSubPose::MorningStretch { elapsed_s } => Some(elapsed_s),
            _ => None,
        };
        if let Some(value) = elapsed {
            frames += 1;
            if !in_run {
                runs += 1;
            }
            if first_elapsed.is_none() {
                first_elapsed = Some(value);
            }
            in_run = true;
        } else {
            in_run = false;
        }
    }
    (runs, frames, first_elapsed)
}

// ---------------------------------------------------------------------------
// 1. Morning stretch happens once per date, only inside 05:00..=10:59.
// ---------------------------------------------------------------------------

#[test]
fn morning_stretch_once_per_date_between_0500_and_1059() {
    let mut rng = Rng::new(1101);
    let mut brain = CatBrain::new();

    // 04:59 (hour 4) is outside the morning window.
    let (runs, frames, _) = run_morning(&mut brain, &mut rng, "2026-03-01", 4, 90);
    assert_eq!((runs, frames), (0, 0), "04:59 must never stretch");

    // 05:00 opens the window: exactly one stretch, 2.4s long.
    let (runs, frames, first) = run_morning(&mut brain, &mut rng, "2026-03-01", 5, 120);
    assert_eq!(runs, 1, "05:00 must stretch exactly once");
    assert!(
        (first.unwrap() - DT).abs() < 1e-4,
        "stretch must start at its first frame, got {first:?}"
    );
    assert!(
        (20..=24).contains(&frames),
        "stretch envelope must be ~2.4s, got {frames} frames"
    );

    // Same date again: the greeting flag blocks a second stretch.
    let (runs, frames, _) = run_morning(&mut brain, &mut rng, "2026-03-01", 5, 120);
    assert_eq!((runs, frames), (0, 0), "must not repeat on the same date");

    // The next date re-arms the greeting.
    let (runs, _, first) = run_morning(&mut brain, &mut rng, "2026-03-02", 5, 120);
    assert_eq!(runs, 1, "a new date must stretch again");
    assert!((first.unwrap() - DT).abs() < 1e-4);

    // 10:59 is still inside the window.
    let (runs, frames, _) = run_morning(&mut brain, &mut rng, "2026-03-03", 10, 120);
    assert_eq!(runs, 1, "10:59 is inside the morning window");
    assert!((20..=24).contains(&frames));

    // 11:00 is outside it, even on a fresh date.
    let (runs, frames, _) = run_morning(&mut brain, &mut rng, "2026-03-04", 11, 120);
    assert_eq!((runs, frames), (0, 0), "11:00 must never stretch");
}

// ---------------------------------------------------------------------------
// 2. Morning stretch is cancelled immediately by user activity.
// ---------------------------------------------------------------------------

#[test]
fn morning_stretch_cancels_on_keystroke_hunting_or_manual_music() {
    let mut rng = Rng::new(1102);
    let idle = idle_snapshot();

    // --- A keystroke cancels it on the very same frame. -------------------
    let mut brain = CatBrain::new();
    brain.set_local_date_and_hour("2026-03-05", 8);
    let mut env = base_env(&mut rng);
    let started = brain.tick(DT, &idle, &mut env);
    assert!(matches!(
        started.pose.desk_sub,
        DeskSubPose::MorningStretch { .. }
    ));

    let mut env = base_env(&mut rng);
    let cancelled = brain.tick(DT, &work_snapshot(), &mut env);
    assert_eq!(cancelled.pose.desk_sub, DeskSubPose::Typing);

    let mut resumed = 0usize;
    for _ in 0..60 {
        let mut env = base_env(&mut rng);
        let frame = brain.tick(DT, &idle, &mut env);
        if matches!(frame.pose.desk_sub, DeskSubPose::MorningStretch { .. }) {
            resumed += 1;
        }
    }
    assert_eq!(
        resumed, 0,
        "a cancelled greeting must not resume on the same date"
    );

    // --- A hunting shake cancels it as soon as Hunting engages. ----------
    let mut brain = CatBrain::new();
    brain.set_local_date_and_hour("2026-03-05", 8);
    {
        let mut env = base_env(&mut rng);
        let started = brain.tick(DT, &idle, &mut env);
        assert!(matches!(
            started.pose.desk_sub,
            DeskSubPose::MorningStretch { .. }
        ));
    }
    let shake = InputSnapshot {
        mouse_dx: 90.0,
        mouse_dy: 0.0,
        any_activity: true,
        ..InputSnapshot::default()
    };
    let mut hunted = false;
    for _ in 0..30 {
        let mut env = base_env(&mut rng);
        let frame = brain.tick(0.016, &shake, &mut env);
        if matches!(frame.pose.desk_sub, DeskSubPose::Hunting(_)) {
            hunted = true;
            break;
        }
        assert!(matches!(
            frame.pose.desk_sub,
            DeskSubPose::MorningStretch { .. }
        ));
    }
    assert!(hunted, "a fast mouse shake must engage Hunting");
    let mut env = base_env(&mut rng);
    let after_hunt = brain.tick(0.016, &idle, &mut env);
    assert!(
        !matches!(after_hunt.pose.desk_sub, DeskSubPose::MorningStretch { .. }),
        "hunting must have cleared the stretch, got {:?}",
        after_hunt.pose.desk_sub
    );

    // --- Toggling manual music cancels it and shows the MusicNote. -------
    let mut brain = CatBrain::new();
    brain.set_local_date_and_hour("2026-03-06", 9);
    {
        let mut env = base_env(&mut rng);
        let started = brain.tick(DT, &idle, &mut env);
        assert!(matches!(
            started.pose.desk_sub,
            DeskSubPose::MorningStretch { .. }
        ));
    }
    brain.toggle_manual_music();
    assert!(brain.is_listening_music());
    let mut env = base_env(&mut rng);
    let listening = brain.tick(DT, &idle, &mut env);
    assert!(matches!(
        listening.pose.desk_sub,
        DeskSubPose::ListeningMusic { .. }
    ));
    assert_eq!(listening.bubble, BubbleKind::MusicNote);

    brain.toggle_manual_music();
    let mut resumed = 0usize;
    for _ in 0..60 {
        let mut env = base_env(&mut rng);
        let frame = brain.tick(DT, &idle, &mut env);
        if matches!(frame.pose.desk_sub, DeskSubPose::MorningStretch { .. }) {
            resumed += 1;
        }
    }
    assert_eq!(resumed, 0, "the music toggle must consume the greeting");
}

// ---------------------------------------------------------------------------
// 3. Late-night yawn lives in 23:00..=04:59 and obeys its 90s cooldown.
// ---------------------------------------------------------------------------

#[test]
fn late_night_yawn_respects_cooldown_and_never_at_noon() {
    let mut rng = Rng::new(1103);
    let idle = idle_snapshot();
    let work = work_snapshot();

    // 23:00 — the first yawn lands inside the short Idle window (4s..10s).
    let mut brain = CatBrain::new();
    brain.set_local_date_and_hour("2026-03-07", 23);
    let mut yawn_ticks: Vec<usize> = Vec::new();
    for index in 0..100 {
        let mut env = base_env(&mut rng);
        env.desk_idle_mode = DeskIdleMode::MusicOnly;
        let frame = brain.tick(DT, &idle, &mut env);
        if matches!(frame.pose.desk_sub, DeskSubPose::Yawn { .. }) {
            yawn_ticks.push(index);
        }
    }
    assert!(!yawn_ticks.is_empty(), "23:00 must yawn");
    let first_yawn = yawn_ticks[0];
    assert!(
        (38..=46).contains(&first_yawn),
        "first yawn must wait ~4s of idle, got tick {first_yawn}"
    );
    assert!(
        yawn_ticks.len() >= 12,
        "yawn envelope must be ~1.6s, got {} frames",
        yawn_ticks.len()
    );
    assert!(
        yawn_ticks.windows(2).all(|pair| pair[1] == pair[0] + 1),
        "yawn frames must be contiguous inside one run"
    );

    // Reset the work timer while the 90s cooldown is still running: the next
    // 4s..10s Idle window must stay yawn-free.
    let mut env = base_env(&mut rng);
    env.desk_idle_mode = DeskIdleMode::MusicOnly;
    brain.tick(DT, &work, &mut env);
    let mut blocked = 0usize;
    for _ in 0..90 {
        let mut env = base_env(&mut rng);
        env.desk_idle_mode = DeskIdleMode::MusicOnly;
        let frame = brain.tick(DT, &idle, &mut env);
        if matches!(frame.pose.desk_sub, DeskSubPose::Yawn { .. }) {
            blocked += 1;
        }
    }
    assert_eq!(blocked, 0, "the 90s cooldown must suppress a second yawn");

    // Burn past the cooldown, reset the timer, and the yawn returns.
    let mut env_burn = 0usize;
    for _ in 0..800 {
        let mut env = base_env(&mut rng);
        env.desk_idle_mode = DeskIdleMode::MusicOnly;
        let frame = brain.tick(DT, &idle, &mut env);
        if matches!(frame.pose.desk_sub, DeskSubPose::Yawn { .. }) {
            env_burn += 1;
        }
    }
    assert_eq!(env_burn, 0, "yawn must not fire while listening to music");

    let mut env = base_env(&mut rng);
    env.desk_idle_mode = DeskIdleMode::MusicOnly;
    brain.tick(DT, &work, &mut env);
    let mut second_yawn = 0usize;
    for _ in 0..90 {
        let mut env = base_env(&mut rng);
        env.desk_idle_mode = DeskIdleMode::MusicOnly;
        let frame = brain.tick(DT, &idle, &mut env);
        if matches!(frame.pose.desk_sub, DeskSubPose::Yawn { .. }) {
            second_yawn += 1;
        }
    }
    assert!(
        second_yawn > 0,
        "yawn must come back once the 90s cooldown has expired"
    );

    // 04:59 is still late night.
    let mut early = CatBrain::new();
    early.set_local_date_and_hour("2026-03-08", 4);
    let mut early_yawns = 0usize;
    for _ in 0..60 {
        let mut env = base_env(&mut rng);
        env.desk_idle_mode = DeskIdleMode::MusicOnly;
        let frame = early.tick(DT, &idle, &mut env);
        if matches!(frame.pose.desk_sub, DeskSubPose::Yawn { .. }) {
            early_yawns += 1;
        }
    }
    assert!(early_yawns > 0, "04:59 must still yawn");

    // 12:00 never yawns, even though the cat is genuinely Idle.
    let mut noon = CatBrain::new();
    noon.set_local_date_and_hour("2026-03-09", 12);
    let mut noon_idle = 0usize;
    let mut noon_yawns = 0usize;
    for _ in 0..140 {
        let mut env = base_env(&mut rng);
        env.desk_idle_mode = DeskIdleMode::MusicOnly;
        let frame = noon.tick(DT, &idle, &mut env);
        if frame.pose.desk_sub == DeskSubPose::Idle {
            noon_idle += 1;
        }
        if matches!(frame.pose.desk_sub, DeskSubPose::Yawn { .. }) {
            noon_yawns += 1;
        }
    }
    assert!(noon_idle > 0, "noon must reach the plain Idle pose");
    assert_eq!(noon_yawns, 0, "12:00 must never yawn");
}

// ---------------------------------------------------------------------------
// 4. Gentle Nudge gating and pause accounting.
// ---------------------------------------------------------------------------

#[test]
fn gentle_nudge_flag_pomodoro_and_pause_accumulation() {
    let mut rng = Rng::new(1104);
    let work = work_snapshot();
    let idle = idle_snapshot();

    // (a) Disabled flag: > 15 min of continuous work must never nudge.
    let mut brain = CatBrain::new();
    let disabled = NudgeOpts {
        enabled: false,
        ..NUDGE_ON
    };
    let hits = run_ticks(&mut brain, &mut rng, &work, DT, 9500, disabled);
    assert_eq!(hits, 0, "a disabled Gentle Nudge must never fire");

    // (b) An active Pomodoro suppresses it with the same workload.
    let mut brain = CatBrain::new();
    let focus = NudgeOpts {
        pomodoro_off: false,
        ..NUDGE_ON
    };
    let hits = run_ticks(&mut brain, &mut rng, &work, DT, 9500, focus);
    assert_eq!(hits, 0, "an active Pomodoro must suppress Gentle Nudge");

    // (c) A 100s pause (< 120s) keeps the work accumulating.
    let mut brain = CatBrain::new();
    let hits = run_ticks(&mut brain, &mut rng, &work, DT, 6000, NUDGE_ON);
    assert_eq!(hits, 0, "10 min of work is below the 15 min limit");
    let hits = run_ticks(&mut brain, &mut rng, &idle, DT, 1000, NUDGE_ON);
    assert_eq!(hits, 0, "a 100s pause must not fire the nudge itself");
    let mut fired = false;
    for _ in 0..2400 {
        if run_ticks(&mut brain, &mut rng, &work, DT, 1, NUDGE_ON) > 0 {
            fired = true;
            break;
        }
    }
    assert!(
        fired,
        "a 100s pause must keep the 600s of work counting past 15 min"
    );

    // (d) Resting >= 120s resets the accumulator.
    let mut brain = CatBrain::new();
    run_ticks(&mut brain, &mut rng, &work, DT, 6000, NUDGE_ON);
    let rest = run_ticks(&mut brain, &mut rng, &idle, DT, 1300, NUDGE_ON);
    assert_eq!(rest, 0);
    let after_rest = run_ticks(&mut brain, &mut rng, &work, DT, 3000, NUDGE_ON);
    assert_eq!(after_rest, 0, "resting 130s must reset the accumulator");

    // (e) Leaving the Desk resets the accumulator too.
    let mut brain = CatBrain::new();
    run_ticks(&mut brain, &mut rng, &work, DT, 6000, NUDGE_ON);
    {
        let mut env = base_env(&mut rng);
        brain.send_roaming(&mut env);
    }
    assert!(brain.is_roaming_or_transitioning());
    run_ticks(&mut brain, &mut rng, &idle, DT, 10, NUDGE_ON);
    brain.call_back();
    let mut back_on_desk = false;
    for _ in 0..400 {
        let mut env = base_env(&mut rng);
        brain.tick(0.05, &idle, &mut env);
        if matches!(brain.state, BrainState::Desk(_)) {
            back_on_desk = true;
            break;
        }
    }
    assert!(back_on_desk, "the cat must walk back to the Desk");
    let after_trip = run_ticks(&mut brain, &mut rng, &work, DT, 3000, NUDGE_ON);
    assert_eq!(after_trip, 0, "leaving the Desk must reset the accumulator");
}

// ---------------------------------------------------------------------------
// 5. Bubble priority: Heart > WaterDrop > MusicNote.
// ---------------------------------------------------------------------------

#[test]
fn bubble_priority_heart_over_waterdrop_over_music_note() {
    let mut rng = Rng::new(1105);
    let mut brain = CatBrain::new();
    let work = work_snapshot();
    let idle = idle_snapshot();

    // 14m53s of work, just shy of the 15 min nudge limit.
    run_ticks(&mut brain, &mut rng, &work, DT, 8930, NUDGE_ON);

    // Manual music puts the cat in ListeningMusic with the ambient MusicNote.
    brain.toggle_manual_music();
    assert!(brain.is_listening_music());
    let mut env = base_env(&mut rng);
    env.gentle_nudge_minutes = NUDGE_ON.minutes;
    let music_frame = brain.tick(DT, &idle, &mut env);
    assert!(matches!(
        music_frame.pose.desk_sub,
        DeskSubPose::ListeningMusic { .. }
    ));
    assert_eq!(music_frame.bubble, BubbleKind::MusicNote);
    assert_eq!(music_frame.pose.nudge_pulse, 0.0);

    // Cross the limit: WaterDrop takes over but music keeps playing.
    let mut saw_drop = false;
    for _ in 0..100 {
        let mut env = base_env(&mut rng);
        env.gentle_nudge_minutes = NUDGE_ON.minutes;
        let frame = brain.tick(DT, &idle, &mut env);
        if frame.bubble == BubbleKind::WaterDrop {
            assert!(frame.pose.nudge_pulse > 0.0);
            assert!(matches!(
                frame.pose.desk_sub,
                DeskSubPose::ListeningMusic { .. }
            ));
            saw_drop = true;
            break;
        }
        assert_eq!(frame.bubble, BubbleKind::MusicNote);
    }
    assert!(saw_drop, "WaterDrop must replace MusicNote once nudging");

    // Petting: Heart outranks the still-active WaterDrop.
    brain.on_desk_petted();
    let mut env = base_env(&mut rng);
    env.gentle_nudge_minutes = NUDGE_ON.minutes;
    let pet_frame = brain.tick(DT, &idle, &mut env);
    assert_eq!(pet_frame.bubble, BubbleKind::Heart);
    assert!(
        pet_frame.pose.nudge_pulse > 0.0,
        "the nudge stays active under the heart"
    );

    // Heart expires -> WaterDrop comes back while the nudge window lasts.
    let mut back_to_drop = false;
    for _ in 0..20 {
        let mut env = base_env(&mut rng);
        env.gentle_nudge_minutes = NUDGE_ON.minutes;
        let frame = brain.tick(DT, &idle, &mut env);
        if frame.bubble == BubbleKind::WaterDrop {
            back_to_drop = true;
            break;
        }
        assert_eq!(frame.bubble, BubbleKind::Heart);
    }
    assert!(back_to_drop, "WaterDrop must return after the heart fades");

    // Nudge expires -> MusicNote comes back without leaving ListeningMusic.
    let mut back_to_music = false;
    for _ in 0..130 {
        let mut env = base_env(&mut rng);
        env.gentle_nudge_minutes = NUDGE_ON.minutes;
        let frame = brain.tick(DT, &idle, &mut env);
        assert!(matches!(
            frame.pose.desk_sub,
            DeskSubPose::ListeningMusic { .. }
        ));
        if frame.bubble == BubbleKind::MusicNote {
            assert_eq!(frame.pose.nudge_pulse, 0.0);
            back_to_music = true;
            break;
        }
        assert_eq!(frame.bubble, BubbleKind::WaterDrop);
    }
    assert!(back_to_music, "MusicNote must return after the nudge ends");
}

// ---------------------------------------------------------------------------
// 6. Turbo Typing: the enable flag and the 4.0s ramp-up gate.
// ---------------------------------------------------------------------------

/// Typing snapshot carrying a live keystroke, which keeps the brain's
/// `since_last_key_s` at zero (Turbo Typing needs it to stay <= 2.0s).
fn typing_snapshot(kpm: u32) -> InputSnapshot {
    InputSnapshot {
        pressed_count: 1,
        had_keystroke: true,
        any_activity: true,
        kpm,
        ..InputSnapshot::default()
    }
}

#[test]
fn turbo_typing_disabled_never_activates_and_ramps_up_after_four_seconds() {
    let mut rng = Rng::new(1106);
    // 260 KPM sits well above the 200 KPM threshold configured by `base_env`.
    let high = typing_snapshot(260);

    // (a) Disabled: 6s of fast typing must leave the animation flag off.
    let mut brain = CatBrain::new();
    for _ in 0..60 {
        let mut env = base_env(&mut rng);
        env.turbo_typing_enabled = false;
        let frame = brain.tick(DT, &high, &mut env);
        assert_eq!(frame.pose.desk_sub, DeskSubPose::Typing);
        assert!(
            !frame.pose.turbo_typing,
            "turbo must never activate while its setting is disabled"
        );
    }

    // (b) Enabled: 3.5s of sustained typing at/above the threshold is not enough.
    let mut brain = CatBrain::new();
    for frame_index in 1..=35 {
        let mut env = base_env(&mut rng);
        let frame = brain.tick(DT, &high, &mut env);
        assert!(
            !frame.pose.turbo_typing,
            "turbo activated after only {frame_index} frames ({:.1}s)",
            frame_index as f32 * DT
        );
    }

    // (c) Crossing 4.0s engages Turbo Typing.
    let mut first_turbo = None;
    for frame_index in 36..=45 {
        let mut env = base_env(&mut rng);
        let frame = brain.tick(DT, &high, &mut env);
        if frame.pose.turbo_typing {
            assert_eq!(frame.pose.desk_sub, DeskSubPose::Typing);
            first_turbo = Some(frame_index);
            break;
        }
    }
    let first_turbo = first_turbo.expect("turbo must engage once 4.0s is crossed");
    assert!(
        (36..=41).contains(&first_turbo),
        "turbo must engage right at 4.0s, got frame {first_turbo}"
    );
}

// ---------------------------------------------------------------------------
// 7. Turbo Typing: 75% hysteresis band and the 2.0s no-keystroke exit.
// ---------------------------------------------------------------------------

#[test]
fn turbo_typing_hysteresis_band_holds_and_idle_exits_after_two_seconds() {
    let mut rng = Rng::new(1107);
    let high = typing_snapshot(260);
    let mut brain = CatBrain::new();

    // Engage turbo with 5s of fast typing.
    let mut engaged = false;
    for _ in 0..50 {
        let mut env = base_env(&mut rng);
        let frame = brain.tick(DT, &high, &mut env);
        engaged = frame.pose.turbo_typing;
    }
    assert!(engaged, "turbo must engage before the hysteresis checks");

    // 170 KPM lies inside the 150..200 band (75%..100% of the threshold).
    for _ in 0..5 {
        let mut env = base_env(&mut rng);
        let frame = brain.tick(DT, &typing_snapshot(170), &mut env);
        assert!(
            frame.pose.turbo_typing,
            "170 KPM is inside the 75%..100% hysteresis band"
        );
    }

    // 150 KPM is exactly 75% of the threshold: the band floor is inclusive.
    let mut env = base_env(&mut rng);
    let at_floor = brain.tick(DT, &typing_snapshot(150), &mut env);
    assert!(
        at_floor.pose.turbo_typing,
        "150 KPM is the inclusive 75% band floor"
    );

    // 149 KPM drops below 75%: turbo switches off on that very frame.
    let mut env = base_env(&mut rng);
    let below_floor = brain.tick(DT, &typing_snapshot(149), &mut env);
    assert!(
        !below_floor.pose.turbo_typing,
        "149 KPM is below the 75% band floor"
    );

    // Re-engage, then stop typing while the reported KPM stays at 260.
    let mut reengaged = false;
    for _ in 0..50 {
        let mut env = base_env(&mut rng);
        let frame = brain.tick(DT, &high, &mut env);
        reengaged = frame.pose.turbo_typing;
    }
    assert!(reengaged, "turbo must re-engage after the KPM recovers");

    let quiet = InputSnapshot {
        kpm: 260,
        ..InputSnapshot::default()
    };
    // 1.9s without a keystroke is still inside the 2.0s grace window.
    for _ in 0..19 {
        let mut env = base_env(&mut rng);
        let frame = brain.tick(DT, &quiet, &mut env);
        assert!(
            frame.pose.turbo_typing,
            "the 2.0s no-keystroke grace must not have expired yet"
        );
    }

    // Crossing 2.0s without a keystroke deactivates turbo.
    let mut first_off = None;
    for frame_index in 20..=30 {
        let mut env = base_env(&mut rng);
        let frame = brain.tick(DT, &quiet, &mut env);
        if !frame.pose.turbo_typing {
            first_off = Some(frame_index);
            break;
        }
    }
    let first_off = first_off.expect("idling past 2.0s must deactivate turbo");
    assert!(
        (20..=23).contains(&first_off),
        "turbo must drop just past 2.0s of no keystrokes, got frame {first_off}"
    );
}

// ---------------------------------------------------------------------------
// 8. Hunting interrupts ListeningMusic, faces the cursor and releases after
//    the 1.2s shake hold.
// ---------------------------------------------------------------------------

/// Env with playing system audio, which drives `ListeningMusic` on its own
/// (no manual toggle, so hunting cannot silently clear the music flag).
fn listening_env<'a>(rng: &'a mut Rng) -> Env<'a> {
    let mut env = base_env(rng);
    env.audio = AudioTelemetry {
        is_active: true,
        peak_level: 0.55,
        seq: 1,
        ..AudioTelemetry::default()
    };
    env
}

#[test]
fn hunting_interrupts_listening_music_faces_cursor_and_releases_after_shake() {
    let mut rng = Rng::new(1108);
    let idle = idle_snapshot();
    let mut brain = CatBrain::new();

    // Audio-driven ListeningMusic: 4s of idle with active system audio.
    for _ in 0..40 {
        let mut env = listening_env(&mut rng);
        brain.tick(DT, &idle, &mut env);
    }
    assert!(
        brain.is_listening_music(),
        "audio must drive ListeningMusic"
    );
    let mut env = listening_env(&mut rng);
    let music_frame = brain.tick(DT, &idle, &mut env);
    assert!(matches!(
        music_frame.pose.desk_sub,
        DeskSubPose::ListeningMusic { .. }
    ));
    assert_eq!(music_frame.bubble, BubbleKind::MusicNote);

    // Rapid cursor shake (90px per 16ms frame = 5625px/s) engages Hunting as
    // soon as the 0.25s hold elapses; the music note is interrupted at once.
    let shake = InputSnapshot {
        mouse_dx: 90.0,
        mouse_dy: 0.0,
        any_activity: true,
        ..InputSnapshot::default()
    };
    let mut hunting_at = None;
    for frame_index in 0..40 {
        let mut env = listening_env(&mut rng);
        env.cursor_rel = (-250.0, 0.0);
        let frame = brain.tick(0.016, &shake, &mut env);
        if matches!(frame.pose.desk_sub, DeskSubPose::Hunting(_)) {
            assert_eq!(
                frame.pose.desk_sub,
                DeskSubPose::Hunting(Facing::Left),
                "hunting must face the cursor on the left side"
            );
            assert_eq!(
                frame.bubble,
                BubbleKind::None,
                "the music note must be interrupted while hunting"
            );
            hunting_at = Some(frame_index);
            break;
        }
        assert!(
            matches!(frame.pose.desk_sub, DeskSubPose::ListeningMusic { .. }),
            "hunting engaged before the 0.25s shake hold, frame {frame_index}"
        );
    }
    let hunting_at = hunting_at.expect("rapid shaking must engage Hunting");
    assert!(
        (15..=28).contains(&hunting_at),
        "Hunting must engage within ~0.45s of the shake, got frame {hunting_at}"
    );

    // Stop shaking: Hunting persists for the 1.2s exit hold, then releases.
    let calm = idle_snapshot();
    let mut released_at = None;
    for frame_index in 0..120 {
        let mut env = listening_env(&mut rng);
        env.cursor_rel = (-250.0, 0.0);
        let frame = brain.tick(0.016, &calm, &mut env);
        if !matches!(frame.pose.desk_sub, DeskSubPose::Hunting(_)) {
            released_at = Some(frame_index);
            break;
        }
    }
    let released_at = released_at.expect("Hunting must release after the shake stops");
    assert!(
        (70..=95).contains(&released_at),
        "Hunting must hold ~1.2s after the shake, got frame {released_at} (~{:.2}s)",
        released_at as f32 * 0.016
    );

    // With audio still playing, the cat returns to ListeningMusic (which needs
    // 1.5s of desk idle to re-engage after the hunt).
    let mut music_back_at = None;
    for frame_index in 0..200 {
        let mut env = listening_env(&mut rng);
        env.cursor_rel = (-250.0, 0.0);
        let frame = brain.tick(0.016, &calm, &mut env);
        if matches!(frame.pose.desk_sub, DeskSubPose::ListeningMusic { .. }) {
            assert_eq!(frame.bubble, BubbleKind::MusicNote);
            music_back_at = Some(frame_index);
            break;
        }
    }
    let music_back_at = music_back_at.expect("ListeningMusic must resume after the hunt");
    assert!(
        (85..=110).contains(&music_back_at),
        "ListeningMusic must resume ~1.5s after Hunting releases, got frame {music_back_at}"
    );
}

// ---------------------------------------------------------------------------
// 9. DeskIdleMode: DozeOnly skips music, MusicOnly never dozes.
// ---------------------------------------------------------------------------

#[test]
fn desk_idle_modes_doze_only_skips_music_and_music_only_never_dozes() {
    let mut rng = Rng::new(1109);
    let idle = idle_snapshot();

    // (a) DozeOnly: Idle until the 25s doze window, then straight to Dozing.
    let mut brain = CatBrain::new();
    let mut first_dozing = None;
    for frame_index in 0..400 {
        let mut env = base_env(&mut rng);
        env.desk_idle_mode = DeskIdleMode::DozeOnly;
        let frame = brain.tick(DT, &idle, &mut env);
        assert!(
            !matches!(frame.pose.desk_sub, DeskSubPose::ListeningMusic { .. }),
            "DozeOnly must never enter ListeningMusic, frame {frame_index}"
        );
        match frame.pose.desk_sub {
            DeskSubPose::Dozing => {
                assert_eq!(frame.bubble, BubbleKind::Zzz, "Dozing must show Zzz");
                if first_dozing.is_none() {
                    first_dozing = Some(frame_index);
                }
            }
            DeskSubPose::Idle => {
                assert!(
                    first_dozing.is_none(),
                    "DozeOnly must not fall back to Idle after Dozing, frame {frame_index}"
                );
            }
            other => panic!("unexpected DozeOnly sub-pose {other:?} at frame {frame_index}"),
        }
    }
    let first_dozing = first_dozing.expect("DozeOnly must reach Dozing");
    assert!(
        (245..=252).contains(&first_dozing),
        "DozeOnly must doze at ~25s, got frame {first_dozing} (~{:.1}s)",
        first_dozing as f32 * DT
    );

    // (b) MusicOnly: ListeningMusic at ~10s and still there well past the
    // 45s doze timeout, never Dozing.
    let mut brain = CatBrain::new();
    let mut first_music = None;
    for frame_index in 0..900 {
        let mut env = base_env(&mut rng);
        env.desk_idle_mode = DeskIdleMode::MusicOnly;
        let frame = brain.tick(DT, &idle, &mut env);
        assert!(
            !matches!(frame.pose.desk_sub, DeskSubPose::Dozing),
            "MusicOnly must never doze, frame {frame_index}"
        );
        if matches!(frame.pose.desk_sub, DeskSubPose::ListeningMusic { .. }) {
            assert_eq!(frame.bubble, BubbleKind::MusicNote);
            if first_music.is_none() {
                first_music = Some(frame_index);
            }
        }
    }
    let first_music = first_music.expect("MusicOnly must reach ListeningMusic");
    assert!(
        (95..=102).contains(&first_music),
        "MusicOnly must start listening at ~10s, got frame {first_music}"
    );

    let mut env = base_env(&mut rng);
    env.desk_idle_mode = DeskIdleMode::MusicOnly;
    let late = brain.tick(DT, &idle, &mut env);
    assert!(
        matches!(late.pose.desk_sub, DeskSubPose::ListeningMusic { .. }),
        "MusicOnly must still be listening after ~90s, past the 45s doze timeout"
    );
    assert_eq!(late.bubble, BubbleKind::MusicNote);
}
