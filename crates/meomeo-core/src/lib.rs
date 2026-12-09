pub mod audio;
pub mod brain;
pub mod config;
pub mod i18n;
pub mod input;
pub mod math;
pub mod pomodoro;
pub mod pose;

pub use audio::{AudioSourceKind, AudioTelemetry};
pub use brain::{ActiveWindow, BrainState, CatBrain, CatFrame, DeskMode, Env, Rect, RoamAction};
pub use config::{
    load_custom_skins_from_dir, Config, CustomPalette, DeskIdleMode, DeskProp, HeadAccessory,
    RoamZone, ScreenPos, SkinId,
};
pub use i18n::{t, Key, Lang};
pub use input::{
    InputEvent, InputSnapshot, KeyPopup, KeyboardState, KpmTracker, MouseButton, PhysicalKey,
};
pub use math::{Rng, Spring};
pub use pomodoro::{PomodoroEvent, PomodoroPhase, PomodoroTimer};
pub use pose::{
    BubbleKind, DeskSubPose, Facing, LeftPawMode, Pose, RightPawMode, RoamSubPose, ViewMode,
};
