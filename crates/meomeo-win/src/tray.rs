use meomeo_core::{
    t, Config, CustomPalette, DeskIdleMode, DeskProp, HeadAccessory, Key, Lang, RoamZone, SkinId,
};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HINSTANCE, HWND, POINT};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, IsWindow, LoadIconW,
    SetForegroundWindow, TrackPopupMenu, HICON, HMENU, MF_CHECKED, MF_POPUP, MF_SEPARATOR,
    MF_STRING, MF_UNCHECKED, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RIGHTBUTTON, WM_APP,
};

pub const WM_TRAYICON: u32 = WM_APP + 1;
pub const TRAY_ICON_ID: u32 = 1;

pub const CMD_TOGGLE_ROAM: u16 = 1001;
pub const CMD_TOGGLE_MUSIC: u16 = 1002;
pub const CMD_SIZE_60: u16 = 1010;
pub const CMD_SIZE_80: u16 = 1011;
pub const CMD_SIZE_100: u16 = 1012;
pub const CMD_SIZE_125: u16 = 1013;
pub const CMD_SIZE_150: u16 = 1014;
pub const CMD_IDLE_1: u16 = 1020;
pub const CMD_IDLE_3: u16 = 1021;
pub const CMD_IDLE_5: u16 = 1022;
pub const CMD_IDLE_10: u16 = 1023;
pub const CMD_IDLE_NEVER: u16 = 1024;
pub const CMD_IDLE_MODE_MUSIC_DOZE: u16 = 1025;
pub const CMD_IDLE_MODE_MUSIC_ONLY: u16 = 1026;
pub const CMD_IDLE_MODE_DOZE_ONLY: u16 = 1027;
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
pub const CMD_PROP_NONE: u16 = 1075;
pub const CMD_PROP_COFFEE: u16 = 1076;
pub const CMD_PROP_PLANT: u16 = 1077;
pub const CMD_ROAM_ZONE_FULL: u16 = 1080;
pub const CMD_ROAM_ZONE_TASKBAR: u16 = 1081;
pub const CMD_LANG_VI: u16 = 1040;
pub const CMD_LANG_EN: u16 = 1041;
pub const CMD_FULL_CLICK_THROUGH: u16 = 1050;
pub const CMD_LAUNCH_AT_LOGIN: u16 = 1051;
pub const CMD_CHECK_UPDATES: u16 = 1052;
pub const CMD_AUTO_HIDE_FULLSCREEN: u16 = 1053;
pub const CMD_SHOW_KEY_POPUPS: u16 = 1054;
pub const CMD_SHOW_KPM_BADGE: u16 = 1055;
pub const CMD_RGB_PULSE: u16 = 1056;
pub const CMD_RESET_POSITION: u16 = 1057;
pub const CMD_OPACITY_100: u16 = 1060;
pub const CMD_OPACITY_85: u16 = 1061;
pub const CMD_OPACITY_70: u16 = 1062;
pub const CMD_OPACITY_50: u16 = 1063;
pub const CMD_SYNC_SYSTEM_AUDIO: u16 = 1082;
pub const CMD_TOGGLE_POMODORO: u16 = 1083;
pub const CMD_CUSTOM_SKIN_NONE: u16 = 1100;
pub const CMD_CUSTOM_SKIN_BASE: u16 = 1101;
pub const CMD_QUIT: u16 = 1099;

/// Unified application command decoupled from Win32 menu IDs for reuse by future Settings UI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppCommand {
    ToggleRoam,
    ToggleMusic,
    ToggleSyncSystemAudio,
    TogglePomodoro,
    SetScale(f32),
    SetOpacity(f32),
    SetIdleMinutes(u32),
    SetDeskIdleMode(DeskIdleMode),
    SetSkin(SkinId),
    ClearCustomSkin,
    SelectCustomSkin(usize),
    SetHeadAccessory(HeadAccessory),
    SetDeskProp(DeskProp),
    SetRoamZone(RoamZone),
    SetLang(Lang),
    ToggleAutoHideFullscreen,
    ToggleShowKeyPopups,
    ToggleShowKpmBadge,
    ToggleRgbPulse,
    ResetPosition,
    ToggleFullClickThrough,
    ToggleLaunchAtLogin,
    CheckUpdates,
    Quit,
}

