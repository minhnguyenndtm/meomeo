#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    /// Front 3/4 seated desk view (360x320 canvas).
    Front3Q,
    /// Side view for roaming (200x160 canvas).
    Side(Facing),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BubbleKind {
    None,
    Heart,
    Zzz,
    MusicNote,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DeskSubPose {
    Typing,
    Idle,
    Hunting(Facing),
    Dozing,
    ListeningMusic { beat_phase: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftPawMode {
    Raised,
    SlapKeyboard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightPawMode {
    Raised,
    SlapKeyboardLeft,
    SlapKeyboardRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoamSubPose {
    Walk,
    Sit,
    Loaf,
    Groom,
    Sleep,
    Dragged,
    Jump,
    Pounce,
}

#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub view: ViewMode,
    /// Body offset from neutral anchor (logical canvas units).
    pub body_dx: f32,
    pub body_dy: f32,
    pub body_squash: f32,
    pub lie_intensity: f32,
    pub head_yaw: f32,
    pub head_pitch: f32,
    pub gaze: (f32, f32),
    pub ear_perk: f32,
    /// 0.0 = closed happy/sleeping eyes, 1.0 = open.
    pub eye_open: f32,
    /// 1.0 = normal slit/oval, 2.2 = hunting boba pupils.
    pub pupil_scale: f32,
    pub left_paw_mode: LeftPawMode,
    pub right_paw_mode: RightPawMode,
    /// Roam walk phase in radians.
    pub walk_phase: f32,
    /// Tail wag phase in radians and amplitude `[0, 1.5]`.
    pub tail_phase: f32,
    pub tail_amp: f32,
    pub groom_phase: f32,
    pub roam_sub: RoamSubPose,
    pub desk_sub: DeskSubPose,
    pub is_curled: bool,
    pub audio_energy: f32,
    pub audio_beat_pulse: f32,
    pub petted_intensity: f32,
    pub petting_chime_trigger: bool,
    pub turbo_typing: bool,
    pub turbo_phase: f32,
    pub pounce_arc: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            view: ViewMode::Front3Q,
            body_dx: 0.0,
            body_dy: 0.0,
            body_squash: 1.0,
            lie_intensity: 0.0,
            head_yaw: 0.0,
            head_pitch: 0.0,
            gaze: (0.0, 0.0),
            ear_perk: 0.0,
            eye_open: 1.0,
            pupil_scale: 1.0,
            left_paw_mode: LeftPawMode::Raised,
            right_paw_mode: RightPawMode::Raised,
            walk_phase: 0.0,
            tail_phase: 0.0,
            tail_amp: 0.35,
            groom_phase: 0.0,
            roam_sub: RoamSubPose::Sit,
            desk_sub: DeskSubPose::Idle,
            is_curled: false,
            audio_energy: 0.0,
            audio_beat_pulse: 0.0,
            petted_intensity: 0.0,
            petting_chime_trigger: false,
            turbo_typing: false,
            turbo_phase: 0.0,
            pounce_arc: 0.0,
        }
    }
}
