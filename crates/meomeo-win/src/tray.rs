use meomeo_core::{
    t, AudioSyncMode, BeatSensitivity, Config, CustomPalette, DeskIdleMode, DeskProp,
    FramePackManifest, FramePackMode, HeadAccessory, HotkeyAction, HotkeyBinding, Key,
    KeyboardTheme, Lang, PomodoroPhase, PomodoroPreset, RgbLedMode, RoamZone, SkinId,
};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HINSTANCE, HWND, POINT};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, IsWindow, LoadIconW,
    SetForegroundWindow, TrackPopupMenu, HICON, HMENU, MF_CHECKED, MF_GRAYED, MF_POPUP,
    MF_SEPARATOR, MF_STRING, MF_UNCHECKED, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RIGHTBUTTON, WM_APP,
};

pub const WM_TRAYICON: u32 = WM_APP + 1;
pub const TRAY_ICON_ID: u32 = 1;

pub const CMD_TOGGLE_ROAM: u16 = 1001;
pub const CMD_TOGGLE_MUSIC: u16 = 1002;
pub const CMD_OPEN_SETTINGS: u16 = 1003;
pub const CMD_TOGGLE_LASER: u16 = 1004;
pub const CMD_SKIN_BLACK: u16 = 1030;
pub const CMD_SKIN_ORANGE: u16 = 1031;
pub const CMD_SKIN_WHITE: u16 = 1032;
pub const CMD_SKIN_GREY: u16 = 1033;
pub const CMD_SKIN_TUXEDO: u16 = 1034;
pub const CMD_SKIN_SIAMESE: u16 = 1035;
pub const CMD_SKIN_CALICO: u16 = 1036;
pub const CMD_ACC_NONE: u16 = 1070;
pub const CMD_ACC_GLASSES: u16 = 1071;
pub const CMD_ACC_BEANIE: u16 = 1072;
pub const CMD_ACC_BOW: u16 = 1073;
pub const CMD_ACC_CROWN: u16 = 1074;
pub const CMD_FULL_CLICK_THROUGH: u16 = 1050;
pub const CMD_CHECK_UPDATES: u16 = 1052;
pub const CMD_RESET_POSITION: u16 = 1057;
pub const CMD_MUTE_ALL_SOUNDS: u16 = 1058;
pub const CMD_AUDIO_OFF: u16 = 1082;
pub const CMD_AUDIO_MEDIA_ONLY: u16 = 1083;
pub const CMD_AUDIO_ANY: u16 = 1084;
pub const CMD_AUDIO_REACTIVE: u16 = 1085;
pub const CMD_POMO_STATUS: u16 = 1086;
pub const CMD_POMO_START_OR_PAUSE: u16 = 1087;
pub const CMD_POMO_SKIP: u16 = 1088;
pub const CMD_POMO_STOP: u16 = 1089;
pub const CMD_POMO_PRESET_CLASSIC: u16 = 1090;
pub const CMD_POMO_PRESET_DEEP: u16 = 1091;
pub const CMD_POMO_PRESET_SPRINT: u16 = 1092;
pub const CMD_POMO_AUTO_REPEAT: u16 = 1093;
pub const CMD_POMO_SOUND: u16 = 1094;
pub const CMD_BEAT_SENS_LOW: u16 = 1095;
pub const CMD_BEAT_SENS_NORMAL: u16 = 1096;
pub const CMD_BEAT_SENS_HIGH: u16 = 1097;
pub const CMD_CUSTOM_SKIN_NONE: u16 = 1100;
pub const CMD_CUSTOM_SKIN_BASE: u16 = 1101;
pub const CMD_OPEN_SKINS_FOLDER: u16 = 1120;
pub const CMD_FRAME_PACK_NONE: u16 = 1130;
pub const CMD_FRAME_PACK_BASE: u16 = 1131;
pub const CMD_QUIT: u16 = 1099;

#[derive(Debug, Clone)]
pub struct PomodoroMenuState {
    pub phase: PomodoroPhase,
    pub paused: bool,
    pub status_line: String,
}

