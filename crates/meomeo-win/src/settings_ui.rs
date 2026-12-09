use std::cell::{Cell, RefCell};
use std::sync::OnceLock;

use meomeo_core::{
    build_pomodoro_7day_bars, format_streak, t, AudioSyncMode, BeatSensitivity, Config,
    DeskIdleMode, DeskProp, HeadAccessory, HotkeyAction, HotkeyBinding, Key, KeyboardTheme, Lang,
    PomodoroPreset, RgbLedMode, RoamZone, SkinId,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateFontIndirectW, DeleteObject, GetStockObject, GetSysColorBrush, InvalidateRect, SetBkMode,
    StretchDIBits, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, COLOR_BTNFACE, DEFAULT_GUI_FONT,
    DIB_RGB_COLORS, HBRUSH, HDC, HFONT, SRCCOPY, TRANSPARENT,
};
use windows::Win32::UI::Controls::{
    InitCommonControlsEx, DRAWITEMSTRUCT, ICC_BAR_CLASSES, ICC_STANDARD_CLASSES, ICC_TAB_CLASSES,
    ICC_UPDOWN_CLASS, INITCOMMONCONTROLSEX, NMHDR, TBM_SETPOS, TBM_SETRANGE, TBM_SETTICFREQ,
    TBS_AUTOTICKS, TCIF_TEXT, TCITEMW, TCM_ADJUSTRECT, TCM_GETCURSEL, TCM_INSERTITEMW,
    TCM_SETITEMW, TCN_SELCHANGE, TRACKBAR_CLASSW, UDM_GETPOS32, UDM_SETPOS32, UDM_SETRANGE32,
    UDS_ALIGNRIGHT, UDS_ARROWKEYS, UDS_SETBUDDYINT, UPDOWN_CLASSW, WC_TABCONTROLW,
};
use windows::Win32::UI::HiDpi::{
    AdjustWindowRectExForDpi, GetDpiForWindow, SystemParametersInfoForDpi,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, GetKeyState};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, GetParent, GetWindowRect,
    IsChild, IsWindow, LoadCursorW, RegisterClassExW, SendMessageW, SetForegroundWindow,
    SetWindowPos, SetWindowTextW, ShowWindow, BM_GETCHECK, BM_SETCHECK, BN_CLICKED,
    BS_AUTOCHECKBOX, BS_AUTORADIOBUTTON, BS_GROUPBOX, BS_PUSHBUTTON, CBN_SELCHANGE,
    CBS_DROPDOWNLIST, CB_ADDSTRING, CB_GETCURSEL, CB_RESETCONTENT, CB_SETCURSEL, EN_CHANGE,
    ES_NUMBER, ES_READONLY, HMENU, HWND_BOTTOM, IDCANCEL, IDC_ARROW, MSG, NONCLIENTMETRICSW,
    SPI_GETNONCLIENTMETRICS, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_HIDE, SW_RESTORE, SW_SHOW,
    WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLOSE, WM_COMMAND, WM_CTLCOLORBTN, WM_CTLCOLORSTATIC,
    WM_DRAWITEM, WM_HSCROLL, WM_KEYDOWN, WM_NCDESTROY, WM_NOTIFY, WM_SETFONT, WM_SYSKEYDOWN,
    WNDCLASSEXW, WS_BORDER, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS,
    WS_EX_CONTROLPARENT, WS_GROUP, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP,
    WS_VISIBLE, WS_VSCROLL,
};

use crate::tray::AppCommand;

const SETTINGS_CLASS: PCWSTR = w!("MeoMeoSettingsWindow");
const PAGE_CLASS: PCWSTR = w!("MeoMeoSettingsPage");

const ID_TAB: i32 = 2000;
const ID_BTN_CLOSE: i32 = IDCANCEL.0;

// Tab 0 — General
const ID_CB_LANG: i32 = 2101;
const ID_TB_SCALE: i32 = 2102;
const ID_TB_OPACITY: i32 = 2103;
const ID_CB_IDLE: i32 = 2104;
const ID_CB_IDLE_MODE: i32 = 2105;
const ID_CB_ROAM_ZONE: i32 = 2106;
const ID_CHK_AUTOHIDE: i32 = 2107;
const ID_CHK_CLICKTHROUGH: i32 = 2108;
const ID_CHK_LAUNCH_LOGIN: i32 = 2109;
const ID_CHK_AUTO_UPDATE: i32 = 2110;
const ID_CHK_WINDOW_PERCH: i32 = 2111;
const ID_CHK_PETTING: i32 = 2112;
const ID_CHK_PETTING_SOUND: i32 = 2113;
const ID_CHK_DAILY_RHYTHM: i32 = 2114;
const ID_CHK_GENTLE_NUDGE: i32 = 2115;
const ID_ED_GENTLE_NUDGE_MINS: i32 = 2116;
const ID_UD_GENTLE_NUDGE_MINS: i32 = 2117;

// Tab 1 — Appearance
const ID_CB_SKIN: i32 = 2201;
const ID_CB_ACCESSORY: i32 = 2202;
const ID_CB_PROP: i32 = 2203;
const ID_CB_KB_THEME: i32 = 2213;
const ID_CB_RGB_LED: i32 = 2214;
const ID_CHK_KEY_POPUPS: i32 = 2204;
const ID_CHK_KPM_BADGE: i32 = 2205;
const ID_CHK_DESK_FLIP: i32 = 2215;
const ID_BTN_OPEN_SKINS: i32 = 2207;
const ID_BTN_CREATE_TEMPLATE: i32 = 2208;
const ID_BTN_RELOAD_SKINS: i32 = 2209;
const ID_CHK_TURBO_TYPING: i32 = 2210;
const ID_ED_TURBO_KPM: i32 = 2211;
const ID_UD_TURBO_KPM: i32 = 2212;

// Tab 4 — Hotkeys
const ID_BTN_HK_REC_BASE: i32 = 2500;
const ID_BTN_HK_CLR_BASE: i32 = 2510;
const ID_BTN_HK_RESET: i32 = 2520;

// Tab 2 — Audio Sync
const ID_RAD_AUDIO_OFF: i32 = 2301;
const ID_RAD_AUDIO_MEDIA: i32 = 2302;
const ID_RAD_AUDIO_ANY: i32 = 2303;
const ID_CHK_BEAT_VISUALS: i32 = 2304;
const ID_CB_BEAT_SENS: i32 = 2305;
const ID_CHK_MUTE_ALL_SOUNDS: i32 = 2306;

// Tab 3 — Pomodoro
const ID_CB_POMO_PRESET: i32 = 2401;
const ID_ED_POMO_FOCUS: i32 = 2402;
const ID_UD_POMO_FOCUS: i32 = 2403;
const ID_ED_POMO_SHORT: i32 = 2404;
const ID_UD_POMO_SHORT: i32 = 2405;
const ID_ED_POMO_LONG: i32 = 2406;
const ID_UD_POMO_LONG: i32 = 2407;
const ID_ED_POMO_SESSIONS: i32 = 2408;
const ID_UD_POMO_SESSIONS: i32 = 2409;
const ID_CHK_POMO_AUTOREPEAT: i32 = 2410;
const ID_CHK_POMO_SOUND: i32 = 2411;
const ID_POMO_CHART: i32 = 2412;

const TB_THUMBTRACK_CODE: u32 = 5;
const TB_ENDTRACK_CODE: u32 = 8;
const TBM_GETPOS_MSG: u32 = 0x0400;

const IDLE_OPTIONS: [u32; 5] = [1, 3, 5, 10, 0];
const BUILTIN_SKINS: [(SkinId, Key); 7] = [
    (SkinId::Black, Key::SkinBlack),
    (SkinId::Orange, Key::SkinOrange),
    (SkinId::White, Key::SkinWhite),
    (SkinId::Grey, Key::SkinGrey),
    (SkinId::Tuxedo, Key::SkinTuxedo),
    (SkinId::Siamese, Key::SkinSiamese),
    (SkinId::Calico, Key::SkinCalico),
];

#[derive(Debug, Clone)]
pub struct SettingsSnapshot {
    pub cfg: Config,
    pub custom_skin_names: Vec<String>,
    pub is_portable: bool,
    pub portable_fallback_used: bool,
    pub today_ymd: String,
}

pub type CommandCallback = unsafe fn(AppCommand);

#[derive(Clone, Copy)]
struct SettingsControls {
    hwnd: HWND,
    font: HFONT,
    tab: HWND,
    pages: [HWND; 5],
    btn_close: HWND,

    // General labels & controls
    lbl_lang: HWND,
    cb_lang: HWND,
    lbl_scale: HWND,
    tb_scale: HWND,
    lbl_scale_val: HWND,
    lbl_opacity: HWND,
    tb_opacity: HWND,
    lbl_opacity_val: HWND,
    lbl_idle: HWND,
    cb_idle: HWND,
    lbl_idle_mode: HWND,
    cb_idle_mode: HWND,
    lbl_roam_zone: HWND,
    cb_roam_zone: HWND,
    chk_autohide: HWND,
    chk_clickthrough: HWND,
    chk_launch_login: HWND,
    chk_auto_update: HWND,
    chk_window_perch: HWND,
    chk_petting: HWND,
    chk_petting_sound: HWND,
    chk_daily_rhythm: HWND,
    chk_gentle_nudge: HWND,
    lbl_gentle_nudge_mins: HWND,
    ed_gentle_nudge_mins: HWND,
    ud_gentle_nudge_mins: HWND,
    lbl_storage: HWND,

    // Appearance labels & controls
    lbl_skin: HWND,
    cb_skin: HWND,
    lbl_acc: HWND,
    cb_acc: HWND,
    lbl_prop: HWND,
    cb_prop: HWND,
    lbl_kb_theme: HWND,
    cb_kb_theme: HWND,
    lbl_rgb_led: HWND,
    cb_rgb_led: HWND,
    chk_key_popups: HWND,
    chk_kpm_badge: HWND,
    chk_desk_flip: HWND,
    chk_turbo_typing: HWND,
    lbl_turbo_kpm: HWND,
    ed_turbo_kpm: HWND,
    ud_turbo_kpm: HWND,
    btn_open_skins: HWND,
    btn_create_template: HWND,
    btn_reload_skins: HWND,

    // Audio Sync labels & controls
    grp_audio_mode: HWND,
    rad_audio_off: HWND,
    rad_audio_media: HWND,
    rad_audio_any: HWND,
    chk_beat_visuals: HWND,
    lbl_beat_sens: HWND,
    cb_beat_sens: HWND,
    chk_mute_all_sounds: HWND,

