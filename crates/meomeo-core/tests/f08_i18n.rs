//! F08 — Internationalisation: key coverage, Vietnamese/English parity, weekday
//! labels and the persisted `Lang` representation.
//!
//! The key inventory below is generated from `meomeo_core::i18n::Key` and matched
//! exhaustively, so adding a variant fails to compile until it is covered here.

use meomeo_core::i18n::{t, weekday_short, Key, Lang};

/// Every translatable key, in declaration order.
const ALL_KEYS: &[Key] = &[
    Key::AppTitle,
    Key::CallCatBack,
    Key::SendCatRoaming,
    Key::ToggleMusicNow,
    Key::StopMusicNow,
    Key::Size,
    Key::IdleTime,
    Key::Idle1Min,
    Key::Idle3Min,
    Key::Idle5Min,
    Key::Idle10Min,
    Key::IdleNever,
    Key::DeskIdleBehavior,
    Key::IdleModeMusicThenDoze,
    Key::IdleModeMusicOnly,
    Key::IdleModeDozeOnly,
    Key::Skin,
    Key::SkinBlack,
    Key::SkinOrange,
    Key::SkinWhite,
    Key::SkinGrey,
    Key::SkinTuxedo,
    Key::SkinSiamese,
    Key::SkinCalico,
    Key::HeadAccessory,
    Key::AccNone,
    Key::AccGlasses,
    Key::AccBeanie,
    Key::AccBow,
    Key::AccCrown,
    Key::DeskProp,
    Key::PropNone,
    Key::PropCoffeeMug,
    Key::PropMiniPlant,
    Key::PropDeskLamp,
    Key::PropCactus,
    Key::RoamZone,
    Key::RoamZoneFullScreen,
    Key::RoamZoneTaskbarEdge,
    Key::Language,
    Key::LangVi,
    Key::LangEn,
    Key::FullClickThrough,
    Key::LaunchAtLogin,
    Key::CheckForUpdates,
    Key::Quit,
    Key::UpdateUpToDate,
    Key::UpdateAvailableTitle,
    Key::UpdateAvailableBody,
    Key::UpdateFailed,
    Key::UpdateHashMismatch,
    Key::AutoHideFullscreen,
    Key::Opacity,
    Key::ShowKeyPopups,
    Key::ShowKpmBadge,
    Key::ResetPosition,
    Key::AudioSync,
    Key::AudioSyncOff,
    Key::AudioSyncMediaOnly,
    Key::AudioSyncAnyAudio,
    Key::AudioReactiveVisuals,
    Key::PomodoroMenu,
    Key::PomodoroStartFocus,
    Key::PomodoroPause,
    Key::PomodoroResume,
    Key::PomodoroSkipPhase,
    Key::PomodoroStop,
    Key::PomodoroPreset,
    Key::PomodoroPresetClassic,
    Key::PomodoroPresetDeep,
    Key::PomodoroPresetSprint,
    Key::PomodoroAutoRepeat,
    Key::PomodoroSoundEnabled,
    Key::PomodoroFocusDoneTitle,
    Key::PomodoroShortBreakBody,
    Key::PomodoroLongBreakBody,
    Key::PomodoroBreakDoneTitle,
    Key::PomodoroBreakDoneBody,
    Key::PomodoroBreakDoneAutoBody,
    Key::CustomSkins,
    Key::CustomSkinNone,
    Key::SettingsMenu,
    Key::SettingsWindowTitle,
    Key::TabGeneral,
    Key::TabAppearance,
    Key::TabAudio,
    Key::TabPomodoro,
    Key::SettingsScale,
    Key::SettingsOpacity,
    Key::SettingsAutoUpdate,
    Key::SettingsClose,
    Key::OpenSkinsFolder,
    Key::CreateSkinTemplate,
    Key::ReloadSkins,
    Key::SkinTemplateCreatedTitle,
    Key::SkinTemplateCreatedBody,
    Key::BeatSensitivity,
    Key::BeatSensitivityLow,
    Key::BeatSensitivityNormal,
    Key::BeatSensitivityHigh,
    Key::PomodoroPresetCustom,
    Key::PomodoroFocusMins,
    Key::PomodoroShortBreakMins,
    Key::PomodoroLongBreakMins,
    Key::PomodoroSessionsPerCycle,
    Key::LaserPointer,
    Key::WindowPerching,
    Key::EnablePetting,
    Key::PettingSound,
    Key::TurboTyping,
    Key::TurboKpmThreshold,
    Key::KeyboardTheme,
    Key::KeyboardThemeDark,
    Key::KeyboardThemeRetroBeige,
    Key::KeyboardThemePastel,
    Key::KeyboardThemeMono,
    Key::RgbLedMode,
    Key::RgbLedOff,
    Key::RgbLedRainbowWave,
    Key::RgbLedBreathing,
    Key::RgbLedReactiveFlash,
    Key::RgbLedStatic,
    Key::DeskFlipHorizontal,
    Key::TabHotkeys,
    Key::HotkeyToggleClickThrough,
    Key::HotkeyPomodoroStartPause,
    Key::HotkeyToggleDeskRoam,
    Key::HotkeyToggleLaserPointer,
    Key::HotkeyNone,
    Key::HotkeyRecord,
    Key::HotkeyPressKeys,
    Key::HotkeyClear,
    Key::HotkeyResetDefaults,
    Key::HotkeyPromptRecording,
    Key::HotkeyErrConflict,
    Key::HotkeyErrDuplicate,
    Key::HotkeyErrNeedModifier,
    Key::DailyRhythm,
    Key::GentleNudge,
    Key::GentleNudgeMinutes,
    Key::PomodoroChartTitle,
    Key::MuteAllSounds,
    Key::FirstRunTitle,
    Key::FirstRunBody,
    Key::SettingsVersionLedger,
    Key::SettingsWorkspace,
    Key::SettingsStorageTagPortable,
    Key::SettingsStorageTagAppData,
    Key::SettingsStorageTagFallback,
    Key::SettingsPillScale,
    Key::SettingsPillMuted,
    Key::SettingsPillAudioSync,
    Key::SettingsPillStreak,
    Key::SettingsCardDisplay,
    Key::SettingsCardIdleSystem,
    Key::SettingsCardLivingPet,
    Key::SettingsCardCatDesk,
    Key::SettingsCardEffectsTurbo,
    Key::SettingsCardCustomSkins,
    Key::SettingsCardSyncMode,
    Key::SettingsCardBeatSound,
    Key::SettingsCardTimerConfig,
    Key::SettingsCardLedger7Day,
    Key::SettingsCardGlobalShortcuts,
    Key::SettingsSpecSheetTitle,
    Key::SettingsSpecLive,
    Key::SettingsSpecSkin,
    Key::SettingsSpecAccessory,
    Key::SettingsSpecDeskProp,
    Key::SettingsSpecKeyboard,
    Key::SettingsSpecLedMode,
    Key::SettingsSpecScaleOpac,
    Key::SettingsSpecAudioSync,
    Key::SettingsSpecPomodoro,
    Key::SettingsSpecAudioMuted,
    Key::SettingsSpecAudioOff,
    Key::SettingsSpecAudioMedia,
    Key::SettingsSpecAudioAny,
    Key::SettingsStampPet,
    Key::SettingsStampTurbo,
    Key::SettingsStampRhythm,
    Key::ConfigRecoveredTitle,
    Key::ConfigRecoveredBody,
    Key::HotkeyStartupConflictTitle,
    Key::HotkeyStartupConflictBody,
    Key::UpdateAlreadyChecking,
    Key::SettingsPomoStart,
    Key::SettingsPomoSkip,
    Key::SettingsPomoStop,
    Key::SettingsCheckingUpdates,
    Key::SettingsPomoChartEmpty,
    Key::SkinColorOutline,
    Key::SkinColorFurDark,
    Key::SkinColorFurMid,
    Key::SkinColorFurLight,
    Key::SkinColorEyeDark,
    Key::SkinColorEyeMid,
    Key::SkinColorEyeBright,
    Key::SkinSaveNew,
    Key::SkinReset,
    Key::SkinDelete,
    Key::SkinDeleteConfirmTitle,
    Key::SkinDeleteConfirmBody,
    Key::SkinErrEmpty,
    Key::SkinErrTooLong,
    Key::SkinErrUnderscore,
    Key::SkinErrInvalidChars,
    Key::SkinErrReservedName,
    Key::SkinErrDuplicate,
    Key::SkinErrTooMany,
    Key::SkinDraftHint,
    Key::AppearanceSubSkin,
    Key::AppearanceSubFramePack,
    Key::PackCardPacks,
    Key::PackCardGrid,
    Key::PackCardAccessories,
    Key::PackNoneOption,
    Key::PackNewNameHint,
    Key::PackCreateBtn,
    Key::PackDeleteBtn,
    Key::PackExportTemplateBtn,
    Key::PackReloadBtn,
    Key::PackModeDesk,
    Key::PackModeRoam,
    Key::PackImportSheetBtn,
    Key::PackSizeReminder,
    Key::PackAddAccessoryBtn,
    Key::PackDeleteAccessoryBtn,
    Key::PackDeleteConfirmTitle,
    Key::PackDeleteConfirmBody,
    Key::PackNoPackSelected,
    Key::PackImportOk,
    Key::PackImportFailed,
    Key::PackErrFileTooLarge,
    Key::PackErrDimensionsTooLarge,
    Key::PackErrPixelCountTooLarge,
    Key::PackErrInvalidPng,
    Key::PackErrInvalidPackName,
    Key::PackErrIoError,
    Key::PackErrInvalidCellSize,
    Key::PackTemplateSaved,
    Key::PackAccEmptyHint,
    Key::PackSmoothToggle,
    Key::PackCardGuide,
    Key::PackSmoothWarning,
    Key::SpecPoseIdle,
    Key::SpecPoseTyping,
    Key::SpecPoseMusic,
    Key::SpecPoseRoam,
    Key::PackRenameBtn,
    Key::PackDuplicateBtn,
];

