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
    WaterDrop,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DeskSubPose {
    Typing,
    Idle,
    Hunting(Facing),
    Dozing,
    ListeningMusic { beat_phase: f32 },
    MorningStretch { elapsed_s: f32 },
    Yawn { elapsed_s: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftPawMode {
    Raised,
    Mid,
    SlapOuter,
    SlapInner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightPawMode {
    Raised,
    Mid,
    SlapOuter,
    SlapInner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PackTypingPose {
    #[default]
    Auto,
    Left,
    Right,
    Both,
    Rebound,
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
    pub body_dy: f32,
    pub body_squash: f32,
    pub gaze: (f32, f32),
    pub ear_perk: f32,
    /// 0.0 = closed happy/sleeping eyes, 1.0 = open.
    pub eye_open: f32,
    /// 1.0 = normal slit/oval, 2.2 = hunting boba pupils.
    pub pupil_scale: f32,
    pub left_paw_mode: LeftPawMode,
    pub right_paw_mode: RightPawMode,
    pub pack_typing: PackTypingPose,
    /// Roam walk phase in radians.
    pub walk_phase: f32,
    /// Tail wag phase in radians.
    pub tail_phase: f32,
    pub groom_phase: f32,
    pub roam_sub: RoamSubPose,
    pub desk_sub: DeskSubPose,
    pub audio_energy: f32,
    pub audio_beat_pulse: f32,
    pub petted_intensity: f32,
    pub petting_chime_trigger: bool,
    pub turbo_typing: bool,
    pub turbo_phase: f32,
    pub pounce_arc: f32,
    /// Normalized `[0.0, 1.0]` progress for multi-frame Jump and Pounce animations.
    pub action_progress: f32,
    pub reactive_flash: f32,
    pub nudge_pulse: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            view: ViewMode::Front3Q,
            body_dy: 0.0,
            body_squash: 1.0,
            gaze: (0.0, 0.0),
            ear_perk: 0.0,
            eye_open: 1.0,
            pupil_scale: 1.0,
            left_paw_mode: LeftPawMode::Raised,
            right_paw_mode: RightPawMode::Raised,
            pack_typing: PackTypingPose::Auto,
            walk_phase: 0.0,
            tail_phase: 0.0,
            groom_phase: 0.0,
            roam_sub: RoamSubPose::Sit,
            desk_sub: DeskSubPose::Idle,
            audio_energy: 0.0,
            audio_beat_pulse: 0.0,
            petted_intensity: 0.0,
            petting_chime_trigger: false,
            turbo_typing: false,
            turbo_phase: 0.0,
            pounce_arc: 0.0,
            action_progress: 0.0,
            reactive_flash: 0.0,
            nudge_pulse: 0.0,
        }
    }
}

impl Pose {
    /// Returns a copy of `Pose` adjusted for horizontal Desk mirroring when `flip_horizontal` is true.
    pub fn for_desk_render(mut self, flip_horizontal: bool) -> Self {
        if !flip_horizontal {
            return self;
        }
        self.gaze.0 = -self.gaze.0;
        if let DeskSubPose::Hunting(facing) = self.desk_sub {
            self.desk_sub = DeskSubPose::Hunting(match facing {
                Facing::Left => Facing::Right,
                Facing::Right => Facing::Left,
            });
        }
        let next_left = match self.right_paw_mode {
            RightPawMode::Raised => LeftPawMode::Raised,
            RightPawMode::Mid => LeftPawMode::Mid,
            RightPawMode::SlapOuter => LeftPawMode::SlapOuter,
            RightPawMode::SlapInner => LeftPawMode::SlapInner,
        };
        let next_right = match self.left_paw_mode {
            LeftPawMode::Raised => RightPawMode::Raised,
            LeftPawMode::Mid => RightPawMode::Mid,
            LeftPawMode::SlapOuter => RightPawMode::SlapOuter,
            LeftPawMode::SlapInner => RightPawMode::SlapInner,
        };
        self.left_paw_mode = next_left;
        self.right_paw_mode = next_right;
        self.pack_typing = match self.pack_typing {
            PackTypingPose::Left => PackTypingPose::Right,
            PackTypingPose::Right => PackTypingPose::Left,
            other => other,
        };
        self
    }
}