impl AppCommand {
    pub fn from_menu_id(id: u16) -> Option<Self> {
        match id {
            CMD_TOGGLE_ROAM => Some(Self::ToggleRoam),
            CMD_TOGGLE_MUSIC => Some(Self::ToggleMusic),
            CMD_SYNC_SYSTEM_AUDIO => Some(Self::ToggleSyncSystemAudio),
            CMD_TOGGLE_POMODORO => Some(Self::TogglePomodoro),
            CMD_SIZE_60 => Some(Self::SetScale(0.60)),
            CMD_SIZE_80 => Some(Self::SetScale(0.80)),
            CMD_SIZE_100 => Some(Self::SetScale(1.00)),
            CMD_SIZE_125 => Some(Self::SetScale(1.25)),
            CMD_SIZE_150 => Some(Self::SetScale(1.50)),
            CMD_OPACITY_100 => Some(Self::SetOpacity(1.00)),
            CMD_OPACITY_85 => Some(Self::SetOpacity(0.85)),
            CMD_OPACITY_70 => Some(Self::SetOpacity(0.70)),
            CMD_OPACITY_50 => Some(Self::SetOpacity(0.50)),
            CMD_IDLE_1 => Some(Self::SetIdleMinutes(1)),
            CMD_IDLE_3 => Some(Self::SetIdleMinutes(3)),
            CMD_IDLE_5 => Some(Self::SetIdleMinutes(5)),
            CMD_IDLE_10 => Some(Self::SetIdleMinutes(10)),
            CMD_IDLE_NEVER => Some(Self::SetIdleMinutes(0)),
            CMD_IDLE_MODE_MUSIC_DOZE => Some(Self::SetDeskIdleMode(DeskIdleMode::MusicThenDoze)),
            CMD_IDLE_MODE_MUSIC_ONLY => Some(Self::SetDeskIdleMode(DeskIdleMode::MusicOnly)),
            CMD_IDLE_MODE_DOZE_ONLY => Some(Self::SetDeskIdleMode(DeskIdleMode::DozeOnly)),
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
            CMD_ACC_NONE => Some(Self::SetHeadAccessory(HeadAccessory::None)),
            CMD_ACC_GLASSES => Some(Self::SetHeadAccessory(HeadAccessory::Glasses)),
            CMD_ACC_BEANIE => Some(Self::SetHeadAccessory(HeadAccessory::Beanie)),
            CMD_ACC_BOW => Some(Self::SetHeadAccessory(HeadAccessory::Bow)),
            CMD_PROP_NONE => Some(Self::SetDeskProp(DeskProp::None)),
            CMD_PROP_COFFEE => Some(Self::SetDeskProp(DeskProp::CoffeeMug)),
            CMD_PROP_PLANT => Some(Self::SetDeskProp(DeskProp::MiniPlant)),
            CMD_ROAM_ZONE_FULL => Some(Self::SetRoamZone(RoamZone::FullScreen)),
            CMD_ROAM_ZONE_TASKBAR => Some(Self::SetRoamZone(RoamZone::TaskbarEdge)),
            CMD_LANG_VI => Some(Self::SetLang(Lang::Vi)),
            CMD_LANG_EN => Some(Self::SetLang(Lang::En)),
            CMD_AUTO_HIDE_FULLSCREEN => Some(Self::ToggleAutoHideFullscreen),
            CMD_SHOW_KEY_POPUPS => Some(Self::ToggleShowKeyPopups),
            CMD_SHOW_KPM_BADGE => Some(Self::ToggleShowKpmBadge),
            CMD_RGB_PULSE => Some(Self::ToggleRgbPulse),
            CMD_RESET_POSITION => Some(Self::ResetPosition),
            CMD_FULL_CLICK_THROUGH => Some(Self::ToggleFullClickThrough),
            CMD_LAUNCH_AT_LOGIN => Some(Self::ToggleLaunchAtLogin),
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
    let wide = to_wide_null(tip);
    let len = wide.len().min(nid.szTip.len());
    nid.szTip[..len].copy_from_slice(&wide[..len]);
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
    let wide = to_wide_null(tip);
    let len = wide.len().min(nid.szTip.len());
    nid.szTip[..len].copy_from_slice(&wide[..len]);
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
    let wt = to_wide_null(title);
    let tlen = wt.len().min(nid.szInfoTitle.len());
    nid.szInfoTitle[..tlen].copy_from_slice(&wt[..tlen]);
    let wb = to_wide_null(body);
    let blen = wb.len().min(nid.szInfo.len());
    nid.szInfo[..blen].copy_from_slice(&wb[..blen]);
    let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
}

unsafe fn add_item(menu: HMENU, id: u16, label: &str, checked: bool) {
    let w = to_wide_null(label);
    let flags = MF_STRING | if checked { MF_CHECKED } else { MF_UNCHECKED };
    let _ = AppendMenuW(menu, flags, id as usize, PCWSTR(w.as_ptr()));
}

unsafe fn add_submenu(parent: HMENU, sub: HMENU, label: &str) {
    let w = to_wide_null(label);
    let _ = AppendMenuW(parent, MF_POPUP, sub.0 as usize, PCWSTR(w.as_ptr()));
}

pub unsafe fn show_context_menu(
    hwnd: HWND,
    cfg: &Config,
    is_roaming: bool,
    is_listening_music: bool,
    pomodoro_active: bool,
    custom_skins: &[(String, CustomPalette)],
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
        CMD_SYNC_SYSTEM_AUDIO,
        t(lang, Key::SyncSystemAudio),
        cfg.sync_system_audio,
    );
    let pomo_label = if pomodoro_active {
        t(lang, Key::PomodoroStop)
    } else {
        t(lang, Key::PomodoroStart)
    };
    add_item(menu, CMD_TOGGLE_POMODORO, pomo_label, pomodoro_active);
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);

