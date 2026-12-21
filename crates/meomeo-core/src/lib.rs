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
    builtin_palette, frame_pack_prompt_spec, hash_display_topology, is_safe_single_segment,
    load_custom_skins_from_dir, palette_for_skin, skin_static_accent,
    validate_and_slugify_pack_name, validate_custom_skin_name, AudioSyncMode, BeatSensitivity,
    Config, CustomPalette, DeskIdleMode, DeskProp, FramePackAccessory, FramePackManifest,
    FramePackMode, HeadAccessory, HotkeyAction, HotkeyBinding, HotkeyConfig, KeyboardTheme,
    MonitorGeometry, PomodoroDayRecord, RgbLedMode, RoamZone, ScreenPos, SkinId, SkinNameError,
    CONFIG_SCHEMA_VERSION, DESK_PACK_AWAY_CELL, DESK_PACK_CELLS, DESK_PACK_COLS, DESK_PACK_ROWS,
    DESK_PACK_SMOOTH_CELLS, DESK_PACK_SMOOTH_ROWS, MAX_CUSTOM_SKINS, MAX_CUSTOM_SKIN_NAME_LEN,
    MAX_FRAME_PACKS, MAX_PACK_ACCESSORIES, ROAM_PACK_CELLS, ROAM_PACK_COLS, ROAM_PACK_ROWS,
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
    BubbleKind, DeskSubPose, Facing, LeftPawMode, PackTypingPose, Pose, RightPawMode, RoamSubPose,
    ViewMode,
};
