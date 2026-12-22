use super::*;

#[test]
fn settings_and_notification_i18n_keys_are_non_empty() {
    let keys = [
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
        Key::PomodoroChartTitle,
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
    for key in keys {
        assert!(!t(Lang::Vi, key).is_empty(), "empty Vi for {key:?}");
        assert!(!t(Lang::En, key).is_empty(), "empty En for {key:?}");
    }

    for wd in 0..7u8 {
        let vi_wd = weekday_short(Lang::Vi, wd);
        let en_wd = weekday_short(Lang::En, wd);
        assert!(!vi_wd.is_empty(), "empty Vi weekday for {wd}");
        assert!(!en_wd.is_empty(), "empty En weekday for {wd}");
        assert_ne!(vi_wd, en_wd, "weekday {wd} should differ between Vi and En");
    }
    assert_eq!(weekday_short(Lang::Vi, 0), "T2");
    assert_eq!(weekday_short(Lang::Vi, 6), "CN");
    assert_eq!(weekday_short(Lang::En, 0), "Mon");
    assert_eq!(weekday_short(Lang::En, 6), "Sun");

    for key in [
        Key::SettingsPomoStart,
        Key::PomodoroPause,
        Key::PomodoroResume,
        Key::SettingsPomoSkip,
        Key::SettingsPomoStop,
        Key::CheckForUpdates,
        Key::SettingsCheckingUpdates,
        Key::PomodoroChartTitle,
        Key::SettingsPomoChartEmpty,
    ] {
        let vi = t(Lang::Vi, key);
        let en = t(Lang::En, key);
        assert!(!vi.is_empty(), "empty Vi for {key:?}");
        assert!(!en.is_empty(), "empty En for {key:?}");
        assert_ne!(vi, en, "Vi and En must differ for {key:?}");
    }
}
