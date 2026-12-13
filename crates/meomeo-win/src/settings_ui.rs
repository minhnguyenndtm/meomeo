use std::cell::{Cell, RefCell};
use std::sync::OnceLock;

use meomeo_core::{
    build_pomodoro_7day_bars, format_streak, t, AudioSyncMode, BeatSensitivity, BubbleKind, Config,
    CustomPalette, DeskIdleMode, DeskProp, HeadAccessory, HotkeyAction, HotkeyBinding, Key,
    KeyboardTheme, Lang, PomodoroPreset, Pose, RgbLedMode, RoamZone, SkinId,
};
use meomeo_render::{DeskRenderOpts, Renderer};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWINDOWATTRIBUTE};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, FrameRect,
    GetMonitorInfoW, InvalidateRect, LineTo, MapWindowPoints, MonitorFromRect, MonitorFromWindow,
    MoveToEx, SelectObject, SetBkColor, SetBkMode, SetTextColor, StretchDIBits, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET,
    DEFAULT_PITCH, DIB_RGB_COLORS, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_RIGHT,
    DT_SINGLELINE, DT_VCENTER, FF_MODERN, FF_SWISS, FW_BOLD, FW_EXTRABOLD, FW_NORMAL, FW_SEMIBOLD,
    HBRUSH, HDC, HFONT, HPEN, MONITORINFO, MONITOR_DEFAULTTONEAREST, OPAQUE, OUT_DEFAULT_PRECIS,
    PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows::Win32::UI::Controls::{
    InitCommonControlsEx, DRAWITEMSTRUCT, ICC_BAR_CLASSES, ICC_STANDARD_CLASSES, ICC_UPDOWN_CLASS,
    INITCOMMONCONTROLSEX, ODS_DISABLED, ODS_FOCUS, ODS_SELECTED, UDM_GETPOS32, UDM_SETPOS32,
    UDM_SETRANGE32, UDS_ALIGNRIGHT, UDS_ARROWKEYS, UDS_SETBUDDYINT, UPDOWN_CLASSW,
};
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetFocus, GetKeyState, IsWindowEnabled, ReleaseCapture, SetCapture, SetFocus,
    VK_DOWN, VK_END, VK_HOME, VK_LEFT, VK_RIGHT, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, GetDlgCtrlID, GetParent,
    GetWindowRect, GetWindowTextW, IsChild, IsWindow, LoadCursorW, MoveWindow, RegisterClassExW,
    SendMessageW, SetForegroundWindow, SetWindowPos, SetWindowTextW, ShowWindow, BN_CLICKED,
    BS_OWNERDRAW, CBN_SELCHANGE, CBS_DROPDOWNLIST, CB_ADDSTRING, CB_GETCURSEL, CB_RESETCONTENT,
    CB_SETCURSEL, EN_CHANGE, EN_KILLFOCUS, ES_NUMBER, ES_READONLY, HMENU, IDCANCEL, IDC_ARROW, MSG,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER, SW_HIDE, SW_RESTORE, SW_SHOW, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_CAPTURECHANGED, WM_CLOSE, WM_COMMAND, WM_CTLCOLOREDIT, WM_CTLCOLORLISTBOX,
    WM_CTLCOLORSTATIC, WM_DPICHANGED, WM_DRAWITEM, WM_ERASEBKGND, WM_GETFONT, WM_KEYDOWN,
    WM_KILLFOCUS, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_NCDESTROY, WM_PAINT, WM_SETFOCUS,
    WM_SETFONT, WM_SYSKEYDOWN, WNDCLASSEXW, WS_BORDER, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN,
    WS_CLIPSIBLINGS, WS_EX_CONTROLPARENT, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP,
    WS_VISIBLE, WS_VSCROLL,
};

use crate::tray::AppCommand;

const SETTINGS_CLASS: PCWSTR = w!("MeoMeoSettingsWindow");
const PAGE_CLASS: PCWSTR = w!("MeoMeoSettingsPage");
const SLIDER_CLASS: PCWSTR = w!("MeoMeoNeoSlider");

const CLIENT_W_DIP: i32 = 920;
const CLIENT_H_DIP: i32 = 610;
const SIDEBAR_W_DIP: i32 = 188;
const HEADER_H_DIP: i32 = 64;
const MID_W_DIP: i32 = 448;

const ID_NAV_BASE: i32 = 2010;
const ID_BTN_CLOSE: i32 = IDCANCEL.0;

// Page 0 — General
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

// Page 1 — Appearance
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

// Page 2 — Audio Sync
const ID_RAD_AUDIO_OFF: i32 = 2301;
const ID_RAD_AUDIO_MEDIA: i32 = 2302;
const ID_RAD_AUDIO_ANY: i32 = 2303;
const ID_CHK_BEAT_VISUALS: i32 = 2304;
const ID_CB_BEAT_SENS: i32 = 2305;
const ID_CHK_MUTE_ALL_SOUNDS: i32 = 2306;

// Page 3 — Pomodoro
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

// Page 4 — Hotkeys
const ID_BTN_HK_REC_BASE: i32 = 2500;
const ID_BTN_HK_CLR_BASE: i32 = 2510;
const ID_BTN_HK_RESET: i32 = 2520;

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

#[inline]
const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

const COL_MINT_BG: COLORREF = rgb(0xD6, 0xEA, 0xD9);
const COL_GRID_LINE: COLORREF = rgb(0xBE, 0xD9, 0xC3);
const COL_PREVIEW_BG: COLORREF = rgb(0xE8, 0xF4, 0xEA);
const COL_WHITE: COLORREF = rgb(0xFF, 0xFF, 0xFF);
const COL_INK: COLORREF = rgb(0x14, 0x14, 0x14);
const COL_MUTED: COLORREF = rgb(0x52, 0x5B, 0x54);
const COL_GREEN: COLORREF = rgb(0x26, 0x7A, 0x3E);
const COL_AMBER: COLORREF = rgb(0xE8, 0x9D, 0x2C);
const COL_RED: COLORREF = rgb(0xB8, 0x32, 0x2A);
const COL_TAG_MINT: COLORREF = rgb(0xD4, 0xEB, 0xD9);
const COL_HOVER: COLORREF = rgb(0xED, 0xF6, 0xEE);
const COL_DIVIDER: COLORREF = rgb(0xDC, 0xE5, 0xDD);

#[derive(Debug, Clone)]
pub struct SettingsSnapshot {
    pub cfg: Config,
    pub custom_skin_names: Vec<String>,
    pub active_custom_palette: Option<CustomPalette>,
    pub is_portable: bool,
    pub portable_fallback_used: bool,
    pub today_ymd: String,
}

pub type CommandCallback = unsafe fn(AppCommand);

#[derive(Clone, Copy)]
enum FontSlot {
    Brand,
    Title,
    Nav,
    Ui,
    UiBold,
    Mono,
    MonoBold,
    Tag,
}

#[derive(Clone, Copy)]
struct LayoutItem {
    hwnd: HWND,
    x_dip: f32,
    y_dip: f32,
    w_dip: f32,
    h_dip: f32,
    font: Option<FontSlot>,
    is_combo: bool,
    buddy_ed: Option<HWND>,
}

#[derive(Clone, Copy)]
struct ThemeGdi {
    font_brand: HFONT,
    font_title: HFONT,
    font_nav: HFONT,
    font_ui: HFONT,
    font_ui_bold: HFONT,
    font_mono: HFONT,
    font_mono_bold: HFONT,
    font_tag: HFONT,
    br_mint: HBRUSH,
    br_white: HBRUSH,
    br_ink: HBRUSH,
    br_green: HBRUSH,
    br_amber: HBRUSH,
    br_red: HBRUSH,
    br_muted: HBRUSH,
    br_tag_mint: HBRUSH,
    br_preview_bg: HBRUSH,
    br_hover: HBRUSH,
    pen_ink_2: HPEN,
    pen_ink_1: HPEN,
    pen_grid: HPEN,
    pen_divider: HPEN,
}

impl ThemeGdi {
    unsafe fn create(dpi: u32) -> Self {
        let s = |d: i32| scale_px(d, dpi);
        let mk_font = |face: PCWSTR, h: i32, weight: i32, family: u32| -> HFONT {
            CreateFontW(
                -h,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET.0 as u32,
                OUT_DEFAULT_PRECIS.0 as u32,
                CLIP_DEFAULT_PRECIS.0 as u32,
                CLEARTYPE_QUALITY.0 as u32,
                DEFAULT_PITCH.0 as u32 | family,
                face,
            )
        };
        let ui = w!("Segoe UI");
        let mono = w!("Consolas");
        Self {
            font_brand: mk_font(ui, s(15), FW_EXTRABOLD.0 as i32, FF_SWISS.0 as u32),
            font_title: mk_font(ui, s(20), FW_BOLD.0 as i32, FF_SWISS.0 as u32),
            font_nav: mk_font(ui, s(13), FW_BOLD.0 as i32, FF_SWISS.0 as u32),
            font_ui: mk_font(ui, s(12), FW_NORMAL.0 as i32, FF_SWISS.0 as u32),
            font_ui_bold: mk_font(ui, s(12), FW_SEMIBOLD.0 as i32, FF_SWISS.0 as u32),
            font_mono: mk_font(mono, s(11), FW_NORMAL.0 as i32, FF_MODERN.0 as u32),
            font_mono_bold: mk_font(mono, s(11), FW_BOLD.0 as i32, FF_MODERN.0 as u32),
            font_tag: mk_font(mono, s(10), FW_BOLD.0 as i32, FF_MODERN.0 as u32),
            br_mint: CreateSolidBrush(COL_MINT_BG),
            br_white: CreateSolidBrush(COL_WHITE),
            br_ink: CreateSolidBrush(COL_INK),
            br_green: CreateSolidBrush(COL_GREEN),
            br_amber: CreateSolidBrush(COL_AMBER),
            br_red: CreateSolidBrush(COL_RED),
            br_muted: CreateSolidBrush(COL_MUTED),
            br_tag_mint: CreateSolidBrush(COL_TAG_MINT),
            br_preview_bg: CreateSolidBrush(COL_PREVIEW_BG),
            br_hover: CreateSolidBrush(COL_HOVER),
            pen_ink_2: CreatePen(PS_SOLID, s(2).max(2), COL_INK),
            pen_ink_1: CreatePen(PS_SOLID, 1, COL_INK),
            pen_grid: CreatePen(PS_SOLID, 1, COL_GRID_LINE),
            pen_divider: CreatePen(PS_SOLID, 1, COL_DIVIDER),
        }
    }

    fn font(&self, slot: FontSlot) -> HFONT {
        match slot {
            FontSlot::Brand => self.font_brand,
            FontSlot::Title => self.font_title,
            FontSlot::Nav => self.font_nav,
            FontSlot::Ui => self.font_ui,
            FontSlot::UiBold => self.font_ui_bold,
            FontSlot::Mono => self.font_mono,
            FontSlot::MonoBold => self.font_mono_bold,
            FontSlot::Tag => self.font_tag,
        }
    }

    fn slot_for(&self, f: HFONT) -> Option<FontSlot> {
        if f.0.is_null() {
            return None;
        }
        [
            (self.font_brand, FontSlot::Brand),
            (self.font_title, FontSlot::Title),
            (self.font_nav, FontSlot::Nav),
            (self.font_ui, FontSlot::Ui),
            (self.font_ui_bold, FontSlot::UiBold),
            (self.font_mono, FontSlot::Mono),
            (self.font_mono_bold, FontSlot::MonoBold),
            (self.font_tag, FontSlot::Tag),
        ]
        .into_iter()
        .find(|(h, _)| *h == f)
        .map(|(_, slot)| slot)
    }

    unsafe fn destroy(self) {
        for f in [
            self.font_brand,
            self.font_title,
            self.font_nav,
            self.font_ui,
            self.font_ui_bold,
            self.font_mono,
            self.font_mono_bold,
            self.font_tag,
        ] {
            if !f.0.is_null() {
                let _ = DeleteObject(f);
            }
        }
        for b in [
            self.br_mint,
            self.br_white,
            self.br_ink,
            self.br_green,
            self.br_amber,
            self.br_red,
            self.br_muted,
            self.br_tag_mint,
            self.br_preview_bg,
            self.br_hover,
        ] {
            if !b.0.is_null() {
                let _ = DeleteObject(b);
            }
        }
        for p in [
            self.pen_ink_2,
            self.pen_ink_1,
            self.pen_grid,
            self.pen_divider,
        ] {
            if !p.0.is_null() {
                let _ = DeleteObject(p);
            }
        }
    }
}

