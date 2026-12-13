use crate::audio::{AudioReactiveOutput, AudioReactiveState, AudioTelemetry};
use crate::config::{BeatSensitivity, DeskIdleMode, RoamZone};
use crate::input::{InputSnapshot, PawDepth, PawZone, PettingDetector, PettingOutput};
use crate::math::{lerp, smoothstep, Rng, Spring};
use crate::pose::{
    BubbleKind, DeskSubPose, Facing, LeftPawMode, Pose, RightPawMode, RoamSubPose, ViewMode,
};

pub const DESK_CANVAS_W: f32 = 360.0;
pub const DESK_CANVAS_H: f32 = 320.0;
pub const ROAM_CANVAS_W: f32 = 200.0;
pub const ROAM_CANVAS_H: f32 = 200.0;

const HUNT_ENTER_SPEED_PX_S: f32 = 2500.0;
const HUNT_ENTER_HOLD_S: f32 = 0.25;
const HUNT_EXIT_HOLD_S: f32 = 1.2;

const MUSIC_ENTER_IDLE_S: f32 = 10.0;
const MUSIC_TO_DOZE_IDLE_S: f32 = 45.0;
const DOZE_ONLY_IDLE_S: f32 = 25.0;
const MUSIC_BEAT_RAD_S: f32 = (110.0 / 60.0) * std::f32::consts::TAU;

const ROAM_WALK_SPEED_PX_S: f32 = 95.0;
const RETURN_RUN_SPEED_PX_S: f32 = 210.0;
const ROAM_FEET_OFFSET_Y: f32 = 188.0;
const LASER_CHASE_SPEED_PX_S: f32 = 185.0;
const POUNCE_TRIGGER_DIST_PX: f32 = 55.0;
const POUNCE_DURATION_S: f32 = 0.55;
const POUNCE_COOLDOWN_S: f32 = 1.2;
const PAW_SLAP_HOLD_S: f32 = 0.12;
const PAW_MID_WINDOW_S: f32 = 0.04;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PawSide {
    Left,
    Right,
}

impl PawSide {
    const fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct PawSlapState {
    hold_s: f32,
    depth: PawDepth,
    rest_s: f32,
}

impl PawSlapState {
    const fn new() -> Self {
        Self {
            hold_s: 0.0,
            depth: PawDepth::Outer,
            rest_s: 0.0,
        }
    }

    fn advance(&mut self, dt: f32) {
        self.hold_s = (self.hold_s - dt).max(0.0);
        if self.hold_s > 0.0 {
            self.rest_s = 0.0;
        } else {
            self.rest_s = (self.rest_s + dt).min(60.0);
        }
    }

    fn trigger(&mut self, depth: PawDepth) {
        self.hold_s = PAW_SLAP_HOLD_S;
        self.depth = depth;
        self.rest_s = 0.0;
    }

    fn is_slapping(&self) -> bool {
        self.hold_s > 0.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerchSurface {
    pub id: u64,
    pub left: i32,
    pub right: i32,
    pub top: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerchSubAction {
    Sit,
    Loaf,
    Sleep,
}

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w * 0.5, self.y + self.h * 0.5)
    }