    // Size submenu
    if let Ok(sub_size) = CreatePopupMenu() {
        let sizes = [
            (CMD_SIZE_60, "60%", 0.60f32),
            (CMD_SIZE_80, "80%", 0.80),
            (CMD_SIZE_100, "100%", 1.00),
            (CMD_SIZE_125, "125%", 1.25),
            (CMD_SIZE_150, "150%", 1.50),
        ];
        for (id, label, val) in sizes {
            add_item(sub_size, id, label, (cfg.scale - val).abs() < 0.04);
        }
        add_submenu(menu, sub_size, t(lang, Key::Size));
    }

    // Opacity submenu
    if let Ok(sub_opacity) = CreatePopupMenu() {
        let opacities = [
            (CMD_OPACITY_100, Key::Opacity100, 1.00f32),
            (CMD_OPACITY_85, Key::Opacity85, 0.85),
            (CMD_OPACITY_70, Key::Opacity70, 0.70),
            (CMD_OPACITY_50, Key::Opacity50, 0.50),
        ];
        for (id, k, val) in opacities {
            add_item(
                sub_opacity,
                id,
                t(lang, k),
                (cfg.opacity - val).abs() < 0.05,
            );
        }
        add_submenu(menu, sub_opacity, t(lang, Key::Opacity));
    }

    // Idle time submenu
    if let Ok(sub_idle) = CreatePopupMenu() {
        let idles = [
            (CMD_IDLE_1, Key::Idle1Min, 1u32),
            (CMD_IDLE_3, Key::Idle3Min, 3),
            (CMD_IDLE_5, Key::Idle5Min, 5),
            (CMD_IDLE_10, Key::Idle10Min, 10),
            (CMD_IDLE_NEVER, Key::IdleNever, 0),
        ];
        for (id, k, mins) in idles {
            add_item(sub_idle, id, t(lang, k), cfg.idle_minutes == mins);
        }
        add_submenu(menu, sub_idle, t(lang, Key::IdleTime));
    }