#[derive(Clone, Copy)]
struct SliderData {
    min: i32,
    max: i32,
    val: i32,
    dragging: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct PreviewVisualKey {
    skin: SkinId,
    custom_palette: Option<CustomPalette>,
    head_accessory: HeadAccessory,
    desk_prop: DeskProp,
    keyboard_theme: KeyboardTheme,
    rgb_led_mode: RgbLedMode,
    desk_flip_horizontal: bool,
}

impl PreviewVisualKey {
    fn from_snap(snap: &SettingsSnapshot) -> Self {
        Self {
            skin: snap.cfg.skin,
            custom_palette: snap.active_custom_palette,
            head_accessory: snap.cfg.head_accessory,
            desk_prop: snap.cfg.desk_prop,
            keyboard_theme: snap.cfg.keyboard_theme,
            rgb_led_mode: snap.cfg.rgb_led_mode,
            desk_flip_horizontal: snap.cfg.desk_flip_horizontal,
        }
    }
}

#[derive(Clone, Copy)]
struct SettingsControls {
    hwnd: HWND,
    dpi: u32,
    nav_btns: [HWND; 5],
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
    layout_items: Vec<LayoutItem>,
    theme: ThemeGdi,
    active_page: usize,
    cfg: Config,
    custom_skin_names: Vec<String>,
    active_custom_palette: Option<CustomPalette>,
    is_portable: bool,
    portable_fallback_used: bool,
    today_ymd: String,
    on_command: CommandCallback,
    recording_action: Option<HotkeyAction>,
    hk_status_key: Option<Key>,
    slider_scale: SliderData,
    slider_opacity: SliderData,
    pomo_chart_bgra: Vec<u8>,
    pomo_chart_w: u32,
    pomo_chart_h: u32,
    preview_renderer: Renderer,
    preview_key: Option<PreviewVisualKey>,
    preview_bgra: Vec<u8>,
    preview_w: u32,
    preview_h: u32,
}

thread_local! {
    static SETTINGS: RefCell<Option<SettingsWindowState>> = const { RefCell::new(None) };
    static IS_SYNCING_UI: Cell<bool> = const { Cell::new(false) };
}

static CLASSES_REGISTERED: OnceLock<()> = OnceLock::new();

pub unsafe fn init_common_controls() {
    let icc = INITCOMMONCONTROLSEX {
        dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_BAR_CLASSES | ICC_UPDOWN_CLASS | ICC_STANDARD_CLASSES,
    };
    let _ = InitCommonControlsEx(&icc);
}

unsafe fn ensure_classes(hinst: HINSTANCE) {
    CLASSES_REGISTERED.get_or_init(|| {
        let cursor = LoadCursorW(HINSTANCE::default(), IDC_ARROW).unwrap_or_default();

        let wc_main = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(settings_wnd_proc),
            hInstance: hinst,
            hCursor: cursor,
            lpszClassName: SETTINGS_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc_main);

        let wc_page = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(page_wnd_proc),
            hInstance: hinst,
            hCursor: cursor,
            lpszClassName: PAGE_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc_page);

        let wc_slider = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(slider_wnd_proc),
            hInstance: hinst,
            hCursor: cursor,
            lpszClassName: SLIDER_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc_slider);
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

pub(crate) fn compute_effective_dpi(
    raw_dpi: u32,
    work_w: i32,
    work_h: i32,
    nc_w: i32,
    nc_h: i32,
) -> u32 {
    let raw = raw_dpi.max(96);
    let avail_w = (work_w - 16 - nc_w).max(320);
    let avail_h = (work_h - 16 - nc_h).max(240);
    if scale_px(CLIENT_W_DIP, raw) <= avail_w && scale_px(CLIENT_H_DIP, raw) <= avail_h {
        return raw;
    }
    let dpi_w = ((avail_w as f32 * 96.0) / CLIENT_W_DIP as f32).floor() as u32;
    let dpi_h = ((avail_h as f32 * 96.0) / CLIENT_H_DIP as f32).floor() as u32;
    dpi_w.min(dpi_h).clamp(72, raw)
}

fn slider_val_from_x(x: i32, track_left: i32, track_w: i32, min: i32, max: i32) -> i32 {
    if max <= min || track_w <= 0 {
        return min;
    }
    let rel = (x - track_left).clamp(0, track_w) as f32 / track_w as f32;
    (min as f32 + rel * (max - min) as f32)
        .round()
        .clamp(min as f32, max as f32) as i32
}

fn slider_x_from_val(val: i32, track_left: i32, track_w: i32, min: i32, max: i32) -> i32 {
    if max <= min || track_w <= 0 {
        return track_left;
    }
    let ratio = (val.clamp(min, max) - min) as f32 / (max - min) as f32;
    track_left + (ratio * track_w as f32).round() as i32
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

unsafe fn read_edit_clamped(ed: HWND, min: u32, max: u32, fallback: u32) -> u32 {
    let mut buf = [0u16; 32];
    let len = GetWindowTextW(ed, &mut buf).max(0) as usize;
    let text = String::from_utf16_lossy(&buf[..len]);
    text.trim()
        .parse::<u32>()
        .unwrap_or(fallback)
        .clamp(min, max)
}

unsafe fn sync_edit_and_updown(ed: HWND, ud: HWND, val: u32) {
    IS_SYNCING_UI.with(|flag| flag.set(true));
    set_text(ed, &val.to_string());
    SendMessageW(ud, UDM_SETPOS32, WPARAM(0), LPARAM(val as isize));
    IS_SYNCING_UI.with(|flag| flag.set(false));
}

unsafe fn draw_text_str(hdc: HDC, text: &str, rc: &mut RECT, flags: u32) {
    let mut w: Vec<u16> = text.encode_utf16().collect();
    if !w.is_empty() {
        let _ = DrawTextW(
            hdc,
            &mut w,
            rc,
            windows::Win32::Graphics::Gdi::DRAW_TEXT_FORMAT(flags | DT_NOPREFIX.0),
        );
    }
}

unsafe fn draw_neo_box(
    hdc: HDC,
    rc: RECT,
    fill: HBRUSH,
    shadow_br: HBRUSH,
    border_px: i32,
    shadow_px: i32,
) {
    if shadow_px > 0 {
        let sh = RECT {
            left: rc.left + shadow_px,
            top: rc.top + shadow_px,
            right: rc.right + shadow_px,
            bottom: rc.bottom + shadow_px,
        };
        let _ = FillRect(hdc, &sh, shadow_br);
    }
    let _ = FillRect(hdc, &rc, fill);
    draw_thick_border(hdc, rc, shadow_br, border_px);
}

unsafe fn draw_thick_border(hdc: HDC, rc: RECT, br: HBRUSH, t: i32) {
    if t <= 0 {
        return;
    }
    if t == 1 {
        let _ = FrameRect(hdc, &rc, br);
        return;
    }
    let top = RECT {
        left: rc.left,
        top: rc.top,
        right: rc.right,
        bottom: rc.top + t,
    };
    let bot = RECT {
        left: rc.left,
        top: (rc.bottom - t).max(rc.top),
        right: rc.right,
        bottom: rc.bottom,
    };
    let left = RECT {
        left: rc.left,
        top: rc.top,
        right: rc.left + t,
        bottom: rc.bottom,
    };
    let right = RECT {
        left: (rc.right - t).max(rc.left),
        top: rc.top,
        right: rc.right,
        bottom: rc.bottom,
    };
    let _ = FillRect(hdc, &top, br);
    let _ = FillRect(hdc, &bot, br);
    let _ = FillRect(hdc, &left, br);
    let _ = FillRect(hdc, &right, br);
}

unsafe fn draw_card_with_tab(
    hdc: HDC,
    dpi: u32,
    theme: ThemeGdi,
    card_rc: RECT,
    tab_label: &str,
    tab_brush: HBRUSH,
    tab_text_col: COLORREF,
) {
    let s = |d: i32| scale_px(d, dpi);
    let bw = s(2).max(2);
    let sh = s(3).max(2);
    draw_neo_box(hdc, card_rc, theme.br_white, theme.br_ink, bw, sh);

    let tab_h = s(18);
    let tab_w = s(14) + (tab_label.chars().count() as i32) * s(7);
    let tab_rc = RECT {
        left: card_rc.left + s(10),
        top: card_rc.top - s(10),
        right: (card_rc.left + s(10) + tab_w).min(card_rc.right - s(12)),
        bottom: card_rc.top - s(10) + tab_h,
    };
    let _ = FillRect(hdc, &tab_rc, tab_brush);
    draw_thick_border(hdc, tab_rc, theme.br_ink, bw);

    let prev_font = SelectObject(hdc, theme.font_tag);
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, tab_text_col);
    let mut tr = tab_rc;
    draw_text_str(
        hdc,
        tab_label,
        &mut tr,
        DT_CENTER.0 | DT_VCENTER.0 | DT_SINGLELINE.0 | DT_END_ELLIPSIS.0,
    );
    let _ = SelectObject(hdc, prev_font);
}

unsafe fn frame_child_control(
    hdc: HDC,
    parent: HWND,
    ctrl: HWND,
    dpi: u32,
    theme: ThemeGdi,
    extra_right: i32,
) {
    if ctrl.0.is_null() || !IsWindow(ctrl).as_bool() {
        return;
    }
    let mut r = RECT::default();
    if GetWindowRect(ctrl, &mut r).is_err() {
        return;
    }
    let mut pts = [
        POINT {
            x: r.left,
            y: r.top,
        },
        POINT {
            x: r.right,
            y: r.bottom,
        },
    ];
    let _ = MapWindowPoints(HWND::default(), parent, &mut pts);
    let bw = scale_px(2, dpi).max(2);
    let outer = RECT {
        left: pts[0].x - bw,
        top: pts[0].y - bw,
        right: pts[1].x + extra_right + bw,
        bottom: pts[1].y + bw,
    };
    draw_thick_border(hdc, outer, theme.br_ink, bw);
}

unsafe fn draw_pill(
    hdc: HDC,
    dpi: u32,
    theme: ThemeGdi,
    pos: (i32, i32),
    text: &str,
    fill: HBRUSH,
    text_col: COLORREF,
) -> i32 {
    let s = |d: i32| scale_px(d, dpi);
    let w = s(16) + (text.chars().count() as i32) * s(7);
    let h = s(22);
    let rc = RECT {
        left: pos.0,
        top: pos.1,
        right: pos.0 + w,
        bottom: pos.1 + h,
    };
    let _ = FillRect(hdc, &rc, fill);
    draw_thick_border(hdc, rc, theme.br_ink, s(2).max(2));
    let prev = SelectObject(hdc, theme.font_tag);
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, text_col);
    let mut tr = rc;
    draw_text_str(
        hdc,
        text,
        &mut tr,
        DT_CENTER.0 | DT_VCENTER.0 | DT_SINGLELINE.0,
    );
    let _ = SelectObject(hdc, prev);
    w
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

unsafe fn render_cat_preview_bgra(
    renderer: &mut Renderer,
    snap: &SettingsSnapshot,
) -> (Vec<u8>, u32, u32) {
    let pose = Pose {
        eye_open: 1.0,
        ..Default::default()
    };
    let opts = DeskRenderOpts {
        show_key_popups: false,
        show_kpm_badge: false,
        kpm: 0,
        rgb_phase: 0.7,
        keyboard_theme: snap.cfg.keyboard_theme,
        rgb_led_mode: snap.cfg.rgb_led_mode,
        desk_flip_horizontal: snap.cfg.desk_flip_horizontal,
        head_accessory: snap.cfg.head_accessory,
        desk_prop: snap.cfg.desk_prop,
        custom_palette: snap.active_custom_palette,
        pomodoro_hud: None,
    };
    let Some(pm) = renderer.render_desk_with_popups(
        &pose,
        &[],
        snap.cfg.skin,
        true,
        BubbleKind::None,
        0.0,
        1.0,
        &opts,
    ) else {
        return (Vec::new(), 0, 0);
    };
    let w = pm.width();
    let h = pm.height();
    let src = pm.data();
    let mut out = vec![0u8; (w as usize) * (h as usize) * 4];
    let bg_r: u32 = 0xE8;
    let bg_g: u32 = 0xF4;
    let bg_b: u32 = 0xEA;
    for (dst_px, src_px) in out
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(src.as_chunks::<4>().0.iter())
    {
        let a = src_px[3] as u32;
        let inv = 255 - a;
        let r = (src_px[0] as u32 + (bg_r * inv + 127) / 255).min(255) as u8;
        let g = (src_px[1] as u32 + (bg_g * inv + 127) / 255).min(255) as u8;
        let b = (src_px[2] as u32 + (bg_b * inv + 127) / 255).min(255) as u8;
        dst_px[0] = b;
        dst_px[1] = g;
        dst_px[2] = r;
        dst_px[3] = 255;
    }
    (out, w, h)
}

unsafe fn tint_titlebar(hwnd: HWND) {
    // DWMWA_CAPTION_COLOR = 35, DWMWA_TEXT_COLOR = 36 (Windows 11 22H2+)
    let cap_col: u32 = COL_MINT_BG.0;
    let txt_col: u32 = COL_INK.0;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWINDOWATTRIBUTE(35),
        (&cap_col as *const u32).cast(),
        std::mem::size_of::<u32>() as u32,
    );
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWINDOWATTRIBUTE(36),
        (&txt_col as *const u32).cast(),
        std::mem::size_of::<u32>() as u32,
    );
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

    let raw_dpi = if !owner_hint.0.is_null() && IsWindow(owner_hint).as_bool() {
        GetDpiForWindow(owner_hint).max(96)
    } else {
        96
    };
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    let mut nc_rect = RECT::default();
    let _ = AdjustWindowRectExForDpi(&mut nc_rect, style, false, Default::default(), raw_dpi);
    let nc_w = nc_rect.right - nc_rect.left;
    let nc_h = nc_rect.bottom - nc_rect.top;

    let mon = MonitorFromWindow(owner_hint, MONITOR_DEFAULTTONEAREST);
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let mut work_area = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    if GetMonitorInfoW(mon, &mut mi).as_bool() {
        work_area = mi.rcWork;
    }

    let dpi = compute_effective_dpi(
        raw_dpi,
        work_area.right - work_area.left,
        work_area.bottom - work_area.top,
        nc_w,
        nc_h,
    );
    let client_w = scale_px(CLIENT_W_DIP, dpi);
    let client_h = scale_px(CLIENT_H_DIP, dpi);
    let win_w = client_w + nc_w;
    let win_h = client_h + nc_h;

    let (mut pos_x, mut pos_y) = {
        let mut r = RECT::default();
        if !owner_hint.0.is_null() && GetWindowRect(owner_hint, &mut r).is_ok() {
            (
                r.left - win_w - scale_px(12, dpi),
                r.top - scale_px(40, dpi),
            )
        } else {
            (100, 80)
        }
    };
    if pos_x < work_area.left {
        pos_x = work_area.left + scale_px(24, dpi);
    }
    if pos_x + win_w > work_area.right {
        pos_x = (work_area.right - win_w - scale_px(16, dpi)).max(work_area.left);
    }
    pos_y = pos_y.clamp(
        work_area.top + scale_px(16, dpi),
        (work_area.bottom - win_h).max(work_area.top),
    );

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

    tint_titlebar(hwnd);

    let real_raw_dpi = GetDpiForWindow(hwnd).max(96);
    let mut real_nc = RECT::default();
    let _ = AdjustWindowRectExForDpi(&mut real_nc, style, false, Default::default(), real_raw_dpi);
    let hwnd_mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
    let mut hwnd_mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(hwnd_mon, &mut hwnd_mi).as_bool() {
        work_area = hwnd_mi.rcWork;
    }
    let real_dpi = compute_effective_dpi(
        real_raw_dpi,
        work_area.right - work_area.left,
        work_area.bottom - work_area.top,
        real_nc.right - real_nc.left,
        real_nc.bottom - real_nc.top,
    );
    let client_w = scale_px(CLIENT_W_DIP, real_dpi);
    let client_h = scale_px(CLIENT_H_DIP, real_dpi);
    if real_dpi != dpi || real_raw_dpi != raw_dpi {
        let rw = client_w + (real_nc.right - real_nc.left);
        let rh = client_h + (real_nc.bottom - real_nc.top);
        let _ = SetWindowPos(
            hwnd,
            HWND::default(),
            0,
            0,
            rw,
            rh,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    let theme = ThemeGdi::create(real_dpi);
    let s = |d: i32| scale_px(d, real_dpi);
    let font_ui = theme.font_ui;
    let font_mono = theme.font_mono;

    // Sidebar navigation buttons
    let mut nav_btns = [HWND::default(); 5];
    let nav_x = s(14);
    let nav_w = s(SIDEBAR_W_DIP - 28);
    let nav_h = s(40);
    let mut nav_y = s(98);
    for (i, slot) in nav_btns.iter_mut().enumerate() {
        *slot = create_ctrl(
            hwnd,
            hinst,
            theme.font_nav,
            w!("BUTTON"),
            "",
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
            Default::default(),
            ID_NAV_BASE + i as i32,
            nav_x,
            nav_y,
            nav_w,
            nav_h,
        );
        nav_y += nav_h + s(10);
    }

    // Header Close button
    let btn_close = create_ctrl(
        hwnd,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        t(snap.cfg.lang, Key::SettingsClose),
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_CLOSE,
        client_w - s(14) - s(96),
        s(14),
        s(96),
        s(36),
    );

    // 5 middle pages
    let page_x = s(SIDEBAR_W_DIP);
    let page_y = s(HEADER_H_DIP);
    let pw = s(MID_W_DIP);
    let ph = client_h - page_y;

    let mut pages = [HWND::default(); 5];
    for (i, slot) in pages.iter_mut().enumerate() {
        let vis = if i == 0 { WS_VISIBLE } else { WINDOW_STYLE(0) };
        *slot = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            PAGE_CLASS,
            PCWSTR::null(),
            WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS | vis,
            page_x,
            page_y,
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

    let card_x = s(14);
    let card_w = pw - s(28);
    let lbl_x = card_x + s(14);
    let lbl_w = s(134);
    let ctrl_x = lbl_x + lbl_w + s(8);
    let ctrl_w = card_x + card_w - s(14) - ctrl_x;
    let cb_drop_h = s(180);

    // --- Page 0: General ---
    let p0 = pages[0];
    // Card 1: DISPLAY (y=14, h=118)
    let mut y = s(28);
    let lbl_lang = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        y + s(3),
        lbl_w,
        s(18),
    );
    let cb_lang = create_ctrl(
        p0,
        hinst,
        font_ui,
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
    y += s(32);

    let lbl_scale = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        y + s(3),
        lbl_w,
        s(18),
    );
    let tb_scale = create_ctrl(
        p0,
        hinst,
        font_ui,
        SLIDER_CLASS,
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP,
        Default::default(),
        ID_TB_SCALE,
        ctrl_x,
        y,
        ctrl_w - s(52),
        s(24),
    );
    let lbl_scale_val = create_ctrl(
        p0,
        hinst,
        theme.font_mono_bold,
        w!("STATIC"),
        "100%",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        ctrl_x + ctrl_w - s(46),
        y + s(4),
        s(46),
        s(18),
    );
    y += s(30);

    let lbl_opacity = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        y + s(3),
        lbl_w,
        s(18),
    );
    let tb_opacity = create_ctrl(
        p0,
        hinst,
        font_ui,
        SLIDER_CLASS,
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP,
        Default::default(),
        ID_TB_OPACITY,
        ctrl_x,
        y,
        ctrl_w - s(52),
        s(24),
    );
    let lbl_opacity_val = create_ctrl(
        p0,
        hinst,
        theme.font_mono_bold,
        w!("STATIC"),
        "100%",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        ctrl_x + ctrl_w - s(46),
        y + s(4),
        s(46),
        s(18),
    );

    // Card 2: IDLE & SYSTEM (y=146, h=172)
    y = s(160);
    let lbl_idle = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        y + s(3),
        lbl_w,
        s(18),
    );
    let cb_idle = create_ctrl(
        p0,
        hinst,
        font_ui,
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
    y += s(30);

    let lbl_idle_mode = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        y + s(3),
        lbl_w,
        s(18),
    );
    let cb_idle_mode = create_ctrl(
        p0,
        hinst,
        font_ui,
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
    y += s(30);

    let lbl_roam_zone = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        y + s(3),
        lbl_w,
        s(18),
    );
    let cb_roam_zone = create_ctrl(
        p0,
        hinst,
        font_ui,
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
    y += s(34);

    let half_w = (card_w - s(32)) / 2;
    let col2_x = lbl_x + half_w + s(4);
    let chk_autohide = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_AUTOHIDE,
        lbl_x,
        y,
        half_w,
        s(24),
    );
    let chk_clickthrough = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_CLICKTHROUGH,
        col2_x,
        y,
        half_w,
        s(24),
    );
    y += s(26);
    let chk_launch_login = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_LAUNCH_LOGIN,
        lbl_x,
        y,
        half_w,
        s(24),
    );
    let chk_auto_update = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_AUTO_UPDATE,
        col2_x,
        y,
        half_w,
        s(24),
    );

    // Card 3: LIVING PET (y=332, h=198)
    y = s(348);
    let full_chk_w = card_w - s(28);
    let chk_window_perch = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_WINDOW_PERCH,
        lbl_x,
        y,
        full_chk_w,
        s(24),
    );
    y += s(26);
    let chk_petting = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_PETTING,
        lbl_x,
        y,
        full_chk_w,
        s(24),
    );
    y += s(26);
    let chk_petting_sound = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_PETTING_SOUND,
        lbl_x + s(18),
        y,
        full_chk_w - s(18),
        s(24),
    );
    y += s(26);
    let chk_daily_rhythm = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_DAILY_RHYTHM,
        lbl_x,
        y,
        full_chk_w,
        s(24),
    );
    y += s(26);
    let chk_gentle_nudge = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_GENTLE_NUDGE,
        lbl_x,
        y,
        full_chk_w,
        s(24),
    );
    y += s(28);
    let ud_w_nudge = s(84);
    let lbl_gentle_nudge_mins = create_ctrl(
        p0,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x + s(18),
        y + s(3),
        lbl_w - s(18),
        s(18),
    );
    let ed_gentle_nudge_mins = create_ctrl(
        p0,
        hinst,
        font_mono,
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
        font_mono,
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

    // --- Page 1: Appearance ---
    let p1 = pages[1];
    // Card 1: CAT & DESK (y=14, h=174)
    let mut y1 = s(28);
    let lbl_skin = create_ctrl(
        p1,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        y1 + s(3),
        lbl_w,
        s(18),
    );
    let cb_skin = create_ctrl(
        p1,
        hinst,
        font_ui,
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
    y1 += s(30);

    let lbl_acc = create_ctrl(
        p1,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        y1 + s(3),
        lbl_w,
        s(18),
    );
    let cb_acc = create_ctrl(
        p1,
        hinst,
        font_ui,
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
    y1 += s(30);

    let lbl_prop = create_ctrl(
        p1,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        y1 + s(3),
        lbl_w,
        s(18),
    );
    let cb_prop = create_ctrl(
        p1,
        hinst,
        font_ui,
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
    y1 += s(30);

    let lbl_kb_theme = create_ctrl(
        p1,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        y1 + s(3),
        lbl_w,
        s(18),
    );
    let cb_kb_theme = create_ctrl(
        p1,
        hinst,
        font_ui,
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
    y1 += s(30);

    let lbl_rgb_led = create_ctrl(
        p1,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        y1 + s(3),
        lbl_w,
        s(18),
    );
    let cb_rgb_led = create_ctrl(
        p1,
        hinst,
        font_ui,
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

    // Card 2: EFFECTS & TURBO (y=202, h=174)
    y1 = s(218);
    let chk_key_popups = create_ctrl(
        p1,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_KEY_POPUPS,
        lbl_x,
        y1,
        full_chk_w,
        s(24),
    );
    y1 += s(26);
    let chk_kpm_badge = create_ctrl(
        p1,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_KPM_BADGE,
        lbl_x,
        y1,
        full_chk_w,
        s(24),
    );
    y1 += s(26);
    let chk_desk_flip = create_ctrl(
        p1,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_DESK_FLIP,
        lbl_x,
        y1,
        full_chk_w,
        s(24),
    );
    y1 += s(26);
    let chk_turbo_typing = create_ctrl(
        p1,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_TURBO_TYPING,
        lbl_x,
        y1,
        full_chk_w,
        s(24),
    );
    y1 += s(30);
    let ud_w_tab1 = s(92);
    let lbl_turbo_kpm = create_ctrl(
        p1,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        y1 + s(3),
        lbl_w,
        s(18),
    );
    let ed_turbo_kpm = create_ctrl(
        p1,
        hinst,
        font_mono,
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
        font_mono,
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

    // Card 3: CUSTOM SKINS (y=390, h=78)
    let btn_y1 = s(414);
    let btn_w = (card_w - s(44)) / 3;
    let btn_open_skins = create_ctrl(
        p1,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_OPEN_SKINS,
        lbl_x,
        btn_y1,
        btn_w,
        s(34),
    );
    let btn_create_template = create_ctrl(
        p1,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_CREATE_TEMPLATE,
        lbl_x + btn_w + s(8),
        btn_y1,
        btn_w,
        s(34),
    );
    let btn_reload_skins = create_ctrl(
        p1,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_RELOAD_SKINS,
        lbl_x + (btn_w + s(8)) * 2,
        btn_y1,
        btn_w,
        s(34),
    );

    // --- Page 2: Audio Sync ---
    let p2 = pages[2];
    // Card 1: SYNC MODE (y=14, h=136)
    let rad_audio_off = create_ctrl(
        p2,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_RAD_AUDIO_OFF,
        lbl_x,
        s(32),
        full_chk_w,
        s(30),
    );
    let rad_audio_media = create_ctrl(
        p2,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_RAD_AUDIO_MEDIA,
        lbl_x,
        s(68),
        full_chk_w,
        s(30),
    );
    let rad_audio_any = create_ctrl(
        p2,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_RAD_AUDIO_ANY,
        lbl_x,
        s(104),
        full_chk_w,
        s(30),
    );

    // Card 2: BEAT & SOUND (y=164, h=150)
    let chk_beat_visuals = create_ctrl(
        p2,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_BEAT_VISUALS,
        lbl_x,
        s(182),
        full_chk_w,
        s(24),
    );
    let lbl_beat_sens = create_ctrl(
        p2,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        s(219),
        lbl_w,
        s(18),
    );
    let cb_beat_sens = create_ctrl(
        p2,
        hinst,
        font_ui,
        w!("COMBOBOX"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        Default::default(),
        ID_CB_BEAT_SENS,
        ctrl_x,
        s(216),
        ctrl_w,
        cb_drop_h,
    );
    let chk_mute_all_sounds = create_ctrl(
        p2,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_MUTE_ALL_SOUNDS,
        lbl_x,
        s(262),
        full_chk_w,
        s(28),
    );

    // --- Page 3: Pomodoro ---
    let p3 = pages[3];
    // Card 1: TIMER CONFIG (y=14, h=222)
    let lbl_pomo_preset = create_ctrl(
        p3,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        s(33),
        lbl_w,
        s(18),
    );
    let cb_pomo_preset = create_ctrl(
        p3,
        hinst,
        font_ui,
        w!("COMBOBOX"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        Default::default(),
        ID_CB_POMO_PRESET,
        ctrl_x,
        s(30),
        ctrl_w,
        cb_drop_h,
    );

    let spin_lbl_w = s(112);
    let spin_ed_w = s(58);
    let spin_ud_w = s(18);
    let col_r_x = lbl_x + s(198);
    let make_spin_cell =
        |cx: i32, cy: i32, ed_id: i32, ud_id: i32, min: i32, max: i32| -> (HWND, HWND, HWND) {
            let lbl = create_ctrl(
                p3,
                hinst,
                font_ui,
                w!("STATIC"),
                "",
                WS_CHILD | WS_VISIBLE,
                Default::default(),
                0,
                cx,
                cy + s(3),
                spin_lbl_w,
                s(18),
            );
            let ed_x = cx + spin_lbl_w + s(4);
            let ed = create_ctrl(
                p3,
                hinst,
                font_mono,
                w!("EDIT"),
                "",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_BORDER | WINDOW_STYLE(ES_NUMBER as u32),
                Default::default(),
                ed_id,
                ed_x,
                cy,
                spin_ed_w,
                s(22),
            );
            let ud = create_ctrl(
                p3,
                hinst,
                font_mono,
                UPDOWN_CLASSW,
                "",
                WS_CHILD
                    | WS_VISIBLE
                    | WINDOW_STYLE(UDS_SETBUDDYINT | UDS_ALIGNRIGHT | UDS_ARROWKEYS),
                Default::default(),
                ud_id,
                ed_x + spin_ed_w,
                cy,
                spin_ud_w,
                s(22),
            );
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
        make_spin_cell(lbl_x, s(68), ID_ED_POMO_FOCUS, ID_UD_POMO_FOCUS, 1, 120);
    let (lbl_pomo_short, ed_pomo_short, ud_pomo_short) =
        make_spin_cell(col_r_x, s(68), ID_ED_POMO_SHORT, ID_UD_POMO_SHORT, 1, 60);
    let (lbl_pomo_long, ed_pomo_long, ud_pomo_long) =
        make_spin_cell(lbl_x, s(106), ID_ED_POMO_LONG, ID_UD_POMO_LONG, 1, 90);
    let (lbl_pomo_sessions, ed_pomo_sessions, ud_pomo_sessions) = make_spin_cell(
        col_r_x,
        s(106),
        ID_ED_POMO_SESSIONS,
        ID_UD_POMO_SESSIONS,
        1,
        12,
    );

    let chk_pomo_autorepeat = create_ctrl(
        p3,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_POMO_AUTOREPEAT,
        lbl_x,
        s(152),
        full_chk_w,
        s(24),
    );
    let chk_pomo_sound = create_ctrl(
        p3,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_POMO_SOUND,
        lbl_x,
        s(182),
        full_chk_w,
        s(24),
    );

    // Card 2: 7-DAY LEDGER (y=250, h=278)
    let lbl_pomo_stats = create_ctrl(
        p3,
        hinst,
        theme.font_mono_bold,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        s(270),
        full_chk_w,
        s(18),
    );
    let lbl_pomo_streak = create_ctrl(
        p3,
        hinst,
        theme.font_mono,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        s(292),
        full_chk_w,
        s(18),
    );
    let lbl_pomo_chart = create_ctrl(
        p3,
        hinst,
        theme.font_ui_bold,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        s(320),
        full_chk_w,
        s(18),
    );
    // SS_OWNERDRAW = 0x000D
    let ctrl_pomo_chart = create_ctrl(
        p3,
        hinst,
        font_ui,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE | WINDOW_STYLE(0x000D),
        Default::default(),
        ID_POMO_CHART,
        lbl_x,
        s(344),
        full_chk_w,
        s(164),
    );

    // --- Page 4: Hotkeys ---
    let p4 = pages[4];
    // Card 1: GLOBAL SHORTCUTS (y=14, h=312)
    let mut y4 = s(32);
    let hk_lbl_w = s(114);
    let hk_ed_x = lbl_x + hk_lbl_w + s(6);
    let hk_ed_w = s(144);
    let hk_rec_x = hk_ed_x + hk_ed_w + s(8);
    let hk_rec_w = s(70);
    let hk_clr_x = hk_rec_x + hk_rec_w + s(6);
    let hk_clr_w = s(44);

    let mut lbl_hk = [HWND::default(); 4];
    let mut ed_hk = [HWND::default(); 4];
    let mut btn_hk_rec = [HWND::default(); 4];
    let mut btn_hk_clr = [HWND::default(); 4];
    for i in 0..4 {
        lbl_hk[i] = create_ctrl(
            p4,
            hinst,
            font_ui,
            w!("STATIC"),
            "",
            WS_CHILD | WS_VISIBLE,
            Default::default(),
            0,
            lbl_x,
            y4 - s(2),
            hk_lbl_w,
            s(32),
        );
        ed_hk[i] = create_ctrl(
            p4,
            hinst,
            font_mono,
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
            theme.font_ui_bold,
            w!("BUTTON"),
            "",
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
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
            theme.font_ui_bold,
            w!("BUTTON"),
            "",
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
            Default::default(),
            ID_BTN_HK_CLR_BASE + i as i32,
            hk_clr_x,
            y4,
            hk_clr_w,
            s(24),
        );
        y4 += s(42);
    }

    y4 += s(10);
    let btn_hk_reset = create_ctrl(
        p4,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_HK_RESET,
        lbl_x,
        y4,
        s(146),
        s(32),
    );
    y4 += s(44);
    let lbl_hk_status = create_ctrl(
        p4,
        hinst,
        theme.font_mono_bold,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        y4,
        full_chk_w,
        s(40),
    );

    let controls = SettingsControls {
        hwnd,
        dpi: real_dpi,
        nav_btns,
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

    let scale_pct = (snap.cfg.scale * 100.0).round().clamp(60.0, 150.0) as i32;
    let op_pct = (snap.cfg.opacity * 100.0).round().clamp(40.0, 100.0) as i32;

    let mut layout_items = Vec::with_capacity(96);
    let mut capture = |ctrl: HWND, parent: HWND, is_combo: bool, buddy_ed: Option<HWND>| {
        if ctrl.0.is_null() {
            return;
        }
        let mut rc = RECT::default();
        if GetWindowRect(ctrl, &mut rc).is_ok() {
            let mut pts = [
                POINT {
                    x: rc.left,
                    y: rc.top,
                },
                POINT {
                    x: rc.right,
                    y: rc.bottom,
                },
            ];
            let _ = MapWindowPoints(HWND::default(), parent, &mut pts);
            let f = HFONT(SendMessageW(ctrl, WM_GETFONT, WPARAM(0), LPARAM(0)).0 as *mut _);
            let inv = 96.0 / real_dpi as f32;
            layout_items.push(LayoutItem {
                hwnd: ctrl,
                x_dip: pts[0].x as f32 * inv,
                y_dip: pts[0].y as f32 * inv,
                w_dip: (pts[1].x - pts[0].x) as f32 * inv,
                h_dip: (pts[1].y - pts[0].y) as f32 * inv,
                font: theme.slot_for(f),
                is_combo,
                buddy_ed,
            });
        }
    };
    for btn in controls.nav_btns {
        capture(btn, hwnd, false, None);
    }
    capture(controls.btn_close, hwnd, false, None);
    for page in controls.pages {
        capture(page, hwnd, false, None);
    }
    for (ctrl, is_combo, buddy_ed) in [
        (controls.lbl_lang, false, None),
        (controls.cb_lang, true, None),
        (controls.lbl_scale, false, None),
        (controls.tb_scale, false, None),
        (controls.lbl_scale_val, false, None),
        (controls.lbl_opacity, false, None),
        (controls.tb_opacity, false, None),
        (controls.lbl_opacity_val, false, None),
        (controls.lbl_idle, false, None),
        (controls.cb_idle, true, None),
        (controls.lbl_idle_mode, false, None),
        (controls.cb_idle_mode, true, None),
        (controls.lbl_roam_zone, false, None),
        (controls.cb_roam_zone, true, None),
        (controls.chk_autohide, false, None),
        (controls.chk_clickthrough, false, None),
        (controls.chk_launch_login, false, None),
        (controls.chk_auto_update, false, None),
        (controls.chk_window_perch, false, None),
        (controls.chk_petting, false, None),
        (controls.chk_petting_sound, false, None),
        (controls.chk_daily_rhythm, false, None),
        (controls.chk_gentle_nudge, false, None),
        (controls.lbl_gentle_nudge_mins, false, None),
        (controls.ed_gentle_nudge_mins, false, None),
        (
            controls.ud_gentle_nudge_mins,
            false,
            Some(controls.ed_gentle_nudge_mins),
        ),
    ] {
        capture(ctrl, pages[0], is_combo, buddy_ed);
    }
    for (ctrl, is_combo, buddy_ed) in [
        (controls.lbl_skin, false, None),
        (controls.cb_skin, true, None),
        (controls.lbl_acc, false, None),
        (controls.cb_acc, true, None),
        (controls.lbl_prop, false, None),
        (controls.cb_prop, true, None),
        (controls.lbl_kb_theme, false, None),
        (controls.cb_kb_theme, true, None),
        (controls.lbl_rgb_led, false, None),
        (controls.cb_rgb_led, true, None),
        (controls.chk_key_popups, false, None),
        (controls.chk_kpm_badge, false, None),
        (controls.chk_desk_flip, false, None),
        (controls.chk_turbo_typing, false, None),
        (controls.lbl_turbo_kpm, false, None),
        (controls.ed_turbo_kpm, false, None),
        (controls.ud_turbo_kpm, false, Some(controls.ed_turbo_kpm)),
        (controls.btn_open_skins, false, None),
        (controls.btn_create_template, false, None),
        (controls.btn_reload_skins, false, None),
    ] {
        capture(ctrl, pages[1], is_combo, buddy_ed);
    }
    for (ctrl, is_combo) in [
        (controls.rad_audio_off, false),
        (controls.rad_audio_media, false),
        (controls.rad_audio_any, false),
        (controls.chk_beat_visuals, false),
        (controls.lbl_beat_sens, false),
        (controls.cb_beat_sens, true),
        (controls.chk_mute_all_sounds, false),
    ] {
        capture(ctrl, pages[2], is_combo, None);
    }
    for (ctrl, is_combo, buddy_ed) in [
        (controls.lbl_pomo_preset, false, None),
        (controls.cb_pomo_preset, true, None),
        (controls.lbl_pomo_focus, false, None),
        (controls.ed_pomo_focus, false, None),
        (controls.ud_pomo_focus, false, Some(controls.ed_pomo_focus)),
        (controls.lbl_pomo_short, false, None),
        (controls.ed_pomo_short, false, None),
        (controls.ud_pomo_short, false, Some(controls.ed_pomo_short)),
        (controls.lbl_pomo_long, false, None),
        (controls.ed_pomo_long, false, None),
        (controls.ud_pomo_long, false, Some(controls.ed_pomo_long)),
        (controls.lbl_pomo_sessions, false, None),
        (controls.ed_pomo_sessions, false, None),
        (
            controls.ud_pomo_sessions,
            false,
            Some(controls.ed_pomo_sessions),
        ),
        (controls.chk_pomo_autorepeat, false, None),
        (controls.chk_pomo_sound, false, None),
        (controls.lbl_pomo_stats, false, None),
        (controls.lbl_pomo_streak, false, None),
        (controls.lbl_pomo_chart, false, None),
        (controls.ctrl_pomo_chart, false, None),
    ] {
        capture(ctrl, pages[3], is_combo, buddy_ed);
    }
    for i in 0..4 {
        capture(controls.lbl_hk[i], pages[4], false, None);
        capture(controls.ed_hk[i], pages[4], false, None);
        capture(controls.btn_hk_rec[i], pages[4], false, None);
        capture(controls.btn_hk_clr[i], pages[4], false, None);
    }
    capture(controls.btn_hk_reset, pages[4], false, None);
    capture(controls.lbl_hk_status, pages[4], false, None);

    SETTINGS.with(|cell| {
        *cell.borrow_mut() = Some(SettingsWindowState {
            controls,
            layout_items,
            theme,
            active_page: 0,
            cfg: snap.cfg.clone(),
            custom_skin_names: snap.custom_skin_names.clone(),
            active_custom_palette: snap.active_custom_palette,
            is_portable: snap.is_portable,
            portable_fallback_used: snap.portable_fallback_used,
            today_ymd: snap.today_ymd.clone(),
            on_command,
            recording_action: None,
            hk_status_key: None,
            slider_scale: SliderData {
                min: 60,
                max: 150,
                val: scale_pct,
                dragging: false,
            },
            slider_opacity: SliderData {
                min: 40,
                max: 100,
                val: op_pct,
                dragging: false,
            },
            pomo_chart_bgra: Vec::new(),
            pomo_chart_w: 0,
            pomo_chart_h: 0,
            preview_renderer: Renderer::new(),
            preview_key: None,
            preview_bgra: Vec::new(),
            preview_w: 0,
            preview_h: 0,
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
        Some((state.controls.lbl_hk_status, state.cfg.lang))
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
        let ui = SETTINGS.with(|cell| {
            let Ok(mut guard) = cell.try_borrow_mut() else {
                return None;
            };
            let s = guard.as_mut()?;
            s.recording_action = None;
            s.hk_status_key = None;
            Some((s.controls, s.cfg.lang))
        });
        if let Some((c, lang)) = ui {
            for btn in c.btn_hk_rec {
                set_text(btn, t(lang, Key::HotkeyRecord));
                let _ = InvalidateRect(btn, None, false);
            }
            set_text(c.lbl_hk_status, "");
        }
        on_command(AppCommand::ResumeHotkeys);
        return true;
    }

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
        Some((s.controls, s.cfg.lang))
    });
    if let Some((c, lang)) = ui {
        for btn in c.btn_hk_rec {
            set_text(btn, t(lang, Key::HotkeyRecord));
            let _ = InvalidateRect(btn, None, false);
        }
        set_text(c.lbl_hk_status, "");
    }
    on_command(AppCommand::ResumeHotkeys);
    on_command(AppCommand::SetHotkey(action, Some(binding)));
    true
}

pub unsafe fn sync_from_snapshot(snap: &SettingsSnapshot) {
    let preview_key = PreviewVisualKey::from_snap(snap);
    let info = SETTINGS.with(|cell| {
        let Ok(mut guard) = cell.try_borrow_mut() else {
            return None;
        };
        let state = guard.as_mut()?;
        if state.controls.hwnd.0.is_null() || !IsWindow(state.controls.hwnd).as_bool() {
            return None;
        }
        let custom_reloaded = state.custom_skin_names != snap.custom_skin_names;
        state.cfg = snap.cfg.clone();
        state.custom_skin_names = snap.custom_skin_names.clone();
        state.active_custom_palette = snap.active_custom_palette;
        state.is_portable = snap.is_portable;
        state.portable_fallback_used = snap.portable_fallback_used;
        state.today_ymd = snap.today_ymd.clone();

        if custom_reloaded {
            state.preview_renderer.invalidate_atlas_cache();
            state.preview_key = None;
        }
        if state.preview_key != Some(preview_key) {
            let (bgra, pw, ph) = render_cat_preview_bgra(&mut state.preview_renderer, snap);
            state.preview_bgra = bgra;
            state.preview_w = pw;
            state.preview_h = ph;
            state.preview_key = Some(preview_key);
        }

        let scale_pct = (snap.cfg.scale * 100.0).round().clamp(60.0, 150.0) as i32;
        if !state.slider_scale.dragging {
            state.slider_scale.val = scale_pct;
        }
        let op_pct = (snap.cfg.opacity * 100.0).round().clamp(40.0, 100.0) as i32;
        if !state.slider_opacity.dragging {
            state.slider_opacity.val = op_pct;
        }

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

    // Sidebar nav buttons
    let nav_keys = [
        Key::TabGeneral,
        Key::TabAppearance,
        Key::TabAudio,
        Key::TabPomodoro,
        Key::TabHotkeys,
    ];
    for (idx, key) in nav_keys.iter().enumerate() {
        set_text(c.nav_btns[idx], t(lang, *key));
        let _ = InvalidateRect(c.nav_btns[idx], None, false);
    }

    // Page 0 — General
    set_text(c.lbl_lang, t(lang, Key::Language));
    populate_combo(
        c.cb_lang,
        &[t(lang, Key::LangVi), t(lang, Key::LangEn)],
        usize::from(lang == Lang::En),
    );

    set_text(c.lbl_scale, t(lang, Key::SettingsScale));
    let scale_pct = (cfg.scale * 100.0).round().clamp(60.0, 150.0) as i32;
    set_text(c.lbl_scale_val, &format!("{scale_pct}%"));
    let _ = InvalidateRect(c.tb_scale, None, false);

    set_text(c.lbl_opacity, t(lang, Key::SettingsOpacity));
    let op_pct = (cfg.opacity * 100.0).round().clamp(40.0, 100.0) as i32;
    set_text(c.lbl_opacity_val, &format!("{op_pct}%"));
    let _ = InvalidateRect(c.tb_opacity, None, false);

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
    set_text(c.chk_clickthrough, t(lang, Key::FullClickThrough));
    set_text(c.chk_launch_login, t(lang, Key::LaunchAtLogin));
    set_text(c.chk_auto_update, t(lang, Key::SettingsAutoUpdate));
    set_text(c.chk_window_perch, t(lang, Key::WindowPerching));
    set_text(c.chk_petting, t(lang, Key::EnablePetting));
    set_text(c.chk_petting_sound, t(lang, Key::PettingSound));
    set_text(c.chk_daily_rhythm, t(lang, Key::DailyRhythm));
    set_text(c.chk_gentle_nudge, t(lang, Key::GentleNudge));
    set_text(c.lbl_gentle_nudge_mins, t(lang, Key::GentleNudgeMinutes));
    set_updown_if_unfocused(
        c.ed_gentle_nudge_mins,
        c.ud_gentle_nudge_mins,
        u32::from(cfg.gentle_nudge_minutes),
    );

    // Page 1 — Appearance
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
    set_text(c.chk_kpm_badge, t(lang, Key::ShowKpmBadge));
    set_text(c.chk_desk_flip, t(lang, Key::DeskFlipHorizontal));
    set_text(c.chk_turbo_typing, t(lang, Key::TurboTyping));
    set_text(c.lbl_turbo_kpm, t(lang, Key::TurboKpmThreshold));
    set_updown_if_unfocused(
        c.ed_turbo_kpm,
        c.ud_turbo_kpm,
        cfg.turbo_typing_kpm_threshold,
    );
    set_text(c.btn_open_skins, t(lang, Key::OpenSkinsFolder));
    set_text(c.btn_create_template, t(lang, Key::CreateSkinTemplate));
    set_text(c.btn_reload_skins, t(lang, Key::ReloadSkins));

    // Page 2 — Audio Sync
    set_text(c.rad_audio_off, t(lang, Key::AudioSyncOff));
    set_text(c.rad_audio_media, t(lang, Key::AudioSyncMediaOnly));
    set_text(c.rad_audio_any, t(lang, Key::AudioSyncAnyAudio));
    set_text(c.chk_beat_visuals, t(lang, Key::AudioReactiveVisuals));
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

    // Page 3 — Pomodoro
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
    set_text(c.chk_pomo_sound, t(lang, Key::PomodoroSoundEnabled));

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

    // Page 4 — Hotkeys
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

    // Enable/disable dependent controls according to parent toggles
    let _ = EnableWindow(c.chk_petting_sound, cfg.petting_enabled);
    let _ = EnableWindow(c.lbl_gentle_nudge_mins, cfg.gentle_nudge_enabled);
    let _ = EnableWindow(c.ed_gentle_nudge_mins, cfg.gentle_nudge_enabled);
    let _ = EnableWindow(c.ud_gentle_nudge_mins, cfg.gentle_nudge_enabled);
    let _ = EnableWindow(c.lbl_turbo_kpm, cfg.turbo_typing_enabled);
    let _ = EnableWindow(c.ed_turbo_kpm, cfg.turbo_typing_enabled);
    let _ = EnableWindow(c.ud_turbo_kpm, cfg.turbo_typing_enabled);
    let audio_on = cfg.audio_sync_mode != AudioSyncMode::Off;
    let _ = EnableWindow(c.chk_beat_visuals, audio_on);
    let _ = EnableWindow(c.lbl_beat_sens, audio_on);
    let _ = EnableWindow(c.cb_beat_sens, audio_on);
    for lbl in [c.lbl_gentle_nudge_mins, c.lbl_turbo_kpm, c.lbl_beat_sens] {
        let _ = InvalidateRect(lbl, None, false);
    }

    // Repaint owner-draw controls and main spec sheet
    for owner_btn in [
        c.btn_close,
        c.chk_autohide,
        c.chk_clickthrough,
        c.chk_launch_login,
        c.chk_auto_update,
        c.chk_window_perch,
        c.chk_petting,
        c.chk_petting_sound,
        c.chk_daily_rhythm,
        c.chk_gentle_nudge,
        c.chk_key_popups,
        c.chk_kpm_badge,
        c.chk_desk_flip,
        c.chk_turbo_typing,
        c.btn_open_skins,
        c.btn_create_template,
        c.btn_reload_skins,
        c.rad_audio_off,
        c.rad_audio_media,
        c.rad_audio_any,
        c.chk_beat_visuals,
        c.chk_mute_all_sounds,
        c.chk_pomo_autorepeat,
        c.chk_pomo_sound,
        c.btn_hk_reset,
    ] {
        let _ = InvalidateRect(owner_btn, None, false);
    }
    for i in 0..4 {
        let _ = InvalidateRect(c.btn_hk_rec[i], None, false);
        let _ = InvalidateRect(c.btn_hk_clr[i], None, false);
    }
    let _ = InvalidateRect(c.hwnd, None, false);

    IS_SYNCING_UI.with(|flag| flag.set(false));
}

unsafe fn switch_page(target: usize) {
    let info = SETTINGS.with(|cell| {
        let Ok(mut guard) = cell.try_borrow_mut() else {
            return None;
        };
        let s = guard.as_mut()?;
        let was_recording = s.recording_action.take().is_some();
        if was_recording {
            s.hk_status_key = None;
            for btn in s.controls.btn_hk_rec {
                set_text(btn, t(s.cfg.lang, Key::HotkeyRecord));
            }
            set_text(s.controls.lbl_hk_status, "");
        }
        s.active_page = target.min(4);
        Some((
            s.controls.hwnd,
            s.controls.pages,
            s.controls.nav_btns,
            s.active_page,
            was_recording,
            s.on_command,
        ))
    });
    let Some((hwnd, pages, nav_btns, active, was_recording, on_command)) = info else {
        return;
    };
    if was_recording {
        on_command(AppCommand::ResumeHotkeys);
    }
    for (i, page) in pages.iter().enumerate() {
        if !page.0.is_null() {
            let _ = ShowWindow(*page, if i == active { SW_SHOW } else { SW_HIDE });
        }
    }
    for btn in nav_btns {
        let _ = InvalidateRect(btn, None, false);
    }
    let _ = InvalidateRect(hwnd, None, false);
}

fn is_checkbox_checked(cfg: &Config, id: i32) -> bool {
    match id {
        ID_CHK_AUTOHIDE => cfg.auto_hide_fullscreen,
        ID_CHK_CLICKTHROUGH => cfg.full_click_through,
        ID_CHK_LAUNCH_LOGIN => cfg.launch_at_login,
        ID_CHK_AUTO_UPDATE => cfg.auto_update_check,
        ID_CHK_WINDOW_PERCH => cfg.roam_window_perching,
        ID_CHK_PETTING => cfg.petting_enabled,
        ID_CHK_PETTING_SOUND => cfg.petting_sound_enabled,
        ID_CHK_DAILY_RHYTHM => cfg.daily_rhythm_enabled,
        ID_CHK_GENTLE_NUDGE => cfg.gentle_nudge_enabled,
        ID_CHK_KEY_POPUPS => cfg.show_key_popups,
        ID_CHK_KPM_BADGE => cfg.show_kpm_badge,
        ID_CHK_DESK_FLIP => cfg.desk_flip_horizontal,
        ID_CHK_TURBO_TYPING => cfg.turbo_typing_enabled,
        ID_CHK_BEAT_VISUALS => cfg.audio_reactive_visuals,
        ID_CHK_MUTE_ALL_SOUNDS => cfg.mute_all_sounds,
        ID_CHK_POMO_AUTOREPEAT => cfg.pomodoro_auto_repeat,
        ID_CHK_POMO_SOUND => cfg.pomodoro_sound_enabled,
        _ => false,
    }
}

fn is_radio_selected(cfg: &Config, id: i32) -> bool {
    matches!(
        (id, cfg.audio_sync_mode),
        (ID_RAD_AUDIO_OFF, AudioSyncMode::Off)
            | (ID_RAD_AUDIO_MEDIA, AudioSyncMode::MediaOnly)
            | (ID_RAD_AUDIO_ANY, AudioSyncMode::AnyAudio)
    )
}

unsafe fn draw_owner_item(dis: &DRAWITEMSTRUCT) {
    let id = dis.CtlID as i32;
    let rc = dis.rcItem;
    let w = (rc.right - rc.left).max(1);
    let h = (rc.bottom - rc.top).max(1);

    let mem_dc = CreateCompatibleDC(dis.hDC);
    let bmp = CreateCompatibleBitmap(dis.hDC, w, h);
    let old_bmp = SelectObject(mem_dc, bmp);
    let local_rc = RECT {
        left: 0,
        top: 0,
        right: w,
        bottom: h,
    };

    SETTINGS.with(|cell| {
        let Ok(guard) = cell.try_borrow() else {
            return;
        };
        let Some(s) = guard.as_ref() else {
            return;
        };
        let dpi = s.controls.dpi;
        let sd = |d: i32| scale_px(d, dpi);
        let theme = s.theme;
        let pressed = (dis.itemState.0 & ODS_SELECTED.0) != 0;
        let focused = (dis.itemState.0 & ODS_FOCUS.0) != 0;

        if (ID_NAV_BASE..ID_NAV_BASE + 5).contains(&id) {
            let idx = (id - ID_NAV_BASE) as usize;
            let active = idx == s.active_page;
            let _ = FillRect(mem_dc, &local_rc, theme.br_mint);

            let off = if pressed { sd(2) } else { 0 };
            let sh = if active || pressed { 0 } else { sd(3).max(2) };
            let card_rc = RECT {
                left: off,
                top: off,
                right: w - sd(3) + off,
                bottom: h - sd(3) + off,
            };
            let fill = if active {
                theme.br_amber
            } else {
                theme.br_white
            };
            draw_neo_box(mem_dc, card_rc, fill, theme.br_ink, sd(2).max(2), sh);

            let nav_keys = [
                Key::TabGeneral,
                Key::TabAppearance,
                Key::TabAudio,
                Key::TabPomodoro,
                Key::TabHotkeys,
            ];
            let label = t(s.cfg.lang, nav_keys[idx]);
            let badge = match idx {
                0 => format!("{}%", (s.cfg.scale * 100.0).round() as i32),
                1 => format!("{}", BUILTIN_SKINS.len() + s.custom_skin_names.len()),
                2 => {
                    if s.cfg.mute_all_sounds {
                        "MUTE".to_string()
                    } else {
                        match s.cfg.audio_sync_mode {
                            AudioSyncMode::Off => "OFF".to_string(),
                            AudioSyncMode::MediaOnly => "MEDIA".to_string(),
                            AudioSyncMode::AnyAudio => "ANY".to_string(),
                        }
                    }
                }
                3 => format!("{}", s.cfg.pomodoro_completed_today),
                _ => {
                    let count = s
                        .cfg
                        .hotkeys
                        .as_array()
                        .iter()
                        .filter(|b| b.is_some())
                        .count();
                    format!("{count}/4")
                }
            };

            let badge_w = sd(12) + (badge.len() as i32) * sd(7);
            let badge_rc = RECT {
                left: (card_rc.right - sd(8) - badge_w).max(card_rc.left + sd(50)),
                top: card_rc.top + sd(8),
                right: card_rc.right - sd(8),
                bottom: card_rc.bottom - sd(8),
            };
            let badge_fill = if active {
                theme.br_ink
            } else if idx == 2 && s.cfg.mute_all_sounds {
                theme.br_red
            } else {
                theme.br_tag_mint
            };
            let badge_txt = if active || (idx == 2 && s.cfg.mute_all_sounds) {
                COL_WHITE
            } else {
                COL_INK
            };
            let _ = FillRect(mem_dc, &badge_rc, badge_fill);
            if !active {
                draw_thick_border(mem_dc, badge_rc, theme.br_ink, 1);
            }
            let prev_f = SelectObject(mem_dc, theme.font_tag);
            SetBkMode(mem_dc, TRANSPARENT);
            SetTextColor(mem_dc, badge_txt);
            let mut br = badge_rc;
            draw_text_str(
                mem_dc,
                &badge,
                &mut br,
                DT_CENTER.0 | DT_VCENTER.0 | DT_SINGLELINE.0,
            );

            let _ = SelectObject(mem_dc, theme.font_nav);
            SetTextColor(mem_dc, COL_INK);
            let mut lr = RECT {
                left: card_rc.left + sd(10),
                top: card_rc.top,
                right: badge_rc.left - sd(6),
                bottom: card_rc.bottom,
            };
            draw_text_str(
                mem_dc,
                label,
                &mut lr,
                DT_LEFT.0 | DT_VCENTER.0 | DT_SINGLELINE.0 | DT_END_ELLIPSIS.0,
            );
            let _ = SelectObject(mem_dc, prev_f);
        } else if id == ID_BTN_CLOSE
            || id == ID_BTN_OPEN_SKINS
            || id == ID_BTN_CREATE_TEMPLATE
            || id == ID_BTN_RELOAD_SKINS
            || id == ID_BTN_HK_RESET
            || (ID_BTN_HK_REC_BASE..ID_BTN_HK_REC_BASE + 4).contains(&id)
            || (ID_BTN_HK_CLR_BASE..ID_BTN_HK_CLR_BASE + 4).contains(&id)
        {
            let bg_outer = if id == ID_BTN_CLOSE {
                theme.br_mint
            } else {
                theme.br_white
            };
            let _ = FillRect(mem_dc, &local_rc, bg_outer);

            let is_rec = (ID_BTN_HK_REC_BASE..ID_BTN_HK_REC_BASE + 4).contains(&id)
                && s.recording_action
                    == Some(HotkeyAction::ALL[(id - ID_BTN_HK_REC_BASE) as usize]);
            let is_clr = (ID_BTN_HK_CLR_BASE..ID_BTN_HK_CLR_BASE + 4).contains(&id);

            let (fill, txt_col) = if id == ID_BTN_CLOSE {
                (theme.br_ink, COL_WHITE)
            } else if is_rec {
                (theme.br_amber, COL_INK)
            } else if is_clr {
                (theme.br_tag_mint, COL_INK)
            } else {
                (theme.br_white, COL_INK)
            };

            let off = if pressed { sd(2) } else { 0 };
            let sh = if pressed { 0 } else { sd(2).max(2) };
            let box_rc = RECT {
                left: off,
                top: off,
                right: w - sd(2) + off,
                bottom: h - sd(2) + off,
            };
            draw_neo_box(mem_dc, box_rc, fill, theme.br_ink, sd(2).max(2), sh);

            let text = match id {
                ID_BTN_CLOSE => t(s.cfg.lang, Key::SettingsClose),
                ID_BTN_OPEN_SKINS => t(s.cfg.lang, Key::OpenSkinsFolder),
                ID_BTN_CREATE_TEMPLATE => t(s.cfg.lang, Key::CreateSkinTemplate),
                ID_BTN_RELOAD_SKINS => t(s.cfg.lang, Key::ReloadSkins),
                ID_BTN_HK_RESET => t(s.cfg.lang, Key::HotkeyResetDefaults),
                x if (ID_BTN_HK_REC_BASE..ID_BTN_HK_REC_BASE + 4).contains(&x) => {
                    if is_rec {
                        t(s.cfg.lang, Key::HotkeyPressKeys)
                    } else {
                        t(s.cfg.lang, Key::HotkeyRecord)
                    }
                }
                _ => t(s.cfg.lang, Key::HotkeyClear),
            };
            let prev_f = SelectObject(mem_dc, theme.font_ui_bold);
            SetBkMode(mem_dc, TRANSPARENT);
            SetTextColor(mem_dc, txt_col);
            let mut tr = RECT {
                left: box_rc.left + sd(4),
                top: box_rc.top,
                right: box_rc.right - sd(4),
                bottom: box_rc.bottom,
            };
            draw_text_str(
                mem_dc,
                text,
                &mut tr,
                DT_CENTER.0 | DT_VCENTER.0 | DT_SINGLELINE.0 | DT_END_ELLIPSIS.0,
            );
            let _ = SelectObject(mem_dc, prev_f);
        } else if matches!(id, ID_RAD_AUDIO_OFF | ID_RAD_AUDIO_MEDIA | ID_RAD_AUDIO_ANY) {
            let selected = is_radio_selected(&s.cfg, id);
            let _ = FillRect(mem_dc, &local_rc, theme.br_white);
            let fill = if selected {
                theme.br_hover
            } else {
                theme.br_white
            };
            let box_rc = RECT {
                left: 0,
                top: 0,
                right: w,
                bottom: h,
            };
            let _ = FillRect(mem_dc, &box_rc, fill);
            draw_thick_border(mem_dc, box_rc, theme.br_ink, sd(2).max(2));

            let dot_sz = sd(14);
            let dot_rc = RECT {
                left: sd(10),
                top: (h - dot_sz) / 2,
                right: sd(10) + dot_sz,
                bottom: (h + dot_sz) / 2,
            };
            let _ = FillRect(
                mem_dc,
                &dot_rc,
                if selected {
                    theme.br_green
                } else {
                    theme.br_white
                },
            );
            draw_thick_border(mem_dc, dot_rc, theme.br_ink, sd(2).max(2));

            let key = match id {
                ID_RAD_AUDIO_OFF => Key::AudioSyncOff,
                ID_RAD_AUDIO_MEDIA => Key::AudioSyncMediaOnly,
                _ => Key::AudioSyncAnyAudio,
            };
            let prev_f = SelectObject(
                mem_dc,
                if selected {
                    theme.font_ui_bold
                } else {
                    theme.font_ui
                },
            );
            SetBkMode(mem_dc, TRANSPARENT);
            SetTextColor(mem_dc, COL_INK);
            let mut tr = RECT {
                left: dot_rc.right + sd(10),
                top: 0,
                right: w - sd(8),
                bottom: h,
            };
            draw_text_str(
                mem_dc,
                t(s.cfg.lang, key),
                &mut tr,
                DT_LEFT.0 | DT_VCENTER.0 | DT_SINGLELINE.0 | DT_END_ELLIPSIS.0,
            );
            let _ = SelectObject(mem_dc, prev_f);
        } else {
            // Checkbox owner-draw
            let checked = is_checkbox_checked(&s.cfg, id);
            let disabled = (dis.itemState.0 & ODS_DISABLED.0) != 0;
            let is_mute = id == ID_CHK_MUTE_ALL_SOUNDS;
            let _ = FillRect(mem_dc, &local_rc, theme.br_white);
            if is_mute && checked {
                let bg = RECT {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: h,
                };
                let _ = FillRect(mem_dc, &bg, theme.br_red);
            }

            let sq = sd(15);
            let sq_rc = RECT {
                left: sd(4),
                top: (h - sq) / 2,
                right: sd(4) + sq,
                bottom: (h + sq) / 2,
            };
            let sq_fill = if disabled {
                if checked {
                    theme.br_tag_mint
                } else {
                    theme.br_white
                }
            } else if checked {
                if is_mute {
                    theme.br_white
                } else {
                    theme.br_green
                }
            } else {
                theme.br_white
            };
            let _ = FillRect(mem_dc, &sq_rc, sq_fill);
            draw_thick_border(
                mem_dc,
                sq_rc,
                if disabled {
                    theme.br_muted
                } else {
                    theme.br_ink
                },
                sd(2).max(2),
            );

            if checked {
                let check_col = if disabled {
                    COL_MUTED
                } else if is_mute {
                    COL_RED
                } else {
                    COL_WHITE
                };
                let pen = CreatePen(PS_SOLID, sd(2).max(2), check_col);
                let prev_p = SelectObject(mem_dc, pen);
                let x0 = sq_rc.left + sd(3);
                let y0 = sq_rc.top + sq / 2;
                let x1 = sq_rc.left + sq / 2 - 1;
                let y1 = sq_rc.bottom - sd(4);
                let x2 = sq_rc.right - sd(3);
                let y2 = sq_rc.top + sd(4);
                let _ = MoveToEx(mem_dc, x0, y0, None);
                let _ = LineTo(mem_dc, x1, y1);
                let _ = LineTo(mem_dc, x2, y2);
                let _ = SelectObject(mem_dc, prev_p);
                let _ = DeleteObject(pen);
            }

            let label_key = match id {
                ID_CHK_AUTOHIDE => Some(Key::AutoHideFullscreen),
                ID_CHK_CLICKTHROUGH => Some(Key::FullClickThrough),
                ID_CHK_LAUNCH_LOGIN => Some(Key::LaunchAtLogin),
                ID_CHK_AUTO_UPDATE => Some(Key::SettingsAutoUpdate),
                ID_CHK_WINDOW_PERCH => Some(Key::WindowPerching),
                ID_CHK_PETTING => Some(Key::EnablePetting),
                ID_CHK_PETTING_SOUND => Some(Key::PettingSound),
                ID_CHK_DAILY_RHYTHM => Some(Key::DailyRhythm),
                ID_CHK_GENTLE_NUDGE => Some(Key::GentleNudge),
                ID_CHK_KEY_POPUPS => Some(Key::ShowKeyPopups),
                ID_CHK_KPM_BADGE => Some(Key::ShowKpmBadge),
                ID_CHK_DESK_FLIP => Some(Key::DeskFlipHorizontal),
                ID_CHK_TURBO_TYPING => Some(Key::TurboTyping),
                ID_CHK_BEAT_VISUALS => Some(Key::AudioReactiveVisuals),
                ID_CHK_MUTE_ALL_SOUNDS => Some(Key::MuteAllSounds),
                ID_CHK_POMO_AUTOREPEAT => Some(Key::PomodoroAutoRepeat),
                ID_CHK_POMO_SOUND => Some(Key::PomodoroSoundEnabled),
                _ => None,
            };
            if let Some(k) = label_key {
                let prev_f = SelectObject(
                    mem_dc,
                    if is_mute && checked {
                        theme.font_ui_bold
                    } else {
                        theme.font_ui
                    },
                );
                SetBkMode(mem_dc, TRANSPARENT);
                SetTextColor(
                    mem_dc,
                    if disabled {
                        COL_MUTED
                    } else if is_mute && checked {
                        COL_WHITE
                    } else {
                        COL_INK
                    },
                );
                let mut tr = RECT {
                    left: sq_rc.right + sd(8),
                    top: 0,
                    right: w - sd(4),
                    bottom: h,
                };
                draw_text_str(
                    mem_dc,
                    t(s.cfg.lang, k),
                    &mut tr,
                    DT_LEFT.0 | DT_VCENTER.0 | DT_SINGLELINE.0 | DT_END_ELLIPSIS.0,
                );
                let _ = SelectObject(mem_dc, prev_f);
            }
        }

        if focused && !(ID_NAV_BASE..ID_NAV_BASE + 5).contains(&id) {
            let focus_rc = RECT {
                left: sd(2),
                top: sd(2),
                right: w - sd(4),
                bottom: h - sd(4),
            };
            let prev_p = SelectObject(mem_dc, theme.pen_ink_1);
            let _ = MoveToEx(mem_dc, focus_rc.left, focus_rc.bottom, None);
            let _ = LineTo(mem_dc, focus_rc.right, focus_rc.bottom);
            let _ = SelectObject(mem_dc, prev_p);
        }
    });

    let _ = BitBlt(dis.hDC, rc.left, rc.top, w, h, mem_dc, 0, 0, SRCCOPY);
    let _ = SelectObject(mem_dc, old_bmp);
    let _ = DeleteObject(bmp);
    let _ = DeleteDC(mem_dc);
}

unsafe fn paint_slider(hwnd: HWND, id: i32, hdc: HDC) {
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);
    let w = (rc.right - rc.left).max(1);
    let h = (rc.bottom - rc.top).max(1);

    let mem_dc = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old_bmp = SelectObject(mem_dc, bmp);

    SETTINGS.with(|cell| {
        let Ok(guard) = cell.try_borrow() else {
            return;
        };
        let Some(s) = guard.as_ref() else {
            return;
        };
        let theme = s.theme;
        let sd = |d: i32| scale_px(d, s.controls.dpi);
        let data = if id == ID_TB_SCALE {
            s.slider_scale
        } else {
            s.slider_opacity
        };

        let _ = FillRect(mem_dc, &rc, theme.br_white);
        let pad_x = sd(8);
        let track_w = (w - pad_x * 2).max(10);
        let track_h = sd(8);
        let track_top = (h - track_h) / 2;
        let track_rc = RECT {
            left: pad_x,
            top: track_top,
            right: pad_x + track_w,
            bottom: track_top + track_h,
        };
        let _ = FillRect(mem_dc, &track_rc, theme.br_tag_mint);

        let thumb_x = slider_x_from_val(data.val, pad_x, track_w, data.min, data.max);
        let fill_rc = RECT {
            left: track_rc.left,
            top: track_rc.top,
            right: thumb_x.clamp(track_rc.left, track_rc.right),
            bottom: track_rc.bottom,
        };
        let _ = FillRect(mem_dc, &fill_rc, theme.br_green);
        draw_thick_border(mem_dc, track_rc, theme.br_ink, sd(2).max(2));

        let thumb_w = sd(12);
        let thumb_h = sd(18);
        let thumb_rc = RECT {
            left: (thumb_x - thumb_w / 2).clamp(0, w - thumb_w),
            top: (h - thumb_h) / 2,
            right: (thumb_x - thumb_w / 2).clamp(0, w - thumb_w) + thumb_w,
            bottom: (h + thumb_h) / 2,
        };
        let _ = FillRect(
            mem_dc,
            &thumb_rc,
            if data.dragging || GetFocus() == hwnd {
                theme.br_amber
            } else {
                theme.br_white
            },
        );
        draw_thick_border(mem_dc, thumb_rc, theme.br_ink, sd(2).max(2));
    });

    let _ = BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
    let _ = SelectObject(mem_dc, old_bmp);
    let _ = DeleteObject(bmp);
    let _ = DeleteDC(mem_dc);
}

unsafe extern "system" fn slider_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let id = GetDlgCtrlID(hwnd);
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        0x0318 => {
            paint_slider(hwnd, id, HDC(wparam.0 as *mut _));
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            paint_slider(hwnd, id, hdc);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_LBUTTONDOWN | WM_MOUSEMOVE | WM_LBUTTONUP => {
            if msg == WM_LBUTTONDOWN {
                let _ = SetFocus(hwnd);
                SetCapture(hwnd);
            }
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let w = (rc.right - rc.left).max(1);

            let action = SETTINGS.with(|cell| {
                let Ok(mut guard) = cell.try_borrow_mut() else {
                    return None;
                };
                let s = guard.as_mut()?;
                let pad_x = scale_px(8, s.controls.dpi);
                let track_w = (w - pad_x * 2).max(10);
                let data = if id == ID_TB_SCALE {
                    &mut s.slider_scale
                } else {
                    &mut s.slider_opacity
                };
                if msg == WM_LBUTTONDOWN {
                    data.dragging = true;
                } else if !data.dragging {
                    return None;
                }
                let new_val = slider_val_from_x(x, pad_x, track_w, data.min, data.max);
                data.val = new_val;
                if msg == WM_LBUTTONUP {
                    data.dragging = false;
                }
                let lbl = if id == ID_TB_SCALE {
                    s.controls.lbl_scale_val
                } else {
                    s.controls.lbl_opacity_val
                };
                let cmd = match (id, msg == WM_LBUTTONUP) {
                    (ID_TB_SCALE, false) => AppCommand::SetScaleLive(new_val as f32 / 100.0),
                    (ID_TB_SCALE, true) => AppCommand::SetScale(new_val as f32 / 100.0),
                    (_, false) => AppCommand::SetOpacityLive(new_val as f32 / 100.0),
                    (_, true) => AppCommand::SetOpacity(new_val as f32 / 100.0),
                };
                Some((s.controls.hwnd, lbl, new_val, cmd, s.on_command))
            });
            if msg == WM_LBUTTONUP {
                let _ = ReleaseCapture();
            }
            if let Some((main_hwnd, lbl, new_val, cmd, on_command)) = action {
                set_text(lbl, &format!("{new_val}%"));
                let _ = InvalidateRect(hwnd, None, false);
                let _ = InvalidateRect(main_hwnd, None, false);
                on_command(cmd);
            }
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            let action = SETTINGS.with(|cell| {
                let Ok(mut guard) = cell.try_borrow_mut() else {
                    return None;
                };
                let s = guard.as_mut()?;
                let data = if id == ID_TB_SCALE {
                    &mut s.slider_scale
                } else {
                    &mut s.slider_opacity
                };
                if !data.dragging {
                    return None;
                }
                data.dragging = false;
                let cmd = if id == ID_TB_SCALE {
                    AppCommand::SetScale(data.val as f32 / 100.0)
                } else {
                    AppCommand::SetOpacity(data.val as f32 / 100.0)
                };
                Some((s.controls.hwnd, cmd, s.on_command))
            });
            if let Some((main_hwnd, cmd, on_command)) = action {
                let _ = InvalidateRect(hwnd, None, false);
                let _ = InvalidateRect(main_hwnd, None, false);
                on_command(cmd);
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            let delta = match vk {
                x if x == VK_LEFT.0 || x == VK_DOWN.0 => Some(-5),
                x if x == VK_RIGHT.0 || x == VK_UP.0 => Some(5),
                x if x == VK_HOME.0 => Some(-1000),
                x if x == VK_END.0 => Some(1000),
                _ => None,
            };
            if let Some(d) = delta {
                let action = SETTINGS.with(|cell| {
                    let Ok(mut guard) = cell.try_borrow_mut() else {
                        return None;
                    };
                    let s = guard.as_mut()?;
                    let data = if id == ID_TB_SCALE {
                        &mut s.slider_scale
                    } else {
                        &mut s.slider_opacity
                    };
                    let new_val = (data.val + d).clamp(data.min, data.max);
                    if new_val == data.val {
                        return None;
                    }
                    data.val = new_val;
                    let lbl = if id == ID_TB_SCALE {
                        s.controls.lbl_scale_val
                    } else {
                        s.controls.lbl_opacity_val
                    };
                    let cmd = if id == ID_TB_SCALE {
                        AppCommand::SetScale(new_val as f32 / 100.0)
                    } else {
                        AppCommand::SetOpacity(new_val as f32 / 100.0)
                    };
                    Some((lbl, new_val, cmd, s.on_command))
                });
                if let Some((lbl, new_val, cmd, on_command)) = action {
                    set_text(lbl, &format!("{new_val}%"));
                    let _ = InvalidateRect(hwnd, None, false);
                    on_command(cmd);
                }
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_SETFOCUS | WM_KILLFOCUS => {
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn paint_page(hwnd: HWND, hdc: HDC) {
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);
    let w = (rc.right - rc.left).max(1);
    let h = (rc.bottom - rc.top).max(1);

    let mem_dc = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old_bmp = SelectObject(mem_dc, bmp);

    SETTINGS.with(|cell| {
        let Ok(guard) = cell.try_borrow() else {
            return;
        };
        let Some(s) = guard.as_ref() else {
            return;
        };
        let theme = s.theme;
        let dpi = s.controls.dpi;
        let sd = |d: i32| scale_px(d, dpi);
        let c = s.controls;
        let page_idx = c.pages.iter().position(|&p| p == hwnd).unwrap_or(0);
        let lang = s.cfg.lang;

        let _ = FillRect(mem_dc, &rc, theme.br_mint);

        let card_x = sd(14);
        let card_r = w - sd(14);
        let mk_rc = |top: i32, height: i32| RECT {
            left: card_x,
            top: sd(top),
            right: card_r,
            bottom: sd(top + height),
        };

        match page_idx {
            0 => {
                draw_card_with_tab(
                    mem_dc,
                    dpi,
                    theme,
                    mk_rc(14, 118),
                    t(lang, Key::SettingsCardDisplay),
                    theme.br_amber,
                    COL_INK,
                );
                draw_card_with_tab(
                    mem_dc,
                    dpi,
                    theme,
                    mk_rc(146, 172),
                    t(lang, Key::SettingsCardIdleSystem),
                    theme.br_tag_mint,
                    COL_INK,
                );
                draw_card_with_tab(
                    mem_dc,
                    dpi,
                    theme,
                    mk_rc(332, 198),
                    t(lang, Key::SettingsCardLivingPet),
                    theme.br_green,
                    COL_WHITE,
                );
                for cb in [c.cb_lang, c.cb_idle, c.cb_idle_mode, c.cb_roam_zone] {
                    frame_child_control(mem_dc, hwnd, cb, dpi, theme, 0);
                }
                frame_child_control(mem_dc, hwnd, c.ed_gentle_nudge_mins, dpi, theme, sd(18));
            }
            1 => {
                draw_card_with_tab(
                    mem_dc,
                    dpi,
                    theme,
                    mk_rc(14, 174),
                    t(lang, Key::SettingsCardCatDesk),
                    theme.br_amber,
                    COL_INK,
                );
                draw_card_with_tab(
                    mem_dc,
                    dpi,
                    theme,
                    mk_rc(202, 174),
                    t(lang, Key::SettingsCardEffectsTurbo),
                    theme.br_tag_mint,
                    COL_INK,
                );
                draw_card_with_tab(
                    mem_dc,
                    dpi,
                    theme,
                    mk_rc(390, 78),
                    t(lang, Key::SettingsCardCustomSkins),
                    theme.br_green,
                    COL_WHITE,
                );
                for cb in [c.cb_skin, c.cb_acc, c.cb_prop, c.cb_kb_theme, c.cb_rgb_led] {
                    frame_child_control(mem_dc, hwnd, cb, dpi, theme, 0);
                }
                frame_child_control(mem_dc, hwnd, c.ed_turbo_kpm, dpi, theme, sd(18));
            }
            2 => {
                draw_card_with_tab(
                    mem_dc,
                    dpi,
                    theme,
                    mk_rc(14, 136),
                    t(lang, Key::SettingsCardSyncMode),
                    theme.br_amber,
                    COL_INK,
                );
                draw_card_with_tab(
                    mem_dc,
                    dpi,
                    theme,
                    mk_rc(164, 150),
                    t(lang, Key::SettingsCardBeatSound),
                    theme.br_tag_mint,
                    COL_INK,
                );
                frame_child_control(mem_dc, hwnd, c.cb_beat_sens, dpi, theme, 0);
            }
            3 => {
                draw_card_with_tab(
                    mem_dc,
                    dpi,
                    theme,
                    mk_rc(14, 222),
                    t(lang, Key::SettingsCardTimerConfig),
                    theme.br_amber,
                    COL_INK,
                );
                draw_card_with_tab(
                    mem_dc,
                    dpi,
                    theme,
                    mk_rc(250, 278),
                    t(lang, Key::SettingsCardLedger7Day),
                    theme.br_green,
                    COL_WHITE,
                );
                frame_child_control(mem_dc, hwnd, c.cb_pomo_preset, dpi, theme, 0);
                for ed in [
                    c.ed_pomo_focus,
                    c.ed_pomo_short,
                    c.ed_pomo_long,
                    c.ed_pomo_sessions,
                ] {
                    frame_child_control(mem_dc, hwnd, ed, dpi, theme, sd(18));
                }
            }
            _ => {
                draw_card_with_tab(
                    mem_dc,
                    dpi,
                    theme,
                    mk_rc(14, 312),
                    t(lang, Key::SettingsCardGlobalShortcuts),
                    theme.br_amber,
                    COL_INK,
                );
                for ed in c.ed_hk {
                    frame_child_control(mem_dc, hwnd, ed, dpi, theme, 0);
                }
            }
        }
    });

    let _ = BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
    let _ = SelectObject(mem_dc, old_bmp);
    let _ = DeleteObject(bmp);
    let _ = DeleteDC(mem_dc);
}

unsafe fn paint_main_window(hwnd: HWND, hdc: HDC) {
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);
    let w = (rc.right - rc.left).max(1);
    let h = (rc.bottom - rc.top).max(1);

    let mem_dc = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old_bmp = SelectObject(mem_dc, bmp);

    SETTINGS.with(|cell| {
        let Ok(guard) = cell.try_borrow() else {
            return;
        };
        let Some(s) = guard.as_ref() else {
            return;
        };
        let theme = s.theme;
        let dpi = s.controls.dpi;
        let sd = |d: i32| scale_px(d, dpi);
        let lang = s.cfg.lang;
        let bw = sd(2).max(2);

        // Base Mint background
        let _ = FillRect(mem_dc, &rc, theme.br_mint);

        let sb_w = sd(SIDEBAR_W_DIP);
        let hdr_h = sd(HEADER_H_DIP);

        // Sidebar right divider
        let div_sb = RECT {
            left: sb_w - bw,
            top: 0,
            right: sb_w,
            bottom: h,
        };
        let _ = FillRect(mem_dc, &div_sb, theme.br_ink);

        // Brand stamp at top-left
        let logo_rc = RECT {
            left: sd(14),
            top: sd(14),
            right: sd(14 + 28),
            bottom: sd(14 + 28),
        };
        draw_neo_box(
            mem_dc,
            logo_rc,
            theme.br_green,
            theme.br_ink,
            bw,
            sd(2).max(2),
        );
        let prev_f = SelectObject(mem_dc, theme.font_mono_bold);
        SetBkMode(mem_dc, TRANSPARENT);
        SetTextColor(mem_dc, COL_WHITE);
        let mut lrc = logo_rc;
        draw_text_str(
            mem_dc,
            "M",
            &mut lrc,
            DT_CENTER.0 | DT_VCENTER.0 | DT_SINGLELINE.0,
        );

        let _ = SelectObject(mem_dc, theme.font_brand);
        SetTextColor(mem_dc, COL_INK);
        let mut brc = RECT {
            left: sd(50),
            top: sd(12),
            right: sb_w - sd(8),
            bottom: sd(32),
        };
        draw_text_str(mem_dc, "MEOMEO", &mut brc, DT_LEFT.0 | DT_SINGLELINE.0);

        let _ = SelectObject(mem_dc, theme.font_tag);
        SetTextColor(mem_dc, COL_MUTED);
        let mut vrc = RECT {
            left: sd(50),
            top: sd(31),
            right: sb_w - sd(8),
            bottom: sd(45),
        };
        let ver_tag = format!(
            "v{} · {}",
            env!("CARGO_PKG_VERSION"),
            t(lang, Key::SettingsVersionLedger)
        );
        draw_text_str(mem_dc, &ver_tag, &mut vrc, DT_LEFT.0 | DT_SINGLELINE.0);

        // WORKSPACE label
        let mut wrc = RECT {
            left: sd(14),
            top: sd(76),
            right: sb_w - sd(14),
            bottom: sd(92),
        };
        draw_text_str(
            mem_dc,
            t(lang, Key::SettingsWorkspace),
            &mut wrc,
            DT_LEFT.0 | DT_SINGLELINE.0,
        );

        // Storage mode card at bottom of sidebar
        let st_rc = RECT {
            left: sd(14),
            top: h - sd(66),
            right: sb_w - sd(16),
            bottom: h - sd(14),
        };
        draw_neo_box(
            mem_dc,
            st_rc,
            theme.br_white,
            theme.br_ink,
            bw,
            sd(2).max(2),
        );
        let (st_tag, st_detail) = if s.portable_fallback_used {
            (
                t(lang, Key::SettingsStorageTagFallback),
                "%APPDATA%\\MeoMeo",
            )
        } else if s.is_portable {
            (t(lang, Key::SettingsStorageTagPortable), "meomeo.portable")
        } else {
            (t(lang, Key::SettingsStorageTagAppData), "%APPDATA%\\MeoMeo")
        };
        let _ = SelectObject(mem_dc, theme.font_tag);
        SetTextColor(
            mem_dc,
            if s.portable_fallback_used {
                COL_RED
            } else {
                COL_GREEN
            },
        );
        let mut str1 = RECT {
            left: st_rc.left + sd(8),
            top: st_rc.top + sd(7),
            right: st_rc.right - sd(8),
            bottom: st_rc.top + sd(22),
        };
        draw_text_str(mem_dc, st_tag, &mut str1, DT_LEFT.0 | DT_SINGLELINE.0);
        let _ = SelectObject(mem_dc, theme.font_mono);
        SetTextColor(mem_dc, COL_MUTED);
        let mut str2 = RECT {
            left: st_rc.left + sd(8),
            top: st_rc.top + sd(24),
            right: st_rc.right - sd(8),
            bottom: st_rc.bottom - sd(6),
        };
        draw_text_str(
            mem_dc,
            st_detail,
            &mut str2,
            DT_LEFT.0 | DT_SINGLELINE.0 | DT_END_ELLIPSIS.0,
        );

        // Top Header Bar
        let hdr_line = RECT {
            left: sb_w,
            top: hdr_h - bw,
            right: w,
            bottom: hdr_h,
        };
        let _ = FillRect(mem_dc, &hdr_line, theme.br_ink);

        let nav_keys = [
            Key::TabGeneral,
            Key::TabAppearance,
            Key::TabAudio,
            Key::TabPomodoro,
            Key::TabHotkeys,
        ];
        let sec_title = t(s.cfg.lang, nav_keys[s.active_page.min(4)]);
        let _ = SelectObject(mem_dc, theme.font_title);
        SetTextColor(mem_dc, COL_INK);
        let mut trc = RECT {
            left: sb_w + sd(18),
            top: sd(10),
            right: sb_w + sd(220),
            bottom: sd(38),
        };
        draw_text_str(mem_dc, sec_title, &mut trc, DT_LEFT.0 | DT_SINGLELINE.0);

        let mut pill_x = sb_w + sd(200);
        let scale_pill = format!(
            "{} {}%",
            t(lang, Key::SettingsPillScale),
            (s.cfg.scale * 100.0).round() as i32
        );
        let pw1 = draw_pill(
            mem_dc,
            dpi,
            theme,
            (pill_x, sd(13)),
            &scale_pill,
            theme.br_white,
            COL_INK,
        );
        pill_x += pw1 + sd(8);
        if s.cfg.mute_all_sounds {
            draw_pill(
                mem_dc,
                dpi,
                theme,
                (pill_x, sd(13)),
                t(lang, Key::SettingsPillMuted),
                theme.br_red,
                COL_WHITE,
            );
        } else if s.cfg.audio_sync_mode != AudioSyncMode::Off {
            draw_pill(
                mem_dc,
                dpi,
                theme,
                (pill_x, sd(13)),
                t(lang, Key::SettingsPillAudioSync),
                theme.br_green,
                COL_WHITE,
            );
        } else {
            let streak_txt = format!(
                "{} {}D",
                t(lang, Key::SettingsPillStreak),
                s.cfg.pomodoro_current_streak
            );
            draw_pill(
                mem_dc,
                dpi,
                theme,
                (pill_x, sd(13)),
                &streak_txt,
                theme.br_tag_mint,
                COL_INK,
            );
        }

        let _ = SelectObject(mem_dc, theme.font_mono);
        SetTextColor(mem_dc, COL_MUTED);
        let sub_txt = format!("MEOMEO DESKTOP PET · {}", s.today_ymd);
        let mut sub_rc = RECT {
            left: sb_w + sd(18),
            top: sd(40),
            right: w - sd(130),
            bottom: sd(56),
        };
        draw_text_str(mem_dc, &sub_txt, &mut sub_rc, DT_LEFT.0 | DT_SINGLELINE.0);

        // Right Inspector Pane (Graph-paper + Cat Spec Sheet)
        let right_x = sb_w + sd(MID_W_DIP);
        let div_mid = RECT {
            left: right_x,
            top: hdr_h,
            right: right_x + bw,
            bottom: h,
        };
        let _ = FillRect(mem_dc, &div_mid, theme.br_ink);

        // Graph paper grid lines inside right pane
        let prev_p = SelectObject(mem_dc, theme.pen_grid);
        let step = sd(18).max(8);
        let mut gx = right_x + step;
        while gx < w {
            let _ = MoveToEx(mem_dc, gx, hdr_h, None);
            let _ = LineTo(mem_dc, gx, h);
            gx += step;
        }
        let mut gy = hdr_h + step;
        while gy < h {
            let _ = MoveToEx(mem_dc, right_x + bw, gy, None);
            let _ = LineTo(mem_dc, w, gy);
            gy += step;
        }
        let _ = SelectObject(mem_dc, prev_p);

        // Spec Sheet white document card
        let sheet = RECT {
            left: right_x + sd(14),
            top: hdr_h + sd(14),
            right: w - sd(14),
            bottom: h - sd(14),
        };
        draw_neo_box(
            mem_dc,
            sheet,
            theme.br_white,
            theme.br_ink,
            bw,
            sd(4).max(3),
        );

        // Document Header
        let _ = SelectObject(mem_dc, theme.font_brand);
        SetTextColor(mem_dc, COL_INK);
        let mut sh_t = RECT {
            left: sheet.left + sd(14),
            top: sheet.top + sd(12),
            right: sheet.right - sd(70),
            bottom: sheet.top + sd(32),
        };
        draw_text_str(
            mem_dc,
            t(lang, Key::SettingsSpecSheetTitle),
            &mut sh_t,
            DT_LEFT.0 | DT_SINGLELINE.0,
        );
        let _ = SelectObject(mem_dc, theme.font_tag);
        SetTextColor(mem_dc, COL_GREEN);
        let mut sh_live = RECT {
            left: sheet.right - sd(84),
            top: sheet.top + sd(14),
            right: sheet.right - sd(14),
            bottom: sheet.top + sd(30),
        };
        draw_text_str(
            mem_dc,
            t(lang, Key::SettingsSpecLive),
            &mut sh_live,
            DT_RIGHT.0 | DT_SINGLELINE.0,
        );

        let hr1 = RECT {
            left: sheet.left + sd(14),
            top: sheet.top + sd(36),
            right: sheet.right - sd(14),
            bottom: sheet.top + sd(38),
        };
        let _ = FillRect(mem_dc, &hr1, theme.br_ink);

        // Live Cat Preview Box
        let pv_rc = RECT {
            left: sheet.left + sd(14),
            top: sheet.top + sd(46),
            right: sheet.right - sd(14),
            bottom: sheet.top + sd(218),
        };
        let _ = FillRect(mem_dc, &pv_rc, theme.br_preview_bg);
        if s.preview_w > 0
            && s.preview_h > 0
            && s.preview_bgra.len() >= (s.preview_w as usize) * (s.preview_h as usize) * 4
        {
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: s.preview_w as i32,
                    biHeight: -(s.preview_h as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let box_w = pv_rc.right - pv_rc.left - bw * 2;
            let box_h = pv_rc.bottom - pv_rc.top - bw * 2;
            let scale_fit = ((box_w as f32 / s.preview_w as f32)
                .min(box_h as f32 / s.preview_h as f32))
            .max(0.1);
            let dst_w = (s.preview_w as f32 * scale_fit).round() as i32;
            let dst_h = (s.preview_h as f32 * scale_fit).round() as i32;
            let dst_x = pv_rc.left + bw + (box_w - dst_w) / 2;
            let dst_y = pv_rc.top + bw + (box_h - dst_h) / 2;
            let _ = StretchDIBits(
                mem_dc,
                dst_x,
                dst_y,
                dst_w,
                dst_h,
                0,
                0,
                s.preview_w as i32,
                s.preview_h as i32,
                Some(s.preview_bgra.as_ptr().cast()),
                &bmi,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }
        draw_thick_border(mem_dc, pv_rc, theme.br_ink, bw);

        // Spec Ledger Table
        let skin_val = if let Some(ref custom) = s.cfg.custom_skin {
            custom.clone()
        } else {
            let k = BUILTIN_SKINS
                .iter()
                .find(|(sk, _)| *sk == s.cfg.skin)
                .map(|(_, k)| *k)
                .unwrap_or(Key::SkinBlack);
            t(s.cfg.lang, k).to_string()
        };
        let acc_val = t(
            s.cfg.lang,
            match s.cfg.head_accessory {
                HeadAccessory::None => Key::AccNone,
                HeadAccessory::Glasses => Key::AccGlasses,
                HeadAccessory::Beanie => Key::AccBeanie,
                HeadAccessory::Bow => Key::AccBow,
                HeadAccessory::Crown => Key::AccCrown,
            },
        );
        let prop_val = t(
            s.cfg.lang,
            match s.cfg.desk_prop {
                DeskProp::None => Key::PropNone,
                DeskProp::CoffeeMug => Key::PropCoffeeMug,
                DeskProp::MiniPlant => Key::PropMiniPlant,
                DeskProp::DeskLamp => Key::PropDeskLamp,
                DeskProp::Cactus => Key::PropCactus,
            },
        );
        let kb_val = t(
            s.cfg.lang,
            match s.cfg.keyboard_theme {
                KeyboardTheme::Dark => Key::KeyboardThemeDark,
                KeyboardTheme::RetroBeige => Key::KeyboardThemeRetroBeige,
                KeyboardTheme::Pastel => Key::KeyboardThemePastel,
                KeyboardTheme::Mono => Key::KeyboardThemeMono,
            },
        );
        let led_val = t(
            s.cfg.lang,
            match s.cfg.rgb_led_mode {
                RgbLedMode::Off => Key::RgbLedOff,
                RgbLedMode::RainbowWave => Key::RgbLedRainbowWave,
                RgbLedMode::Breathing => Key::RgbLedBreathing,
                RgbLedMode::ReactiveFlash => Key::RgbLedReactiveFlash,
                RgbLedMode::Static => Key::RgbLedStatic,
            },
        );
        let scale_op_val = format!(
            "{}% / {}%",
            (s.cfg.scale * 100.0).round() as i32,
            (s.cfg.opacity * 100.0).round() as i32
        );
        let audio_val = if s.cfg.mute_all_sounds {
            t(lang, Key::SettingsSpecAudioMuted)
        } else {
            match s.cfg.audio_sync_mode {
                AudioSyncMode::Off => t(lang, Key::SettingsSpecAudioOff),
                AudioSyncMode::MediaOnly => t(lang, Key::SettingsSpecAudioMedia),
                AudioSyncMode::AnyAudio => t(lang, Key::SettingsSpecAudioAny),
            }
        };
        let pomo_val = format!(
            "{}/{}/{} ({}x)",
            s.cfg.pomodoro_focus_mins,
            s.cfg.pomodoro_break_mins,
            s.cfg.pomodoro_long_break_mins,
            s.cfg.pomodoro_sessions_before_long_break
        );

        let rows: [(&str, &str); 8] = [
            (t(lang, Key::SettingsSpecSkin), &skin_val),
            (t(lang, Key::SettingsSpecAccessory), acc_val),
            (t(lang, Key::SettingsSpecDeskProp), prop_val),
            (t(lang, Key::SettingsSpecKeyboard), kb_val),
            (t(lang, Key::SettingsSpecLedMode), led_val),
            (t(lang, Key::SettingsSpecScaleOpac), &scale_op_val),
            (t(lang, Key::SettingsSpecAudioSync), audio_val),
            (t(lang, Key::SettingsSpecPomodoro), &pomo_val),
        ];

        let mut ry = pv_rc.bottom + sd(12);
        let row_h = sd(26);
        let row_l = sheet.left + sd(14);
        let row_r = sheet.right - sd(14);
        let prev_div_p = SelectObject(mem_dc, theme.pen_divider);
        for (i, (k, v)) in rows.iter().enumerate() {
            let _ = SelectObject(mem_dc, theme.font_tag);
            SetTextColor(mem_dc, COL_MUTED);
            let mut krc = RECT {
                left: row_l,
                top: ry,
                right: row_l + sd(86),
                bottom: ry + row_h - 2,
            };
            draw_text_str(
                mem_dc,
                k,
                &mut krc,
                DT_LEFT.0 | DT_VCENTER.0 | DT_SINGLELINE.0,
            );

            let _ = SelectObject(mem_dc, theme.font_mono_bold);
            SetTextColor(mem_dc, COL_INK);
            let mut vrc = RECT {
                left: row_l + sd(88),
                top: ry,
                right: row_r,
                bottom: ry + row_h - 2,
            };
            draw_text_str(
                mem_dc,
                v,
                &mut vrc,
                DT_RIGHT.0 | DT_VCENTER.0 | DT_SINGLELINE.0 | DT_END_ELLIPSIS.0,
            );
            ry += row_h;
            if i + 1 < rows.len() {
                let _ = SelectObject(mem_dc, theme.pen_divider);
                let _ = MoveToEx(mem_dc, row_l, ry - 1, None);
                let _ = LineTo(mem_dc, row_r, ry - 1);
            }
        }
        let _ = SelectObject(mem_dc, prev_div_p);

        let hr2 = RECT {
            left: row_l,
            top: ry + sd(4),
            right: row_r,
            bottom: ry + sd(6),
        };
        let _ = FillRect(mem_dc, &hr2, theme.br_ink);

        // Bottom 3 Feature Status Stamps
        let stamp_y = sheet.bottom - sd(44);
        let stamp_h = sd(28);
        let stamp_w = ((row_r - row_l) - sd(12)) / 3;
        let stamps = [
            (t(lang, Key::SettingsStampPet), s.cfg.petting_enabled),
            (t(lang, Key::SettingsStampTurbo), s.cfg.turbo_typing_enabled),
            (
                t(lang, Key::SettingsStampRhythm),
                s.cfg.daily_rhythm_enabled,
            ),
        ];
        for (i, (label, on)) in stamps.iter().enumerate() {
            let sx = row_l + (i as i32) * (stamp_w + sd(6));
            let sr = RECT {
                left: sx,
                top: stamp_y,
                right: sx + stamp_w,
                bottom: stamp_y + stamp_h,
            };
            let _ = FillRect(
                mem_dc,
                &sr,
                if *on { theme.br_green } else { theme.br_white },
            );
            draw_thick_border(mem_dc, sr, theme.br_ink, bw);
            let _ = SelectObject(mem_dc, theme.font_tag);
            SetTextColor(mem_dc, if *on { COL_WHITE } else { COL_MUTED });
            let mut tr = sr;
            let txt = if *on {
                format!("{label} ✓")
            } else {
                format!("{label} ·")
            };
            draw_text_str(
                mem_dc,
                &txt,
                &mut tr,
                DT_CENTER.0 | DT_VCENTER.0 | DT_SINGLELINE.0,
            );
        }

        let _ = SelectObject(mem_dc, prev_f);
    });

    let _ = BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
    let _ = SelectObject(mem_dc, old_bmp);
    let _ = DeleteObject(bmp);
    let _ = DeleteDC(mem_dc);
}

unsafe extern "system" fn page_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        0x0318 => {
            // WM_PRINTCLIENT
            paint_page(hwnd, HDC(wparam.0 as *mut _));
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            paint_page(hwnd, hdc);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_COMMAND | WM_DRAWITEM => {
            if let Ok(parent) = GetParent(hwnd) {
                if !parent.0.is_null() {
                    return SendMessageW(parent, msg, wparam, lparam);
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
            let hdc = HDC(wparam.0 as *mut _);
            let ctrl = HWND(lparam.0 as *mut _);
            let res = SETTINGS.with(|cell| {
                let Ok(guard) = cell.try_borrow() else {
                    return None;
                };
                let s = guard.as_ref()?;
                let is_status = ctrl == s.controls.lbl_hk_status;
                if is_status {
                    SetTextColor(hdc, COL_RED);
                } else if !IsWindowEnabled(ctrl).as_bool() {
                    SetTextColor(hdc, COL_MUTED);
                } else {
                    SetTextColor(hdc, COL_INK);
                }
                SetBkMode(hdc, OPAQUE);
                SetBkColor(hdc, COL_WHITE);
                Some(LRESULT(s.theme.br_white.0 as isize))
            });
            res.unwrap_or_else(|| DefWindowProcW(hwnd, msg, wparam, lparam))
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
        WM_ERASEBKGND => LRESULT(1),
        0x0318 => {
            // WM_PRINTCLIENT
            paint_main_window(hwnd, HDC(wparam.0 as *mut _));
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            paint_main_window(hwnd, hdc);
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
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
            if !dis.hDC.0.is_null() {
                draw_owner_item(dis);
                return LRESULT(1);
            }
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let new_raw_dpi = ((wparam.0 >> 16) & 0xFFFF) as u32;
            if new_raw_dpi == 0 {
                return LRESULT(0);
            }
            let suggested = if lparam.0 != 0 {
                Some(*(lparam.0 as *const RECT))
            } else {
                None
            };
            let mon = if let Some(ref sr) = suggested {
                MonitorFromRect(sr, MONITOR_DEFAULTTONEAREST)
            } else {
                MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)
            };
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let wa = if GetMonitorInfoW(mon, &mut mi).as_bool() {
                mi.rcWork
            } else {
                RECT {
                    left: 0,
                    top: 0,
                    right: 1920,
                    bottom: 1080,
                }
            };
            let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
            let mut nc_rect = RECT::default();
            let _ = AdjustWindowRectExForDpi(
                &mut nc_rect,
                style,
                false,
                Default::default(),
                new_raw_dpi,
            );
            let nc_w = nc_rect.right - nc_rect.left;
            let nc_h = nc_rect.bottom - nc_rect.top;
            let eff_dpi = compute_effective_dpi(
                new_raw_dpi,
                wa.right - wa.left,
                wa.bottom - wa.top,
                nc_w,
                nc_h,
            );
            let client_w = scale_px(CLIENT_W_DIP, eff_dpi);
            let client_h = scale_px(CLIENT_H_DIP, eff_dpi);
            let win_w = client_w + nc_w;
            let win_h = client_h + nc_h;
            let mut cur_rc = RECT::default();
            let _ = GetWindowRect(hwnd, &mut cur_rc);
            let raw_x = suggested.map(|r| r.left).unwrap_or(cur_rc.left);
            let raw_y = suggested.map(|r| r.top).unwrap_or(cur_rc.top);
            let pos_x = raw_x.clamp(wa.left, (wa.right - win_w).max(wa.left));
            let pos_y = raw_y.clamp(wa.top, (wa.bottom - win_h).max(wa.top));

            let new_theme = ThemeGdi::create(eff_dpi);
            let swapped = SETTINGS.with(|cell| {
                let Ok(mut guard) = cell.try_borrow_mut() else {
                    return None;
                };
                let s = guard.as_mut()?;
                let old_theme = std::mem::replace(&mut s.theme, new_theme);
                s.controls.dpi = eff_dpi;
                Some((
                    old_theme,
                    s.layout_items.clone(),
                    s.controls.pages[s.active_page.min(4)],
                    s.controls.ctrl_pomo_chart,
                    s.cfg.clone(),
                    s.today_ymd.clone(),
                ))
            });
            let Some((old_theme, layout_items, active_page, ctrl_pomo_chart, cfg, today_ymd)) =
                swapped
            else {
                new_theme.destroy();
                return LRESULT(0);
            };

            let _ = SetWindowPos(
                hwnd,
                HWND::default(),
                pos_x,
                pos_y,
                win_w,
                win_h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let factor = eff_dpi as f32 / 96.0;
            for item in &layout_items {
                if let Some(ed) = item.buddy_ed {
                    SendMessageW(item.hwnd, 0x0469, WPARAM(ed.0 as usize), LPARAM(0));
                    continue;
                }
                let x = (item.x_dip * factor).round() as i32;
                let y = (item.y_dip * factor).round() as i32;
                let w = (item.w_dip * factor).round().max(1.0) as i32;
                let h = if item.is_combo {
                    scale_px(180, eff_dpi)
                } else {
                    (item.h_dip * factor).round().max(1.0) as i32
                };
                let _ = MoveWindow(item.hwnd, x, y, w, h, false);
                if let Some(slot) = item.font {
                    set_font(item.hwnd, new_theme.font(slot));
                }
            }
            old_theme.destroy();

            if !ctrl_pomo_chart.0.is_null() && IsWindow(ctrl_pomo_chart).as_bool() {
                let mut rc = RECT::default();
                if GetClientRect(ctrl_pomo_chart, &mut rc).is_ok() {
                    let cw = (rc.right - rc.left).max(1) as u32;
                    let ch = (rc.bottom - rc.top).max(1) as u32;
                    let bars = build_pomodoro_7day_bars(&cfg.pomodoro_history, &today_ymd);
                    let bgra = meomeo_render::render_pomodoro_chart_bgra(&bars, cw, ch, cfg.lang);
                    SETTINGS.with(|cell| {
                        if let Ok(mut guard) = cell.try_borrow_mut() {
                            if let Some(s) = guard.as_mut() {
                                s.pomo_chart_bgra = bgra;
                                s.pomo_chart_w = cw;
                                s.pomo_chart_h = ch;
                            }
                        }
                    });
                }
            }

            let _ = InvalidateRect(hwnd, None, true);
            if !active_page.0.is_null() {
                let _ = InvalidateRect(active_page, None, true);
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
            if (ID_NAV_BASE..ID_NAV_BASE + 5).contains(&id) && code == BN_CLICKED {
                switch_page((id - ID_NAV_BASE) as usize);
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
                (ID_ED_GENTLE_NUDGE_MINS, EN_KILLFOCUS) => {
                    let v = read_edit_clamped(c.ed_gentle_nudge_mins, 15, 180, 50);
                    sync_edit_and_updown(c.ed_gentle_nudge_mins, c.ud_gentle_nudge_mins, v);
                    Some(AppCommand::SetGentleNudgeMinutes(v as u16))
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
                (ID_ED_TURBO_KPM, EN_KILLFOCUS) => {
                    let v = read_edit_clamped(c.ed_turbo_kpm, 100, 500, 200);
                    sync_edit_and_updown(c.ed_turbo_kpm, c.ud_turbo_kpm, v);
                    Some(AppCommand::SetTurboKpmThreshold(v))
                }
                (ID_BTN_OPEN_SKINS, BN_CLICKED) => Some(AppCommand::OpenSkinsFolder),
                (ID_BTN_CREATE_TEMPLATE, BN_CLICKED) => Some(AppCommand::CreateSkinTemplate),
                (ID_BTN_RELOAD_SKINS, BN_CLICKED) => Some(AppCommand::ReloadCustomSkins),
                (ID_RAD_AUDIO_OFF, BN_CLICKED) => {
                    Some(AppCommand::SetAudioSyncMode(AudioSyncMode::Off))
                }
                (ID_RAD_AUDIO_MEDIA, BN_CLICKED) => {
                    Some(AppCommand::SetAudioSyncMode(AudioSyncMode::MediaOnly))
                }
                (ID_RAD_AUDIO_ANY, BN_CLICKED) => {
                    Some(AppCommand::SetAudioSyncMode(AudioSyncMode::AnyAudio))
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
                (
                    ID_ED_POMO_FOCUS | ID_ED_POMO_SHORT | ID_ED_POMO_LONG | ID_ED_POMO_SESSIONS,
                    EN_KILLFOCUS,
                ) => {
                    let focus = read_edit_clamped(c.ed_pomo_focus, 1, 120, 25);
                    let short_break = read_edit_clamped(c.ed_pomo_short, 1, 60, 5);
                    let long_break = read_edit_clamped(c.ed_pomo_long, 1, 90, 15);
                    let sessions = read_edit_clamped(c.ed_pomo_sessions, 1, 12, 4);
                    match id {
                        ID_ED_POMO_FOCUS => {
                            sync_edit_and_updown(c.ed_pomo_focus, c.ud_pomo_focus, focus);
                        }
                        ID_ED_POMO_SHORT => {
                            sync_edit_and_updown(c.ed_pomo_short, c.ud_pomo_short, short_break);
                        }
                        ID_ED_POMO_LONG => {
                            sync_edit_and_updown(c.ed_pomo_long, c.ud_pomo_long, long_break);
                        }
                        _ => {
                            sync_edit_and_updown(c.ed_pomo_sessions, c.ud_pomo_sessions, sessions);
                        }
                    }
                    Some(AppCommand::SetPomodoroCustom {
                        focus,
                        short_break,
                        long_break,
                        sessions,
                    })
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
                                set_text(btn, t(s.cfg.lang, Key::HotkeyRecord));
                                let _ = InvalidateRect(btn, None, false);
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
                                set_text(btn, t(s.cfg.lang, k));
                                let _ = InvalidateRect(btn, None, false);
                            }
                            set_text(
                                s.controls.lbl_hk_status,
                                t(s.cfg.lang, Key::HotkeyPromptRecording),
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
                                        set_text(btn, t(s.cfg.lang, Key::HotkeyRecord));
                                        let _ = InvalidateRect(btn, None, false);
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
                                        set_text(btn, t(s.cfg.lang, Key::HotkeyRecord));
                                        let _ = InvalidateRect(btn, None, false);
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
                    .map(|s| (s.theme, s.recording_action.is_some(), s.on_command))
            });
            if let Some((theme, was_recording, on_command)) = taken {
                if was_recording {
                    on_command(AppCommand::ResumeHotkeys);
                }
                theme.destroy();
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rgb_colorref_packing() {
        assert_eq!(rgb(0x12, 0x34, 0x56).0, 0x0056_3412);
        assert_eq!(COL_MINT_BG.0, 0x00D9_EAD6);
    }

    #[test]
    fn test_slider_val_and_x_roundtrip() {
        assert_eq!(slider_val_from_x(0, 8, 100, 60, 150), 60);
        assert_eq!(slider_val_from_x(58, 8, 100, 60, 150), 105);
        assert_eq!(slider_val_from_x(200, 8, 100, 60, 150), 150);
        assert_eq!(slider_val_from_x(50, 8, 0, 60, 150), 60);
        assert_eq!(slider_val_from_x(50, 8, 100, 100, 100), 100);

        assert_eq!(slider_x_from_val(60, 8, 100, 60, 150), 8);
        assert_eq!(slider_x_from_val(150, 8, 100, 60, 150), 108);
        assert_eq!(slider_x_from_val(20, 8, 100, 60, 150), 8);
    }

    unsafe fn dummy_cmd(_cmd: AppCommand) {}

    #[test]
    fn test_compute_effective_dpi_clamps_small_work_area() {
        assert_eq!(compute_effective_dpi(96, 1920, 1040, 16, 39), 96);
        assert_eq!(compute_effective_dpi(120, 1920, 1040, 20, 48), 120);
        // 1366x768 @ 125% (work_h ~ 720): 610*1.25=763 overflows 720, so effective DPI scales down to fit
        let eff = compute_effective_dpi(120, 1366, 720, 20, 48);
        assert!((72..120).contains(&eff));
        assert!(scale_px(CLIENT_H_DIP, eff) + 48 <= 720 - 16);
    }

    #[test]
    fn test_settings_window_lifecycle_and_pages() {
        use windows::Win32::System::Threading::{
            GetCurrentProcess, GetGuiResources, GR_GDIOBJECTS,
        };
        use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, PeekMessageW, PM_REMOVE};

        unsafe {
            let hinst: HINSTANCE = windows::Win32::System::LibraryLoader::GetModuleHandleW(None)
                .unwrap_or_default()
                .into();
            let mut snap = SettingsSnapshot {
                cfg: Config::default(),
                custom_skin_names: vec![],
                active_custom_palette: None,
                is_portable: true,
                portable_fallback_used: false,
                today_ymd: "2026-12-12".to_string(),
            };
            let pump = || {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, HWND::default(), 0, 0, PM_REMOVE).as_bool() {
                    let _ = DispatchMessageW(&msg);
                }
            };

            // Warm up once so OS one-time GDI caches stabilize
            open_or_focus(hinst, HWND::default(), &snap, dummy_cmd);
            pump();
            close_if_open();
            pump();

            let proc_handle = GetCurrentProcess();
            let gdi_baseline = GetGuiResources(proc_handle, GR_GDIOBJECTS);

            for cycle in 0..10 {
                open_or_focus(hinst, HWND::default(), &snap, dummy_cmd);
                let shwnd = active_hwnd().expect("settings hwnd");
                if cycle == 0 {
                    for p in 0..5 {
                        switch_page(p);
                        sync_from_snapshot(&snap);
                        pump();
                    }
                    // Verify dependent controls disable/enable cleanly (F04.2)
                    snap.cfg.petting_enabled = false;
                    snap.cfg.audio_sync_mode = AudioSyncMode::Off;
                    sync_from_snapshot(&snap);
                    SETTINGS.with(|cell| {
                        let guard = cell.borrow();
                        let s = guard.as_ref().unwrap();
                        assert!(!IsWindowEnabled(s.controls.chk_petting_sound).as_bool());
                        assert!(!IsWindowEnabled(s.controls.chk_beat_visuals).as_bool());
                        assert!(!IsWindowEnabled(s.controls.cb_beat_sens).as_bool());
                    });
                    // Verify EN_KILLFOCUS clamps out-of-range numeric text (F04.2)
                    let (p0, ed_nudge) = SETTINGS.with(|cell| {
                        let guard = cell.borrow();
                        let s = guard.as_ref().unwrap();
                        (s.controls.pages[0], s.controls.ed_gentle_nudge_mins)
                    });
                    set_text(ed_nudge, "999");
                    let _ = SendMessageW(
                        p0,
                        WM_COMMAND,
                        WPARAM(
                            ((EN_KILLFOCUS as usize) << 16) | (ID_ED_GENTLE_NUDGE_MINS as usize),
                        ),
                        LPARAM(ed_nudge.0 as isize),
                    );
                    assert_eq!(read_edit_clamped(ed_nudge, 15, 180, 0), 180);
                }
                // Exercise dynamic WM_DPICHANGED across 144 -> 96 -> 120 DPI (F04.1)
                for dpi_val in [144usize, 96, 120] {
                    let r = RECT {
                        left: 40,
                        top: 40,
                        right: 960,
                        bottom: 700,
                    };
                    let _ = SendMessageW(
                        shwnd,
                        WM_DPICHANGED,
                        WPARAM((dpi_val << 16) | dpi_val),
                        LPARAM(&r as *const RECT as isize),
                    );
                }
                pump();
                close_if_open();
                pump();
                assert!(active_hwnd().is_none());
            }

            let gdi_after = GetGuiResources(proc_handle, GR_GDIOBJECTS);
            assert_eq!(
                gdi_after, gdi_baseline,
                "GDI object leak detected across 10 DPI+page cycles: before={gdi_baseline}, after={gdi_after}"
            );
        }
    }
}