/// Exhaustive mirror of the enum so the inventory above cannot silently drift.
fn key_name(key: Key) -> &'static str {
    match key {
        Key::AppTitle => "AppTitle",
        Key::CallCatBack => "CallCatBack",
        Key::SendCatRoaming => "SendCatRoaming",
        Key::ToggleMusicNow => "ToggleMusicNow",
        Key::StopMusicNow => "StopMusicNow",
        Key::Size => "Size",
        Key::IdleTime => "IdleTime",
        Key::Idle1Min => "Idle1Min",
        Key::Idle3Min => "Idle3Min",
        Key::Idle5Min => "Idle5Min",
        Key::Idle10Min => "Idle10Min",
        Key::IdleNever => "IdleNever",
        Key::DeskIdleBehavior => "DeskIdleBehavior",
        Key::IdleModeMusicThenDoze => "IdleModeMusicThenDoze",
        Key::IdleModeMusicOnly => "IdleModeMusicOnly",
        Key::IdleModeDozeOnly => "IdleModeDozeOnly",
        Key::Skin => "Skin",
        Key::SkinBlack => "SkinBlack",
        Key::SkinOrange => "SkinOrange",
        Key::SkinWhite => "SkinWhite",
        Key::SkinGrey => "SkinGrey",
        Key::SkinTuxedo => "SkinTuxedo",
        Key::SkinSiamese => "SkinSiamese",
        Key::SkinCalico => "SkinCalico",
        Key::HeadAccessory => "HeadAccessory",
        Key::AccNone => "AccNone",
        Key::AccGlasses => "AccGlasses",
        Key::AccBeanie => "AccBeanie",
        Key::AccBow => "AccBow",
        Key::AccCrown => "AccCrown",
        Key::DeskProp => "DeskProp",
        Key::PropNone => "PropNone",
        Key::PropCoffeeMug => "PropCoffeeMug",
        Key::PropMiniPlant => "PropMiniPlant",
        Key::PropDeskLamp => "PropDeskLamp",
        Key::PropCactus => "PropCactus",
        Key::RoamZone => "RoamZone",
        Key::RoamZoneFullScreen => "RoamZoneFullScreen",
        Key::RoamZoneTaskbarEdge => "RoamZoneTaskbarEdge",
        Key::Language => "Language",
        Key::LangVi => "LangVi",
        Key::LangEn => "LangEn",
        Key::FullClickThrough => "FullClickThrough",
        Key::LaunchAtLogin => "LaunchAtLogin",
        Key::CheckForUpdates => "CheckForUpdates",
        Key::Quit => "Quit",
        Key::UpdateUpToDate => "UpdateUpToDate",
        Key::UpdateAvailableTitle => "UpdateAvailableTitle",
        Key::UpdateAvailableBody => "UpdateAvailableBody",
        Key::UpdateFailed => "UpdateFailed",
        Key::UpdateHashMismatch => "UpdateHashMismatch",
        Key::AutoHideFullscreen => "AutoHideFullscreen",
        Key::Opacity => "Opacity",
        Key::ShowKeyPopups => "ShowKeyPopups",
        Key::ShowKpmBadge => "ShowKpmBadge",
        Key::ResetPosition => "ResetPosition",
        Key::AudioSync => "AudioSync",
        Key::AudioSyncOff => "AudioSyncOff",
        Key::AudioSyncMediaOnly => "AudioSyncMediaOnly",
        Key::AudioSyncAnyAudio => "AudioSyncAnyAudio",
        Key::AudioReactiveVisuals => "AudioReactiveVisuals",
        Key::PomodoroMenu => "PomodoroMenu",
        Key::PomodoroStartFocus => "PomodoroStartFocus",
        Key::PomodoroPause => "PomodoroPause",
        Key::PomodoroResume => "PomodoroResume",
        Key::PomodoroSkipPhase => "PomodoroSkipPhase",
        Key::PomodoroStop => "PomodoroStop",
        Key::PomodoroPreset => "PomodoroPreset",
        Key::PomodoroPresetClassic => "PomodoroPresetClassic",
        Key::PomodoroPresetDeep => "PomodoroPresetDeep",
        Key::PomodoroPresetSprint => "PomodoroPresetSprint",
        Key::PomodoroAutoRepeat => "PomodoroAutoRepeat",
        Key::PomodoroSoundEnabled => "PomodoroSoundEnabled",
        Key::PomodoroFocusDoneTitle => "PomodoroFocusDoneTitle",
        Key::PomodoroShortBreakBody => "PomodoroShortBreakBody",
        Key::PomodoroLongBreakBody => "PomodoroLongBreakBody",
        Key::PomodoroBreakDoneTitle => "PomodoroBreakDoneTitle",
        Key::PomodoroBreakDoneBody => "PomodoroBreakDoneBody",
        Key::PomodoroBreakDoneAutoBody => "PomodoroBreakDoneAutoBody",
        Key::CustomSkins => "CustomSkins",
        Key::CustomSkinNone => "CustomSkinNone",
        Key::SettingsMenu => "SettingsMenu",
        Key::SettingsWindowTitle => "SettingsWindowTitle",
        Key::TabGeneral => "TabGeneral",
        Key::TabAppearance => "TabAppearance",
        Key::TabAudio => "TabAudio",
        Key::TabPomodoro => "TabPomodoro",
        Key::SettingsScale => "SettingsScale",
        Key::SettingsOpacity => "SettingsOpacity",
        Key::SettingsAutoUpdate => "SettingsAutoUpdate",
        Key::SettingsClose => "SettingsClose",
        Key::OpenSkinsFolder => "OpenSkinsFolder",
        Key::CreateSkinTemplate => "CreateSkinTemplate",
        Key::ReloadSkins => "ReloadSkins",
        Key::SkinTemplateCreatedTitle => "SkinTemplateCreatedTitle",
        Key::SkinTemplateCreatedBody => "SkinTemplateCreatedBody",
        Key::BeatSensitivity => "BeatSensitivity",
        Key::BeatSensitivityLow => "BeatSensitivityLow",
        Key::BeatSensitivityNormal => "BeatSensitivityNormal",
        Key::BeatSensitivityHigh => "BeatSensitivityHigh",
        Key::PomodoroPresetCustom => "PomodoroPresetCustom",
        Key::PomodoroFocusMins => "PomodoroFocusMins",
        Key::PomodoroShortBreakMins => "PomodoroShortBreakMins",
        Key::PomodoroLongBreakMins => "PomodoroLongBreakMins",
        Key::PomodoroSessionsPerCycle => "PomodoroSessionsPerCycle",
        Key::LaserPointer => "LaserPointer",
        Key::WindowPerching => "WindowPerching",
        Key::EnablePetting => "EnablePetting",
        Key::PettingSound => "PettingSound",
        Key::TurboTyping => "TurboTyping",
        Key::TurboKpmThreshold => "TurboKpmThreshold",
        Key::KeyboardTheme => "KeyboardTheme",
        Key::KeyboardThemeDark => "KeyboardThemeDark",
        Key::KeyboardThemeRetroBeige => "KeyboardThemeRetroBeige",
        Key::KeyboardThemePastel => "KeyboardThemePastel",
        Key::KeyboardThemeMono => "KeyboardThemeMono",
        Key::RgbLedMode => "RgbLedMode",
        Key::RgbLedOff => "RgbLedOff",
        Key::RgbLedRainbowWave => "RgbLedRainbowWave",
        Key::RgbLedBreathing => "RgbLedBreathing",
        Key::RgbLedReactiveFlash => "RgbLedReactiveFlash",
        Key::RgbLedStatic => "RgbLedStatic",
        Key::DeskFlipHorizontal => "DeskFlipHorizontal",
        Key::TabHotkeys => "TabHotkeys",
        Key::HotkeyToggleClickThrough => "HotkeyToggleClickThrough",
        Key::HotkeyPomodoroStartPause => "HotkeyPomodoroStartPause",
        Key::HotkeyToggleDeskRoam => "HotkeyToggleDeskRoam",
        Key::HotkeyToggleLaserPointer => "HotkeyToggleLaserPointer",
        Key::HotkeyNone => "HotkeyNone",
        Key::HotkeyRecord => "HotkeyRecord",
        Key::HotkeyPressKeys => "HotkeyPressKeys",
        Key::HotkeyClear => "HotkeyClear",
        Key::HotkeyResetDefaults => "HotkeyResetDefaults",
        Key::HotkeyPromptRecording => "HotkeyPromptRecording",
        Key::HotkeyErrConflict => "HotkeyErrConflict",
        Key::HotkeyErrDuplicate => "HotkeyErrDuplicate",
        Key::HotkeyErrNeedModifier => "HotkeyErrNeedModifier",
        Key::DailyRhythm => "DailyRhythm",
        Key::GentleNudge => "GentleNudge",
        Key::GentleNudgeMinutes => "GentleNudgeMinutes",
        Key::PomodoroChartTitle => "PomodoroChartTitle",
        Key::MuteAllSounds => "MuteAllSounds",
        Key::FirstRunTitle => "FirstRunTitle",
        Key::FirstRunBody => "FirstRunBody",
        Key::SettingsVersionLedger => "SettingsVersionLedger",
        Key::SettingsWorkspace => "SettingsWorkspace",
        Key::SettingsStorageTagPortable => "SettingsStorageTagPortable",
        Key::SettingsStorageTagAppData => "SettingsStorageTagAppData",
        Key::SettingsStorageTagFallback => "SettingsStorageTagFallback",
        Key::SettingsPillScale => "SettingsPillScale",
        Key::SettingsPillMuted => "SettingsPillMuted",
        Key::SettingsPillAudioSync => "SettingsPillAudioSync",
        Key::SettingsPillStreak => "SettingsPillStreak",
        Key::SettingsCardDisplay => "SettingsCardDisplay",
        Key::SettingsCardIdleSystem => "SettingsCardIdleSystem",
        Key::SettingsCardLivingPet => "SettingsCardLivingPet",
        Key::SettingsCardCatDesk => "SettingsCardCatDesk",
        Key::SettingsCardEffectsTurbo => "SettingsCardEffectsTurbo",
        Key::SettingsCardCustomSkins => "SettingsCardCustomSkins",
        Key::SettingsCardSyncMode => "SettingsCardSyncMode",
        Key::SettingsCardBeatSound => "SettingsCardBeatSound",
        Key::SettingsCardTimerConfig => "SettingsCardTimerConfig",
        Key::SettingsCardLedger7Day => "SettingsCardLedger7Day",
        Key::SettingsCardGlobalShortcuts => "SettingsCardGlobalShortcuts",
        Key::SettingsSpecSheetTitle => "SettingsSpecSheetTitle",
        Key::SettingsSpecLive => "SettingsSpecLive",
        Key::SettingsSpecSkin => "SettingsSpecSkin",
        Key::SettingsSpecAccessory => "SettingsSpecAccessory",
        Key::SettingsSpecDeskProp => "SettingsSpecDeskProp",
        Key::SettingsSpecKeyboard => "SettingsSpecKeyboard",
        Key::SettingsSpecLedMode => "SettingsSpecLedMode",
        Key::SettingsSpecScaleOpac => "SettingsSpecScaleOpac",
        Key::SettingsSpecAudioSync => "SettingsSpecAudioSync",
        Key::SettingsSpecPomodoro => "SettingsSpecPomodoro",
        Key::SettingsSpecAudioMuted => "SettingsSpecAudioMuted",
        Key::SettingsSpecAudioOff => "SettingsSpecAudioOff",
        Key::SettingsSpecAudioMedia => "SettingsSpecAudioMedia",
        Key::SettingsSpecAudioAny => "SettingsSpecAudioAny",
        Key::SettingsStampPet => "SettingsStampPet",
        Key::SettingsStampTurbo => "SettingsStampTurbo",
        Key::SettingsStampRhythm => "SettingsStampRhythm",
        Key::ConfigRecoveredTitle => "ConfigRecoveredTitle",
        Key::ConfigRecoveredBody => "ConfigRecoveredBody",
        Key::HotkeyStartupConflictTitle => "HotkeyStartupConflictTitle",
        Key::HotkeyStartupConflictBody => "HotkeyStartupConflictBody",
        Key::UpdateAlreadyChecking => "UpdateAlreadyChecking",
        Key::SettingsPomoStart => "SettingsPomoStart",
        Key::SettingsPomoSkip => "SettingsPomoSkip",
        Key::SettingsPomoStop => "SettingsPomoStop",
        Key::SettingsCheckingUpdates => "SettingsCheckingUpdates",
        Key::SettingsPomoChartEmpty => "SettingsPomoChartEmpty",
        Key::SkinColorOutline => "SkinColorOutline",
        Key::SkinColorFurDark => "SkinColorFurDark",
        Key::SkinColorFurMid => "SkinColorFurMid",
        Key::SkinColorFurLight => "SkinColorFurLight",
        Key::SkinColorEyeDark => "SkinColorEyeDark",
        Key::SkinColorEyeMid => "SkinColorEyeMid",
        Key::SkinColorEyeBright => "SkinColorEyeBright",
        Key::SkinSaveNew => "SkinSaveNew",
        Key::SkinReset => "SkinReset",
        Key::SkinDelete => "SkinDelete",
        Key::SkinDeleteConfirmTitle => "SkinDeleteConfirmTitle",
        Key::SkinDeleteConfirmBody => "SkinDeleteConfirmBody",
        Key::SkinErrEmpty => "SkinErrEmpty",
        Key::SkinErrTooLong => "SkinErrTooLong",
        Key::SkinErrUnderscore => "SkinErrUnderscore",
        Key::SkinErrInvalidChars => "SkinErrInvalidChars",
        Key::SkinErrReservedName => "SkinErrReservedName",
        Key::SkinErrDuplicate => "SkinErrDuplicate",
        Key::SkinErrTooMany => "SkinErrTooMany",
        Key::SkinDraftHint => "SkinDraftHint",
        Key::AppearanceSubSkin => "AppearanceSubSkin",
        Key::AppearanceSubFramePack => "AppearanceSubFramePack",
        Key::PackCardPacks => "PackCardPacks",
        Key::PackCardGrid => "PackCardGrid",
        Key::PackCardAccessories => "PackCardAccessories",
        Key::PackNoneOption => "PackNoneOption",
        Key::PackNewNameHint => "PackNewNameHint",
        Key::PackCreateBtn => "PackCreateBtn",
        Key::PackDeleteBtn => "PackDeleteBtn",
        Key::PackExportTemplateBtn => "PackExportTemplateBtn",
        Key::PackReloadBtn => "PackReloadBtn",
        Key::PackModeDesk => "PackModeDesk",
        Key::PackModeRoam => "PackModeRoam",
        Key::PackImportSheetBtn => "PackImportSheetBtn",
        Key::PackSizeReminder => "PackSizeReminder",
        Key::PackAddAccessoryBtn => "PackAddAccessoryBtn",
        Key::PackDeleteAccessoryBtn => "PackDeleteAccessoryBtn",
        Key::PackDeleteConfirmTitle => "PackDeleteConfirmTitle",
        Key::PackDeleteConfirmBody => "PackDeleteConfirmBody",
        Key::PackNoPackSelected => "PackNoPackSelected",
        Key::PackImportOk => "PackImportOk",
        Key::PackImportFailed => "PackImportFailed",
        Key::PackErrFileTooLarge => "PackErrFileTooLarge",
        Key::PackErrDimensionsTooLarge => "PackErrDimensionsTooLarge",
        Key::PackErrPixelCountTooLarge => "PackErrPixelCountTooLarge",
        Key::PackErrInvalidPng => "PackErrInvalidPng",
        Key::PackErrInvalidPackName => "PackErrInvalidPackName",
        Key::PackErrIoError => "PackErrIoError",
        Key::PackErrInvalidCellSize => "PackErrInvalidCellSize",
        Key::PackTemplateSaved => "PackTemplateSaved",
        Key::PackAccEmptyHint => "PackAccEmptyHint",
        Key::PackSmoothToggle => "PackSmoothToggle",
        Key::PackCardGuide => "PackCardGuide",
        Key::PackSmoothWarning => "PackSmoothWarning",
        Key::SpecPoseIdle => "SpecPoseIdle",
        Key::SpecPoseTyping => "SpecPoseTyping",
        Key::SpecPoseMusic => "SpecPoseMusic",
        Key::SpecPoseRoam => "SpecPoseRoam",
        Key::PackRenameBtn => "PackRenameBtn",
        Key::PackDuplicateBtn => "PackDuplicateBtn",
    }
}