/// Unified application command decoupled from Win32 menu IDs for reuse by Settings UI.
#[derive(Debug, Clone, PartialEq)]
pub enum AppCommand {
    OpenSettings,
    ToggleRoam,
    ToggleMusic,
    ToggleLaserPointer,
    ToggleWindowPerching,
    TogglePetting,
    TogglePettingSound,
    ToggleTurboTyping,
    SetTurboKpmThreshold(u32),
    SetAudioSyncMode(AudioSyncMode),
    ToggleAudioReactiveVisuals,
    SetBeatSensitivity(BeatSensitivity),
    PomodoroStartOrTogglePause,
    PomodoroSkipPhase,
    PomodoroStop,
    PomodoroSetPreset(PomodoroPreset),
    SetPomodoroCustom {
        focus: u32,
        short_break: u32,
        long_break: u32,
        sessions: u32,
    },
    TogglePomodoroAutoRepeat,
    TogglePomodoroSound,
    SetScale(f32),
    SetScaleLive(f32),
    SetOpacity(f32),
    SetOpacityLive(f32),
    SetIdleMinutes(u32),
    SetDeskIdleMode(DeskIdleMode),
    SetSkin(SkinId),
    ClearCustomSkin,
    SelectCustomSkin(usize),
    SaveCustomSkin(String, CustomPalette),
    DeleteCustomSkin(String),
    SelectFramePack(Option<String>),
    SelectFramePackIndex(usize),
    CreateFramePack(String),
    DeleteFramePack(String),
    ReloadFramePacks,
    ImportFramePackSheet(String, FramePackMode, Vec<u8>),
    ImportFramePackCell(String, FramePackMode, usize, Vec<u8>),
    ImportFramePackAccessory(String, FramePackMode, String, Vec<u8>),
    ToggleFramePackAccessory(String, FramePackMode, String),
    DeleteFramePackAccessory(String, FramePackMode, String),
    SetFramePackDeskSmooth(String, bool),
    SetHeadAccessory(HeadAccessory),
    SetDeskProp(DeskProp),
    SetRoamZone(RoamZone),
    SetLang(Lang),
    ToggleAutoHideFullscreen,
    ToggleShowKeyPopups,
    ToggleShowKpmBadge,
    SetKeyboardTheme(KeyboardTheme),
    SetRgbLedMode(RgbLedMode),
    ToggleDeskFlipHorizontal,
    ToggleDailyRhythm,
    ToggleGentleNudge,
    SetGentleNudgeMinutes(u16),
    SetHotkey(HotkeyAction, Option<HotkeyBinding>),
    ResetHotkeys,
    SuspendHotkeys,
    ResumeHotkeys,
    ResetPosition,
    ToggleFullClickThrough,
    ToggleMuteAllSounds,
    ToggleLaunchAtLogin,
    ToggleAutoUpdateCheck,
    OpenSkinsFolder,
    CreateSkinTemplate,
    ReloadCustomSkins,
    CheckUpdates,
    Quit,
}