    /// Clamps a window's top-left `(x, y)` with size `(win_w, win_h)` so it stays
    /// fully inside this work area (falling back to `(min_x, min_y)` if larger than the area).
    pub fn clamp_window_pos(&self, x: i32, y: i32, win_w: i32, win_h: i32) -> (i32, i32) {
        let min_x = self.x.round() as i32;
        let min_y = self.y.round() as i32;
        let max_x = (self.x + self.w).round() as i32 - win_w.max(1);
        let max_y = (self.y + self.h).round() as i32 - win_h.max(1);
        let cx = if max_x >= min_x {
            x.clamp(min_x, max_x)
        } else {
            min_x
        };
        let cy = if max_y >= min_y {
            y.clamp(min_y, max_y)
        } else {
            min_y
        };
        (cx, cy)
    }
}

pub struct Env<'a> {
    /// Home DeskWindow bounding rect in screen pixels (already scaled).
    pub desk_rect: Rect,
    /// Work area of the monitor containing the cat (screen pixels).
    pub work_area: Rect,
    /// Current cursor position in screen pixels.
    pub cursor_pos: (f32, f32),
    /// Cursor position relative to DeskWindow center in screen pixels.
    pub cursor_rel: (f32, f32),
    /// Configured idle minutes before roaming (0 = never roam automatically).
    pub idle_minutes: u32,
    /// Configured behavior while idle on the desk.
    pub desk_idle_mode: DeskIdleMode,
    /// Where the cat is allowed to roam when idle.
    pub roam_zone: RoamZone,
    /// Allow roaming cat to hop onto top edges of visible windows.
    pub roam_window_perching: bool,
    /// Enable gentle cursor petting detection on head hitboxes.
    pub petting_enabled: bool,
    /// Enable Turbo Typing animation when KPM sustains above threshold.
    pub turbo_typing_enabled: bool,
    /// KPM threshold to enter Turbo Typing mode.
    pub turbo_typing_kpm_threshold: u32,
    /// Windows system audio telemetry (activity, peak level, source kind).
    pub audio: AudioTelemetry,
    /// Enable beat-reactive visual response in ListeningMusic.
    pub audio_reactive_visuals: bool,
    /// Beat detection sensitivity threshold.
    pub audio_beat_sensitivity: BeatSensitivity,
    /// True during a Pomodoro Focus phase so the cat stays at the desk.
    pub suppress_auto_roam: bool,
    /// Enable time-of-day Daily Rhythm (morning stretch & late-night yawn/doze).
    pub daily_rhythm_enabled: bool,
    /// Enable Gentle Nudge break/hydration reminders when Pomodoro is Off.
    pub gentle_nudge_enabled: bool,
    /// Continuous work minutes before triggering a Gentle Nudge (15..=180).
    pub gentle_nudge_minutes: u16,
    /// True when Pomodoro timer is in `PomodoroPhase::Off`.
    pub pomodoro_off: bool,
    /// Current UI scale (0.6..=1.5).
    pub scale: f32,
    pub rng: &'a mut Rng,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DeskMode {
    Typing,
    Idle,
    Hunting,
    Dozing,
    ListeningMusic,
    MorningStretch,
    Yawn,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RoamAction {
    Walk {
        target_x: f32,
        target_y: f32,
    },
    Sit,
    Loaf,
    Groom,
    Sleep,
    Dragged,
    MovingToPerch {
        perch_id: u64,
        target_x: f32,
        target_y: f32,
    },
    Perched {
        perch_id: u64,
        anchor_x: f32,
        anchor_y: f32,
        sub_action: PerchSubAction,
        remaining: f32,
    },
    ChaseLaser,
    Pounce {
        t: f32,
        target_x: f32,
        target_y: f32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BrainState {
    Desk(DeskMode),
    Leaving {
        t: f32,
        start_x: f32,
        start_y: f32,
        end_x: f32,
        end_y: f32,
    },
    Roam {
        action: RoamAction,
        remaining: f32,
    },
    Returning {
        phase: ReturnPhase,
        t: f32,
        start_x: f32,
        start_y: f32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReturnPhase {
    RunningHome,
    JumpingUp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveWindow {
    Desk,
    Roam,
}

#[derive(Debug, Clone)]
pub struct CatFrame {
    pub active_window: ActiveWindow,
    /// Top-left of RoamWindow in screen pixels (aligned so handoff is seamless).
    pub roam_pos: (f32, f32),
    pub pose: Pose,
    pub bubble: BubbleKind,
    pub bubble_phase: f32,
    /// True when the cat is actively animating and needs ~60fps updates.
    pub high_activity: bool,
}

pub struct CatBrain {
    pub state: BrainState,
    idle_s: f32,
    desk_action_idle_s: f32,
    music_beat_phase: f32,
    manual_music: bool,
    manual_music_grace_s: f32,
    roam_wake_grace_s: f32,
    mouse_speed_ema: f32,
    hunt_above_s: f32,
    hunt_below_s: f32,
    hunting: bool,

    // Smooth springs
    gaze_x: Spring,
    gaze_y: Spring,
    body_squash: Spring,
    pupil_scale: Spring,
    eye_open: Spring,

    // Phases & two-paw timers
    time_s: f32,
    blink_timer_s: f32,
    blink_progress_s: f32,
    tail_phase: f32,
    walk_phase: f32,
    groom_phase: f32,
    left_paw: PawSlapState,
    right_paw: PawSlapState,
    next_center_side: PawSide,
    space_active_side: Option<PawSide>,

    // Roam position (top-left of RoamWindow in screen coords)
    roam_x: f32,
    roam_y: f32,
    facing: Facing,

    // Bubble state
    heart_remaining_s: f32,
    bubble_phase: f32,
    audio_reactive: AudioReactiveState,
    last_audio_output: AudioReactiveOutput,
    music_note_cooldown_s: f32,
    music_note_timer_s: f32,
    music_note_phase: f32,
    since_music_onset_s: f32,

    // Living Pet v0.8.0 state
    perch_surfaces: Vec<PerchSurface>,
    last_work_area: Rect,
    last_scale: f32,
    petting: PettingDetector,
    last_cursor_pos: Option<(f32, f32)>,
    turbo_sustain_s: f32,
    turbo_active: bool,
    since_last_key_s: f32,
    turbo_phase: f32,
    laser_active: bool,
    laser_pos: (f32, f32),
    pounce_start: (f32, f32),
    pounce_cooldown_s: f32,
    last_pounce_arc: f32,
    reactive_flash: f32,

    // Daily Rhythm & Gentle Nudge v0.9.5 state
    local_hour: Option<u8>,
    today_ymd: String,
    morning_greeted_ymd: Option<String>,
    morning_stretch_s: Option<f32>,
    yawn_elapsed_s: Option<f32>,
    yawn_cooldown_s: f32,
    continuous_work_s: f32,
    nudge_idle_reset_s: f32,
    nudge_active_s: f32,
    nudge_phase_s: f32,
}

impl CatBrain {
    pub fn new() -> Self {
        Self {
            state: BrainState::Desk(DeskMode::Idle),
            idle_s: 0.0,
            desk_action_idle_s: 0.0,
            music_beat_phase: 0.0,
            manual_music: false,
            manual_music_grace_s: 0.0,
            roam_wake_grace_s: 0.0,
            mouse_speed_ema: 0.0,
            hunt_above_s: 0.0,
            hunt_below_s: 0.0,
            hunting: false,
            gaze_x: Spring::new(0.0),
            gaze_y: Spring::new(0.0),
            body_squash: Spring::new(1.0),
            pupil_scale: Spring::new(1.0),
            eye_open: Spring::new(1.0),
            time_s: 0.0,
            blink_timer_s: 3.2,
            blink_progress_s: -1.0,
            tail_phase: 0.0,
            walk_phase: 0.0,
            groom_phase: 0.0,
            left_paw: PawSlapState::new(),
            right_paw: PawSlapState::new(),
            next_center_side: PawSide::Left,
            space_active_side: None,
            roam_x: 0.0,
            roam_y: 0.0,
            facing: Facing::Right,
            heart_remaining_s: 0.0,
            bubble_phase: 0.0,
            audio_reactive: AudioReactiveState::new(),
            last_audio_output: AudioReactiveOutput::default(),
            music_note_cooldown_s: 0.0,
            music_note_timer_s: 0.0,
            music_note_phase: 0.0,
            since_music_onset_s: 0.0,
            perch_surfaces: Vec::new(),
            last_work_area: Rect {
                x: 0.0,
                y: 0.0,
                w: 1920.0,
                h: 1040.0,
            },
            last_scale: 1.0,
            petting: PettingDetector::new(),
            last_cursor_pos: None,
            turbo_sustain_s: 0.0,
            turbo_active: false,
            since_last_key_s: 60.0,
            turbo_phase: 0.0,
            laser_active: false,
            laser_pos: (0.0, 0.0),
            pounce_start: (0.0, 0.0),
            pounce_cooldown_s: 0.0,
            last_pounce_arc: 0.0,
            reactive_flash: 0.0,
            local_hour: None,
            today_ymd: String::new(),
            morning_greeted_ymd: None,
            morning_stretch_s: None,
            yawn_elapsed_s: None,
            yawn_cooldown_s: 0.0,
            continuous_work_s: 0.0,
            nudge_idle_reset_s: 0.0,
            nudge_active_s: 0.0,
            nudge_phase_s: 0.0,
        }
    }

    pub fn set_local_hour(&mut self, hour: u8) {
        self.local_hour = Some(hour.min(23));
    }

    pub fn set_local_date_and_hour(&mut self, ymd: &str, hour: u8) {
        if self.today_ymd != ymd {
            self.today_ymd = ymd.to_string();
        }
        self.local_hour = Some(hour.min(23));
    }

    pub fn is_laser_active(&self) -> bool {
        self.laser_active
    }

    pub fn update_laser_pos(&mut self, pos: (f32, f32)) {
        self.laser_pos = pos;
    }

    pub fn set_laser_active(&mut self, active: bool, env: &mut Env<'_>) {
        if active {
            self.laser_active = true;
            self.laser_pos = env.cursor_pos;
            self.pounce_cooldown_s = 0.0;
            self.last_pounce_arc = 0.0;
            if matches!(self.state, BrainState::Desk(_)) {
                self.begin_leaving(env);
            } else if matches!(
                self.state,
                BrainState::Roam { .. } | BrainState::Returning { .. }
            ) {
                self.state = BrainState::Roam {
                    action: RoamAction::ChaseLaser,
                    remaining: 999.0,
                };
            }
        } else {
            self.laser_active = false;
            self.last_pounce_arc = 0.0;
            self.roam_wake_grace_s = self.roam_wake_grace_s.max(0.45);
            if matches!(
                self.state,
                BrainState::Roam {
                    action: RoamAction::ChaseLaser | RoamAction::Pounce { .. },
                    ..
                }
            ) {
                self.state = BrainState::Roam {
                    action: RoamAction::Sit,
                    remaining: 2.5,
                };
            }
        }
    }

    pub fn sync_perch_surfaces(&mut self, surfaces: &[PerchSurface]) {
        self.perch_surfaces.clear();
        self.perch_surfaces.extend_from_slice(surfaces);

        match self.state {
            BrainState::Roam {
                action:
                    RoamAction::Perched {
                        perch_id,
                        anchor_x,
                        anchor_y,
                        ..
                    },
                ..
            } => {
                let valid = surfaces.iter().find(|s| s.id == perch_id).is_some_and(|s| {
                    (s.top as f32 - anchor_y).abs() <= 12.0
                        && anchor_x >= (s.left + 40) as f32
                        && anchor_x <= (s.right - 40) as f32
                });
                if !valid {
                    let rw = ROAM_CANVAS_W * self.last_scale;
                    let rh = ROAM_CANVAS_H * self.last_scale;
                    let min_x = self.last_work_area.x;
                    let max_x = (self.last_work_area.x + self.last_work_area.w - rw).max(min_x);
                    let min_y = self.last_work_area.y;
                    let max_y = (self.last_work_area.y + self.last_work_area.h - rh).max(min_y);
                    let target_x = self.roam_x.clamp(min_x, max_x);
                    let target_y = (self.roam_y + 120.0 * self.last_scale).clamp(min_y, max_y);
                    self.state = BrainState::Roam {
                        action: RoamAction::Walk { target_x, target_y },
                        remaining: 3.0,
                    };
                }
            }
            BrainState::Roam {
                action: RoamAction::MovingToPerch { perch_id, .. },
                ..
            } if !surfaces.iter().any(|s| s.id == perch_id) => {
                self.state = BrainState::Roam {
                    action: RoamAction::Sit,
                    remaining: 0.5,
                };
            }
            _ => {}
        }
    }

    pub fn is_roaming_or_transitioning(&self) -> bool {
        !matches!(self.state, BrainState::Desk(_))
    }

    pub fn roam_pos(&self) -> (f32, f32) {
        (self.roam_x, self.roam_y)
    }

    pub fn suppress_roam_wake(&mut self, secs: f32) {
        self.roam_wake_grace_s = self.roam_wake_grace_s.max(secs);
    }

    pub fn is_listening_music(&self) -> bool {
        matches!(self.state, BrainState::Desk(DeskMode::ListeningMusic))
    }

    pub fn toggle_manual_music(&mut self) {
        if self.is_listening_music() || self.manual_music {
            self.manual_music = false;
            self.manual_music_grace_s = 0.0;
            self.desk_action_idle_s = 0.0;
            if matches!(self.state, BrainState::Desk(_)) {
                self.state = BrainState::Desk(DeskMode::Idle);
            }
        } else {
            self.manual_music = true;
            self.manual_music_grace_s = 0.25;
            self.hunting = false;
            self.hunt_above_s = 0.0;
            self.hunt_below_s = 0.0;
            if matches!(self.state, BrainState::Desk(_)) {
                self.state = BrainState::Desk(DeskMode::ListeningMusic);
            } else {
                self.begin_returning();
            }
        }
    }

    pub fn send_roaming(&mut self, env: &mut Env<'_>) {
        if matches!(self.state, BrainState::Desk(_)) {
            self.roam_wake_grace_s = self.roam_wake_grace_s.max(0.6);
            self.begin_leaving(env);
        }
    }

    pub fn call_back(&mut self) {
        match self.state {
            BrainState::Roam { .. } | BrainState::Leaving { .. } => {
                self.begin_returning();
            }
            BrainState::Desk(_) | BrainState::Returning { .. } => {}
        }
    }

    pub fn on_roam_clicked(&mut self) {
        if matches!(self.state, BrainState::Roam { .. }) {
            self.heart_remaining_s = 1.6;
            self.bubble_phase = 0.0;
        }
    }

    pub fn on_desk_petted(&mut self) {
        if matches!(self.state, BrainState::Desk(_)) {
            self.heart_remaining_s = 1.6;
            self.bubble_phase = 0.0;
        }
    }

    pub fn start_drag_roam(&mut self) {
        if matches!(self.state, BrainState::Roam { .. }) {
            self.state = BrainState::Roam {
                action: RoamAction::Dragged,
                remaining: 999.0,
            };
        }
    }

    pub fn move_drag_roam(&mut self, x: f32, y: f32, env: &Env<'_>) {
        let rw = ROAM_CANVAS_W * env.scale;
        let rh = ROAM_CANVAS_H * env.scale;
        let max_y = (env.work_area.y + env.work_area.h - rh).max(env.work_area.y);
        self.roam_x = x.clamp(
            env.work_area.x,
            (env.work_area.x + env.work_area.w - rw).max(env.work_area.x),
        );
        self.roam_y = if env.roam_zone == RoamZone::TaskbarEdge {
            max_y
        } else {
            y.clamp(env.work_area.y, max_y)
        };
    }

    pub fn end_drag_roam(&mut self, env: &mut Env<'_>) {
        if matches!(
            self.state,
            BrainState::Roam {
                action: RoamAction::Dragged,
                ..
            }
        ) {
            self.pick_next_roam_action(env);
        }
    }

    /// Computes the screen-space RoamWindow position whose cat center aligns with the DeskWindow seat.
    fn home_roam_pos(env: &Env<'_>) -> (f32, f32) {
        let seat_screen_x = env.desk_rect.x + 184.0 * env.scale;
        let seat_screen_y = env.desk_rect.y + 188.0 * env.scale;
        let rx = seat_screen_x - (ROAM_CANVAS_W * 0.5) * env.scale;
        let ry = seat_screen_y - (ROAM_CANVAS_H * 0.65) * env.scale;
        (rx, ry)
    }

    fn jump_land_pos(env: &mut Env<'_>) -> (f32, f32) {
        let (hx, hy) = Self::home_roam_pos(env);
        let rw = ROAM_CANVAS_W * env.scale;
        let rh = ROAM_CANVAS_H * env.scale;
        let min_x = env.work_area.x;
        let max_x = (env.work_area.x + env.work_area.w - rw).max(min_x);
        let min_y = env.work_area.y;
        let max_y = (env.work_area.y + env.work_area.h - rh).max(min_y);

        // Prefer landing near the bottom-side of the desk or slightly to the side.
        let dir = if hx + rw * 0.5 > env.work_area.x + env.work_area.w * 0.5 {
            -1.0
        } else {
            1.0
        };
        let lx = (hx + dir * 72.0 * env.scale).clamp(min_x, max_x);
        let ly = if env.roam_zone == RoamZone::TaskbarEdge {
            max_y
        } else {
            (hy + 54.0 * env.scale).clamp(min_y, max_y)
        };
        (lx, ly)
    }

    fn facing_from_dx(&mut self, dx: f32) {
        if dx > 1.0 {
            self.facing = Facing::Right;
        } else if dx < -1.0 {
            self.facing = Facing::Left;
        }
    }

    fn begin_leaving(&mut self, env: &mut Env<'_>) {
        let (sx, sy) = Self::home_roam_pos(env);
        let (ex, ey) = Self::jump_land_pos(env);
        self.roam_x = sx;
        self.roam_y = sy;
        self.facing = if ex >= sx {
            Facing::Right
        } else {
            Facing::Left
        };
        self.hunting = false;
        self.hunt_above_s = 0.0;
        self.hunt_below_s = 0.0;
        self.state = BrainState::Leaving {
            t: 0.0,
            start_x: sx,
            start_y: sy,
            end_x: ex,
            end_y: ey,
        };
    }

    fn begin_returning(&mut self) {
        self.heart_remaining_s = 0.0;
        self.state = BrainState::Returning {
            phase: ReturnPhase::RunningHome,
            t: 0.0,
            start_x: self.roam_x,
            start_y: self.roam_y,
        };
    }

    fn pick_next_roam_action(&mut self, env: &mut Env<'_>) {
        if self.laser_active {
            self.state = BrainState::Roam {
                action: RoamAction::ChaseLaser,
                remaining: 999.0,
            };
            return;
        }

        if env.roam_window_perching
            && env.roam_zone == RoamZone::FullScreen
            && !self.perch_surfaces.is_empty()
        {
            let cur_cx = self.roam_x + (ROAM_CANVAS_W * 0.5) * env.scale;
            let cur_cy = self.roam_y + ROAM_FEET_OFFSET_Y * env.scale;
            let valid: Vec<PerchSurface> = self
                .perch_surfaces
                .iter()
                .copied()
                .filter(|s| {
                    (s.right - s.left) >= 220
                        && (s.top as f32) >= env.work_area.y + 60.0
                        && (s.left as f32) < env.work_area.x + env.work_area.w - 80.0
                        && (s.right as f32) > env.work_area.x + 80.0
                })
                .collect();
            if !valid.is_empty() && env.rng.next_f32() < 0.35 {
                if let Some(best) = valid.iter().min_by(|a, b| {
                    let acx = (a.left + a.right) as f32 * 0.5;
                    let bcx = (b.left + b.right) as f32 * 0.5;
                    let ad2 = (acx - cur_cx).powi(2) + (a.top as f32 - cur_cy).powi(2);
                    let bd2 = (bcx - cur_cx).powi(2) + (b.top as f32 - cur_cy).powi(2);
                    ad2.total_cmp(&bd2)
                }) {
                    let min_ax = (best.left + 40) as f32;
                    let max_ax = (best.right - 40) as f32;
                    let anchor_x = if max_ax > min_ax {
                        env.rng.range_f32(min_ax, max_ax)
                    } else {
                        (best.left + best.right) as f32 * 0.5
                    };
                    let target_x = anchor_x - (ROAM_CANVAS_W * 0.5) * env.scale;
                    let target_y = best.top as f32 - ROAM_FEET_OFFSET_Y * env.scale;
                    self.facing_from_dx(target_x - self.roam_x);
                    self.state = BrainState::Roam {
                        action: RoamAction::MovingToPerch {
                            perch_id: best.id,
                            target_x,
                            target_y,
                        },
                        remaining: 8.0,
                    };
                    return;
                }
            }
        }

        let roll = env.rng.next_f32();
        let (action, duration) = if roll < 0.40 {
            let rw = ROAM_CANVAS_W * env.scale;
            let rh = ROAM_CANVAS_H * env.scale;
            let min_x = env.work_area.x;
            let max_x = (env.work_area.x + env.work_area.w - rw).max(min_x);
            let min_y = env.work_area.y;
            let max_y = (env.work_area.y + env.work_area.h - rh).max(min_y);

            // Walk around work area, slightly favouring the lower/outer bands like a desktop pet.
            let tx = env.rng.range_f32(min_x, max_x.max(min_x + 1.0));
            let ty = if env.roam_zone == RoamZone::TaskbarEdge {
                max_y
            } else if env.rng.next_f32() < 0.65 {
                let low_min = min_y + (max_y - min_y) * 0.55;
                env.rng.range_f32(low_min, max_y.max(low_min + 1.0))
            } else {
                env.rng.range_f32(min_y, max_y.max(min_y + 1.0))
            };
            let tx = tx.clamp(min_x, max_x);
            let ty = ty.clamp(min_y, max_y);
            self.facing_from_dx(tx - self.roam_x);
            (
                RoamAction::Walk {
                    target_x: tx,
                    target_y: ty,
                },
                env.rng.range_f32(4.0, 9.0),
            )
        } else if roll < 0.58 {
            (RoamAction::Sit, env.rng.range_f32(3.5, 7.0))
        } else if roll < 0.74 {
            (RoamAction::Loaf, env.rng.range_f32(4.5, 9.0))
        } else if roll < 0.88 {
            (RoamAction::Groom, env.rng.range_f32(3.0, 5.5))
        } else {
            (RoamAction::Sleep, env.rng.range_f32(6.0, 12.0))
        };
        self.state = BrainState::Roam {
            action,
            remaining: duration,
        };
    }

    pub fn tick(&mut self, dt: f32, snap: &InputSnapshot, env: &mut Env<'_>) -> CatFrame {
        let dt = dt.clamp(0.001, 0.1);
        self.time_s += dt;
        self.last_work_area = env.work_area;
        self.last_scale = env.scale;
        self.pounce_cooldown_s = (self.pounce_cooldown_s - dt).max(0.0);
        self.yawn_cooldown_s = (self.yawn_cooldown_s - dt).max(0.0);
        self.bubble_phase += dt * 2.2;
        if self.heart_remaining_s > 0.0 {
            self.heart_remaining_s = (self.heart_remaining_s - dt).max(0.0);
        }

        if snap.had_keystroke || !snap.paw_strokes.is_empty() {
            self.reactive_flash = 1.0;
        } else {
            self.reactive_flash = (self.reactive_flash - dt * 4.5).max(0.0);
        }

        if snap.pressed_count > 0 || snap.had_keystroke {
            self.since_last_key_s = 0.0;
        } else {
            self.since_last_key_s = (self.since_last_key_s + dt).min(60.0);
        }

        let turbo_thresh = env.turbo_typing_kpm_threshold.clamp(100, 500);
        let turbo_exit_thresh = (turbo_thresh * 3) / 4;
        if !env.turbo_typing_enabled || !matches!(self.state, BrainState::Desk(_)) {
            self.turbo_sustain_s = 0.0;
            self.turbo_active = false;
        } else if !self.turbo_active {
            if snap.kpm >= turbo_thresh && self.since_last_key_s <= 2.0 {
                self.turbo_sustain_s += dt;
                if self.turbo_sustain_s >= 4.0 {
                    self.turbo_active = true;
                }
            } else {
                self.turbo_sustain_s = 0.0;
            }
        } else if snap.kpm < turbo_exit_thresh || self.since_last_key_s > 2.0 {
            self.turbo_active = false;
            self.turbo_sustain_s = 0.0;
        }

        self.manual_music_grace_s = (self.manual_music_grace_s - dt).max(0.0);
        self.roam_wake_grace_s = (self.roam_wake_grace_s - dt).max(0.0);
        self.music_note_cooldown_s = (self.music_note_cooldown_s - dt).max(0.0);
        self.music_note_timer_s = (self.music_note_timer_s - dt).max(0.0);
        self.music_note_phase += dt * 2.2;
        self.since_music_onset_s = (self.since_music_onset_s + dt).min(30.0);
        self.last_audio_output =
            self.audio_reactive
                .update(dt, env.audio, env.audio_beat_sensitivity);

        // Update idle timer
        if snap.any_activity {
            self.idle_s = 0.0;
        } else {
            self.idle_s += dt;
        }

        // Update mouse speed EMA for hunting detection
        let dist = (snap.mouse_dx * snap.mouse_dx + snap.mouse_dy * snap.mouse_dy).sqrt();
        let inst_speed = dist / dt;
        let alpha = 1.0 - (-dt * 12.0).exp();
        self.mouse_speed_ema = lerp(self.mouse_speed_ema, inst_speed, alpha);

        if (snap.pressed_count > 0
            || snap.mouse_left_down
            || snap.mouse_right_down
            || snap.wake_action
            || self.hunting)
            && self.manual_music_grace_s <= 0.0
        {
            self.desk_action_idle_s = 0.0;
        } else {
            self.desk_action_idle_s += dt;
        }

        // Track two-paw typing slap timers symmetrically and independently
        self.update_typing_paws(dt, snap);

        if matches!(self.state, BrainState::Desk(_)) {
            if self.mouse_speed_ema >= HUNT_ENTER_SPEED_PX_S {
                self.hunt_above_s += dt;
                self.hunt_below_s = 0.0;
                if self.hunt_above_s >= HUNT_ENTER_HOLD_S {
                    self.hunting = true;
                }
            } else {
                self.hunt_above_s = 0.0;
                if self.hunting {
                    self.hunt_below_s += dt;
                    if self.hunt_below_s >= HUNT_EXIT_HOLD_S {
                        self.hunting = false;
                    }
                }
            }
        }

        let is_morning =
            env.daily_rhythm_enabled && self.local_hour.is_some_and(|h| (5..=10).contains(&h));
        let is_late_night =
            env.daily_rhythm_enabled && self.local_hour.is_some_and(|h| h >= 23 || h <= 4);

        // Handle transitions
        match self.state {
            BrainState::Desk(_) => {
                let threshold_s = if env.idle_minutes == 0 {
                    f32::INFINITY
                } else {
                    env.idle_minutes as f32 * 60.0
                };
                if !env.suppress_auto_roam
                    && self.idle_s >= threshold_s
                    && !self.manual_music
                    && !env.audio.is_active
                {
                    self.morning_stretch_s = None;
                    self.yawn_elapsed_s = None;
                    self.begin_leaving(env);
                } else {
                    let has_input = snap.pressed_count > 0
                        || !snap.paw_strokes.is_empty()
                        || snap.mouse_left_down
                        || snap.mouse_right_down
                        || snap.wake_action;
                    let music_active = self.manual_music
                        || (env.audio.is_active && self.desk_action_idle_s >= 1.5);
                    if has_input
                        || self.hunting
                        || self.laser_active
                        || music_active
                        || self.turbo_active
                    {
                        self.morning_stretch_s = None;
                        self.yawn_elapsed_s = None;
                    }

                    let mode = if self.hunting {
                        self.manual_music = false;
                        DeskMode::Hunting
                    } else if self.manual_music && self.manual_music_grace_s > 0.0 {
                        DeskMode::ListeningMusic
                    } else if has_input || self.turbo_active {
                        self.manual_music = false;
                        DeskMode::Typing
                    } else if music_active {
                        DeskMode::ListeningMusic
                    } else {
                        let mut active_rhythm: Option<DeskMode> = None;

                        if is_morning
                            && self.morning_greeted_ymd.as_deref() != Some(self.today_ymd.as_str())
                            && self.morning_stretch_s.is_none()
                        {
                            self.morning_greeted_ymd = Some(self.today_ymd.clone());
                            self.morning_stretch_s = Some(0.0);
                        }
                        if let Some(ref mut elapsed) = self.morning_stretch_s {
                            *elapsed += dt;
                            if *elapsed >= 2.4 {
                                self.morning_stretch_s = None;
                            } else {
                                active_rhythm = Some(DeskMode::MorningStretch);
                            }
                        }

                        if let Some(rm) = active_rhythm {
                            rm
                        } else {
                            let (music_to_doze_s, doze_only_s) = if is_late_night
                                && !env.suppress_auto_roam
                                && env.desk_idle_mode != DeskIdleMode::MusicOnly
                            {
                                (
                                    (MUSIC_TO_DOZE_IDLE_S * 0.55).max(15.0),
                                    (DOZE_ONLY_IDLE_S * 0.55).max(15.0),
                                )
                            } else {
                                (MUSIC_TO_DOZE_IDLE_S, DOZE_ONLY_IDLE_S)
                            };

                            let base_mode = match env.desk_idle_mode {
                                DeskIdleMode::MusicThenDoze => {
                                    if !(is_late_night && env.suppress_auto_roam)
                                        && self.desk_action_idle_s >= music_to_doze_s
                                    {
                                        DeskMode::Dozing
                                    } else if self.desk_action_idle_s >= MUSIC_ENTER_IDLE_S {
                                        DeskMode::ListeningMusic
                                    } else {
                                        DeskMode::Idle
                                    }
                                }
                                DeskIdleMode::MusicOnly => {
                                    if self.desk_action_idle_s >= MUSIC_ENTER_IDLE_S {
                                        DeskMode::ListeningMusic
                                    } else {
                                        DeskMode::Idle
                                    }
                                }
                                DeskIdleMode::DozeOnly => {
                                    if !(is_late_night && env.suppress_auto_roam)
                                        && self.desk_action_idle_s >= doze_only_s
                                    {
                                        DeskMode::Dozing
                                    } else {
                                        DeskMode::Idle
                                    }
                                }
                            };

                            if base_mode == DeskMode::Idle
                                && is_late_night
                                && !env.suppress_auto_roam
                                && self.yawn_elapsed_s.is_none()
                                && self.yawn_cooldown_s <= 0.0
                                && self.desk_action_idle_s >= 4.0
                            {
                                self.yawn_elapsed_s = Some(0.0);
                                self.yawn_cooldown_s = 90.0;
                            }

                            if base_mode == DeskMode::Idle {
                                if let Some(ref mut elapsed) = self.yawn_elapsed_s {
                                    *elapsed += dt;
                                    if *elapsed >= 1.6 {
                                        self.yawn_elapsed_s = None;
                                        DeskMode::Idle
                                    } else {
                                        DeskMode::Yawn
                                    }
                                } else {
                                    DeskMode::Idle
                                }
                            } else {
                                self.yawn_elapsed_s = None;
                                base_mode
                            }
                        }
                    };
                    if mode == DeskMode::Typing && self.turbo_active {
                        self.turbo_phase = (self.turbo_phase + dt * 6.0) % 4.0;
                    }
                    if mode == DeskMode::ListeningMusic {
                        let bpm = if env.audio.is_active && env.audio_reactive_visuals {
                            self.last_audio_output.bpm_estimate
                        } else {
                            MUSIC_BEAT_RAD_S * 60.0 / std::f32::consts::TAU
                        };
                        let rad_s = (bpm / 60.0) * std::f32::consts::TAU;
                        self.music_beat_phase =
                            (self.music_beat_phase + dt * rad_s).rem_euclid(std::f32::consts::TAU);
                        if env.audio.is_active && env.audio_reactive_visuals {
                            if self.last_audio_output.beat_hit {
                                self.since_music_onset_s = 0.0;
                                if self.music_note_cooldown_s <= 0.0 {
                                    self.music_note_timer_s = 1.8;
                                    self.music_note_phase = 0.0;
                                    self.music_note_cooldown_s = 2.0;
                                }
                            }
                        } else {
                            self.since_music_onset_s = 0.0;
                            self.music_note_timer_s = 0.0;
                        }
                    } else {
                        self.since_music_onset_s = 0.0;
                        self.music_note_timer_s = 0.0;
                    }
                    self.state = BrainState::Desk(mode);
                }
            }
            BrainState::Leaving {
                mut t,
                start_x,
                start_y,
                end_x,
                end_y,
            } => {
                if snap.wake_action && !self.laser_active && self.roam_wake_grace_s <= 0.0 {
                    self.begin_returning();
                } else {
                    t += dt / 0.55;
                    if t >= 1.0 {
                        self.roam_x = end_x;
                        self.roam_y = end_y;
                        if self.laser_active {
                            self.state = BrainState::Roam {
                                action: RoamAction::ChaseLaser,
                                remaining: 999.0,
                            };
                        } else {
                            self.pick_next_roam_action(env);
                        }
                    } else {
                        let s = smoothstep(t);
                        let arc = -4.0 * t * (t - 1.0) * 34.0 * env.scale;
                        self.roam_x = lerp(start_x, end_x, s);
                        self.roam_y = lerp(start_y, end_y, s) - arc;
                        self.state = BrainState::Leaving {
                            t,
                            start_x,
                            start_y,
                            end_x,
                            end_y,
                        };
                    }
                }
            }
            BrainState::Roam {
                action,
                mut remaining,
            } => {
                if snap.wake_action
                    && !self.laser_active
                    && self.roam_wake_grace_s <= 0.0
                    && !matches!(action, RoamAction::Dragged)
                {
                    self.begin_returning();
                } else {
                    remaining -= dt;
                    match action {
                        RoamAction::Walk { target_x, target_y } => {
                            let dx = target_x - self.roam_x;
                            let dy = target_y - self.roam_y;
                            let d = (dx * dx + dy * dy).sqrt();
                            let step = ROAM_WALK_SPEED_PX_S * env.scale * dt;
                            if d <= step.max(2.0) {
                                self.roam_x = target_x;
                                self.roam_y = target_y;
                                self.pick_next_roam_action(env);
                            } else {
                                self.facing_from_dx(dx);
                                self.roam_x += (dx / d) * step;
                                self.roam_y += (dy / d) * step;
                                self.walk_phase += dt * 9.0;
                                if remaining <= 0.0 {
                                    self.pick_next_roam_action(env);
                                } else {
                                    self.state = BrainState::Roam { action, remaining };
                                }
                            }
                        }
                        RoamAction::Groom => {
                            self.groom_phase += dt * 5.0;
                            if remaining <= 0.0 {
                                self.pick_next_roam_action(env);
                            } else {
                                self.state = BrainState::Roam { action, remaining };
                            }
                        }
                        RoamAction::Dragged => {
                            // Wait for end_drag_roam.
                        }
                        RoamAction::Sit | RoamAction::Loaf | RoamAction::Sleep => {
                            if remaining <= 0.0 {
                                self.pick_next_roam_action(env);
                            } else {
                                self.state = BrainState::Roam { action, remaining };
                            }
                        }
                        RoamAction::MovingToPerch {
                            perch_id,
                            target_x,
                            target_y,
                        } => {
                            if !env.roam_window_perching {
                                self.pick_next_roam_action(env);
                            } else {
                                let dx = target_x - self.roam_x;
                                let dy = target_y - self.roam_y;
                                let d = (dx * dx + dy * dy).sqrt();
                                let step = ROAM_WALK_SPEED_PX_S * env.scale * dt;
                                if d <= step.max(2.0) {
                                    if let Some(surface) = self
                                        .perch_surfaces
                                        .iter()
                                        .copied()
                                        .find(|s| s.id == perch_id && (s.right - s.left) >= 220)
                                    {
                                        self.roam_x = target_x;
                                        self.roam_y =
                                            surface.top as f32 - ROAM_FEET_OFFSET_Y * env.scale;
                                        let anchor_x =
                                            self.roam_x + (ROAM_CANVAS_W * 0.5) * env.scale;
                                        let anchor_y = surface.top as f32;
                                        let sub_roll = env.rng.next_f32();
                                        let sub_action = if sub_roll < 0.40 {
                                            PerchSubAction::Sit
                                        } else if sub_roll < 0.75 {
                                            PerchSubAction::Loaf
                                        } else {
                                            PerchSubAction::Sleep
                                        };
                                        let dur = env.rng.range_f32(5.0, 11.0);
                                        self.state = BrainState::Roam {
                                            action: RoamAction::Perched {
                                                perch_id,
                                                anchor_x,
                                                anchor_y,
                                                sub_action,
                                                remaining: dur,
                                            },
                                            remaining: dur,
                                        };
                                    } else {
                                        self.pick_next_roam_action(env);
                                    }
                                } else {
                                    self.facing_from_dx(dx);
                                    self.roam_x += (dx / d) * step;
                                    self.roam_y += (dy / d) * step;
                                    self.walk_phase += dt * 9.0;
                                    if remaining <= 0.0 {
                                        self.pick_next_roam_action(env);
                                    } else {
                                        self.state = BrainState::Roam { action, remaining };
                                    }
                                }
                            }
                        }
                        RoamAction::Perched {
                            perch_id,
                            anchor_x,
                            anchor_y,
                            sub_action,
                            remaining: mut perch_rem,
                        } => {
                            if !env.roam_window_perching {
                                self.pick_next_roam_action(env);
                            } else {
                                perch_rem -= dt;
                                if perch_rem <= 0.0 {
                                    self.pick_next_roam_action(env);
                                } else {
                                    self.state = BrainState::Roam {
                                        action: RoamAction::Perched {
                                            perch_id,
                                            anchor_x,
                                            anchor_y,
                                            sub_action,
                                            remaining: perch_rem,
                                        },
                                        remaining: perch_rem,
                                    };
                                }
                            }
                        }
                        RoamAction::ChaseLaser => {
                            if !self.laser_active {
                                self.state = BrainState::Roam {
                                    action: RoamAction::Sit,
                                    remaining: 2.5,
                                };
                            } else {
                                let rw = ROAM_CANVAS_W * env.scale;
                                let rh = ROAM_CANVAS_H * env.scale;
                                let min_x = env.work_area.x;
                                let max_x = (env.work_area.x + env.work_area.w - rw).max(min_x);
                                let min_y = env.work_area.y;
                                let max_y = (env.work_area.y + env.work_area.h - rh).max(min_y);
                                let tx = (self.laser_pos.0 - (ROAM_CANVAS_W * 0.5) * env.scale)
                                    .clamp(min_x, max_x);
                                let ty = if env.roam_zone == RoamZone::TaskbarEdge {
                                    max_y
                                } else {
                                    (self.laser_pos.1 - 140.0 * env.scale).clamp(min_y, max_y)
                                };
                                let dx = tx - self.roam_x;
                                let dy = ty - self.roam_y;
                                let d = (dx * dx + dy * dy).sqrt();
                                self.facing_from_dx(dx);
                                if d < POUNCE_TRIGGER_DIST_PX * env.scale
                                    && self.pounce_cooldown_s <= 0.0
                                {
                                    self.pounce_start = (self.roam_x, self.roam_y);
                                    self.last_pounce_arc = 0.0;
                                    self.state = BrainState::Roam {
                                        action: RoamAction::Pounce {
                                            t: 0.0,
                                            target_x: tx,
                                            target_y: ty,
                                        },
                                        remaining: POUNCE_DURATION_S,
                                    };
                                } else if d > 4.0 {
                                    let step = (LASER_CHASE_SPEED_PX_S * env.scale * dt).min(d);
                                    self.roam_x += (dx / d) * step;
                                    self.roam_y += (dy / d) * step;
                                    self.walk_phase += dt * 9.0 * 1.8;
                                }
                            }
                        }
                        RoamAction::Pounce {
                            mut t,
                            target_x,
                            target_y,
                        } => {
                            t += dt / POUNCE_DURATION_S;
                            self.facing_from_dx(target_x - self.pounce_start.0);
                            if t >= 1.0 {
                                self.roam_x = target_x;
                                self.roam_y = target_y;
                                self.pounce_cooldown_s = POUNCE_COOLDOWN_S;
                                self.last_pounce_arc = 0.0;
                                if self.laser_active {
                                    self.state = BrainState::Roam {
                                        action: RoamAction::ChaseLaser,
                                        remaining: 999.0,
                                    };
                                } else {
                                    self.state = BrainState::Roam {
                                        action: RoamAction::Sit,
                                        remaining: 2.5,
                                    };
                                }
                            } else {
                                if t >= 0.18 {
                                    let leap_u = ((t - 0.18) / 0.82).clamp(0.0, 1.0);
                                    let s = smoothstep(leap_u);
                                    self.roam_x = lerp(self.pounce_start.0, target_x, s);
                                    self.roam_y = lerp(self.pounce_start.1, target_y, s);
                                    self.last_pounce_arc = 4.0 * leap_u * (1.0 - leap_u);
                                } else {
                                    self.last_pounce_arc = 0.0;
                                }
                                self.state = BrainState::Roam {
                                    action: RoamAction::Pounce {
                                        t,
                                        target_x,
                                        target_y,
                                    },
                                    remaining: (1.0 - t) * POUNCE_DURATION_S,
                                };
                            }
                        }
                    }
                }
            }
            BrainState::Returning {
                phase,
                mut t,
                start_x,
                start_y,
            } => {
                let (hx, hy) = Self::home_roam_pos(env);
                match phase {
                    ReturnPhase::RunningHome => {
                        let land_x = hx;
                        let land_y = hy + 46.0 * env.scale;
                        let dx = land_x - self.roam_x;
                        let dy = land_y - self.roam_y;
                        let d = (dx * dx + dy * dy).sqrt();
                        let step = RETURN_RUN_SPEED_PX_S * env.scale * dt;
                        self.facing_from_dx(dx);
                        self.walk_phase += dt * 15.0;
                        if d <= step.max(4.0) {
                            self.roam_x = land_x;
                            self.roam_y = land_y;
                            self.state = BrainState::Returning {
                                phase: ReturnPhase::JumpingUp,
                                t: 0.0,
                                start_x: land_x,
                                start_y: land_y,
                            };
                        } else {
                            self.roam_x += (dx / d) * step;
                            self.roam_y += (dy / d) * step;
                        }
                    }
                    ReturnPhase::JumpingUp => {
                        t += dt / 0.38;
                        if t >= 1.0 {
                            self.roam_x = hx;
                            self.roam_y = hy;
                            self.state = BrainState::Desk(if self.manual_music {
                                DeskMode::ListeningMusic
                            } else {
                                DeskMode::Typing
                            });
                        } else {
                            let s = smoothstep(t);
                            let arc = -4.0 * t * (t - 1.0) * 28.0 * env.scale;
                            self.roam_x = lerp(start_x, hx, s);
                            self.roam_y = lerp(start_y, hy, s) - arc;
                            self.state = BrainState::Returning {
                                phase: ReturnPhase::JumpingUp,
                                t,
                                start_x,
                                start_y,
                            };
                        }
                    }
                }
            }
        }

        let (pdx, pdy) = if let Some(prev) = self.last_cursor_pos {
            let cdx = env.cursor_pos.0 - prev.0;
            let cdy = env.cursor_pos.1 - prev.1;
            if cdx.abs() > f32::EPSILON || cdy.abs() > f32::EPSILON {
                (cdx, cdy)
            } else {
                (snap.mouse_dx, snap.mouse_dy)
            }
        } else {
            (snap.mouse_dx, snap.mouse_dy)
        };
        self.last_cursor_pos = Some(env.cursor_pos);

        let move_dist = (pdx * pdx + pdy * pdy)
            .sqrt()
            .max((snap.mouse_dx * snap.mouse_dx + snap.mouse_dy * snap.mouse_dy).sqrt());
        let had_work_input = snap.had_keystroke
            || snap.pressed_count > 0
            || !snap.paw_strokes.is_empty()
            || snap.mouse_left_down
            || snap.mouse_right_down
            || move_dist > 8.0;
        if !env.gentle_nudge_enabled
            || !env.pomodoro_off
            || !matches!(self.state, BrainState::Desk(_))
        {
            self.continuous_work_s = 0.0;
            self.nudge_idle_reset_s = 0.0;
            self.nudge_active_s = 0.0;
            self.nudge_phase_s = 0.0;
        } else {
            if had_work_input {
                self.nudge_idle_reset_s = 0.0;
                self.continuous_work_s += dt;
            } else if self.continuous_work_s > 0.0 {
                self.nudge_idle_reset_s += dt;
                if self.nudge_idle_reset_s >= 120.0 {
                    self.continuous_work_s = 0.0;
                    self.nudge_idle_reset_s = 0.0;
                } else {
                    self.continuous_work_s += dt;
                }
            }
            let limit_s = (env.gentle_nudge_minutes.clamp(15, 180) as f32) * 60.0;
            if self.continuous_work_s >= limit_s {
                self.continuous_work_s = 0.0;
                self.nudge_idle_reset_s = 0.0;
                self.nudge_active_s = 12.0;
                self.nudge_phase_s = 0.0;
            }
            if self.nudge_active_s > 0.0 {
                self.nudge_phase_s += dt;
                self.nudge_active_s = (self.nudge_active_s - dt).max(0.0);
            }
        }

        let in_head_hitbox = match self.state {
            BrainState::Desk(_) => {
                let cx = env.cursor_pos.0;
                let cy = env.cursor_pos.1;
                cx >= env.desk_rect.x + 114.0 * env.scale
                    && cx <= env.desk_rect.x + 246.0 * env.scale
                    && cy >= env.desk_rect.y + 96.0 * env.scale
                    && cy <= env.desk_rect.y + 196.0 * env.scale
            }
            BrainState::Roam { action, .. }
                if !matches!(
                    action,
                    RoamAction::Dragged | RoamAction::ChaseLaser | RoamAction::Pounce { .. }
                ) =>
            {
                let cx = env.cursor_pos.0;
                let cy = env.cursor_pos.1;
                cx >= self.roam_x + 36.0 * env.scale
                    && cx <= self.roam_x + 164.0 * env.scale
                    && cy >= self.roam_y + 44.0 * env.scale
                    && cy <= self.roam_y + 176.0 * env.scale
            }
            _ => false,
        };
        let pet_enabled = env.petting_enabled && !self.hunting && !self.laser_active;
        let pet_out = self
            .petting
            .update(dt, in_head_hitbox, pdx, pdy, pet_enabled);
        if pet_out.heart_trigger {
            self.heart_remaining_s = self.heart_remaining_s.max(1.1);
            self.bubble_phase = 0.0;
        }

        // Compute Pose & output frame
        self.build_frame(dt, snap, env, pet_out)
    }

    fn pick_center_paw_side(&mut self) -> PawSide {
        let side = if (self.left_paw.rest_s - self.right_paw.rest_s).abs() > 1e-4 {
            if self.left_paw.rest_s > self.right_paw.rest_s {
                PawSide::Left
            } else {
                PawSide::Right
            }
        } else {
            self.next_center_side
        };
        self.next_center_side = side.opposite();
        side
    }

    fn trigger_paw(&mut self, side: PawSide, depth: PawDepth) {
        match side {
            PawSide::Left => self.left_paw.trigger(depth),
            PawSide::Right => self.right_paw.trigger(depth),
        }
    }

    fn update_typing_paws(&mut self, dt: f32, snap: &InputSnapshot) {
        self.left_paw.advance(dt);
        self.right_paw.advance(dt);

        if let Some(depth) = snap.held_left_paw {
            self.left_paw.trigger(depth);
        }
        if let Some(depth) = snap.held_right_paw {
            self.right_paw.trigger(depth);
        }
        if !snap.space_held {
            self.space_active_side = None;
        } else if let Some(side) = self.space_active_side {
            self.trigger_paw(side, PawDepth::Inner);
        }

        for &zone in &snap.paw_strokes {
            match zone {
                PawZone::LeftOuter => self.left_paw.trigger(PawDepth::Outer),
                PawZone::LeftInner => self.left_paw.trigger(PawDepth::Inner),
                PawZone::RightInner => self.right_paw.trigger(PawDepth::Inner),
                PawZone::RightOuter => self.right_paw.trigger(PawDepth::Outer),
                PawZone::Center => {
                    let side = self.pick_center_paw_side();
                    self.trigger_paw(side, PawDepth::Inner);
                    if snap.space_held {
                        self.space_active_side = Some(side);
                    }
                }
            }
        }
    }

    fn update_blink(&mut self, dt: f32, env: &mut Env<'_>, dozing: bool) -> f32 {
        if dozing {
            return 0.0;
        }
        if self.blink_progress_s >= 0.0 {
            self.blink_progress_s += dt;
            let dur = 0.16;
            if self.blink_progress_s >= dur {
                self.blink_progress_s = -1.0;
                self.blink_timer_s = env.rng.range_f32(2.4, 5.5);
                1.0
            } else {
                let p = self.blink_progress_s / dur;
                if p < 0.5 {
                    1.0 - p * 2.0
                } else {
                    (p - 0.5) * 2.0
                }
            }
        } else {
            self.blink_timer_s -= dt;
            if self.blink_timer_s <= 0.0 {
                self.blink_progress_s = 0.0;
            }
            1.0
        }
    }

    fn build_frame(
        &mut self,
        dt: f32,
        snap: &InputSnapshot,
        env: &mut Env<'_>,
        pet_out: PettingOutput,
    ) -> CatFrame {
        match self.state {
            BrainState::Desk(mode) => {
                let (target_gx, target_gy) =
                    if matches!(mode, DeskMode::Dozing | DeskMode::ListeningMusic) {
                        (0.0, 0.3)
                    } else {
                        (
                            (env.cursor_rel.0 / 320.0).clamp(-1.0, 1.0),
                            (env.cursor_rel.1 / 240.0).clamp(-1.0, 1.0),
                        )
                    };
                self.gaze_x.step(target_gx, 14.0, dt);
                self.gaze_y.step(target_gy, 14.0, dt);

                // Hunting & posture springs
                let target_squash = match mode {
                    DeskMode::Hunting => 0.80,
                    DeskMode::Dozing => 0.88,
                    _ => 1.0,
                };
                let target_pupil = if mode == DeskMode::Hunting { 2.15 } else { 1.0 };
                let blink = self.update_blink(
                    dt,
                    env,
                    matches!(mode, DeskMode::Dozing | DeskMode::ListeningMusic),
                );
                let tail_speed = match mode {
                    DeskMode::Hunting => 7.2,
                    DeskMode::Typing => 2.6,
                    DeskMode::ListeningMusic => 2.2,
                    DeskMode::Dozing => 0.7,
                    DeskMode::Idle => 1.5,
                    DeskMode::MorningStretch => 3.0,
                    DeskMode::Yawn => 1.0,
                };
                self.tail_phase += dt * tail_speed;

                let squash = self.body_squash.step(target_squash, 14.0, dt);
                let pupil = self.pupil_scale.step(target_pupil, 14.0, dt);
                let eye = self.eye_open.step(blink, 24.0, dt);

                let desk_sub = match mode {
                    DeskMode::Typing => DeskSubPose::Typing,
                    DeskMode::Idle => DeskSubPose::Idle,
                    DeskMode::Hunting => DeskSubPose::Hunting(if env.cursor_rel.0 < 0.0 {
                        Facing::Left
                    } else {
                        Facing::Right
                    }),
                    DeskMode::Dozing => DeskSubPose::Dozing,
                    DeskMode::ListeningMusic => DeskSubPose::ListeningMusic {
                        beat_phase: self.music_beat_phase,
                    },
                    DeskMode::MorningStretch => DeskSubPose::MorningStretch {
                        elapsed_s: self.morning_stretch_s.unwrap_or(0.0),
                    },
                    DeskMode::Yawn => DeskSubPose::Yawn {
                        elapsed_s: self.yawn_elapsed_s.unwrap_or(0.0),
                    },
                };

                let inactive_paws = matches!(
                    mode,
                    DeskMode::Dozing
                        | DeskMode::ListeningMusic
                        | DeskMode::MorningStretch
                        | DeskMode::Yawn
                );
                let left_paw_mode = if self.left_paw.is_slapping() && !inactive_paws {
                    if self.left_paw.hold_s <= PAW_MID_WINDOW_S {
                        LeftPawMode::Mid
                    } else {
                        match self.left_paw.depth {
                            PawDepth::Outer => LeftPawMode::SlapOuter,
                            PawDepth::Inner => LeftPawMode::SlapInner,
                        }
                    }
                } else {
                    LeftPawMode::Raised
                };

                let right_paw_mode = if self.right_paw.is_slapping() && !inactive_paws {
                    if self.right_paw.hold_s <= PAW_MID_WINDOW_S {
                        RightPawMode::Mid
                    } else {
                        match self.right_paw.depth {
                            PawDepth::Outer => RightPawMode::SlapOuter,
                            PawDepth::Inner => RightPawMode::SlapInner,
                        }
                    }
                } else {
                    RightPawMode::Raised
                };

                let reactive_active = mode == DeskMode::ListeningMusic
                    && env.audio.is_active
                    && env.audio_reactive_visuals;
                let (audio_energy, audio_beat_pulse) = if reactive_active {
                    (
                        self.last_audio_output.energy,
                        self.last_audio_output.beat_pulse,
                    )
                } else {
                    (0.0, 0.0)
                };

                let pose = Pose {
                    view: ViewMode::Front3Q,
                    body_dy: (1.0 - squash) * 18.0 + (self.time_s * 2.2).sin() * 0.8,
                    body_squash: squash,
                    gaze: (self.gaze_x.value, self.gaze_y.value),
                    ear_perk: if mode == DeskMode::Hunting { 1.0 } else { 0.0 },
                    eye_open: eye,
                    pupil_scale: pupil,
                    left_paw_mode,
                    right_paw_mode,
                    walk_phase: 0.0,
                    tail_phase: self.tail_phase,
                    groom_phase: 0.0,
                    roam_sub: RoamSubPose::Sit,
                    desk_sub,
                    audio_energy,
                    audio_beat_pulse,
                    petted_intensity: pet_out.intensity,
                    petting_chime_trigger: pet_out.chime_trigger,
                    turbo_typing: mode == DeskMode::Typing && self.turbo_active,
                    turbo_phase: self.turbo_phase,
                    pounce_arc: 0.0,
                    action_progress: 0.0,
                    reactive_flash: self.reactive_flash,
                    nudge_pulse: if self.nudge_active_s > 0.0 {
                        0.5 - 0.5 * (self.nudge_phase_s * 2.5).cos()
                    } else {
                        0.0
                    },
                };

                let (bubble, bubble_phase) = if self.heart_remaining_s > 0.0 {
                    (BubbleKind::Heart, self.bubble_phase)
                } else if self.nudge_active_s > 0.0 {
                    // Gentle Nudge WaterDrop takes precedence over ambient MusicNote without interrupting listening
                    (BubbleKind::WaterDrop, self.nudge_phase_s * 2.2)
                } else if mode == DeskMode::ListeningMusic {
                    if reactive_active {
                        if self.music_note_timer_s > 0.0 {
                            (BubbleKind::MusicNote, self.music_note_phase)
                        } else if self.since_music_onset_s > 3.5 {
                            (BubbleKind::MusicNote, self.bubble_phase)
                        } else {
                            (BubbleKind::None, self.bubble_phase)
                        }
                    } else {
                        (BubbleKind::MusicNote, self.bubble_phase)
                    }
                } else if mode == DeskMode::Dozing {
                    (BubbleKind::Zzz, self.bubble_phase)
                } else {
                    (BubbleKind::None, self.bubble_phase)
                };

                CatFrame {
                    active_window: ActiveWindow::Desk,
                    roam_pos: Self::home_roam_pos(env),
                    pose,
                    bubble,
                    bubble_phase,
                    high_activity: matches!(
                        mode,
                        DeskMode::Typing
                            | DeskMode::Hunting
                            | DeskMode::MorningStretch
                            | DeskMode::Yawn
                    ) || snap.any_activity
                        || self.left_paw.is_slapping()
                        || self.right_paw.is_slapping()
                        || self.blink_progress_s >= 0.0
                        || self.heart_remaining_s > 0.0
                        || pet_out.intensity > 0.02
                        || pose.turbo_typing
                        || self.reactive_flash > 0.0
                        || self.nudge_active_s > 0.0,
                }
            }
            BrainState::Leaving { .. } | BrainState::Returning { .. } => {
                self.tail_phase += dt * 5.0;
                let (roam_sub, body_squash, action_progress) = match self.state {
                    BrainState::Leaving { t, .. } => (RoamSubPose::Jump, 1.08, t.clamp(0.0, 1.0)),
                    BrainState::Returning {
                        phase: ReturnPhase::JumpingUp,
                        t,
                        ..
                    } => (RoamSubPose::Jump, 1.08, t.clamp(0.0, 1.0)),
                    _ => (RoamSubPose::Walk, 1.0, 0.0),
                };
                let pose = Pose {
                    view: ViewMode::Side(self.facing),
                    body_squash,
                    eye_open: 1.0,
                    pupil_scale: 1.2,
                    walk_phase: self.walk_phase,
                    tail_phase: self.tail_phase,
                    roam_sub,
                    petted_intensity: pet_out.intensity,
                    petting_chime_trigger: pet_out.chime_trigger,
                    action_progress,
                    ..Pose::default()
                };
                CatFrame {
                    active_window: ActiveWindow::Roam,
                    roam_pos: (self.roam_x, self.roam_y),
                    pose,
                    bubble: BubbleKind::None,
                    bubble_phase: self.bubble_phase,
                    high_activity: true,
                }
            }
            BrainState::Roam { action, .. } => {
                let (roam_sub, sleeping, tail_speed, pounce_arc, action_progress) = match action {
                    RoamAction::Walk { .. }
                    | RoamAction::MovingToPerch { .. }
                    | RoamAction::ChaseLaser => (RoamSubPose::Walk, false, 3.2, 0.0, 0.0),
                    RoamAction::Sit => (RoamSubPose::Sit, false, 1.6, 0.0, 0.0),
                    RoamAction::Loaf => (RoamSubPose::Loaf, false, 1.1, 0.0, 0.0),
                    RoamAction::Groom => (RoamSubPose::Groom, false, 1.4, 0.0, 0.0),
                    RoamAction::Sleep => (RoamSubPose::Sleep, true, 0.5, 0.0, 0.0),
                    RoamAction::Dragged => (RoamSubPose::Dragged, false, 5.5, 0.0, 0.0),
                    RoamAction::Pounce { t, .. } => (
                        RoamSubPose::Pounce,
                        false,
                        6.0,
                        self.last_pounce_arc,
                        t.clamp(0.0, 1.0),
                    ),
                    RoamAction::Perched { sub_action, .. } => match sub_action {
                        PerchSubAction::Sit => (RoamSubPose::Sit, false, 1.6, 0.0, 0.0),
                        PerchSubAction::Loaf => (RoamSubPose::Loaf, false, 1.1, 0.0, 0.0),
                        PerchSubAction::Sleep => (RoamSubPose::Sleep, true, 0.5, 0.0, 0.0),
                    },
                };
                self.tail_phase += dt * tail_speed;
                let blink = self.update_blink(dt, env, sleeping);
                let eye = self.eye_open.step(blink, 18.0, dt);

                let bubble = if self.heart_remaining_s > 0.0 {
                    BubbleKind::Heart
                } else if sleeping {
                    BubbleKind::Zzz
                } else {
                    BubbleKind::None
                };

                let pose = Pose {
                    view: ViewMode::Side(self.facing),
                    body_dy: if matches!(
                        action,
                        RoamAction::Sleep
                            | RoamAction::Loaf
                            | RoamAction::Perched {
                                sub_action: PerchSubAction::Sleep | PerchSubAction::Loaf,
                                ..
                            }
                    ) {
                        4.0
                    } else {
                        (self.time_s * 2.0).sin() * 0.6
                    },
                    eye_open: eye,
                    pupil_scale: 1.0,
                    walk_phase: self.walk_phase,
                    tail_phase: self.tail_phase,
                    groom_phase: self.groom_phase,
                    roam_sub,
                    petted_intensity: pet_out.intensity,
                    petting_chime_trigger: pet_out.chime_trigger,
                    pounce_arc,
                    action_progress,
                    ..Pose::default()
                };

                CatFrame {
                    active_window: ActiveWindow::Roam,
                    roam_pos: (self.roam_x, self.roam_y),
                    pose,
                    bubble,
                    bubble_phase: self.bubble_phase,
                    high_activity: matches!(
                        action,
                        RoamAction::Walk { .. }
                            | RoamAction::MovingToPerch { .. }
                            | RoamAction::Groom
                            | RoamAction::Dragged
                            | RoamAction::ChaseLaser
                            | RoamAction::Pounce { .. }
                    ) || self.heart_remaining_s > 0.0
                        || pet_out.intensity > 0.02,
                }
            }
        }
    }
}

impl Default for CatBrain {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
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
            if f.pose.left_paw_mode == LeftPawMode::Mid
                && f.pose.right_paw_mode == RightPawMode::Mid
            {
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
}