    // Pomodoro labels & controls
    lbl_pomo_preset: HWND,
    cb_pomo_preset: HWND,
    lbl_pomo_focus: HWND,
    ed_pomo_focus: HWND,
    ud_pomo_focus: HWND,
    lbl_pomo_short: HWND,
    ed_pomo_short: HWND,
    ud_pomo_short: HWND,
    lbl_pomo_long: HWND,
    ed_pomo_long: HWND,
    ud_pomo_long: HWND,
    lbl_pomo_sessions: HWND,
    ed_pomo_sessions: HWND,
    ud_pomo_sessions: HWND,
    chk_pomo_autorepeat: HWND,
    chk_pomo_sound: HWND,
    grp_pomo_stats: HWND,
    lbl_pomo_stats: HWND,
    lbl_pomo_streak: HWND,
    lbl_pomo_chart: HWND,
    ctrl_pomo_chart: HWND,

    // Hotkeys labels & controls
    lbl_hk: [HWND; 4],
    ed_hk: [HWND; 4],
    btn_hk_rec: [HWND; 4],
    btn_hk_clr: [HWND; 4],
    btn_hk_reset: HWND,
    lbl_hk_status: HWND,
}

struct SettingsWindowState {
    controls: SettingsControls,
    custom_skin_names: Vec<String>,
    on_command: CommandCallback,
    recording_action: Option<HotkeyAction>,
    hk_status_key: Option<Key>,
    lang: Lang,
    pomo_chart_bgra: Vec<u8>,
    pomo_chart_w: u32,
    pomo_chart_h: u32,
}

thread_local! {
    static SETTINGS: RefCell<Option<SettingsWindowState>> = const { RefCell::new(None) };
    static IS_SYNCING_UI: Cell<bool> = const { Cell::new(false) };
}

static CLASSES_REGISTERED: OnceLock<()> = OnceLock::new();

pub unsafe fn init_common_controls() {
    let icc = INITCOMMONCONTROLSEX {
        dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_TAB_CLASSES | ICC_BAR_CLASSES | ICC_UPDOWN_CLASS | ICC_STANDARD_CLASSES,
    };
    let _ = InitCommonControlsEx(&icc);
}

unsafe fn ensure_classes(hinst: HINSTANCE) {
    CLASSES_REGISTERED.get_or_init(|| {
        let cursor = LoadCursorW(HINSTANCE::default(), IDC_ARROW).unwrap_or_default();
        let bg = HBRUSH((COLOR_BTNFACE.0 + 1) as isize as *mut _);

        let wc_main = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(settings_wnd_proc),
            hInstance: hinst,
            hCursor: cursor,
            hbrBackground: bg,
            lpszClassName: SETTINGS_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc_main);

        let wc_page = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(page_wnd_proc),
            hInstance: hinst,
            hCursor: cursor,
            hbrBackground: bg,
            lpszClassName: PAGE_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc_page);
    });
}

fn to_wide_null(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = s.encode_utf16().collect();
    v.push(0);
    v
}

#[inline]
fn scale_px(dip: i32, dpi: u32) -> i32 {
    (dip as f32 * (dpi as f32 / 96.0)).round() as i32
}

unsafe fn create_ui_font(dpi: u32) -> HFONT {
    let mut ncm = NONCLIENTMETRICSW {
        cbSize: std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
        ..Default::default()
    };
    if SystemParametersInfoForDpi(
        SPI_GETNONCLIENTMETRICS.0,
        ncm.cbSize,
        Some((&mut ncm as *mut NONCLIENTMETRICSW).cast()),
        0,
        dpi,
    )
    .is_ok()
    {
        if ncm.lfMessageFont.lfHeight == 0 {
            ncm.lfMessageFont.lfHeight = -scale_px(12, dpi);
        }
        let hfont = CreateFontIndirectW(&ncm.lfMessageFont);
        if !hfont.0.is_null() {
            return hfont;
        }
    }
    HFONT(GetStockObject(DEFAULT_GUI_FONT).0)
}

unsafe fn set_text(hwnd: HWND, text: &str) {
    let w = to_wide_null(text);
    let _ = SetWindowTextW(hwnd, PCWSTR(w.as_ptr()));
}