impl AppCommand {
    pub fn from_menu_id(id: u16) -> Option<Self> {
        match id {
            CMD_OPEN_SETTINGS => Some(Self::OpenSettings),
            CMD_TOGGLE_ROAM => Some(Self::ToggleRoam),
            CMD_TOGGLE_MUSIC => Some(Self::ToggleMusic),
            CMD_TOGGLE_LASER => Some(Self::ToggleLaserPointer),
            CMD_AUDIO_OFF => Some(Self::SetAudioSyncMode(AudioSyncMode::Off)),
            CMD_AUDIO_MEDIA_ONLY => Some(Self::SetAudioSyncMode(AudioSyncMode::MediaOnly)),
            CMD_AUDIO_ANY => Some(Self::SetAudioSyncMode(AudioSyncMode::AnyAudio)),
            CMD_AUDIO_REACTIVE => Some(Self::ToggleAudioReactiveVisuals),
            CMD_BEAT_SENS_LOW => Some(Self::SetBeatSensitivity(BeatSensitivity::Low)),
            CMD_BEAT_SENS_NORMAL => Some(Self::SetBeatSensitivity(BeatSensitivity::Normal)),
            CMD_BEAT_SENS_HIGH => Some(Self::SetBeatSensitivity(BeatSensitivity::High)),
            CMD_POMO_START_OR_PAUSE => Some(Self::PomodoroStartOrTogglePause),
            CMD_POMO_SKIP => Some(Self::PomodoroSkipPhase),
            CMD_POMO_STOP => Some(Self::PomodoroStop),
            CMD_POMO_PRESET_CLASSIC => Some(Self::PomodoroSetPreset(PomodoroPreset::Classic)),
            CMD_POMO_PRESET_DEEP => Some(Self::PomodoroSetPreset(PomodoroPreset::DeepWork)),
            CMD_POMO_PRESET_SPRINT => Some(Self::PomodoroSetPreset(PomodoroPreset::Sprint)),
            CMD_POMO_AUTO_REPEAT => Some(Self::TogglePomodoroAutoRepeat),
            CMD_POMO_SOUND => Some(Self::TogglePomodoroSound),
            CMD_SKIN_BLACK => Some(Self::SetSkin(SkinId::Black)),
            CMD_SKIN_ORANGE => Some(Self::SetSkin(SkinId::Orange)),
            CMD_SKIN_WHITE => Some(Self::SetSkin(SkinId::White)),
            CMD_SKIN_GREY => Some(Self::SetSkin(SkinId::Grey)),
            CMD_SKIN_TUXEDO => Some(Self::SetSkin(SkinId::Tuxedo)),
            CMD_SKIN_SIAMESE => Some(Self::SetSkin(SkinId::Siamese)),
            CMD_SKIN_CALICO => Some(Self::SetSkin(SkinId::Calico)),
            CMD_CUSTOM_SKIN_NONE => Some(Self::ClearCustomSkin),
            x if (CMD_CUSTOM_SKIN_BASE..CMD_CUSTOM_SKIN_BASE + 16).contains(&x) => {
                Some(Self::SelectCustomSkin((x - CMD_CUSTOM_SKIN_BASE) as usize))
            }
            CMD_FRAME_PACK_NONE => Some(Self::SelectFramePack(None)),
            x if (CMD_FRAME_PACK_BASE..CMD_FRAME_PACK_BASE + 16).contains(&x) => Some(
                Self::SelectFramePackIndex((x - CMD_FRAME_PACK_BASE) as usize),
            ),
            CMD_OPEN_SKINS_FOLDER => Some(Self::OpenSkinsFolder),
            CMD_ACC_NONE => Some(Self::SetHeadAccessory(HeadAccessory::None)),
            CMD_ACC_GLASSES => Some(Self::SetHeadAccessory(HeadAccessory::Glasses)),
            CMD_ACC_BEANIE => Some(Self::SetHeadAccessory(HeadAccessory::Beanie)),
            CMD_ACC_BOW => Some(Self::SetHeadAccessory(HeadAccessory::Bow)),
            CMD_ACC_CROWN => Some(Self::SetHeadAccessory(HeadAccessory::Crown)),
            CMD_RESET_POSITION => Some(Self::ResetPosition),
            CMD_MUTE_ALL_SOUNDS => Some(Self::ToggleMuteAllSounds),
            CMD_FULL_CLICK_THROUGH => Some(Self::ToggleFullClickThrough),
            CMD_CHECK_UPDATES => Some(Self::CheckUpdates),
            CMD_QUIT => Some(Self::Quit),
            _ => None,
        }
    }
}

fn to_wide_null(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = s.encode_utf16().collect();
    v.push(0);
    v
}

pub(crate) fn copy_utf16_null(dst: &mut [u16], s: &str) {
    if dst.is_empty() {
        return;
    }
    let max_units = dst.len() - 1;
    let mut len = 0usize;
    for ch in s.chars() {
        let mut buf = [0u16; 2];
        let enc = ch.encode_utf16(&mut buf);
        if len + enc.len() > max_units {
            break;
        }
        dst[len..len + enc.len()].copy_from_slice(enc);
        len += enc.len();
    }
    dst[len] = 0;
}

unsafe fn load_app_icon(hinst: HINSTANCE) -> HICON {
    // Resource ID 1 in resource.rc / resource_gnu.rc
    LoadIconW(hinst, PCWSTR(std::ptr::without_provenance(1))).unwrap_or_default()
}

pub unsafe fn add_tray_icon(hwnd: HWND, hinst: HINSTANCE, tip: &str) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: WM_TRAYICON,
        hIcon: load_app_icon(hinst),
        ..Default::default()
    };
    copy_utf16_null(&mut nid.szTip, tip);
    let _ = Shell_NotifyIconW(NIM_ADD, &nid);
}

pub unsafe fn update_tray_tip(hwnd: HWND, tip: &str) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_TIP,
        ..Default::default()
    };
    copy_utf16_null(&mut nid.szTip, tip);
    let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
}

pub unsafe fn remove_tray_icon(hwnd: HWND) {
    let nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        ..Default::default()
    };
    let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
}

pub unsafe fn show_tray_balloon(hwnd: HWND, title: &str, body: &str) {
    if hwnd.0.is_null() || !IsWindow(hwnd).as_bool() {
        return;
    }
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_INFO,
        dwInfoFlags: NIIF_INFO,
        ..Default::default()
    };
    copy_utf16_null(&mut nid.szInfoTitle, title);
    copy_utf16_null(&mut nid.szInfo, body);
    let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
}

