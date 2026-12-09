pub mod audio;
pub mod brain;
pub mod config;
pub mod i18n;
pub mod input;
pub mod math;
pub mod pomodoro;
pub mod pose;

pub use audio::{AudioReactiveOutput, AudioReactiveState, AudioSourceKind, AudioTelemetry};
pub use brain::{
    ActiveWindow, BrainState, CatBrain, CatFrame, DeskMode, Env, PerchSubAction, PerchSurface,
    Rect, RoamAction,
};
pub use config::{
    load_custom_skins_from_dir, AudioSyncMode, BeatSensitivity, Config, CustomPalette,
    DeskIdleMode, DeskProp, HeadAccessory, RoamZone, ScreenPos, SkinId,
};
pub use i18n::{t, Key, Lang};
pub use input::{
    InputEvent, InputSnapshot, KeyPopup, KeyboardState, KpmTracker, MouseButton, PawDepth, PawZone,
    PettingDetector, PettingOutput, PhysicalKey,
};
pub use math::{Rng, Spring};
pub use pomodoro::{
    format_streak, parse_ymd_to_days, PomodoroEvent, PomodoroHud, PomodoroPhase, PomodoroPreset,
    PomodoroTimer,
};
pub use pose::{
    BubbleKind, DeskSubPose, Facing, LeftPawMode, Pose, RightPawMode, RoamSubPose, ViewMode,
};