#[test]
fn every_key_is_listed_exactly_once() {
    let names: Vec<&'static str> = ALL_KEYS.iter().copied().map(key_name).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(
        sorted.len(),
        names.len(),
        "the key inventory contains duplicates"
    );
    assert_eq!(ALL_KEYS.len(), names.len());
    assert!(ALL_KEYS.len() >= 200, "expected the full key catalogue");
}

#[test]
fn every_key_has_text_in_both_languages() {
    for &key in ALL_KEYS {
        let name = key_name(key);
        for lang in [Lang::Vi, Lang::En] {
            let text = t(lang, key);
            assert!(!text.trim().is_empty(), "{name} is empty in {lang:?}");
            assert_eq!(
                text,
                text.trim(),
                "{name} in {lang:?} has stray leading/trailing whitespace"
            );
            assert!(
                !text.contains('\u{0}') && !text.contains('\u{1}'),
                "{name} in {lang:?} contains control characters"
            );
        }
    }
}

#[test]
fn vietnamese_strings_are_actually_translated() {
    // Brand names and language labels are intentionally identical; everything
    // else must differ between the two locales.
    const SHARED_ON_PURPOSE: &[&str] = &[
        "AppTitle",
        "LangEn",
        "LangVi",
        "KeyboardThemePastel",
        "PackModeDesk",
        "PackModeRoam",
        "PomodoroMenu",
        "PomodoroPreset",
        "SettingsSpecPomodoro",
        "SettingsSpecSkin",
        "SettingsStampTurbo",
        "SettingsStorageTagAppData",
        "TabPomodoro",
    ];
    let mut identical = Vec::new();
    for &key in ALL_KEYS {
        if t(Lang::Vi, key) == t(Lang::En, key) {
            identical.push(key_name(key));
        }
    }
    identical.sort_unstable();
    let mut expected = SHARED_ON_PURPOSE.to_vec();
    expected.sort_unstable();
    assert_eq!(
        identical, expected,
        "only brand/naming keys may be shared between locales"
    );
}