unsafe fn add_item(menu: HMENU, id: u16, label: &str, checked: bool) {
    add_item_with_state(menu, id, label, checked, true);
}

unsafe fn add_item_with_state(menu: HMENU, id: u16, label: &str, checked: bool, enabled: bool) {
    let w = to_wide_null(label);
    let mut flags = MF_STRING | if checked { MF_CHECKED } else { MF_UNCHECKED };
    if !enabled {
        flags |= MF_GRAYED;
    }
    let _ = AppendMenuW(menu, flags, id as usize, PCWSTR(w.as_ptr()));
}

unsafe fn add_submenu(parent: HMENU, sub: HMENU, label: &str) {
    let w = to_wide_null(label);
    let _ = AppendMenuW(parent, MF_POPUP, sub.0 as usize, PCWSTR(w.as_ptr()));
}

#[allow(clippy::too_many_arguments)]
pub unsafe fn show_context_menu(
    hwnd: HWND,
    cfg: &Config,
    is_roaming: bool,
    is_listening_music: bool,
    is_laser_active: bool,
    pomo: &PomodoroMenuState,
    custom_skins: &[(String, CustomPalette)],
    frame_packs: &[FramePackManifest],
) {
    if hwnd.0.is_null() || !IsWindow(hwnd).as_bool() {
        return;
    }
    let lang = cfg.lang;
    let Ok(menu) = CreatePopupMenu() else {
        return;
    };

    let roam_label = if is_roaming {
        t(lang, Key::CallCatBack)
    } else {
        t(lang, Key::SendCatRoaming)
    };
    add_item(menu, CMD_TOGGLE_ROAM, roam_label, false);

    let music_label = if is_listening_music {
        t(lang, Key::StopMusicNow)
    } else {
        t(lang, Key::ToggleMusicNow)
    };
    add_item(menu, CMD_TOGGLE_MUSIC, music_label, is_listening_music);
    add_item(
        menu,
        CMD_TOGGLE_LASER,
        t(lang, Key::LaserPointer),
        is_laser_active,
    );

    // Audio Sync submenu
    if let Ok(sub_audio) = CreatePopupMenu() {
        let modes = [
            (CMD_AUDIO_OFF, Key::AudioSyncOff, AudioSyncMode::Off),
            (
                CMD_AUDIO_MEDIA_ONLY,
                Key::AudioSyncMediaOnly,
                AudioSyncMode::MediaOnly,
            ),
            (
                CMD_AUDIO_ANY,
                Key::AudioSyncAnyAudio,
                AudioSyncMode::AnyAudio,
            ),
        ];
        for (id, k, m) in modes {
            add_item(sub_audio, id, t(lang, k), cfg.audio_sync_mode == m);
        }
        let _ = AppendMenuW(sub_audio, MF_SEPARATOR, 0, None);
        add_item(
            sub_audio,
            CMD_AUDIO_REACTIVE,
            t(lang, Key::AudioReactiveVisuals),
            cfg.audio_reactive_visuals,
        );
        if let Ok(sub_sens) = CreatePopupMenu() {
            let sens_list = [
                (
                    CMD_BEAT_SENS_LOW,
                    Key::BeatSensitivityLow,
                    BeatSensitivity::Low,
                ),
                (
                    CMD_BEAT_SENS_NORMAL,
                    Key::BeatSensitivityNormal,
                    BeatSensitivity::Normal,
                ),
                (
                    CMD_BEAT_SENS_HIGH,
                    Key::BeatSensitivityHigh,
                    BeatSensitivity::High,
                ),
            ];
            for (id, k, sens) in sens_list {
                add_item(sub_sens, id, t(lang, k), cfg.audio_beat_sensitivity == sens);
            }
            add_submenu(sub_audio, sub_sens, t(lang, Key::BeatSensitivity));
        }
        add_submenu(menu, sub_audio, t(lang, Key::AudioSync));
    }

    // Pomodoro submenu
    if let Ok(sub_pomo) = CreatePopupMenu() {
        let pomo_active = pomo.phase != PomodoroPhase::Off;
        add_item_with_state(sub_pomo, CMD_POMO_STATUS, &pomo.status_line, false, false);
        let start_pause_label = if !pomo_active {
            t(lang, Key::PomodoroStartFocus)
        } else if pomo.paused {
            t(lang, Key::PomodoroResume)
        } else {
            t(lang, Key::PomodoroPause)
        };
        add_item(sub_pomo, CMD_POMO_START_OR_PAUSE, start_pause_label, false);
        add_item_with_state(
            sub_pomo,
            CMD_POMO_SKIP,
            t(lang, Key::PomodoroSkipPhase),
            false,
            pomo_active,
        );
        add_item_with_state(
            sub_pomo,
            CMD_POMO_STOP,
            t(lang, Key::PomodoroStop),
            false,
            pomo_active,
        );
        let _ = AppendMenuW(sub_pomo, MF_SEPARATOR, 0, None);
        if let Ok(sub_preset) = CreatePopupMenu() {
            let active_preset = PomodoroPreset::from_config(cfg);
            let presets = [
                (
                    CMD_POMO_PRESET_CLASSIC,
                    Key::PomodoroPresetClassic,
                    PomodoroPreset::Classic,
                ),
                (
                    CMD_POMO_PRESET_DEEP,
                    Key::PomodoroPresetDeep,
                    PomodoroPreset::DeepWork,
                ),
                (
                    CMD_POMO_PRESET_SPRINT,
                    Key::PomodoroPresetSprint,
                    PomodoroPreset::Sprint,
                ),
            ];
            for (id, k, preset) in presets {
                add_item(sub_preset, id, t(lang, k), active_preset == Some(preset));
            }
            add_submenu(sub_pomo, sub_preset, t(lang, Key::PomodoroPreset));
        }
        add_item(
            sub_pomo,
            CMD_POMO_AUTO_REPEAT,
            t(lang, Key::PomodoroAutoRepeat),
            cfg.pomodoro_auto_repeat,
        );
        add_item(
            sub_pomo,
            CMD_POMO_SOUND,
            t(lang, Key::PomodoroSoundEnabled),
            cfg.pomodoro_sound_enabled,
        );
        add_submenu(menu, sub_pomo, t(lang, Key::PomodoroMenu));
    }

    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
    add_item(menu, CMD_OPEN_SETTINGS, t(lang, Key::SettingsMenu), false);

    // Skin submenu
    if let Ok(sub_skin) = CreatePopupMenu() {
        let skins = [
            (CMD_SKIN_BLACK, Key::SkinBlack, SkinId::Black),
            (CMD_SKIN_ORANGE, Key::SkinOrange, SkinId::Orange),
            (CMD_SKIN_WHITE, Key::SkinWhite, SkinId::White),
            (CMD_SKIN_GREY, Key::SkinGrey, SkinId::Grey),
            (CMD_SKIN_TUXEDO, Key::SkinTuxedo, SkinId::Tuxedo),
            (CMD_SKIN_SIAMESE, Key::SkinSiamese, SkinId::Siamese),
            (CMD_SKIN_CALICO, Key::SkinCalico, SkinId::Calico),
        ];
        for (id, k, sk) in skins {
            add_item(
                sub_skin,
                id,
                t(lang, k),
                cfg.active_frame_pack.is_none() && cfg.custom_skin.is_none() && cfg.skin == sk,
            );
        }
        if !custom_skins.is_empty() {
            let _ = AppendMenuW(sub_skin, MF_SEPARATOR, 0, None);
            if let Ok(sub_custom) = CreatePopupMenu() {
                add_item(
                    sub_custom,
                    CMD_CUSTOM_SKIN_NONE,
                    t(lang, Key::CustomSkinNone),
                    cfg.active_frame_pack.is_none() && cfg.custom_skin.is_none(),
                );
                for (idx, (name, _)) in custom_skins.iter().take(16).enumerate() {
                    let id = CMD_CUSTOM_SKIN_BASE + idx as u16;
                    add_item(
                        sub_custom,
                        id,
                        name,
                        cfg.active_frame_pack.is_none()
                            && cfg.custom_skin.as_deref() == Some(name.as_str()),
                    );
                }
                add_submenu(sub_skin, sub_custom, t(lang, Key::CustomSkins));
            }
        }
        if !frame_packs.is_empty() {
            let _ = AppendMenuW(sub_skin, MF_SEPARATOR, 0, None);
            if let Ok(sub_packs) = CreatePopupMenu() {
                add_item(
                    sub_packs,
                    CMD_FRAME_PACK_NONE,
                    t(lang, Key::PackNoneOption),
                    cfg.active_frame_pack.is_none(),
                );
                for (idx, pack) in frame_packs.iter().take(16).enumerate() {
                    let id = CMD_FRAME_PACK_BASE + idx as u16;
                    add_item(
                        sub_packs,
                        id,
                        &pack.name,
                        cfg.active_frame_pack.as_deref() == Some(pack.id.as_str()),
                    );
                }
                add_submenu(sub_skin, sub_packs, t(lang, Key::AppearanceSubFramePack));
            }
        }
        let _ = AppendMenuW(sub_skin, MF_SEPARATOR, 0, None);
        add_item(
            sub_skin,
            CMD_OPEN_SKINS_FOLDER,
            t(lang, Key::OpenSkinsFolder),
            false,
        );
        add_submenu(menu, sub_skin, t(lang, Key::Skin));
    }

    // Head accessory submenu
    if let Ok(sub_acc) = CreatePopupMenu() {
        let accs = [
            (CMD_ACC_NONE, Key::AccNone, HeadAccessory::None),
            (CMD_ACC_GLASSES, Key::AccGlasses, HeadAccessory::Glasses),
            (CMD_ACC_BEANIE, Key::AccBeanie, HeadAccessory::Beanie),
            (CMD_ACC_BOW, Key::AccBow, HeadAccessory::Bow),
            (CMD_ACC_CROWN, Key::AccCrown, HeadAccessory::Crown),
        ];
        for (id, k, a) in accs {
            add_item(sub_acc, id, t(lang, k), cfg.head_accessory == a);
        }
        add_submenu(menu, sub_acc, t(lang, Key::HeadAccessory));
    }

    add_item(menu, CMD_RESET_POSITION, t(lang, Key::ResetPosition), false);
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
    add_item(
        menu,
        CMD_MUTE_ALL_SOUNDS,
        t(lang, Key::MuteAllSounds),
        cfg.mute_all_sounds,
    );
    add_item(
        menu,
        CMD_FULL_CLICK_THROUGH,
        t(lang, Key::FullClickThrough),
        cfg.full_click_through,
    );
    add_item(
        menu,
        CMD_CHECK_UPDATES,
        t(lang, Key::CheckForUpdates),
        false,
    );
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
    add_item(menu, CMD_QUIT, t(lang, Key::Quit), false);

    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let _ = SetForegroundWindow(hwnd);
    let _ = TrackPopupMenu(
        menu,
        TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON,
        pt.x,
        pt.y,
        0,
        hwnd,
        None,
    );
    let _ = DestroyMenu(menu);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_utf16_null_always_terminates_and_avoids_surrogate_split() {
        let mut exact = [0xFFFFu16; 5];
        copy_utf16_null(&mut exact, "abcd");
        assert_eq!(
            exact,
            [b'a' as u16, b'b' as u16, b'c' as u16, b'd' as u16, 0]
        );

        let mut over = [0xFFFFu16; 5];
        copy_utf16_null(&mut over, "abcdef");
        assert_eq!(over[4], 0);
        assert_eq!(String::from_utf16(&over[..4]).unwrap(), "abcd");

        // Emoji takes 2 UTF-16 code units; slot 4 can hold 3 + NUL, so emoji at index 2..4 must not split
        let mut surr = [0xFFFFu16; 4];
        copy_utf16_null(&mut surr, "ab🐱cd");
        assert_eq!(surr[2], 0);
        assert_eq!(String::from_utf16(&surr[..2]).unwrap(), "ab");
    }

    #[test]
    fn from_menu_id_maps_active_and_rejects_removed_legacy_ids() {
        assert_eq!(
            AppCommand::from_menu_id(CMD_OPEN_SETTINGS),
            Some(AppCommand::OpenSettings)
        );
        assert_eq!(AppCommand::from_menu_id(CMD_QUIT), Some(AppCommand::Quit));
        for legacy_id in [1010, 1020, 1040, 1051, 1060, 1075, 1080] {
            assert_eq!(AppCommand::from_menu_id(legacy_id), None);
        }
    }

    /// Boundary matrix for the UTF-16 tray-string writer: empty input, exact fit, Vietnamese
    /// BMP diacritics, and surrogate-pair truncation right at the terminator slot.
    #[test]
    fn copy_utf16_null_boundary_matrix() {
        // (1) Empty input writes only the terminator and leaves the rest of the buffer untouched.
        let mut empty = [0xFFFFu16; 4];
        copy_utf16_null(&mut empty, "");
        assert_eq!(empty, [0, 0xFFFF, 0xFFFF, 0xFFFF]);

        // A one-unit buffer can hold the terminator only, never text.
        let mut one_unit = [0xFFFFu16; 1];
        copy_utf16_null(&mut one_unit, "cat");
        assert_eq!(one_unit, [0]);

        // (2) Exact-fit ASCII: char count == dst.len() - 1 is copied verbatim.
        let mut ascii_exact = [0xFFFFu16; 5];
        copy_utf16_null(&mut ascii_exact, "abcd");
        assert_eq!(ascii_exact, [0x0061, 0x0062, 0x0063, 0x0064, 0]);
        assert_eq!(String::from_utf16(&ascii_exact[..4]).unwrap(), "abcd");

        // One character too many is dropped whole; the stored prefix stays "abcd".
        let mut ascii_over = [0xFFFFu16; 5];
        copy_utf16_null(&mut ascii_over, "abcde");
        assert_eq!(ascii_over, [0x0061, 0x0062, 0x0063, 0x0064, 0]);

        // (3) Vietnamese diacritics are BMP code points: one UTF-16 unit each, so the exact-fit
        // buffer round-trips and truncation lands on a character boundary.
        let vietnamese = "Ti\u{1EBF}ng Vi\u{1EC7}t"; // "Tiếng Việt" (10 UTF-16 units)
        let units: Vec<u16> = vietnamese.encode_utf16().collect();
        assert_eq!(units.len(), 10, "Vietnamese sample must stay in the BMP");
        assert_eq!(units[2], 0x1EBF, "U+1EBF must be a single UTF-16 unit");
        assert_eq!(units[8], 0x1EC7, "U+1EC7 must be a single UTF-16 unit");

        let mut vi_exact = [0xFFFFu16; 11];
        copy_utf16_null(&mut vi_exact, vietnamese);
        assert_eq!(vi_exact[10], 0);
        assert_eq!(&vi_exact[..10], units.as_slice());

        let mut vi_trunc = [0xFFFFu16; 6]; // 5 usable units -> "Tiếng"
        copy_utf16_null(&mut vi_trunc, vietnamese);
        assert_eq!(vi_trunc[5], 0);
        assert_eq!(String::from_utf16(&vi_trunc[..5]).unwrap(), "Ti\u{1EBF}ng");

        // (4) Surrogate pairs must fit completely or be rejected completely, so the writer can
        // never leave an unpaired high surrogate behind. "a🐱" is 1 + 2 = 3 UTF-16 units.
        let mut pair_fits = [0xFFFFu16; 4];
        copy_utf16_null(&mut pair_fits, "a\u{1F431}");
        assert_eq!(pair_fits, [0x0061, 0xD83D, 0xDC31, 0]);
        assert_eq!(String::from_utf16(&pair_fits[..3]).unwrap(), "a\u{1F431}");

        // One unit short: the emoji is dropped entirely and only "a" plus the terminator remains.
        let mut pair_split = [0xFFFFu16; 3];
        copy_utf16_null(&mut pair_split, "a\u{1F431}");
        assert_eq!(pair_split, [0x0061, 0, 0xFFFF]);

        // The pair does not even fit at slot 0: only the terminator is written.
        let mut pair_no_room = [0xFFFFu16; 2];
        copy_utf16_null(&mut pair_no_room, "\u{1F431}!");
        assert_eq!(pair_no_room, [0, 0xFFFF]);

        // Every capacity yields a NUL-terminated, valid UTF-16 prefix of "a🐱b"; from_utf16
        // rejects lone surrogates, so this also proves no pair is ever split.
        let expected = ["", "a", "a", "a\u{1F431}", "a\u{1F431}b"];
        for len in 1..=5usize {
            let mut buf = vec![0xFFFFu16; len];
            copy_utf16_null(&mut buf, "a\u{1F431}b");
            let nul = buf.iter().position(|unit| *unit == 0).expect("terminator");
            assert!(
                nul < len,
                "buffer of {len} units must keep a terminator slot"
            );
            assert!(
                buf[nul + 1..].iter().all(|unit| *unit == 0xFFFF),
                "units after the terminator must stay untouched for len {len}"
            );
            assert_eq!(
                String::from_utf16(&buf[..nul]).expect("prefix must be valid UTF-16"),
                expected[len - 1],
                "truncation at capacity {len}"
            );
        }
    }

    /// Static command coverage, the dynamic custom-skin / frame-pack index ranges, and the
    /// retired legacy ids that must stay unmapped.
    #[test]
    fn from_menu_id_dynamic_ranges_and_retired_legacy_ids() {
        // Active static commands keep a one-to-one mapping.
        let active = [
            (CMD_OPEN_SETTINGS, AppCommand::OpenSettings),
            (CMD_TOGGLE_ROAM, AppCommand::ToggleRoam),
            (CMD_TOGGLE_MUSIC, AppCommand::ToggleMusic),
            (CMD_TOGGLE_LASER, AppCommand::ToggleLaserPointer),
            (
                CMD_AUDIO_OFF,
                AppCommand::SetAudioSyncMode(AudioSyncMode::Off),
            ),
            (
                CMD_AUDIO_ANY,
                AppCommand::SetAudioSyncMode(AudioSyncMode::AnyAudio),
            ),
            (
                CMD_BEAT_SENS_LOW,
                AppCommand::SetBeatSensitivity(BeatSensitivity::Low),
            ),
            (
                CMD_POMO_START_OR_PAUSE,
                AppCommand::PomodoroStartOrTogglePause,
            ),
            (CMD_SKIN_CALICO, AppCommand::SetSkin(SkinId::Calico)),
            (
                CMD_ACC_CROWN,
                AppCommand::SetHeadAccessory(HeadAccessory::Crown),
            ),
            (CMD_OPEN_SKINS_FOLDER, AppCommand::OpenSkinsFolder),
            (CMD_RESET_POSITION, AppCommand::ResetPosition),
            (CMD_MUTE_ALL_SOUNDS, AppCommand::ToggleMuteAllSounds),
            (CMD_FULL_CLICK_THROUGH, AppCommand::ToggleFullClickThrough),
            (CMD_CHECK_UPDATES, AppCommand::CheckUpdates),
            (CMD_QUIT, AppCommand::Quit),
        ];
        for (id, expected) in active {
            assert_eq!(
                AppCommand::from_menu_id(id),
                Some(expected),
                "static menu id {id}"
            );
        }

        // The pomodoro status row is display-only (added with MF_GRAYED), so it never dispatches.
        assert_eq!(AppCommand::from_menu_id(CMD_POMO_STATUS), None);

        // Custom skins: CMD_CUSTOM_SKIN_BASE .. +16 -> indices 0..=15, covering start/middle/end.
        for index in 0..16u16 {
            let id = CMD_CUSTOM_SKIN_BASE + index;
            assert_eq!(
                AppCommand::from_menu_id(id),
                Some(AppCommand::SelectCustomSkin(usize::from(index))),
                "custom skin menu id {id}"
            );
        }
        // Boundaries: the NONE sentinel sits directly below the range and keeps its own command,
        // while ids past the 16 rendered slots are unmapped.
        assert_eq!(
            AppCommand::from_menu_id(CMD_CUSTOM_SKIN_BASE - 1),
            Some(AppCommand::ClearCustomSkin)
        );
        assert_eq!(AppCommand::from_menu_id(CMD_CUSTOM_SKIN_BASE + 16), None);
        assert_eq!(AppCommand::from_menu_id(CMD_CUSTOM_SKIN_BASE + 17), None);

        // Frame packs: CMD_FRAME_PACK_BASE .. +16 -> indices 0..=15, covering start/middle/end.
        for index in 0..16u16 {
            let id = CMD_FRAME_PACK_BASE + index;
            assert_eq!(
                AppCommand::from_menu_id(id),
                Some(AppCommand::SelectFramePackIndex(usize::from(index))),
                "frame pack menu id {id}"
            );
        }
        assert_eq!(
            AppCommand::from_menu_id(CMD_FRAME_PACK_BASE - 1),
            Some(AppCommand::SelectFramePack(None))
        );
        assert_eq!(AppCommand::from_menu_id(CMD_FRAME_PACK_BASE + 16), None);

        // Retired legacy ids no longer have CMD_* constants and must not be re-claimed by the
        // dynamic ranges; ids just outside those ranges must stay unmapped as well.
        for legacy_id in [
            0u16,
            1,
            1010,
            1020,
            1040,
            1051,
            1060,
            1075,
            1080,
            1098,
            1117,
            1118,
            1119,
            1129,
            1147,
            1148,
            u16::MAX,
        ] {
            assert_eq!(
                AppCommand::from_menu_id(legacy_id),
                None,
                "retired legacy id {legacy_id}"
            );
        }

        // Full sweep: only the 16 rendered slots per dynamic range can ever be produced, because
        // the menu builder renders at most 16 custom skins / frame packs.
        for id in 0..=u16::MAX {
            if let Some(
                AppCommand::SelectCustomSkin(index) | AppCommand::SelectFramePackIndex(index),
            ) = AppCommand::from_menu_id(id)
            {
                assert!(
                    index < 16,
                    "menu id {id} produced unreachable dynamic index {index}"
                );
            }
        }
    }
}