unsafe fn set_font(hwnd: HWND, font: HFONT) {
    SendMessageW(hwnd, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
}

#[allow(clippy::too_many_arguments)]
unsafe fn create_ctrl(
    parent: HWND,
    hinst: HINSTANCE,
    font: HFONT,
    class: PCWSTR,
    text: &str,
    style: WINDOW_STYLE,
    ex_style: WINDOW_EX_STYLE,
    id: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> HWND {
    let wt = to_wide_null(text);
    let hwnd = CreateWindowExW(
        ex_style,
        class,
        PCWSTR(wt.as_ptr()),
        style,
        x,
        y,
        w,
        h,
        parent,
        HMENU(id as isize as *mut _),
        hinst,
        None,
    )
    .unwrap_or_default();
    if !hwnd.0.is_null() {
        set_font(hwnd, font);
    }
    hwnd
}

unsafe fn populate_combo(cb: HWND, items: &[&str], selected: usize) {
    SendMessageW(cb, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
    for item in items {
        let w = to_wide_null(item);
        SendMessageW(cb, CB_ADDSTRING, WPARAM(0), LPARAM(w.as_ptr() as isize));
    }
    SendMessageW(cb, CB_SETCURSEL, WPARAM(selected), LPARAM(0));
}

unsafe fn combo_sel(cb: HWND) -> usize {
    let idx = SendMessageW(cb, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
    if idx < 0 {
        0
    } else {
        idx as usize
    }
}

unsafe fn is_checked(chk: HWND) -> bool {
    SendMessageW(chk, BM_GETCHECK, WPARAM(0), LPARAM(0)).0 == 1
}

unsafe fn set_checked(chk: HWND, checked: bool) {
    SendMessageW(chk, BM_SETCHECK, WPARAM(usize::from(checked)), LPARAM(0));
}

unsafe fn read_updown(ud: HWND, min: u32, max: u32) -> Option<u32> {
    let mut err: i32 = 0;
    let val = SendMessageW(
        ud,
        UDM_GETPOS32,
        WPARAM(0),
        LPARAM(&mut err as *mut i32 as isize),
    )
    .0 as i32;
    if err != 0 || val < min as i32 || val > max as i32 {
        None
    } else {
        Some(val as u32)
    }
}

unsafe fn set_updown_if_unfocused(ed: HWND, ud: HWND, val: u32) {
    if GetFocus() != ed {
        SendMessageW(ud, UDM_SETPOS32, WPARAM(0), LPARAM(val as isize));
    }
}

pub unsafe fn active_hwnd() -> Option<HWND> {
    SETTINGS.with(|cell| {
        let Ok(guard) = cell.try_borrow() else {
            return None;
        };
        let hwnd = guard.as_ref()?.controls.hwnd;
        if !hwnd.0.is_null() && IsWindow(hwnd).as_bool() {
            Some(hwnd)
        } else {
            None
        }
    })
}

pub unsafe fn close_if_open() {
    let hwnd = SETTINGS.with(|cell| {
        cell.try_borrow()
            .ok()
            .and_then(|g| g.as_ref().map(|s| s.controls.hwnd))
    });
    if let Some(h) = hwnd {
        if !h.0.is_null() && IsWindow(h).as_bool() {
            let _ = DestroyWindow(h);
        }
    }
}

pub unsafe fn open_or_focus(
    hinst: HINSTANCE,
    owner_hint: HWND,
    snap: &SettingsSnapshot,
    on_command: CommandCallback,
) {
    if let Some(existing) = active_hwnd() {
        sync_from_snapshot(snap);
        let _ = ShowWindow(existing, SW_RESTORE);
        let _ = SetForegroundWindow(existing);
        return;
    }

    init_common_controls();
    ensure_classes(hinst);

    let dpi = if !owner_hint.0.is_null() && IsWindow(owner_hint).as_bool() {
        GetDpiForWindow(owner_hint).max(96)
    } else {
        96
    };
    let client_w = scale_px(480, dpi);
    let client_h = scale_px(572, dpi);
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    let mut win_rect = RECT {
        left: 0,
        top: 0,
        right: client_w,
        bottom: client_h,
    };
    let _ = AdjustWindowRectExForDpi(&mut win_rect, style, false, Default::default(), dpi);
    let win_w = win_rect.right - win_rect.left;
    let win_h = win_rect.bottom - win_rect.top;

    let (pos_x, pos_y) = {
        let mut r = RECT::default();
        if !owner_hint.0.is_null() && GetWindowRect(owner_hint, &mut r).is_ok() {
            (
                (r.left - win_w - scale_px(12, dpi)).max(20),
                (r.top - scale_px(40, dpi)).max(20),
            )
        } else {
            (120, 120)
        }
    };

    let title_w = to_wide_null(t(snap.cfg.lang, Key::SettingsWindowTitle));
    let Ok(hwnd) = CreateWindowExW(
        WS_EX_CONTROLPARENT,
        SETTINGS_CLASS,
        PCWSTR(title_w.as_ptr()),
        style,
        pos_x,
        pos_y,
        win_w,
        win_h,
        HWND::default(),
        HMENU::default(),
        hinst,
        None,
    ) else {
        return;
    };

    let real_dpi = GetDpiForWindow(hwnd).max(96);
    let font = create_ui_font(real_dpi);
    let s = |d: i32| scale_px(d, real_dpi);

    let margin = s(12);
    let tab_w = client_w - margin * 2;
    let tab_h = client_h - margin * 2 - s(36);
    let tab = create_ctrl(
        hwnd,
        hinst,
        font,
        WC_TABCONTROLW,
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
        Default::default(),
        ID_TAB,
        margin,
        margin,
        tab_w,
        tab_h,
    );

    let tab_keys = [
        Key::TabGeneral,
        Key::TabAppearance,
        Key::TabAudio,
        Key::TabPomodoro,
        Key::TabHotkeys,
    ];
    for (idx, key) in tab_keys.iter().enumerate() {
        let mut wtxt = to_wide_null(t(snap.cfg.lang, *key));
        let item = TCITEMW {
            mask: TCIF_TEXT,
            pszText: windows::core::PWSTR(wtxt.as_mut_ptr()),
            ..Default::default()
        };
        SendMessageW(
            tab,
            TCM_INSERTITEMW,
            WPARAM(idx),
            LPARAM(&item as *const TCITEMW as isize),
        );
    }

    let mut page_rect = RECT {
        left: margin,
        top: margin,
        right: margin + tab_w,
        bottom: margin + tab_h,
    };
    SendMessageW(
        tab,
        TCM_ADJUSTRECT,
        WPARAM(0),
        LPARAM(&mut page_rect as *mut RECT as isize),
    );
    let px = page_rect.left + s(6);
    let py = page_rect.top + s(4);
    let pw = (page_rect.right - page_rect.left - s(12)).max(100);
    let ph = (page_rect.bottom - page_rect.top - s(8)).max(100);

    let mut pages = [HWND::default(); 5];
    for (i, slot) in pages.iter_mut().enumerate() {
        let vis = if i == 0 { WS_VISIBLE } else { WINDOW_STYLE(0) };
        *slot = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            PAGE_CLASS,
            PCWSTR::null(),
            WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS | vis,
            px,
            py,
            pw,
            ph,
            hwnd,
            HMENU::default(),
            hinst,
            None,
        )
        .unwrap_or_default();
        if !slot.0.is_null() {
            let _ = ShowWindow(*slot, if i == 0 { SW_SHOW } else { SW_HIDE });
        }
    }
    let _ = SetWindowPos(
        tab,
        HWND_BOTTOM,
        0,
        0,
        0,
        0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
    );

    let btn_close = create_ctrl(
        hwnd,
        hinst,
        font,
        w!("BUTTON"),
        t(snap.cfg.lang, Key::SettingsClose),
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32),
        Default::default(),
        ID_BTN_CLOSE,
        client_w - margin - s(88),
        client_h - margin - s(28),
        s(88),
        s(28),
    );

    let label_w = s(148);
    let ctrl_x = s(160);
    let ctrl_w = pw - ctrl_x - s(8);
    let row_h = s(30);
    let cb_drop_h = s(180);

    // --- Tab 0: General ---
    let p0 = pages[0];
    let mut y = s(8);
    let lbl_lang = create_ctrl(
        p0,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y + s(3),
        label_w,
        s(20),
    );
    let cb_lang = create_ctrl(
        p0,
        hinst,
        font,
        w!("COMBOBOX"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        Default::default(),
        ID_CB_LANG,
        ctrl_x,
        y,
        ctrl_w,
        cb_drop_h,
    );
    y += row_h;

    let lbl_scale = create_ctrl(
        p0,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y + s(4),
        label_w,
        s(20),
    );
    let tb_scale = create_ctrl(
        p0,
        hinst,
        font,
        TRACKBAR_CLASSW,
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(TBS_AUTOTICKS),
        Default::default(),
        ID_TB_SCALE,
        ctrl_x,
        y,
        ctrl_w - s(46),
        s(26),
    );
    SendMessageW(tb_scale, TBM_SETRANGE, WPARAM(1), LPARAM((150 << 16) | 60));
    SendMessageW(tb_scale, TBM_SETTICFREQ, WPARAM(10), LPARAM(0));
    let lbl_scale_val = create_ctrl(
        p0,
        hinst,
        font,
        w!("STATIC"),
        "100%",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        ctrl_x + ctrl_w - s(42),
        y + s(4),
        s(42),
        s(20),
    );
    y += row_h;

    let lbl_opacity = create_ctrl(
        p0,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y + s(4),
        label_w,
        s(20),
    );
    let tb_opacity = create_ctrl(
        p0,
        hinst,
        font,
        TRACKBAR_CLASSW,
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(TBS_AUTOTICKS),
        Default::default(),
        ID_TB_OPACITY,
        ctrl_x,
        y,
        ctrl_w - s(46),
        s(26),
    );
    SendMessageW(
        tb_opacity,
        TBM_SETRANGE,
        WPARAM(1),
        LPARAM((100 << 16) | 40),
    );
    SendMessageW(tb_opacity, TBM_SETTICFREQ, WPARAM(10), LPARAM(0));
    let lbl_opacity_val = create_ctrl(
        p0,
        hinst,
        font,
        w!("STATIC"),
        "100%",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        ctrl_x + ctrl_w - s(42),
        y + s(4),
        s(42),
        s(20),
    );
    y += row_h;

    let lbl_idle = create_ctrl(
        p0,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y + s(3),
        label_w,
        s(20),
    );
    let cb_idle = create_ctrl(
        p0,
        hinst,
        font,
        w!("COMBOBOX"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        Default::default(),
        ID_CB_IDLE,
        ctrl_x,
        y,
        ctrl_w,
        cb_drop_h,
    );
    y += row_h;

    let lbl_idle_mode = create_ctrl(
        p0,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y + s(3),
        label_w,
        s(20),
    );
    let cb_idle_mode = create_ctrl(
        p0,
        hinst,
        font,
        w!("COMBOBOX"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        Default::default(),
        ID_CB_IDLE_MODE,
        ctrl_x,
        y,
        ctrl_w,
        cb_drop_h,
    );
    y += row_h;

    let lbl_roam_zone = create_ctrl(
        p0,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y + s(3),
        label_w,
        s(20),
    );
    let cb_roam_zone = create_ctrl(
        p0,
        hinst,
        font,
        w!("COMBOBOX"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        Default::default(),
        ID_CB_ROAM_ZONE,
        ctrl_x,
        y,
        ctrl_w,
        cb_drop_h,
    );
    y += row_h + s(4);

    let chk_w = pw - s(16);
    let chk_autohide = create_ctrl(
        p0,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_AUTOHIDE,
        s(8),
        y,
        chk_w,
        s(20),
    );
    y += s(22);
    let chk_clickthrough = create_ctrl(
        p0,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_CLICKTHROUGH,
        s(8),
        y,
        chk_w,
        s(20),
    );
    y += s(22);
    let chk_launch_login = create_ctrl(
        p0,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_LAUNCH_LOGIN,
        s(8),
        y,
        chk_w,
        s(20),
    );
    y += s(22);
    let chk_auto_update = create_ctrl(
        p0,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_AUTO_UPDATE,
        s(8),
        y,
        chk_w,
        s(20),
    );
    y += s(22);
    let chk_window_perch = create_ctrl(
        p0,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_WINDOW_PERCH,
        s(8),
        y,
        chk_w,
        s(20),
    );
    y += s(22);
    let chk_petting = create_ctrl(
        p0,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_PETTING,
        s(8),
        y,
        chk_w,
        s(20),
    );
    y += s(22);
    let chk_petting_sound = create_ctrl(
        p0,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_PETTING_SOUND,
        s(24),
        y,
        chk_w - s(16),
        s(20),
    );
    y += s(22);
    let chk_daily_rhythm = create_ctrl(
        p0,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_DAILY_RHYTHM,
        s(8),
        y,
        chk_w,
        s(20),
    );
    y += s(22);
    let chk_gentle_nudge = create_ctrl(
        p0,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_GENTLE_NUDGE,
        s(8),
        y,
        chk_w,
        s(20),
    );
    y += s(24);
    let ud_w_nudge = s(84);
    let lbl_gentle_nudge_mins = create_ctrl(
        p0,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(24),
        y + s(3),
        label_w - s(16),
        s(20),
    );
    let ed_gentle_nudge_mins = create_ctrl(
        p0,
        hinst,
        font,
        w!("EDIT"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_BORDER | WINDOW_STYLE(ES_NUMBER as u32),
        Default::default(),
        ID_ED_GENTLE_NUDGE_MINS,
        ctrl_x,
        y,
        ud_w_nudge,
        s(22),
    );
    let ud_gentle_nudge_mins = create_ctrl(
        p0,
        hinst,
        font,
        UPDOWN_CLASSW,
        "",
        WS_CHILD | WS_VISIBLE | WINDOW_STYLE(UDS_SETBUDDYINT | UDS_ALIGNRIGHT | UDS_ARROWKEYS),
        Default::default(),
        ID_UD_GENTLE_NUDGE_MINS,
        ctrl_x + ud_w_nudge,
        y,
        s(18),
        s(22),
    );
    SendMessageW(
        ud_gentle_nudge_mins,
        0x0469,
        WPARAM(ed_gentle_nudge_mins.0 as usize),
        LPARAM(0),
    );
    SendMessageW(
        ud_gentle_nudge_mins,
        UDM_SETRANGE32,
        WPARAM(15),
        LPARAM(180),
    );
    y += s(26);
    let lbl_storage = create_ctrl(
        p0,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y,
        chk_w,
        s(20),
    );

    // --- Tab 1: Appearance ---
    let p1 = pages[1];
    let mut y1 = s(10);
    let lbl_skin = create_ctrl(
        p1,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y1 + s(3),
        label_w,
        s(20),
    );
    let cb_skin = create_ctrl(
        p1,
        hinst,
        font,
        w!("COMBOBOX"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        Default::default(),
        ID_CB_SKIN,
        ctrl_x,
        y1,
        ctrl_w,
        cb_drop_h,
    );
    y1 += row_h;

    let lbl_acc = create_ctrl(
        p1,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y1 + s(3),
        label_w,
        s(20),
    );
    let cb_acc = create_ctrl(
        p1,
        hinst,
        font,
        w!("COMBOBOX"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        Default::default(),
        ID_CB_ACCESSORY,
        ctrl_x,
        y1,
        ctrl_w,
        cb_drop_h,
    );
    y1 += row_h;

    let lbl_prop = create_ctrl(
        p1,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y1 + s(3),
        label_w,
        s(20),
    );
    let cb_prop = create_ctrl(
        p1,
        hinst,
        font,
        w!("COMBOBOX"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        Default::default(),
        ID_CB_PROP,
        ctrl_x,
        y1,
        ctrl_w,
        cb_drop_h,
    );
    y1 += row_h;

    let lbl_kb_theme = create_ctrl(
        p1,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y1 + s(3),
        label_w,
        s(20),
    );
    let cb_kb_theme = create_ctrl(
        p1,
        hinst,
        font,
        w!("COMBOBOX"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        Default::default(),
        ID_CB_KB_THEME,
        ctrl_x,
        y1,
        ctrl_w,
        cb_drop_h,
    );
    y1 += row_h;

    let lbl_rgb_led = create_ctrl(
        p1,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y1 + s(3),
        label_w,
        s(20),
    );
    let cb_rgb_led = create_ctrl(
        p1,
        hinst,
        font,
        w!("COMBOBOX"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        Default::default(),
        ID_CB_RGB_LED,
        ctrl_x,
        y1,
        ctrl_w,
        cb_drop_h,
    );
    y1 += row_h + s(4);

    let chk_key_popups = create_ctrl(
        p1,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_KEY_POPUPS,
        s(8),
        y1,
        chk_w,
        s(22),
    );
    y1 += s(24);
    let chk_kpm_badge = create_ctrl(
        p1,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_KPM_BADGE,
        s(8),
        y1,
        chk_w,
        s(22),
    );
    y1 += s(24);
    let chk_desk_flip = create_ctrl(
        p1,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_DESK_FLIP,
        s(8),
        y1,
        chk_w,
        s(22),
    );
    y1 += s(24);
    let chk_turbo_typing = create_ctrl(
        p1,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_TURBO_TYPING,
        s(8),
        y1,
        chk_w,
        s(22),
    );
    y1 += s(26);
    let ud_w_tab1 = s(92);
    let lbl_turbo_kpm = create_ctrl(
        p1,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y1 + s(3),
        label_w,
        s(20),
    );
    let ed_turbo_kpm = create_ctrl(
        p1,
        hinst,
        font,
        w!("EDIT"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_BORDER | WINDOW_STYLE(ES_NUMBER as u32),
        Default::default(),
        ID_ED_TURBO_KPM,
        ctrl_x,
        y1,
        ud_w_tab1,
        s(22),
    );
    let ud_turbo_kpm = create_ctrl(
        p1,
        hinst,
        font,
        UPDOWN_CLASSW,
        "",
        WS_CHILD | WS_VISIBLE | WINDOW_STYLE(UDS_SETBUDDYINT | UDS_ALIGNRIGHT | UDS_ARROWKEYS),
        Default::default(),
        ID_UD_TURBO_KPM,
        ctrl_x + ud_w_tab1,
        y1,
        s(18),
        s(22),
    );
    SendMessageW(
        ud_turbo_kpm,
        0x0469,
        WPARAM(ed_turbo_kpm.0 as usize),
        LPARAM(0),
    );
    SendMessageW(ud_turbo_kpm, UDM_SETRANGE32, WPARAM(100), LPARAM(500));
    y1 += s(36);

    let btn_w = (pw - s(24)) / 3;
    let btn_open_skins = create_ctrl(
        p1,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32),
        Default::default(),
        ID_BTN_OPEN_SKINS,
        s(8),
        y1,
        btn_w,
        s(28),
    );
    let btn_create_template = create_ctrl(
        p1,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32),
        Default::default(),
        ID_BTN_CREATE_TEMPLATE,
        s(12) + btn_w,
        y1,
        btn_w,
        s(28),
    );
    let btn_reload_skins = create_ctrl(
        p1,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32),
        Default::default(),
        ID_BTN_RELOAD_SKINS,
        s(16) + btn_w * 2,
        y1,
        btn_w,
        s(28),
    );

    // --- Tab 2: Audio Sync ---
    let p2 = pages[2];
    let grp_audio_mode = create_ctrl(
        p2,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WINDOW_STYLE(BS_GROUPBOX as u32),
        Default::default(),
        0,
        s(8),
        s(8),
        pw - s(16),
        s(106),
    );
    let rad_audio_off = create_ctrl(
        p2,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_GROUP | WINDOW_STYLE(BS_AUTORADIOBUTTON as u32),
        Default::default(),
        ID_RAD_AUDIO_OFF,
        s(20),
        s(30),
        pw - s(40),
        s(22),
    );
    let rad_audio_media = create_ctrl(
        p2,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTORADIOBUTTON as u32),
        Default::default(),
        ID_RAD_AUDIO_MEDIA,
        s(20),
        s(56),
        pw - s(40),
        s(22),
    );
    let rad_audio_any = create_ctrl(
        p2,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTORADIOBUTTON as u32),
        Default::default(),
        ID_RAD_AUDIO_ANY,
        s(20),
        s(82),
        pw - s(40),
        s(22),
    );
    let chk_beat_visuals = create_ctrl(
        p2,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_BEAT_VISUALS,
        s(8),
        s(128),
        chk_w,
        s(22),
    );
    let lbl_beat_sens = create_ctrl(
        p2,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        s(163),
        label_w,
        s(20),
    );
    let cb_beat_sens = create_ctrl(
        p2,
        hinst,
        font,
        w!("COMBOBOX"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        Default::default(),
        ID_CB_BEAT_SENS,
        ctrl_x,
        s(160),
        ctrl_w,
        cb_drop_h,
    );
    let chk_mute_all_sounds = create_ctrl(
        p2,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_MUTE_ALL_SOUNDS,
        s(8),
        s(198),
        chk_w,
        s(22),
    );

    // --- Tab 3: Pomodoro ---
    let p3 = pages[3];
    let mut y3 = s(8);
    let lbl_pomo_preset = create_ctrl(
        p3,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y3 + s(3),
        label_w,
        s(20),
    );
    let cb_pomo_preset = create_ctrl(
        p3,
        hinst,
        font,
        w!("COMBOBOX"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        Default::default(),
        ID_CB_POMO_PRESET,
        ctrl_x,
        y3,
        ctrl_w,
        cb_drop_h,
    );
    y3 += row_h + s(2);

    let ud_w = s(92);
    let make_spin_row =
        |label_y: i32, ed_id: i32, ud_id: i32, min: i32, max: i32| -> (HWND, HWND, HWND) {
            let lbl = create_ctrl(
                p3,
                hinst,
                font,
                w!("STATIC"),
                "",
                WS_CHILD | WS_VISIBLE,
                Default::default(),
                0,
                s(8),
                label_y + s(3),
                label_w,
                s(20),
            );
            let ed = create_ctrl(
                p3,
                hinst,
                font,
                w!("EDIT"),
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_BORDER | WINDOW_STYLE(ES_NUMBER as u32),
                Default::default(),
                ed_id,
                ctrl_x,
                label_y,
                ud_w,
                s(22),
            );
            let ud = create_ctrl(
                p3,
                hinst,
                font,
                UPDOWN_CLASSW,
                "",
                WS_CHILD
                    | WS_VISIBLE
                    | WINDOW_STYLE(UDS_SETBUDDYINT | UDS_ALIGNRIGHT | UDS_ARROWKEYS),
                Default::default(),
                ud_id,
                ctrl_x + ud_w,
                label_y,
                s(18),
                s(22),
            );
            // Set buddy via UDM_SETBUDDY (WM_USER + 105 = 0x0469)
            SendMessageW(ud, 0x0469, WPARAM(ed.0 as usize), LPARAM(0));
            SendMessageW(
                ud,
                UDM_SETRANGE32,
                WPARAM(min as usize),
                LPARAM(max as isize),
            );
            (lbl, ed, ud)
        };

    let (lbl_pomo_focus, ed_pomo_focus, ud_pomo_focus) =
        make_spin_row(y3, ID_ED_POMO_FOCUS, ID_UD_POMO_FOCUS, 1, 120);
    y3 += s(28);
    let (lbl_pomo_short, ed_pomo_short, ud_pomo_short) =
        make_spin_row(y3, ID_ED_POMO_SHORT, ID_UD_POMO_SHORT, 1, 60);
    y3 += s(28);
    let (lbl_pomo_long, ed_pomo_long, ud_pomo_long) =
        make_spin_row(y3, ID_ED_POMO_LONG, ID_UD_POMO_LONG, 1, 90);
    y3 += s(28);
    let (lbl_pomo_sessions, ed_pomo_sessions, ud_pomo_sessions) =
        make_spin_row(y3, ID_ED_POMO_SESSIONS, ID_UD_POMO_SESSIONS, 1, 12);
    y3 += s(30);

    let chk_pomo_autorepeat = create_ctrl(
        p3,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_POMO_AUTOREPEAT,
        s(8),
        y3,
        chk_w,
        s(22),
    );
    y3 += s(24);
    let chk_pomo_sound = create_ctrl(
        p3,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
        Default::default(),
        ID_CHK_POMO_SOUND,
        s(8),
        y3,
        chk_w,
        s(22),
    );
    y3 += s(28);

    let grp_pomo_stats = create_ctrl(
        p3,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WINDOW_STYLE(BS_GROUPBOX as u32),
        Default::default(),
        0,
        s(8),
        y3,
        pw - s(16),
        s(66),
    );
    let lbl_pomo_stats = create_ctrl(
        p3,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(18),
        y3 + s(20),
        pw - s(36),
        s(18),
    );
    let lbl_pomo_streak = create_ctrl(
        p3,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(18),
        y3 + s(40),
        pw - s(36),
        s(18),
    );
    y3 += s(72);
    let lbl_pomo_chart = create_ctrl(
        p3,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y3,
        pw - s(16),
        s(18),
    );
    y3 += s(20);
    // SS_OWNERDRAW = 0x000D
    let ctrl_pomo_chart = create_ctrl(
        p3,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE | WINDOW_STYLE(0x000D),
        Default::default(),
        ID_POMO_CHART,
        s(8),
        y3,
        pw - s(16),
        s(96),
    );

    // --- Tab 4: Hotkeys ---
    let p4 = pages[4];
    let mut y4 = s(14);
    let hk_lbl_w = s(170);
    let hk_ed_x = s(182);
    let hk_ed_w = (pw - hk_ed_x - s(134)).max(s(100));
    let hk_rec_x = hk_ed_x + hk_ed_w + s(6);
    let hk_rec_w = s(68);
    let hk_clr_x = hk_rec_x + hk_rec_w + s(4);
    let hk_clr_w = s(50);

    let mut lbl_hk = [HWND::default(); 4];
    let mut ed_hk = [HWND::default(); 4];
    let mut btn_hk_rec = [HWND::default(); 4];
    let mut btn_hk_clr = [HWND::default(); 4];
    for i in 0..4 {
        lbl_hk[i] = create_ctrl(
            p4,
            hinst,
            font,
            w!("STATIC"),
            "",
            WS_CHILD | WS_VISIBLE,
            Default::default(),
            0,
            s(8),
            y4 + s(4),
            hk_lbl_w,
            s(20),
        );
        ed_hk[i] = create_ctrl(
            p4,
            hinst,
            font,
            w!("EDIT"),
            "",
            WS_CHILD | WS_VISIBLE | WS_BORDER | WINDOW_STYLE(ES_READONLY as u32),
            Default::default(),
            0,
            hk_ed_x,
            y4,
            hk_ed_w,
            s(24),
        );
        btn_hk_rec[i] = create_ctrl(
            p4,
            hinst,
            font,
            w!("BUTTON"),
            "",
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32),
            Default::default(),
            ID_BTN_HK_REC_BASE + i as i32,
            hk_rec_x,
            y4,
            hk_rec_w,
            s(24),
        );
        btn_hk_clr[i] = create_ctrl(
            p4,
            hinst,
            font,
            w!("BUTTON"),
            "",
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32),
            Default::default(),
            ID_BTN_HK_CLR_BASE + i as i32,
            hk_clr_x,
            y4,
            hk_clr_w,
            s(24),
        );
        y4 += s(34);
    }

    y4 += s(8);
    let btn_hk_reset = create_ctrl(
        p4,
        hinst,
        font,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32),
        Default::default(),
        ID_BTN_HK_RESET,
        s(8),
        y4,
        s(132),
        s(28),
    );
    y4 += s(38);
    let lbl_hk_status = create_ctrl(
        p4,
        hinst,
        font,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        s(8),
        y4,
        pw - s(16),
        s(40),
    );

    let controls = SettingsControls {
        hwnd,
        font,
        tab,
        pages,
        btn_close,
        lbl_lang,
        cb_lang,
        lbl_scale,
        tb_scale,
        lbl_scale_val,
        lbl_opacity,
        tb_opacity,
        lbl_opacity_val,
        lbl_idle,
        cb_idle,
        lbl_idle_mode,
        cb_idle_mode,
        lbl_roam_zone,
        cb_roam_zone,
        chk_autohide,
        chk_clickthrough,
        chk_launch_login,
        chk_auto_update,
        chk_window_perch,
        chk_petting,
        chk_petting_sound,
        chk_daily_rhythm,
        chk_gentle_nudge,
        lbl_gentle_nudge_mins,
        ed_gentle_nudge_mins,
        ud_gentle_nudge_mins,
        lbl_storage,
        lbl_skin,
        cb_skin,
        lbl_acc,
        cb_acc,
        lbl_prop,
        cb_prop,
        lbl_kb_theme,
        cb_kb_theme,
        lbl_rgb_led,
        cb_rgb_led,
        chk_key_popups,
        chk_kpm_badge,
        chk_desk_flip,
        chk_turbo_typing,
        lbl_turbo_kpm,
        ed_turbo_kpm,
        ud_turbo_kpm,
        btn_open_skins,
        btn_create_template,
        btn_reload_skins,
        grp_audio_mode,
        rad_audio_off,
        rad_audio_media,
        rad_audio_any,
        chk_beat_visuals,
        lbl_beat_sens,
        cb_beat_sens,
        chk_mute_all_sounds,
        lbl_pomo_preset,
        cb_pomo_preset,
        lbl_pomo_focus,
        ed_pomo_focus,
        ud_pomo_focus,
        lbl_pomo_short,
        ed_pomo_short,
        ud_pomo_short,
        lbl_pomo_long,
        ed_pomo_long,
        ud_pomo_long,
        lbl_pomo_sessions,
        ed_pomo_sessions,
        ud_pomo_sessions,
        chk_pomo_autorepeat,
        chk_pomo_sound,
        grp_pomo_stats,
        lbl_pomo_stats,
        lbl_pomo_streak,
        lbl_pomo_chart,
        ctrl_pomo_chart,
        lbl_hk,
        ed_hk,
        btn_hk_rec,
        btn_hk_clr,
        btn_hk_reset,
        lbl_hk_status,
    };

    SETTINGS.with(|cell| {
        *cell.borrow_mut() = Some(SettingsWindowState {
            controls,
            custom_skin_names: snap.custom_skin_names.clone(),
            on_command,
            recording_action: None,
            hk_status_key: None,
            lang: snap.cfg.lang,
            pomo_chart_bgra: Vec::new(),
            pomo_chart_w: 0,
            pomo_chart_h: 0,
        });
    });

    sync_from_snapshot(snap);
    let _ = ShowWindow(hwnd, SW_SHOW);
    let _ = SetForegroundWindow(hwnd);
}

pub unsafe fn set_hotkey_status(key: Option<Key>) {
    let info = SETTINGS.with(|cell| {
        let Ok(mut guard) = cell.try_borrow_mut() else {
            return None;
        };
        let state = guard.as_mut()?;
        state.hk_status_key = key;
        Some((state.controls.lbl_hk_status, state.lang))
    });
    if let Some((lbl, lang)) = info {
        if !lbl.0.is_null() && IsWindow(lbl).as_bool() {
            set_text(lbl, key.map(|k| t(lang, k)).unwrap_or(""));
        }
    }
}

pub unsafe fn try_handle_hotkey_recording_msg(msg: &MSG) -> bool {
    if msg.message != WM_KEYDOWN && msg.message != WM_SYSKEYDOWN {
        return false;
    }
    let state_info = SETTINGS.with(|cell| {
        let Ok(guard) = cell.try_borrow() else {
            return None;
        };
        let s = guard.as_ref()?;
        let rec = s.recording_action?;
        Some((s.controls.hwnd, rec, s.on_command))
    });
    let Some((hwnd, action, on_command)) = state_info else {
        return false;
    };
    if msg.hwnd != hwnd && !IsChild(hwnd, msg.hwnd).as_bool() {
        return false;
    }

    let vk = msg.wParam.0 as u32;
    if vk == 0x1B {
        // Esc cancels recording
        let ui = SETTINGS.with(|cell| {
            let Ok(mut guard) = cell.try_borrow_mut() else {
                return None;
            };
            let s = guard.as_mut()?;
            s.recording_action = None;
            s.hk_status_key = None;
            Some((s.controls, s.lang))
        });
        if let Some((c, lang)) = ui {
            for btn in c.btn_hk_rec {
                set_text(btn, t(lang, Key::HotkeyRecord));
            }
            set_text(c.lbl_hk_status, "");
        }
        on_command(AppCommand::ResumeHotkeys);
        return true;
    }

    // Ignore standalone modifier keys while waiting for main key
    if matches!(vk, 0x10..=0x12 | 0x5B | 0x5C | 0xA0..=0xA5) {
        return true;
    }

    let mut mods = 0u32;
    if GetKeyState(0x11) < 0 {
        mods |= HotkeyBinding::MOD_CTRL;
    }
    if GetKeyState(0x12) < 0 {
        mods |= HotkeyBinding::MOD_ALT;
    }
    if GetKeyState(0x10) < 0 {
        mods |= HotkeyBinding::MOD_SHIFT;
    }
    if GetKeyState(0x5B) < 0 || GetKeyState(0x5C) < 0 {
        mods |= HotkeyBinding::MOD_WIN;
    }

    let binding = HotkeyBinding {
        modifiers: mods,
        vk,
    };
    if !binding.is_valid() {
        set_hotkey_status(Some(Key::HotkeyErrNeedModifier));
        return true;
    }

    let ui = SETTINGS.with(|cell| {
        let Ok(mut guard) = cell.try_borrow_mut() else {
            return None;
        };
        let s = guard.as_mut()?;
        s.recording_action = None;
        s.hk_status_key = None;
        Some((s.controls, s.lang))
    });
    if let Some((c, lang)) = ui {
        for btn in c.btn_hk_rec {
            set_text(btn, t(lang, Key::HotkeyRecord));
        }
        set_text(c.lbl_hk_status, "");
    }
    on_command(AppCommand::ResumeHotkeys);
    on_command(AppCommand::SetHotkey(action, Some(binding)));
    true
}

pub unsafe fn sync_from_snapshot(snap: &SettingsSnapshot) {
    let info = SETTINGS.with(|cell| {
        let Ok(mut guard) = cell.try_borrow_mut() else {
            return None;
        };
        let state = guard.as_mut()?;
        if state.controls.hwnd.0.is_null() || !IsWindow(state.controls.hwnd).as_bool() {
            return None;
        }
        state.custom_skin_names = snap.custom_skin_names.clone();
        state.lang = snap.cfg.lang;
        Some((state.controls, state.recording_action, state.hk_status_key))
    });
    let Some((c, recording_action, hk_status_key)) = info else {
        return;
    };

    IS_SYNCING_UI.with(|flag| flag.set(true));

    let cfg = &snap.cfg;
    let lang = cfg.lang;
    set_text(c.hwnd, t(lang, Key::SettingsWindowTitle));
    set_text(c.btn_close, t(lang, Key::SettingsClose));

    // Update tab labels
    let tab_keys = [
        Key::TabGeneral,
        Key::TabAppearance,
        Key::TabAudio,
        Key::TabPomodoro,
        Key::TabHotkeys,
    ];
    for (idx, key) in tab_keys.iter().enumerate() {
        let mut wtxt = to_wide_null(t(lang, *key));
        let item = TCITEMW {
            mask: TCIF_TEXT,
            pszText: windows::core::PWSTR(wtxt.as_mut_ptr()),
            ..Default::default()
        };
        SendMessageW(
            c.tab,
            TCM_SETITEMW,
            WPARAM(idx),
            LPARAM(&item as *const TCITEMW as isize),
        );
    }

    // Tab 0 — General
    set_text(c.lbl_lang, t(lang, Key::Language));
    populate_combo(
        c.cb_lang,
        &[t(lang, Key::LangVi), t(lang, Key::LangEn)],
        usize::from(lang == Lang::En),
    );

    set_text(c.lbl_scale, t(lang, Key::SettingsScale));
    let scale_pct = (cfg.scale * 100.0).round().clamp(60.0, 150.0) as isize;
    SendMessageW(c.tb_scale, TBM_SETPOS, WPARAM(1), LPARAM(scale_pct));
    set_text(c.lbl_scale_val, &format!("{scale_pct}%"));

    set_text(c.lbl_opacity, t(lang, Key::SettingsOpacity));
    let op_pct = (cfg.opacity * 100.0).round().clamp(40.0, 100.0) as isize;
    SendMessageW(c.tb_opacity, TBM_SETPOS, WPARAM(1), LPARAM(op_pct));
    set_text(c.lbl_opacity_val, &format!("{op_pct}%"));

    set_text(c.lbl_idle, t(lang, Key::IdleTime));
    let idle_sel = IDLE_OPTIONS
        .iter()
        .position(|&m| m == cfg.idle_minutes)
        .unwrap_or(1);
    populate_combo(
        c.cb_idle,
        &[
            t(lang, Key::Idle1Min),
            t(lang, Key::Idle3Min),
            t(lang, Key::Idle5Min),
            t(lang, Key::Idle10Min),
            t(lang, Key::IdleNever),
        ],
        idle_sel,
    );

    set_text(c.lbl_idle_mode, t(lang, Key::DeskIdleBehavior));
    let idle_mode_sel = match cfg.desk_idle_mode {
        DeskIdleMode::MusicThenDoze => 0,
        DeskIdleMode::MusicOnly => 1,
        DeskIdleMode::DozeOnly => 2,
    };
    populate_combo(
        c.cb_idle_mode,
        &[
            t(lang, Key::IdleModeMusicThenDoze),
            t(lang, Key::IdleModeMusicOnly),
            t(lang, Key::IdleModeDozeOnly),
        ],
        idle_mode_sel,
    );

    set_text(c.lbl_roam_zone, t(lang, Key::RoamZone));
    populate_combo(
        c.cb_roam_zone,
        &[
            t(lang, Key::RoamZoneFullScreen),
            t(lang, Key::RoamZoneTaskbarEdge),
        ],
        usize::from(cfg.roam_zone == RoamZone::TaskbarEdge),
    );

    set_text(c.chk_autohide, t(lang, Key::AutoHideFullscreen));
    set_checked(c.chk_autohide, cfg.auto_hide_fullscreen);
    set_text(c.chk_clickthrough, t(lang, Key::FullClickThrough));
    set_checked(c.chk_clickthrough, cfg.full_click_through);
    set_text(c.chk_launch_login, t(lang, Key::LaunchAtLogin));
    set_checked(c.chk_launch_login, cfg.launch_at_login);
    set_text(c.chk_auto_update, t(lang, Key::SettingsAutoUpdate));
    set_checked(c.chk_auto_update, cfg.auto_update_check);
    set_text(c.chk_window_perch, t(lang, Key::WindowPerching));
    set_checked(c.chk_window_perch, cfg.roam_window_perching);
    set_text(c.chk_petting, t(lang, Key::EnablePetting));
    set_checked(c.chk_petting, cfg.petting_enabled);
    set_text(c.chk_petting_sound, t(lang, Key::PettingSound));
    set_checked(c.chk_petting_sound, cfg.petting_sound_enabled);
    set_text(c.chk_daily_rhythm, t(lang, Key::DailyRhythm));
    set_checked(c.chk_daily_rhythm, cfg.daily_rhythm_enabled);
    set_text(c.chk_gentle_nudge, t(lang, Key::GentleNudge));
    set_checked(c.chk_gentle_nudge, cfg.gentle_nudge_enabled);
    set_text(c.lbl_gentle_nudge_mins, t(lang, Key::GentleNudgeMinutes));
    set_updown_if_unfocused(
        c.ed_gentle_nudge_mins,
        c.ud_gentle_nudge_mins,
        u32::from(cfg.gentle_nudge_minutes),
    );
    let storage_key = if snap.portable_fallback_used {
        Key::StoragePortableFallback
    } else if snap.is_portable {
        Key::StoragePortable
    } else {
        Key::StorageAppData
    };
    set_text(c.lbl_storage, t(lang, storage_key));

    // Tab 1 — Appearance
    set_text(c.lbl_skin, t(lang, Key::Skin));
    let mut skin_labels: Vec<String> = BUILTIN_SKINS
        .iter()
        .map(|(_, k)| t(lang, *k).to_string())
        .collect();
    for name in &snap.custom_skin_names {
        skin_labels.push(format!("[Custom] {name}"));
    }
    let skin_refs: Vec<&str> = skin_labels.iter().map(String::as_str).collect();
    let skin_sel = if let Some(ref custom_name) = cfg.custom_skin {
        snap.custom_skin_names
            .iter()
            .position(|n| n == custom_name)
            .map(|i| BUILTIN_SKINS.len() + i)
            .unwrap_or(0)
    } else {
        BUILTIN_SKINS
            .iter()
            .position(|(sk, _)| *sk == cfg.skin)
            .unwrap_or(0)
    };
    populate_combo(c.cb_skin, &skin_refs, skin_sel);

    set_text(c.lbl_acc, t(lang, Key::HeadAccessory));
    let acc_sel = match cfg.head_accessory {
        HeadAccessory::None => 0,
        HeadAccessory::Glasses => 1,
        HeadAccessory::Beanie => 2,
        HeadAccessory::Bow => 3,
        HeadAccessory::Crown => 4,
    };
    populate_combo(
        c.cb_acc,
        &[
            t(lang, Key::AccNone),
            t(lang, Key::AccGlasses),
            t(lang, Key::AccBeanie),
            t(lang, Key::AccBow),
            t(lang, Key::AccCrown),
        ],
        acc_sel,
    );

    set_text(c.lbl_prop, t(lang, Key::DeskProp));
    let prop_sel = match cfg.desk_prop {
        DeskProp::None => 0,
        DeskProp::CoffeeMug => 1,
        DeskProp::MiniPlant => 2,
        DeskProp::DeskLamp => 3,
        DeskProp::Cactus => 4,
    };
    populate_combo(
        c.cb_prop,
        &[
            t(lang, Key::PropNone),
            t(lang, Key::PropCoffeeMug),
            t(lang, Key::PropMiniPlant),
            t(lang, Key::PropDeskLamp),
            t(lang, Key::PropCactus),
        ],
        prop_sel,
    );

    set_text(c.lbl_kb_theme, t(lang, Key::KeyboardTheme));
    let theme_sel = match cfg.keyboard_theme {
        KeyboardTheme::Dark => 0,
        KeyboardTheme::RetroBeige => 1,
        KeyboardTheme::Pastel => 2,
        KeyboardTheme::Mono => 3,
    };
    populate_combo(
        c.cb_kb_theme,
        &[
            t(lang, Key::KeyboardThemeDark),
            t(lang, Key::KeyboardThemeRetroBeige),
            t(lang, Key::KeyboardThemePastel),
            t(lang, Key::KeyboardThemeMono),
        ],
        theme_sel,
    );

    set_text(c.lbl_rgb_led, t(lang, Key::RgbLedMode));
    let led_sel = match cfg.rgb_led_mode {
        RgbLedMode::Off => 0,
        RgbLedMode::RainbowWave => 1,
        RgbLedMode::Breathing => 2,
        RgbLedMode::ReactiveFlash => 3,
        RgbLedMode::Static => 4,
    };
    populate_combo(
        c.cb_rgb_led,
        &[
            t(lang, Key::RgbLedOff),
            t(lang, Key::RgbLedRainbowWave),
            t(lang, Key::RgbLedBreathing),
            t(lang, Key::RgbLedReactiveFlash),
            t(lang, Key::RgbLedStatic),
        ],
        led_sel,
    );

    set_text(c.chk_key_popups, t(lang, Key::ShowKeyPopups));
    set_checked(c.chk_key_popups, cfg.show_key_popups);
    set_text(c.chk_kpm_badge, t(lang, Key::ShowKpmBadge));
    set_checked(c.chk_kpm_badge, cfg.show_kpm_badge);
    set_text(c.chk_desk_flip, t(lang, Key::DeskFlipHorizontal));
    set_checked(c.chk_desk_flip, cfg.desk_flip_horizontal);
    set_text(c.chk_turbo_typing, t(lang, Key::TurboTyping));
    set_checked(c.chk_turbo_typing, cfg.turbo_typing_enabled);
    set_text(c.lbl_turbo_kpm, t(lang, Key::TurboKpmThreshold));
    set_updown_if_unfocused(
        c.ed_turbo_kpm,
        c.ud_turbo_kpm,
        cfg.turbo_typing_kpm_threshold,
    );
    set_text(c.btn_open_skins, t(lang, Key::OpenSkinsFolder));
    set_text(c.btn_create_template, t(lang, Key::CreateSkinTemplate));
    set_text(c.btn_reload_skins, t(lang, Key::ReloadSkins));

    // Tab 2 — Audio Sync
    set_text(c.grp_audio_mode, t(lang, Key::AudioSync));
    set_text(c.rad_audio_off, t(lang, Key::AudioSyncOff));
    set_text(c.rad_audio_media, t(lang, Key::AudioSyncMediaOnly));
    set_text(c.rad_audio_any, t(lang, Key::AudioSyncAnyAudio));
    set_checked(c.rad_audio_off, cfg.audio_sync_mode == AudioSyncMode::Off);
    set_checked(
        c.rad_audio_media,
        cfg.audio_sync_mode == AudioSyncMode::MediaOnly,
    );
    set_checked(
        c.rad_audio_any,
        cfg.audio_sync_mode == AudioSyncMode::AnyAudio,
    );
    set_text(c.chk_beat_visuals, t(lang, Key::AudioReactiveVisuals));
    set_checked(c.chk_beat_visuals, cfg.audio_reactive_visuals);
    set_text(c.lbl_beat_sens, t(lang, Key::BeatSensitivity));
    let sens_sel = match cfg.audio_beat_sensitivity {
        BeatSensitivity::Low => 0,
        BeatSensitivity::Normal => 1,
        BeatSensitivity::High => 2,
    };
    populate_combo(
        c.cb_beat_sens,
        &[
            t(lang, Key::BeatSensitivityLow),
            t(lang, Key::BeatSensitivityNormal),
            t(lang, Key::BeatSensitivityHigh),
        ],
        sens_sel,
    );
    set_text(c.chk_mute_all_sounds, t(lang, Key::MuteAllSounds));
    set_checked(c.chk_mute_all_sounds, cfg.mute_all_sounds);

    // Tab 3 — Pomodoro
    set_text(c.lbl_pomo_preset, t(lang, Key::PomodoroPreset));
    let preset_sel = match PomodoroPreset::from_config(cfg) {
        Some(PomodoroPreset::Classic) => 0,
        Some(PomodoroPreset::DeepWork) => 1,
        Some(PomodoroPreset::Sprint) => 2,
        None => 3,
    };
    populate_combo(
        c.cb_pomo_preset,
        &[
            t(lang, Key::PomodoroPresetClassic),
            t(lang, Key::PomodoroPresetDeep),
            t(lang, Key::PomodoroPresetSprint),
            t(lang, Key::PomodoroPresetCustom),
        ],
        preset_sel,
    );
    set_text(c.lbl_pomo_focus, t(lang, Key::PomodoroFocusMins));
    set_updown_if_unfocused(c.ed_pomo_focus, c.ud_pomo_focus, cfg.pomodoro_focus_mins);
    set_text(c.lbl_pomo_short, t(lang, Key::PomodoroShortBreakMins));
    set_updown_if_unfocused(c.ed_pomo_short, c.ud_pomo_short, cfg.pomodoro_break_mins);
    set_text(c.lbl_pomo_long, t(lang, Key::PomodoroLongBreakMins));
    set_updown_if_unfocused(c.ed_pomo_long, c.ud_pomo_long, cfg.pomodoro_long_break_mins);
    set_text(c.lbl_pomo_sessions, t(lang, Key::PomodoroSessionsPerCycle));
    set_updown_if_unfocused(
        c.ed_pomo_sessions,
        c.ud_pomo_sessions,
        cfg.pomodoro_sessions_before_long_break,
    );
    set_text(c.chk_pomo_autorepeat, t(lang, Key::PomodoroAutoRepeat));
    set_checked(c.chk_pomo_autorepeat, cfg.pomodoro_auto_repeat);
    set_text(c.chk_pomo_sound, t(lang, Key::PomodoroSoundEnabled));
    set_checked(c.chk_pomo_sound, cfg.pomodoro_sound_enabled);

    set_text(c.grp_pomo_stats, t(lang, Key::PomodoroStatsGroup));
    let stats_line = match lang {
        Lang::Vi => format!(
            "Hôm nay: {} phiên · {} phút",
            cfg.pomodoro_completed_today, cfg.pomodoro_focus_mins_today
        ),
        Lang::En => format!(
            "Today: {} sessions · {} min",
            cfg.pomodoro_completed_today, cfg.pomodoro_focus_mins_today
        ),
    };
    set_text(c.lbl_pomo_stats, &stats_line);
    set_text(
        c.lbl_pomo_streak,
        &format_streak(lang, cfg.pomodoro_current_streak, cfg.pomodoro_best_streak),
    );
    set_text(c.lbl_pomo_chart, t(lang, Key::PomodoroChartTitle));
    if !c.ctrl_pomo_chart.0.is_null() && IsWindow(c.ctrl_pomo_chart).as_bool() {
        let mut rc = RECT::default();
        if GetClientRect(c.ctrl_pomo_chart, &mut rc).is_ok() {
            let cw = (rc.right - rc.left).max(1) as u32;
            let ch = (rc.bottom - rc.top).max(1) as u32;
            let bars = build_pomodoro_7day_bars(&cfg.pomodoro_history, &snap.today_ymd);
            let bgra = meomeo_render::render_pomodoro_chart_bgra(&bars, cw, ch, lang);
            SETTINGS.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(s) = guard.as_mut() {
                        s.pomo_chart_bgra = bgra;
                        s.pomo_chart_w = cw;
                        s.pomo_chart_h = ch;
                    }
                }
            });
            let _ = InvalidateRect(c.ctrl_pomo_chart, None, false);
        }
    }

    // Tab 4 — Hotkeys
    let hk_label_keys = [
        Key::HotkeyToggleClickThrough,
        Key::HotkeyPomodoroStartPause,
        Key::HotkeyToggleDeskRoam,
        Key::HotkeyToggleLaserPointer,
    ];
    for (i, action) in HotkeyAction::ALL.into_iter().enumerate() {
        set_text(c.lbl_hk[i], t(lang, hk_label_keys[i]));
        let binding_txt = cfg
            .hotkeys
            .get(action)
            .map(|b| b.format_label())
            .unwrap_or_else(|| t(lang, Key::HotkeyNone).to_string());
        set_text(c.ed_hk[i], &binding_txt);
        let rec_key = if recording_action == Some(action) {
            Key::HotkeyPressKeys
        } else {
            Key::HotkeyRecord
        };
        set_text(c.btn_hk_rec[i], t(lang, rec_key));
        set_text(c.btn_hk_clr[i], t(lang, Key::HotkeyClear));
    }
    set_text(c.btn_hk_reset, t(lang, Key::HotkeyResetDefaults));
    let status_txt = if recording_action.is_some() {
        t(lang, Key::HotkeyPromptRecording)
    } else {
        hk_status_key.map(|k| t(lang, k)).unwrap_or("")
    };
    set_text(c.lbl_hk_status, status_txt);

    IS_SYNCING_UI.with(|flag| flag.set(false));
}

unsafe fn switch_tab(tab: HWND, pages: [HWND; 5]) {
    let sel = SendMessageW(tab, TCM_GETCURSEL, WPARAM(0), LPARAM(0)).0;
    let active = if (0..5).contains(&sel) {
        sel as usize
    } else {
        0
    };
    for (i, page) in pages.iter().enumerate() {
        if !page.0.is_null() {
            let _ = ShowWindow(*page, if i == active { SW_SHOW } else { SW_HIDE });
        }
    }
}

unsafe extern "system" fn page_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_COMMAND | WM_HSCROLL | WM_NOTIFY | WM_DRAWITEM => {
            if let Ok(parent) = GetParent(hwnd) {
                if !parent.0.is_null() {
                    return SendMessageW(parent, msg, wparam, lparam);
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            let hdc = HDC(wparam.0 as *mut _);
            SetBkMode(hdc, TRANSPARENT);
            LRESULT(GetSysColorBrush(COLOR_BTNFACE).0 as isize)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn settings_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_DRAWITEM => {
            if lparam.0 == 0 {
                return LRESULT(0);
            }
            let dis = &*(lparam.0 as *const DRAWITEMSTRUCT);
            if dis.CtlID as i32 == ID_POMO_CHART && !dis.hDC.0.is_null() {
                SETTINGS.with(|cell| {
                    if let Ok(guard) = cell.try_borrow() {
                        if let Some(s) = guard.as_ref() {
                            let cw = s.pomo_chart_w as i32;
                            let ch = s.pomo_chart_h as i32;
                            if cw > 0
                                && ch > 0
                                && s.pomo_chart_bgra.len() >= (cw as usize) * (ch as usize) * 4
                            {
                                let bmi = BITMAPINFO {
                                    bmiHeader: BITMAPINFOHEADER {
                                        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                                        biWidth: cw,
                                        biHeight: -ch,
                                        biPlanes: 1,
                                        biBitCount: 32,
                                        biCompression: BI_RGB.0,
                                        ..Default::default()
                                    },
                                    ..Default::default()
                                };
                                let dst_w = (dis.rcItem.right - dis.rcItem.left).max(1);
                                let dst_h = (dis.rcItem.bottom - dis.rcItem.top).max(1);
                                let _ = StretchDIBits(
                                    dis.hDC,
                                    dis.rcItem.left,
                                    dis.rcItem.top,
                                    dst_w,
                                    dst_h,
                                    0,
                                    0,
                                    cw,
                                    ch,
                                    Some(s.pomo_chart_bgra.as_ptr().cast()),
                                    &bmi,
                                    DIB_RGB_COLORS,
                                    SRCCOPY,
                                );
                            }
                        }
                    }
                });
                return LRESULT(1);
            }
            LRESULT(0)
        }
        WM_NOTIFY => {
            if lparam.0 == 0 {
                return LRESULT(0);
            }
            let nm = &*(lparam.0 as *const NMHDR);
            if nm.idFrom as i32 == ID_TAB && nm.code == TCN_SELCHANGE {
                let info = SETTINGS.with(|cell| {
                    cell.try_borrow()
                        .ok()
                        .and_then(|g| g.as_ref().map(|s| (s.controls.tab, s.controls.pages)))
                });
                if let Some((tab, pages)) = info {
                    let was_recording = SETTINGS.with(|cell| {
                        let Ok(mut guard) = cell.try_borrow_mut() else {
                            return false;
                        };
                        if let Some(s) = guard.as_mut() {
                            if s.recording_action.take().is_some() {
                                s.hk_status_key = None;
                                for btn in s.controls.btn_hk_rec {
                                    set_text(btn, t(s.lang, Key::HotkeyRecord));
                                }
                                set_text(s.controls.lbl_hk_status, "");
                                return true;
                            }
                        }
                        false
                    });
                    if was_recording {
                        let cb = SETTINGS.with(|cell| {
                            cell.try_borrow()
                                .ok()
                                .and_then(|g| g.as_ref().map(|s| s.on_command))
                        });
                        if let Some(on_command) = cb {
                            on_command(AppCommand::ResumeHotkeys);
                        }
                    }
                    switch_tab(tab, pages);
                }
            }
            LRESULT(0)
        }
        WM_HSCROLL => {
            if IS_SYNCING_UI.with(Cell::get) {
                return LRESULT(0);
            }
            let scroll_hwnd = HWND(lparam.0 as *mut _);
            let req = (wparam.0 & 0xFFFF) as u32;
            let info = SETTINGS.with(|cell| {
                cell.try_borrow()
                    .ok()
                    .and_then(|g| g.as_ref().map(|s| (s.controls, s.on_command)))
            });
            let Some((c, on_command)) = info else {
                return LRESULT(0);
            };
            if scroll_hwnd == c.tb_scale {
                let pct = SendMessageW(c.tb_scale, TBM_GETPOS_MSG, WPARAM(0), LPARAM(0)).0 as i32;
                let clamped = pct.clamp(60, 150);
                set_text(c.lbl_scale_val, &format!("{clamped}%"));
                let val = clamped as f32 / 100.0;
                if req == TB_THUMBTRACK_CODE {
                    on_command(AppCommand::SetScaleLive(val));
                } else if req != TB_ENDTRACK_CODE || pct == clamped {
                    on_command(AppCommand::SetScale(val));
                }
            } else if scroll_hwnd == c.tb_opacity {
                let pct = SendMessageW(c.tb_opacity, TBM_GETPOS_MSG, WPARAM(0), LPARAM(0)).0 as i32;
                let clamped = pct.clamp(40, 100);
                set_text(c.lbl_opacity_val, &format!("{clamped}%"));
                let val = clamped as f32 / 100.0;
                if req == TB_THUMBTRACK_CODE {
                    on_command(AppCommand::SetOpacityLive(val));
                } else if req != TB_ENDTRACK_CODE || pct == clamped {
                    on_command(AppCommand::SetOpacity(val));
                }
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            if IS_SYNCING_UI.with(Cell::get) {
                return LRESULT(0);
            }
            let id = (wparam.0 & 0xFFFF) as i32;
            let code = ((wparam.0 >> 16) & 0xFFFF) as u32;

            if id == ID_BTN_CLOSE && code == BN_CLICKED {
                let _ = DestroyWindow(hwnd);
                return LRESULT(0);
            }

            let info = SETTINGS.with(|cell| {
                cell.try_borrow().ok().and_then(|g| {
                    g.as_ref()
                        .map(|s| (s.controls, s.custom_skin_names.len(), s.on_command))
                })
            });
            let Some((c, custom_len, on_command)) = info else {
                return LRESULT(0);
            };

            let cmd = match (id, code) {
                (ID_CB_LANG, CBN_SELCHANGE) => {
                    let lang = if combo_sel(c.cb_lang) == 1 {
                        Lang::En
                    } else {
                        Lang::Vi
                    };
                    Some(AppCommand::SetLang(lang))
                }
                (ID_CB_IDLE, CBN_SELCHANGE) => {
                    let idx = combo_sel(c.cb_idle).min(IDLE_OPTIONS.len() - 1);
                    Some(AppCommand::SetIdleMinutes(IDLE_OPTIONS[idx]))
                }
                (ID_CB_IDLE_MODE, CBN_SELCHANGE) => {
                    let mode = match combo_sel(c.cb_idle_mode) {
                        1 => DeskIdleMode::MusicOnly,
                        2 => DeskIdleMode::DozeOnly,
                        _ => DeskIdleMode::MusicThenDoze,
                    };
                    Some(AppCommand::SetDeskIdleMode(mode))
                }
                (ID_CB_ROAM_ZONE, CBN_SELCHANGE) => {
                    let zone = if combo_sel(c.cb_roam_zone) == 1 {
                        RoamZone::TaskbarEdge
                    } else {
                        RoamZone::FullScreen
                    };
                    Some(AppCommand::SetRoamZone(zone))
                }
                (ID_CHK_AUTOHIDE, BN_CLICKED) => Some(AppCommand::ToggleAutoHideFullscreen),
                (ID_CHK_CLICKTHROUGH, BN_CLICKED) => Some(AppCommand::ToggleFullClickThrough),
                (ID_CHK_LAUNCH_LOGIN, BN_CLICKED) => Some(AppCommand::ToggleLaunchAtLogin),
                (ID_CHK_AUTO_UPDATE, BN_CLICKED) => Some(AppCommand::ToggleAutoUpdateCheck),
                (ID_CHK_WINDOW_PERCH, BN_CLICKED) => Some(AppCommand::ToggleWindowPerching),
                (ID_CHK_PETTING, BN_CLICKED) => Some(AppCommand::TogglePetting),
                (ID_CHK_PETTING_SOUND, BN_CLICKED) => Some(AppCommand::TogglePettingSound),
                (ID_CHK_DAILY_RHYTHM, BN_CLICKED) => Some(AppCommand::ToggleDailyRhythm),
                (ID_CHK_GENTLE_NUDGE, BN_CLICKED) => Some(AppCommand::ToggleGentleNudge),
                (ID_ED_GENTLE_NUDGE_MINS, EN_CHANGE) => {
                    read_updown(c.ud_gentle_nudge_mins, 15, 180)
                        .map(|v| AppCommand::SetGentleNudgeMinutes(v as u16))
                }
                (ID_CB_SKIN, CBN_SELCHANGE) => {
                    let idx = combo_sel(c.cb_skin);
                    if idx < BUILTIN_SKINS.len() {
                        Some(AppCommand::SetSkin(BUILTIN_SKINS[idx].0))
                    } else {
                        let custom_idx = idx - BUILTIN_SKINS.len();
                        if custom_idx < custom_len {
                            Some(AppCommand::SelectCustomSkin(custom_idx))
                        } else {
                            None
                        }
                    }
                }
                (ID_CB_ACCESSORY, CBN_SELCHANGE) => {
                    let acc = match combo_sel(c.cb_acc) {
                        1 => HeadAccessory::Glasses,
                        2 => HeadAccessory::Beanie,
                        3 => HeadAccessory::Bow,
                        4 => HeadAccessory::Crown,
                        _ => HeadAccessory::None,
                    };
                    Some(AppCommand::SetHeadAccessory(acc))
                }
                (ID_CB_PROP, CBN_SELCHANGE) => {
                    let prop = match combo_sel(c.cb_prop) {
                        1 => DeskProp::CoffeeMug,
                        2 => DeskProp::MiniPlant,
                        3 => DeskProp::DeskLamp,
                        4 => DeskProp::Cactus,
                        _ => DeskProp::None,
                    };
                    Some(AppCommand::SetDeskProp(prop))
                }
                (ID_CB_KB_THEME, CBN_SELCHANGE) => {
                    let theme = match combo_sel(c.cb_kb_theme) {
                        1 => KeyboardTheme::RetroBeige,
                        2 => KeyboardTheme::Pastel,
                        3 => KeyboardTheme::Mono,
                        _ => KeyboardTheme::Dark,
                    };
                    Some(AppCommand::SetKeyboardTheme(theme))
                }
                (ID_CB_RGB_LED, CBN_SELCHANGE) => {
                    let mode = match combo_sel(c.cb_rgb_led) {
                        0 => RgbLedMode::Off,
                        2 => RgbLedMode::Breathing,
                        3 => RgbLedMode::ReactiveFlash,
                        4 => RgbLedMode::Static,
                        _ => RgbLedMode::RainbowWave,
                    };
                    Some(AppCommand::SetRgbLedMode(mode))
                }
                (ID_CHK_KEY_POPUPS, BN_CLICKED) => Some(AppCommand::ToggleShowKeyPopups),
                (ID_CHK_KPM_BADGE, BN_CLICKED) => Some(AppCommand::ToggleShowKpmBadge),
                (ID_CHK_DESK_FLIP, BN_CLICKED) => Some(AppCommand::ToggleDeskFlipHorizontal),
                (ID_CHK_TURBO_TYPING, BN_CLICKED) => Some(AppCommand::ToggleTurboTyping),
                (ID_ED_TURBO_KPM, EN_CHANGE) => {
                    read_updown(c.ud_turbo_kpm, 100, 500).map(AppCommand::SetTurboKpmThreshold)
                }
                (ID_BTN_OPEN_SKINS, BN_CLICKED) => Some(AppCommand::OpenSkinsFolder),
                (ID_BTN_CREATE_TEMPLATE, BN_CLICKED) => Some(AppCommand::CreateSkinTemplate),
                (ID_BTN_RELOAD_SKINS, BN_CLICKED) => Some(AppCommand::ReloadCustomSkins),
                (ID_RAD_AUDIO_OFF, BN_CLICKED) => {
                    if is_checked(c.rad_audio_off) {
                        Some(AppCommand::SetAudioSyncMode(AudioSyncMode::Off))
                    } else {
                        None
                    }
                }
                (ID_RAD_AUDIO_MEDIA, BN_CLICKED) => {
                    if is_checked(c.rad_audio_media) {
                        Some(AppCommand::SetAudioSyncMode(AudioSyncMode::MediaOnly))
                    } else {
                        None
                    }
                }
                (ID_RAD_AUDIO_ANY, BN_CLICKED) => {
                    if is_checked(c.rad_audio_any) {
                        Some(AppCommand::SetAudioSyncMode(AudioSyncMode::AnyAudio))
                    } else {
                        None
                    }
                }
                (ID_CHK_BEAT_VISUALS, BN_CLICKED) => Some(AppCommand::ToggleAudioReactiveVisuals),
                (ID_CB_BEAT_SENS, CBN_SELCHANGE) => {
                    let sens = match combo_sel(c.cb_beat_sens) {
                        0 => BeatSensitivity::Low,
                        2 => BeatSensitivity::High,
                        _ => BeatSensitivity::Normal,
                    };
                    Some(AppCommand::SetBeatSensitivity(sens))
                }
                (ID_CHK_MUTE_ALL_SOUNDS, BN_CLICKED) => Some(AppCommand::ToggleMuteAllSounds),
                (ID_CB_POMO_PRESET, CBN_SELCHANGE) => match combo_sel(c.cb_pomo_preset) {
                    0 => Some(AppCommand::PomodoroSetPreset(PomodoroPreset::Classic)),
                    1 => Some(AppCommand::PomodoroSetPreset(PomodoroPreset::DeepWork)),
                    2 => Some(AppCommand::PomodoroSetPreset(PomodoroPreset::Sprint)),
                    _ => None,
                },
                (
                    ID_ED_POMO_FOCUS | ID_ED_POMO_SHORT | ID_ED_POMO_LONG | ID_ED_POMO_SESSIONS,
                    EN_CHANGE,
                ) => {
                    if let (Some(focus), Some(short_break), Some(long_break), Some(sessions)) = (
                        read_updown(c.ud_pomo_focus, 1, 120),
                        read_updown(c.ud_pomo_short, 1, 60),
                        read_updown(c.ud_pomo_long, 1, 90),
                        read_updown(c.ud_pomo_sessions, 1, 12),
                    ) {
                        Some(AppCommand::SetPomodoroCustom {
                            focus,
                            short_break,
                            long_break,
                            sessions,
                        })
                    } else {
                        None
                    }
                }
                (ID_CHK_POMO_AUTOREPEAT, BN_CLICKED) => Some(AppCommand::TogglePomodoroAutoRepeat),
                (ID_CHK_POMO_SOUND, BN_CLICKED) => Some(AppCommand::TogglePomodoroSound),
                (x, BN_CLICKED) if (ID_BTN_HK_REC_BASE..ID_BTN_HK_REC_BASE + 4).contains(&x) => {
                    let idx = (x - ID_BTN_HK_REC_BASE) as usize;
                    let action = HotkeyAction::ALL[idx];
                    let toggled_to_record = SETTINGS.with(|cell| {
                        let Ok(mut guard) = cell.try_borrow_mut() else {
                            return false;
                        };
                        let Some(s) = guard.as_mut() else {
                            return false;
                        };
                        let already_this = s.recording_action == Some(action);
                        if already_this {
                            s.recording_action = None;
                            s.hk_status_key = None;
                            for btn in s.controls.btn_hk_rec {
                                set_text(btn, t(s.lang, Key::HotkeyRecord));
                            }
                            set_text(s.controls.lbl_hk_status, "");
                            false
                        } else {
                            s.recording_action = Some(action);
                            s.hk_status_key = None;
                            for (i, btn) in s.controls.btn_hk_rec.into_iter().enumerate() {
                                let k = if i == idx {
                                    Key::HotkeyPressKeys
                                } else {
                                    Key::HotkeyRecord
                                };
                                set_text(btn, t(s.lang, k));
                            }
                            set_text(
                                s.controls.lbl_hk_status,
                                t(s.lang, Key::HotkeyPromptRecording),
                            );
                            true
                        }
                    });
                    if toggled_to_record {
                        Some(AppCommand::SuspendHotkeys)
                    } else {
                        Some(AppCommand::ResumeHotkeys)
                    }
                }
                (x, BN_CLICKED) if (ID_BTN_HK_CLR_BASE..ID_BTN_HK_CLR_BASE + 4).contains(&x) => {
                    let idx = (x - ID_BTN_HK_CLR_BASE) as usize;
                    let action = HotkeyAction::ALL[idx];
                    let was_rec = SETTINGS.with(|cell| {
                        cell.try_borrow_mut()
                            .ok()
                            .and_then(|mut g| {
                                g.as_mut().map(|s| {
                                    let rec = s.recording_action.take().is_some();
                                    s.hk_status_key = None;
                                    for btn in s.controls.btn_hk_rec {
                                        set_text(btn, t(s.lang, Key::HotkeyRecord));
                                    }
                                    set_text(s.controls.lbl_hk_status, "");
                                    rec
                                })
                            })
                            .unwrap_or(false)
                    });
                    if was_rec {
                        on_command(AppCommand::ResumeHotkeys);
                    }
                    Some(AppCommand::SetHotkey(action, None))
                }
                (ID_BTN_HK_RESET, BN_CLICKED) => {
                    let was_rec = SETTINGS.with(|cell| {
                        cell.try_borrow_mut()
                            .ok()
                            .and_then(|mut g| {
                                g.as_mut().map(|s| {
                                    let rec = s.recording_action.take().is_some();
                                    s.hk_status_key = None;
                                    for btn in s.controls.btn_hk_rec {
                                        set_text(btn, t(s.lang, Key::HotkeyRecord));
                                    }
                                    set_text(s.controls.lbl_hk_status, "");
                                    rec
                                })
                            })
                            .unwrap_or(false)
                    });
                    if was_rec {
                        on_command(AppCommand::ResumeHotkeys);
                    }
                    Some(AppCommand::ResetHotkeys)
                }
                _ => None,
            };

            if let Some(cmd) = cmd {
                on_command(cmd);
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_NCDESTROY => {
            let taken = SETTINGS.with(|cell| {
                let mut guard = cell.borrow_mut();
                guard
                    .take()
                    .map(|s| (s.controls.font, s.recording_action.is_some(), s.on_command))
            });
            if let Some((f, was_recording, on_command)) = taken {
                if was_recording {
                    on_command(AppCommand::ResumeHotkeys);
                }
                if !f.0.is_null() {
                    let _ = DeleteObject(f);
                }
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