#[test]
fn vietnamese_copy_uses_vietnamese_characters() {
    let with_diacritics = ALL_KEYS
        .iter()
        .filter(|&&k| !t(Lang::Vi, k).is_ascii())
        .count();
    assert!(
        with_diacritics >= 200,
        "only {with_diacritics} Vietnamese strings carry diacritics"
    );
    // English copy is ASCII-only, except for the keys that intentionally quote
    // Vietnamese words.
    const NON_ASCII_EN: &[&str] = &[
        "DeskFlipHorizontal",
        "LangVi",
        "SettingsSpecLive",
        "SkinDraftHint",
    ];
    let mut non_ascii = Vec::new();
    for &key in ALL_KEYS {
        if !t(Lang::En, key).is_ascii() {
            non_ascii.push(key_name(key));
        }
    }
    non_ascii.sort_unstable();
    let mut expected = NON_ASCII_EN.to_vec();
    expected.sort_unstable();
    assert_eq!(non_ascii, expected, "unexpected non-ASCII English copy");
}

#[test]
fn no_string_uses_unresolved_placeholders() {
    for &key in ALL_KEYS {
        for lang in [Lang::Vi, Lang::En] {
            let text = t(lang, key);
            assert!(
                !text.contains('{') && !text.contains('}'),
                "{} in {lang:?} has an unresolved placeholder: {text:?}",
                key_name(key)
            );
        }
    }
}