    // Desk idle behavior submenu
    if let Ok(sub_behavior) = CreatePopupMenu() {
        let modes = [
            (
                CMD_IDLE_MODE_MUSIC_DOZE,
                Key::IdleModeMusicThenDoze,
                DeskIdleMode::MusicThenDoze,
            ),
            (
                CMD_IDLE_MODE_MUSIC_ONLY,
                Key::IdleModeMusicOnly,
                DeskIdleMode::MusicOnly,
            ),
            (
                CMD_IDLE_MODE_DOZE_ONLY,
                Key::IdleModeDozeOnly,
                DeskIdleMode::DozeOnly,
            ),
        ];
        for (id, k, mode) in modes {
            add_item(sub_behavior, id, t(lang, k), cfg.desk_idle_mode == mode);
        }
        add_submenu(menu, sub_behavior, t(lang, Key::DeskIdleBehavior));
    }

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
                cfg.custom_skin.is_none() && cfg.skin == sk,
            );
        }
        if !custom_skins.is_empty() {
            let _ = AppendMenuW(sub_skin, MF_SEPARATOR, 0, None);
            if let Ok(sub_custom) = CreatePopupMenu() {
                add_item(
                    sub_custom,
                    CMD_CUSTOM_SKIN_NONE,
                    t(lang, Key::CustomSkinNone),
                    cfg.custom_skin.is_none(),
                );
                for (idx, (name, _)) in custom_skins.iter().take(16).enumerate() {
                    let id = CMD_CUSTOM_SKIN_BASE + idx as u16;
                    add_item(
                        sub_custom,
                        id,
                        name,
                        cfg.custom_skin.as_deref() == Some(name.as_str()),
                    );
                }
                add_submenu(sub_skin, sub_custom, t(lang, Key::CustomSkins));
            }
        }
        add_submenu(menu, sub_skin, t(lang, Key::Skin));
    }

    // Head accessory submenu
    if let Ok(sub_acc) = CreatePopupMenu() {
        let accs = [
            (CMD_ACC_NONE, Key::AccNone, HeadAccessory::None),
            (CMD_ACC_GLASSES, Key::AccGlasses, HeadAccessory::Glasses),
            (CMD_ACC_BEANIE, Key::AccBeanie, HeadAccessory::Beanie),
            (CMD_ACC_BOW, Key::AccBow, HeadAccessory::Bow),
        ];
        for (id, k, a) in accs {
            add_item(sub_acc, id, t(lang, k), cfg.head_accessory == a);
        }
        add_submenu(menu, sub_acc, t(lang, Key::HeadAccessory));
    }

    // Desk prop submenu
    if let Ok(sub_prop) = CreatePopupMenu() {
        let props = [
            (CMD_PROP_NONE, Key::PropNone, DeskProp::None),
            (CMD_PROP_COFFEE, Key::PropCoffeeMug, DeskProp::CoffeeMug),
            (CMD_PROP_PLANT, Key::PropMiniPlant, DeskProp::MiniPlant),
        ];
        for (id, k, p) in props {
            add_item(sub_prop, id, t(lang, k), cfg.desk_prop == p);
        }
        add_submenu(menu, sub_prop, t(lang, Key::DeskProp));
    }

    // Roam zone submenu
    if let Ok(sub_rz) = CreatePopupMenu() {
        let zones = [
            (
                CMD_ROAM_ZONE_FULL,
                Key::RoamZoneFullScreen,
                RoamZone::FullScreen,
            ),
            (
                CMD_ROAM_ZONE_TASKBAR,
                Key::RoamZoneTaskbarEdge,
                RoamZone::TaskbarEdge,
            ),
        ];
        for (id, k, z) in zones {
            add_item(sub_rz, id, t(lang, k), cfg.roam_zone == z);
        }
        add_submenu(menu, sub_rz, t(lang, Key::RoamZone));
    }

    // Language submenu
    if let Ok(sub_lang) = CreatePopupMenu() {
        add_item(
            sub_lang,
            CMD_LANG_VI,
            t(lang, Key::LangVi),
            lang == Lang::Vi,
        );
        add_item(
            sub_lang,
            CMD_LANG_EN,
            t(lang, Key::LangEn),
            lang == Lang::En,
        );
        add_submenu(menu, sub_lang, t(lang, Key::Language));
    }

    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
    add_item(
        menu,
        CMD_AUTO_HIDE_FULLSCREEN,
        t(lang, Key::AutoHideFullscreen),
        cfg.auto_hide_fullscreen,
    );
    add_item(
        menu,
        CMD_SHOW_KEY_POPUPS,
        t(lang, Key::ShowKeyPopups),
        cfg.show_key_popups,
    );
    add_item(
        menu,
        CMD_SHOW_KPM_BADGE,
        t(lang, Key::ShowKpmBadge),
        cfg.show_kpm_badge,
    );
    add_item(
        menu,
        CMD_RGB_PULSE,
        t(lang, Key::RgbKeyboardPulse),
        cfg.rgb_keyboard_pulse,
    );
    add_item(menu, CMD_RESET_POSITION, t(lang, Key::ResetPosition), false);
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
    add_item(
        menu,
        CMD_FULL_CLICK_THROUGH,
        t(lang, Key::FullClickThrough),
        cfg.full_click_through,
    );
    add_item(
        menu,
        CMD_LAUNCH_AT_LOGIN,
        t(lang, Key::LaunchAtLogin),
        cfg.launch_at_login,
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
