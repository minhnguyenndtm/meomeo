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
    hash_display_topology, load_custom_skins_from_dir, skin_static_accent, AudioSyncMode,
    BeatSensitivity, Config, CustomPalette, DeskIdleMode, DeskProp, HeadAccessory, HotkeyAction,
    HotkeyBinding, HotkeyConfig, KeyboardTheme, MonitorGeometry, PomodoroDayRecord, RgbLedMode,
    RoamZone, ScreenPos, SkinId, CONFIG_SCHEMA_VERSION,
};
pub use i18n::{t, weekday_short, Key, Lang};
pub use input::{
    InputEvent, InputSnapshot, KeyPopup, KeyboardState, KpmTracker, MouseButton, PawDepth, PawZone,
    PettingDetector, PettingOutput, PhysicalKey,
};
pub use math::{Rng, Spring};
pub use pomodoro::{
    build_pomodoro_7day_bars, days_to_ymd, format_streak, parse_ymd_to_days, weekday_from_days,
    PomodoroChartBar, PomodoroEvent, PomodoroHud, PomodoroPhase, PomodoroPreset, PomodoroTimer,
};
pub use pose::{
    BubbleKind, DeskSubPose, Facing, LeftPawMode, Pose, RightPawMode, RoamSubPose, ViewMode,
};