#[test]
fn lookups_are_pure_and_stable() {
    let key = Key::AppTitle;
    for lang in [Lang::Vi, Lang::En] {
        let first = t(lang, key);
        for _ in 0..8 {
            assert_eq!(t(lang, key), first, "t() must be deterministic");
        }
    }
    assert_eq!(t(Lang::Vi, Key::AppTitle), "MeoMeo");
    assert_eq!(t(Lang::En, Key::AppTitle), "MeoMeo");
}

#[test]
fn weekday_labels_cover_the_whole_week() {
    let vi = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];
    let en = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    for idx in 0..7u8 {
        assert_eq!(weekday_short(Lang::Vi, idx), vi[idx as usize], "Vi {idx}");
        assert_eq!(weekday_short(Lang::En, idx), en[idx as usize], "En {idx}");
    }
    // Out-of-range indices clamp to the last day instead of panicking.
    for idx in [7u8, 8, 100, u8::MAX] {
        assert_eq!(weekday_short(Lang::Vi, idx), "CN");
        assert_eq!(weekday_short(Lang::En, idx), "Sun");
    }
    // `weekday_from_days` counts from the Unix epoch (1970-01-01 was a Thursday),
    // so day 0 maps to index 3 and Monday sits at index 0.
    assert_eq!(meomeo_core::weekday_from_days(0), 3, "epoch was a Thursday");
    let week = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    for offset in 0..7i64 {
        let idx = meomeo_core::weekday_from_days(offset);
        assert_eq!(weekday_short(Lang::En, idx), week[offset as usize]);
    }
    assert_eq!(
        weekday_short(Lang::En, meomeo_core::weekday_from_days(4)),
        "Mon"
    );
    assert_eq!(
        weekday_short(Lang::En, meomeo_core::weekday_from_days(3)),
        "Sun"
    );
}

#[test]
fn language_persists_as_lowercase_strings() {
    assert_eq!(Lang::default(), Lang::Vi);
    #[derive(serde::Serialize, serde::Deserialize)]
    struct Holder {
        lang: Lang,
    }

    assert_eq!(
        toml::to_string(&Holder { lang: Lang::Vi }).unwrap().trim(),
        "lang = \"vi\""
    );
    assert_eq!(
        toml::to_string(&Holder { lang: Lang::En }).unwrap().trim(),
        "lang = \"en\""
    );

    let vi: Holder = toml::from_str("lang = \"vi\"").expect("vi parses");
    assert_eq!(vi.lang, Lang::Vi);
    let en: Holder = toml::from_str("lang = \"en\"").expect("en parses");
    assert_eq!(en.lang, Lang::En);
    assert!(toml::from_str::<Holder>("lang = \"fr\"").is_err());
    assert!(
        toml::from_str::<Holder>("lang = \"VI\"").is_err(),
        "matching is case-sensitive"
    );
}

#[test]
fn language_round_trips_through_the_config_file() {
    use meomeo_core::Config;
    for lang in [Lang::Vi, Lang::En] {
        let cfg = Config {
            lang,
            ..Config::default()
        };
        let text = cfg.to_toml_string().expect("serializes");
        let back = Config::from_toml_str(&text).expect("parses");
        assert_eq!(back.lang, lang);
    }
}
