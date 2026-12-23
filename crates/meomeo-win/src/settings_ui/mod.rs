mod controls;
mod layout;
mod pages;
mod spec_sheet;
#[cfg(test)]
#[path = "../../tests/unit/settings_ui.rs"]
mod tests;
mod theme;

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use controls::{
    combo_sel, draw_owner_item, draw_pomo_chart, register_slider_class, set_text, to_wide_null,
    SliderData,
};
#[cfg(test)]
use layout::compute_effective_dpi;
use layout::{
    adjust_dpi_after_create, apply_dpi_relayout, apply_pack_scroll, compute_dpi_change_geometry,
    compute_initial_window_geometry, LayoutItem, SETTINGS_WINDOW_STYLE,
};
use meomeo_core::{
    build_pomodoro_7day_bars, palette_for_skin, t, validate_and_slugify_pack_name,
    validate_custom_skin_name, AudioSyncMode, Config, CustomPalette, FramePackManifest,
    FramePackMode, HotkeyAction, HotkeyBinding, Key, PomodoroChartBar, PomodoroPhase, SkinId,
    SkinNameError, DESK_PACK_COLS, DESK_PACK_ROWS, DESK_PACK_SMOOTH_ROWS, ROAM_PACK_COLS,
    ROAM_PACK_ROWS,
};
use meomeo_render::{
    decode_png_rgba_typed, FramePackImportError, LoadedFramePack, PomodoroChartLayout, Renderer,
    MAX_FRAME_PNG_BYTES,
};
use pages::{
    create_pages_and_controls, dispatch_page_command, paint_page,
    sync_appearance_subtab_visibility, sync_pages_from_snapshot, PACK_MAX_SCROLL_DIP,
    PACK_SUBTAB_CONTENT_H_DIP, PACK_VIEWPORT_H_DIP,
};
use spec_sheet::{paint_spec_sheet, render_cat_preview_bgra, PreviewPosePreset, PreviewVisualKey};
use theme::{
    draw_neo_box, draw_pill, draw_text_str, rgb, scale_px, tint_titlebar, ThemeGdi, COL_GREEN,
    COL_INK, COL_MUTED, COL_RED, COL_WHITE, HEADER_H_DIP, SIDEBAR_W_DIP,
};
use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject,
    EndPaint, FillRect, InvalidateRect, ScreenToClient, SelectObject, SetBkColor, SetBkMode,
    SetTextColor, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER, HDC, OPAQUE,
    PAINTSTRUCT, SRCCOPY, TRANSPARENT,
};
use windows::Win32::UI::Controls::Dialogs::{
    ChooseColorW, GetOpenFileNameW, GetSaveFileNameW, CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW,
    OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows::Win32::UI::Controls::{
    InitCommonControlsEx, DRAWITEMSTRUCT, ICC_BAR_CLASSES, ICC_STANDARD_CLASSES, ICC_UPDOWN_CLASS,
    INITCOMMONCONTROLSEX,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetKeyState, IsWindowEnabled, SetFocus,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, GetMessagePos, GetParent,
    GetScrollInfo, GetWindowRect, GetWindowTextW, IsChild, IsWindow, LoadCursorW, MessageBoxW,
    RegisterClassExW, SendMessageW, SetForegroundWindow, ShowWindow, BN_CLICKED, HMENU, IDCANCEL,
    IDC_ARROW, IDYES, MB_DEFBUTTON2, MB_ICONWARNING, MB_YESNO, MSG, SB_BOTTOM, SB_LINEDOWN,
    SB_LINEUP, SB_PAGEDOWN, SB_PAGEUP, SB_THUMBPOSITION, SB_THUMBTRACK, SB_TOP, SB_VERT,
    SCROLLINFO, SIF_TRACKPOS, SW_HIDE, SW_RESTORE, SW_SHOW, WM_CLOSE, WM_COMMAND, WM_CTLCOLOREDIT,
    WM_CTLCOLORLISTBOX, WM_CTLCOLORSTATIC, WM_DPICHANGED, WM_DRAWITEM, WM_ERASEBKGND, WM_KEYDOWN,
    WM_MOUSEWHEEL, WM_NCDESTROY, WM_PAINT, WM_SYSKEYDOWN, WM_VSCROLL, WNDCLASSEXW,
    WS_EX_CONTROLPARENT,
};

use crate::config_io::export_frame_template;
use crate::tray::AppCommand;

const SETTINGS_CLASS: PCWSTR = w!("MeoMeoSettingsWindow");
const PAGE_CLASS: PCWSTR = w!("MeoMeoSettingsPage");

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
const ID_BTN_CHECK_UPDATES: i32 = 2118;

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
const ID_SWATCH_BASE: i32 = 2220;
const ID_ED_SKIN_NAME: i32 = 2230;
const ID_BTN_SKIN_SAVE_NEW: i32 = 2231;
const ID_BTN_SKIN_RESET: i32 = 2232;
const ID_BTN_SKIN_DELETE: i32 = 2233;
const ID_BTN_APP_SUB_SKIN: i32 = 2240;
const ID_BTN_APP_SUB_PACK: i32 = 2241;
const ID_CB_PACK_SELECT: i32 = 2242;
const ID_BTN_PACK_DELETE: i32 = 2243;
const ID_BTN_PACK_TEMPLATE: i32 = 2244;
const ID_ED_PACK_NAME: i32 = 2245;
const ID_BTN_PACK_CREATE: i32 = 2246;
const ID_BTN_PACK_RELOAD: i32 = 2247;
const ID_BTN_PACK_MODE_DESK: i32 = 2248;
const ID_BTN_PACK_MODE_ROAM: i32 = 2249;
const ID_BTN_PACK_IMPORT_SHEET: i32 = 2250;
const ID_BTN_PACK_GRID: i32 = 2251;
const ID_BTN_PACK_ADD_ACC: i32 = 2252;
const ID_CB_PACK_ACC: i32 = 2253;
const ID_BTN_PACK_DEL_ACC: i32 = 2254;
const ID_CHK_PACK_SMOOTH: i32 = 2255;
const ID_ED_PACK_GUIDE: i32 = 2256;
// 2257 and 2258 are reserved retired legacy Card D Copy button IDs.
const ID_CHK_PACK_ACC_BASE: i32 = 2260;
const ID_BTN_PACK_RENAME: i32 = 2265;
const ID_BTN_PACK_DUPLICATE: i32 = 2266;
const ID_BTN_SPEC_POSE_BASE: i32 = 2270;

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
const ID_BTN_POMO_START_PAUSE: i32 = 2413;
const ID_BTN_POMO_SKIP: i32 = 2414;
const ID_BTN_POMO_STOP: i32 = 2415;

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

#[derive(Debug, Clone)]
pub struct SettingsSnapshot {
    pub cfg: Config,
    pub custom_skin_names: Vec<String>,
    pub active_custom_palette: Option<CustomPalette>,
    pub frame_packs: Vec<FramePackManifest>,
    pub active_frame_pack: Option<LoadedFramePack>,
    pub is_portable: bool,
    pub portable_fallback_used: bool,
    pub today_ymd: String,
    pub pomodoro_phase: PomodoroPhase,
    pub pomodoro_paused: bool,
    pub update_check_in_progress: bool,
}

pub type CommandCallback = unsafe fn(AppCommand);

#[derive(Clone, Copy)]
struct SettingsControls {
    hwnd: HWND,
    dpi: u32,
    nav_btns: [HWND; 5],
    pages: [HWND; 5],
    btn_close: HWND,
    btn_spec_pose: [HWND; 4],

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
    btn_check_updates: HWND,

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
    btn_swatches: [HWND; 7],
    ed_skin_name: HWND,
    btn_skin_save_new: HWND,
    btn_skin_reset: HWND,
    btn_skin_delete: HWND,
    lbl_skin_status: HWND,
    btn_app_sub_skin: HWND,
    btn_app_sub_pack: HWND,
    pack_viewport: HWND,
    cb_pack_select: HWND,
    btn_pack_delete: HWND,
    btn_pack_template: HWND,
    ed_pack_name: HWND,
    btn_pack_create: HWND,
    btn_pack_reload: HWND,
    btn_pack_rename: HWND,
    btn_pack_duplicate: HWND,
    lbl_pack_hint: HWND,
    btn_pack_mode_desk: HWND,
    btn_pack_mode_roam: HWND,
    btn_pack_import_sheet: HWND,
    chk_pack_smooth: HWND,
    btn_pack_grid: HWND,
    lbl_pack_smooth_warn: HWND,
    btn_pack_add_acc: HWND,
    cb_pack_acc: HWND,
    btn_pack_del_acc: HWND,
    chk_pack_acc: [HWND; 4],
    lbl_pack_acc_empty: HWND,
    ed_pack_guide: HWND,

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
    btn_pomo_start_pause: HWND,
    btn_pomo_skip: HWND,
    btn_pomo_stop: HWND,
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
    frame_packs: Vec<FramePackManifest>,
    active_frame_pack: Option<LoadedFramePack>,
    appearance_sub_tab: usize,
    pack_edit_mode: FramePackMode,
    pack_status_key: Option<(Key, bool)>,
    pack_scroll_dip: i32,
    last_pack_guide_key: Option<(FramePackMode, bool)>,
    is_portable: bool,
    portable_fallback_used: bool,
    today_ymd: String,
    pomodoro_phase: PomodoroPhase,
    pomodoro_paused: bool,
    update_check_in_progress: bool,
    on_command: CommandCallback,
    recording_action: Option<HotkeyAction>,
    hk_status_key: Option<Key>,
    slider_scale: SliderData,
    slider_opacity: SliderData,
    pomo_chart_bgra: Vec<u8>,
    pomo_chart_layout: Option<PomodoroChartLayout>,
    pomo_chart_bars: [PomodoroChartBar; 7],
    preview_renderer: Renderer,
    preview_pose: PreviewPosePreset,
    preview_key: Option<PreviewVisualKey>,
    preview_bgra: Vec<u8>,
    preview_w: u32,
    preview_h: u32,
    draft_palette: Option<CustomPalette>,
    skin_status_key: Option<(Key, bool)>,
    custom_colors: [COLORREF; 16],
}

thread_local! {
    static SETTINGS: RefCell<Option<SettingsWindowState>> = const { RefCell::new(None) };
    static IS_SYNCING_UI: Cell<bool> = const { Cell::new(false) };
}

fn with_settings<R>(f: impl FnOnce(&SettingsWindowState) -> R) -> Option<R> {
    SETTINGS.with(|cell| cell.try_borrow().ok().and_then(|g| g.as_ref().map(f)))
}

fn with_settings_mut<R>(f: impl FnOnce(&mut SettingsWindowState) -> R) -> Option<R> {
    SETTINGS.with(|cell| {
        cell.try_borrow_mut()
            .ok()
            .and_then(|mut g| g.as_mut().map(f))
    })
}

fn set_syncing_ui(val: bool) {
    IS_SYNCING_UI.with(|flag| flag.set(val));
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

        register_slider_class(hinst, cursor);
    });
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

    let geom = compute_initial_window_geometry(owner_hint);

    let title_w = to_wide_null(t(snap.cfg.lang, Key::SettingsWindowTitle));
    let Ok(hwnd) = CreateWindowExW(
        WS_EX_CONTROLPARENT,
        SETTINGS_CLASS,
        PCWSTR(title_w.as_ptr()),
        SETTINGS_WINDOW_STYLE,
        geom.pos_x,
        geom.pos_y,
        geom.win_w,
        geom.win_h,
        HWND::default(),
        HMENU::default(),
        hinst,
        None,
    ) else {
        return;
    };

    tint_titlebar(hwnd);

    let (real_dpi, client_w, client_h) = adjust_dpi_after_create(hwnd, &geom);
    let theme = ThemeGdi::create(real_dpi);
    let (controls, layout_items) =
        create_pages_and_controls(hwnd, hinst, real_dpi, client_w, client_h, &theme, snap);

    let scale_pct = (snap.cfg.scale * 100.0).round().clamp(60.0, 150.0) as i32;
    let op_pct = (snap.cfg.opacity * 100.0).round().clamp(40.0, 100.0) as i32;

    SETTINGS.with(|cell| {
        *cell.borrow_mut() = Some(SettingsWindowState {
            controls,
            layout_items,
            theme,
            active_page: 0,
            cfg: snap.cfg.clone(),
            custom_skin_names: snap.custom_skin_names.clone(),
            active_custom_palette: snap.active_custom_palette,
            frame_packs: snap.frame_packs.clone(),
            active_frame_pack: snap.active_frame_pack.clone(),
            appearance_sub_tab: usize::from(snap.cfg.active_frame_pack.is_some()),
            pack_edit_mode: FramePackMode::Desk,
            pack_status_key: None,
            pack_scroll_dip: 0,
            last_pack_guide_key: None,
            is_portable: snap.is_portable,
            portable_fallback_used: snap.portable_fallback_used,
            today_ymd: snap.today_ymd.clone(),
            pomodoro_phase: snap.pomodoro_phase,
            pomodoro_paused: snap.pomodoro_paused,
            update_check_in_progress: snap.update_check_in_progress,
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
            pomo_chart_layout: None,
            pomo_chart_bars: std::array::from_fn(|i| PomodoroChartBar {
                date: String::new(),
                weekday: i as u8,
                sessions: 0,
                focus_minutes: 0,
                is_today: false,
            }),
            preview_renderer: Renderer::new(),
            preview_pose: PreviewPosePreset::Idle,
            preview_key: None,
            preview_bgra: Vec::new(),
            preview_w: 0,
            preview_h: 0,
            draft_palette: None,
            skin_status_key: None,
            custom_colors: [COLORREF(0x00FF_FFFF); 16],
        });
    });

    sync_from_snapshot(snap);
    sync_pack_scroll(None);
    let _ = ShowWindow(hwnd, SW_SHOW);
    let _ = SetForegroundWindow(hwnd);
}

unsafe fn sync_pack_scroll(new_scroll_opt: Option<i32>) {
    let info = SETTINGS.with(|cell| {
        let Ok(mut guard) = cell.try_borrow_mut() else {
            return None;
        };
        let s = guard.as_mut()?;
        let show_bar = s.appearance_sub_tab == 1;
        if let Some(new_val) = new_scroll_opt {
            s.pack_scroll_dip = if show_bar {
                new_val.clamp(0, PACK_MAX_SCROLL_DIP)
            } else {
                0
            };
        } else if !show_bar {
            s.pack_scroll_dip = 0;
        }
        Some((
            s.controls.pack_viewport,
            s.controls.dpi,
            s.layout_items.clone(),
            s.pack_scroll_dip,
        ))
    });
    if let Some((viewport, dpi, items, scroll_dip)) = info {
        apply_pack_scroll(
            viewport,
            dpi,
            &items,
            scroll_dip,
            PACK_SUBTAB_CONTENT_H_DIP,
            PACK_VIEWPORT_H_DIP,
        );
    }
}

unsafe fn point_in_hwnd(hwnd: HWND, pt: POINT) -> bool {
    let mut rc = RECT::default();
    !hwnd.0.is_null()
        && GetWindowRect(hwnd, &mut rc).is_ok()
        && pt.x >= rc.left
        && pt.x < rc.right
        && pt.y >= rc.top
        && pt.y < rc.bottom
}

fn active_pack_is_smooth(cfg: &Config, packs: &[FramePackManifest]) -> bool {
    cfg.active_frame_pack
        .as_deref()
        .and_then(|id| packs.iter().find(|p| p.id == id))
        .is_some_and(|p| p.desk_smooth)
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

fn skin_name_error_to_key(err: SkinNameError) -> Key {
    match err {
        SkinNameError::Empty => Key::SkinErrEmpty,
        SkinNameError::TooLong => Key::SkinErrTooLong,
        SkinNameError::StartsWithUnderscore => Key::SkinErrUnderscore,
        SkinNameError::PathTraversal | SkinNameError::InvalidChars => Key::SkinErrInvalidChars,
        SkinNameError::ReservedDeviceName => Key::SkinErrReservedName,
        SkinNameError::DuplicateName => Key::SkinErrDuplicate,
        SkinNameError::TooManySkins => Key::SkinErrTooMany,
    }
}

unsafe fn pick_color_win32(
    owner: HWND,
    initial: [u8; 3],
    custom_colors: &mut [COLORREF; 16],
) -> Option<[u8; 3]> {
    let mut cc = CHOOSECOLORW {
        lStructSize: std::mem::size_of::<CHOOSECOLORW>() as u32,
        hwndOwner: owner,
        rgbResult: rgb(initial[0], initial[1], initial[2]),
        lpCustColors: custom_colors.as_mut_ptr(),
        Flags: CC_RGBINIT | CC_FULLOPEN,
        ..Default::default()
    };
    if ChooseColorW(&mut cc).as_bool() {
        let c = cc.rgbResult.0;
        Some([
            (c & 0xFF) as u8,
            ((c >> 8) & 0xFF) as u8,
            ((c >> 16) & 0xFF) as u8,
        ])
    } else {
        None
    }
}

unsafe fn pick_png_file_win32(owner: HWND, save_mode: bool, default_name: &str) -> Option<PathBuf> {
    let filter: Vec<u16> = "PNG Images (*.png)\0*.png\0\0".encode_utf16().collect();
    let mut file_buf = [0u16; 1024];
    if save_mode && !default_name.is_empty() {
        let def_w: Vec<u16> = default_name.encode_utf16().collect();
        let n = def_w.len().min(file_buf.len() - 1);
        file_buf[..n].copy_from_slice(&def_w[..n]);
    }
    let def_ext = w!("png");
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        nFilterIndex: 1,
        lpstrFile: PWSTR(file_buf.as_mut_ptr()),
        nMaxFile: file_buf.len() as u32,
        lpstrDefExt: def_ext,
        Flags: if save_mode {
            OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR
        } else {
            OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR
        },
        ..Default::default()
    };
    let ok = if save_mode {
        GetSaveFileNameW(&mut ofn).as_bool()
    } else {
        GetOpenFileNameW(&mut ofn).as_bool()
    };
    if !ok {
        return None;
    }
    let end = file_buf
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(file_buf.len());
    let path_str = String::from_utf16_lossy(&file_buf[..end]);
    if path_str.is_empty() {
        None
    } else {
        Some(PathBuf::from(path_str))
    }
}

fn import_error_to_key(err: FramePackImportError) -> Key {
    match err {
        FramePackImportError::FileTooLarge => Key::PackErrFileTooLarge,
        FramePackImportError::DimensionsTooLarge => Key::PackErrDimensionsTooLarge,
        FramePackImportError::PixelCountTooLarge => Key::PackErrPixelCountTooLarge,
        FramePackImportError::InvalidPng => Key::PackErrInvalidPng,
        FramePackImportError::InvalidPackName => Key::PackErrInvalidPackName,
        FramePackImportError::IoError => Key::PackErrIoError,
        FramePackImportError::InvalidCellSize => Key::PackErrInvalidCellSize,
    }
}

fn read_validated_png_bytes(path: &Path) -> Result<Vec<u8>, FramePackImportError> {
    let meta = fs::metadata(path).map_err(|_| FramePackImportError::IoError)?;
    if !meta.is_file() {
        return Err(FramePackImportError::IoError);
    }
    if meta.len() > MAX_FRAME_PNG_BYTES as u64 {
        return Err(FramePackImportError::FileTooLarge);
    }
    let bytes = fs::read(path).map_err(|_| FramePackImportError::IoError)?;
    decode_png_rgba_typed(&bytes)?;
    Ok(bytes)
}

fn snapshot_from_state(s: &SettingsWindowState) -> SettingsSnapshot {
    SettingsSnapshot {
        cfg: s.cfg.clone(),
        custom_skin_names: s.custom_skin_names.clone(),
        active_custom_palette: s.active_custom_palette,
        frame_packs: s.frame_packs.clone(),
        active_frame_pack: s.active_frame_pack.clone(),
        is_portable: s.is_portable,
        portable_fallback_used: s.portable_fallback_used,
        today_ymd: s.today_ymd.clone(),
        pomodoro_phase: s.pomodoro_phase,
        pomodoro_paused: s.pomodoro_paused,
        update_check_in_progress: s.update_check_in_progress,
    }
}

fn refresh_preview_in_state(s: &mut SettingsWindowState) {
    let snap = snapshot_from_state(s);
    let effective = s.draft_palette.or(s.active_custom_palette);
    let key = PreviewVisualKey::from_snap_with_palette(&snap, effective, s.preview_pose);
    if s.preview_key != Some(key) {
        let (bgra, pw, ph) =
            render_cat_preview_bgra(&mut s.preview_renderer, &snap, effective, s.preview_pose);
        s.preview_bgra = bgra;
        s.preview_w = pw;
        s.preview_h = ph;
        s.preview_key = Some(key);
    }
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
        let prev_pomo_ui = (state.pomodoro_phase, state.pomodoro_paused, state.cfg.lang);
        let prev_update_ui = (state.update_check_in_progress, state.cfg.lang);
        let custom_reloaded = state.custom_skin_names != snap.custom_skin_names;
        let skin_changed = state.cfg.skin != snap.cfg.skin
            || state.cfg.custom_skin != snap.cfg.custom_skin
            || state.active_custom_palette != snap.active_custom_palette;
        let pack_changed = state.cfg.active_frame_pack != snap.cfg.active_frame_pack
            || state.active_frame_pack.as_ref().map(|p| p.state_hash)
                != snap.active_frame_pack.as_ref().map(|p| p.state_hash);
        state.cfg = snap.cfg.clone();
        state.custom_skin_names = snap.custom_skin_names.clone();
        state.active_custom_palette = snap.active_custom_palette;
        state.frame_packs = snap.frame_packs.clone();
        state.active_frame_pack = snap.active_frame_pack.clone();
        state.is_portable = snap.is_portable;
        state.portable_fallback_used = snap.portable_fallback_used;
        state.today_ymd = snap.today_ymd.clone();
        state.pomodoro_phase = snap.pomodoro_phase;
        state.pomodoro_paused = snap.pomodoro_paused;
        state.update_check_in_progress = snap.update_check_in_progress;

        if skin_changed {
            state.draft_palette = None;
            state.skin_status_key = None;
        }
        if pack_changed {
            state.pack_status_key = None;
        }
        if custom_reloaded {
            state.preview_renderer.invalidate_atlas_cache();
            state.preview_key = None;
        }
        refresh_preview_in_state(state);

        let scale_pct = (snap.cfg.scale * 100.0).round().clamp(60.0, 150.0) as i32;
        if !state.slider_scale.dragging {
            state.slider_scale.val = scale_pct;
        }
        let op_pct = (snap.cfg.opacity * 100.0).round().clamp(40.0, 100.0) as i32;
        if !state.slider_opacity.dragging {
            state.slider_opacity.val = op_pct;
        }

        let pomo_ui_changed =
            prev_pomo_ui != (state.pomodoro_phase, state.pomodoro_paused, state.cfg.lang);
        let update_ui_changed = prev_update_ui != (state.update_check_in_progress, state.cfg.lang);
        let active_acc_count = state
            .cfg
            .active_frame_pack
            .as_deref()
            .and_then(|id| state.frame_packs.iter().find(|p| p.id == id))
            .map(|p| p.accessories(state.pack_edit_mode).len())
            .unwrap_or(0);
        let smooth_now = active_pack_is_smooth(&state.cfg, &state.frame_packs);
        let guide_key = (state.pack_edit_mode, smooth_now);
        let guide_changed = state.last_pack_guide_key != Some(guide_key);
        state.last_pack_guide_key = Some(guide_key);
        Some((
            state.controls,
            state.recording_action,
            state.hk_status_key,
            state.draft_palette.is_some(),
            state.skin_status_key,
            state.appearance_sub_tab,
            state.pack_edit_mode,
            state.pack_status_key,
            guide_changed,
            active_acc_count,
            pomo_ui_changed,
            update_ui_changed,
        ))
    });
    let Some((
        c,
        recording_action,
        hk_status_key,
        has_draft_palette,
        skin_status_key,
        appearance_sub_tab,
        pack_edit_mode,
        pack_status_key,
        guide_changed,
        active_acc_count,
        pomo_ui_changed,
        update_ui_changed,
    )) = info
    else {
        return;
    };

    IS_SYNCING_UI.with(|flag| flag.set(true));

    let chart_buf = sync_pages_from_snapshot(
        &c,
        snap,
        recording_action,
        hk_status_key,
        has_draft_palette,
        skin_status_key,
        appearance_sub_tab,
        pack_edit_mode,
        pack_status_key,
        guide_changed,
        pomo_ui_changed,
        update_ui_changed,
    );
    sync_appearance_subtab_visibility(&c, appearance_sub_tab, active_acc_count);

    IS_SYNCING_UI.with(|flag| flag.set(false));

    if let Some((bgra, layout, bars)) = chart_buf {
        SETTINGS.with(|cell| {
            if let Ok(mut guard) = cell.try_borrow_mut() {
                if let Some(s) = guard.as_mut() {
                    s.pomo_chart_bgra = bgra;
                    s.pomo_chart_layout = Some(layout);
                    s.pomo_chart_bars = bars;
                }
            }
        });
        let _ = InvalidateRect(c.ctrl_pomo_chart, None, false);
    }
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
        paint_spec_sheet(mem_dc, s, w, h);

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
            let grand_parent = SETTINGS.with(|cell| {
                let Ok(guard) = cell.try_borrow() else {
                    return None;
                };
                let s = guard.as_ref()?;
                if hwnd == s.controls.pack_viewport {
                    Some(s.controls.hwnd)
                } else {
                    None
                }
            });
            if let Some(root) = grand_parent {
                if !root.0.is_null() {
                    return SendMessageW(root, msg, wparam, lparam);
                }
            }
            if let Ok(parent) = GetParent(hwnd) {
                if !parent.0.is_null() {
                    return SendMessageW(parent, msg, wparam, lparam);
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_VSCROLL => {
            let scroll_state = SETTINGS.with(|cell| {
                let Ok(guard) = cell.try_borrow() else {
                    return None;
                };
                let s = guard.as_ref()?;
                if hwnd != s.controls.pack_viewport || s.appearance_sub_tab != 1 {
                    return None;
                }
                Some(s.pack_scroll_dip)
            });
            if let Some(cur) = scroll_state {
                let code = (wparam.0 & 0xFFFF) as u32;
                let next = if code == SB_LINEUP.0 as u32 {
                    cur - 24
                } else if code == SB_LINEDOWN.0 as u32 {
                    cur + 24
                } else if code == SB_PAGEUP.0 as u32 {
                    cur - 180
                } else if code == SB_PAGEDOWN.0 as u32 {
                    cur + 180
                } else if code == SB_TOP.0 as u32 {
                    0
                } else if code == SB_BOTTOM.0 as u32 {
                    PACK_MAX_SCROLL_DIP
                } else if code == SB_THUMBTRACK.0 as u32 || code == SB_THUMBPOSITION.0 as u32 {
                    let mut si = SCROLLINFO {
                        cbSize: std::mem::size_of::<SCROLLINFO>() as u32,
                        fMask: SIF_TRACKPOS,
                        ..Default::default()
                    };
                    if GetScrollInfo(hwnd, SB_VERT, &mut si).is_ok() {
                        si.nTrackPos
                    } else {
                        cur
                    }
                } else {
                    cur
                };
                sync_pack_scroll(Some(next));
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_MOUSEWHEEL => {
            let wheel_info = SETTINGS.with(|cell| {
                let Ok(guard) = cell.try_borrow() else {
                    return None;
                };
                let s = guard.as_ref()?;
                if (hwnd != s.controls.pack_viewport && hwnd != s.controls.pages[1])
                    || s.appearance_sub_tab != 1
                {
                    return None;
                }
                Some((
                    s.pack_scroll_dip,
                    s.controls.pack_viewport,
                    s.controls.ed_pack_guide,
                ))
            });
            if let Some((cur, viewport, ed_guide)) = wheel_info {
                let pt = POINT {
                    x: (lparam.0 & 0xFFFF) as i16 as i32,
                    y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
                };
                if point_in_hwnd(viewport, pt) && !point_in_hwnd(ed_guide, pt) {
                    let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as i32;
                    let step = -((delta * 36) / 120);
                    sync_pack_scroll(Some(cur + step));
                    return LRESULT(0);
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
                let is_hk_err = ctrl == s.controls.lbl_hk_status;
                let is_skin_status = ctrl == s.controls.lbl_skin_status;
                let is_pack_hint = ctrl == s.controls.lbl_pack_hint;
                let is_pack_warn = ctrl == s.controls.lbl_pack_smooth_warn;
                if is_hk_err {
                    SetTextColor(hdc, COL_RED);
                } else if is_skin_status {
                    let is_err = s.skin_status_key.is_some_and(|(_, err)| err);
                    SetTextColor(hdc, if is_err { COL_RED } else { COL_MUTED });
                } else if is_pack_hint {
                    let is_err = s.pack_status_key.is_some_and(|(_, err)| err);
                    SetTextColor(hdc, if is_err { COL_RED } else { COL_MUTED });
                } else if is_pack_warn {
                    let smooth = active_pack_is_smooth(&s.cfg, &s.frame_packs);
                    SetTextColor(hdc, if smooth { COL_RED } else { COL_MUTED });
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
                draw_pomo_chart(dis);
                return LRESULT(1);
            }
            if !dis.hDC.0.is_null() {
                draw_owner_item(dis);
                return LRESULT(1);
            }
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let Some(geom) = compute_dpi_change_geometry(hwnd, wparam, lparam) else {
                return LRESULT(0);
            };
            let new_theme = ThemeGdi::create(geom.eff_dpi);
            let swapped = SETTINGS.with(|cell| {
                let Ok(mut guard) = cell.try_borrow_mut() else {
                    return None;
                };
                let s = guard.as_mut()?;
                let old_theme = std::mem::replace(&mut s.theme, new_theme);
                s.controls.dpi = geom.eff_dpi;
                Some((
                    old_theme,
                    s.layout_items.clone(),
                    s.controls.pages[s.active_page.min(4)],
                    s.controls.ctrl_pomo_chart,
                    s.cfg.clone(),
                    s.today_ymd.clone(),
                    s.pack_scroll_dip,
                ))
            });
            let Some((
                old_theme,
                layout_items,
                active_page,
                ctrl_pomo_chart,
                cfg,
                today_ymd,
                pack_scroll_dip,
            )) = swapped
            else {
                new_theme.destroy();
                return LRESULT(0);
            };

            apply_dpi_relayout(hwnd, &geom, &layout_items, &new_theme, pack_scroll_dip);
            old_theme.destroy();
            sync_pack_scroll(None);

            if !ctrl_pomo_chart.0.is_null() && IsWindow(ctrl_pomo_chart).as_bool() {
                let mut rc = RECT::default();
                if GetClientRect(ctrl_pomo_chart, &mut rc).is_ok() {
                    let cw = (rc.right - rc.left).max(1) as u32;
                    let ch = (rc.bottom - rc.top).max(1) as u32;
                    let bars = build_pomodoro_7day_bars(&cfg.pomodoro_history, &today_ymd);
                    let (bgra, layout) = meomeo_render::render_pomodoro_chart_bgra_with_layout(
                        &bars, cw, ch, cfg.lang, false,
                    );
                    SETTINGS.with(|cell| {
                        if let Ok(mut guard) = cell.try_borrow_mut() {
                            if let Some(s) = guard.as_mut() {
                                s.pomo_chart_bgra = bgra;
                                s.pomo_chart_layout = Some(layout);
                                s.pomo_chart_bars = bars;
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
        WM_MOUSEWHEEL => {
            let wheel_info = SETTINGS.with(|cell| {
                let Ok(guard) = cell.try_borrow() else {
                    return None;
                };
                let s = guard.as_ref()?;
                if s.active_page != 1 || s.appearance_sub_tab != 1 {
                    return None;
                }
                Some((
                    s.pack_scroll_dip,
                    s.controls.pack_viewport,
                    s.controls.ed_pack_guide,
                ))
            });
            if let Some((cur, viewport, ed_guide)) = wheel_info {
                let pt = POINT {
                    x: (lparam.0 & 0xFFFF) as i16 as i32,
                    y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
                };
                if point_in_hwnd(viewport, pt) && !point_in_hwnd(ed_guide, pt) {
                    let delta = ((wparam.0 >> 16) & 0xFFFF) as i16 as i32;
                    let step = -((delta * 36) / 120);
                    sync_pack_scroll(Some(cur + step));
                    return LRESULT(0);
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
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
                (x, BN_CLICKED)
                    if (ID_BTN_SPEC_POSE_BASE..ID_BTN_SPEC_POSE_BASE + 4).contains(&x) =>
                {
                    let next = PreviewPosePreset::from_index((x - ID_BTN_SPEC_POSE_BASE) as usize);
                    let btns = SETTINGS.with(|cell| {
                        cell.try_borrow_mut().ok().and_then(|mut g| {
                            let s = g.as_mut()?;
                            if s.preview_pose == next {
                                return None;
                            }
                            s.preview_pose = next;
                            refresh_preview_in_state(s);
                            Some(s.controls.btn_spec_pose)
                        })
                    });
                    if let Some(btns) = btns {
                        for btn in btns {
                            let _ = InvalidateRect(btn, None, false);
                        }
                        let _ = InvalidateRect(hwnd, None, false);
                    }
                    None
                }
                (ID_BTN_APP_SUB_SKIN | ID_BTN_APP_SUB_PACK, BN_CLICKED) => {
                    let target_sub = usize::from(id == ID_BTN_APP_SUB_PACK);
                    let info = SETTINGS.with(|cell| {
                        cell.try_borrow_mut().ok().and_then(|mut g| {
                            let s = g.as_mut()?;
                            s.appearance_sub_tab = target_sub;
                            let acc_cnt = s
                                .cfg
                                .active_frame_pack
                                .as_deref()
                                .and_then(|pid| s.frame_packs.iter().find(|p| p.id == pid))
                                .map(|p| p.accessories(s.pack_edit_mode).len())
                                .unwrap_or(0);
                            Some((s.controls, acc_cnt))
                        })
                    });
                    if let Some((ctrl, acc_cnt)) = info {
                        sync_appearance_subtab_visibility(&ctrl, target_sub, acc_cnt);
                        sync_pack_scroll(Some(0));
                        let _ = InvalidateRect(ctrl.btn_app_sub_skin, None, false);
                        let _ = InvalidateRect(ctrl.btn_app_sub_pack, None, false);
                        let _ = InvalidateRect(ctrl.pages[1], None, true);
                    }
                    None
                }
                (ID_CB_PACK_SELECT, 1 /* CBN_SELCHANGE */) => {
                    let sel = combo_sel(c.cb_pack_select);
                    let pack_id = if sel == 0 {
                        None
                    } else {
                        SETTINGS.with(|cell| {
                            cell.try_borrow().ok().and_then(|g| {
                                g.as_ref()?.frame_packs.get(sel - 1).map(|p| p.id.clone())
                            })
                        })
                    };
                    Some(AppCommand::SelectFramePack(pack_id))
                }
                (ID_BTN_PACK_CREATE, BN_CLICKED) => {
                    let mut buf = [0u16; 96];
                    let len = GetWindowTextW(c.ed_pack_name, &mut buf).max(0) as usize;
                    let raw_name = String::from_utf16_lossy(&buf[..len]);
                    let check = SETTINGS.with(|cell| {
                        cell.try_borrow().ok().and_then(|g| {
                            let s = g.as_ref()?;
                            let ids: Vec<String> =
                                s.frame_packs.iter().map(|p| p.id.clone()).collect();
                            let names: Vec<String> =
                                s.frame_packs.iter().map(|p| p.name.clone()).collect();
                            Some((
                                validate_and_slugify_pack_name(&raw_name, &ids, &names),
                                s.cfg.lang,
                            ))
                        })
                    });
                    match check {
                        Some((Ok((_, clean_name)), _)) => {
                            set_text(c.ed_pack_name, "");
                            Some(AppCommand::CreateFramePack(clean_name))
                        }
                        Some((Err(err), lang)) => {
                            let err_key = skin_name_error_to_key(err);
                            SETTINGS.with(|cell| {
                                if let Ok(mut g) = cell.try_borrow_mut() {
                                    if let Some(s) = g.as_mut() {
                                        s.pack_status_key = Some((err_key, true));
                                    }
                                }
                            });
                            set_text(c.lbl_pack_hint, t(lang, err_key));
                            let _ = InvalidateRect(c.lbl_pack_hint, None, true);
                            let _ = SetFocus(c.ed_pack_name);
                            None
                        }
                        None => None,
                    }
                }
                (ID_BTN_PACK_RENAME, BN_CLICKED) => {
                    if IsWindowEnabled(c.btn_pack_rename).as_bool() {
                        let mut buf = [0u16; 96];
                        let len = GetWindowTextW(c.ed_pack_name, &mut buf).max(0) as usize;
                        let raw_name = String::from_utf16_lossy(&buf[..len]);
                        let check = SETTINGS.with(|cell| {
                            cell.try_borrow().ok().and_then(|g| {
                                let s = g.as_ref()?;
                                let pack_id = s.cfg.active_frame_pack.clone()?;
                                let other_ids: Vec<String> = s
                                    .frame_packs
                                    .iter()
                                    .filter(|p| p.id != pack_id)
                                    .map(|p| p.id.clone())
                                    .collect();
                                let other_names: Vec<String> = s
                                    .frame_packs
                                    .iter()
                                    .filter(|p| p.id != pack_id)
                                    .map(|p| p.name.clone())
                                    .collect();
                                Some((
                                    pack_id,
                                    validate_and_slugify_pack_name(
                                        &raw_name,
                                        &other_ids,
                                        &other_names,
                                    ),
                                    s.cfg.lang,
                                ))
                            })
                        });
                        match check {
                            Some((pack_id, Ok((_, clean_name)), _)) => {
                                set_text(c.ed_pack_name, "");
                                Some(AppCommand::RenameFramePack(pack_id, clean_name))
                            }
                            Some((_, Err(err), lang)) => {
                                let err_key = skin_name_error_to_key(err);
                                SETTINGS.with(|cell| {
                                    if let Ok(mut g) = cell.try_borrow_mut() {
                                        if let Some(s) = g.as_mut() {
                                            s.pack_status_key = Some((err_key, true));
                                        }
                                    }
                                });
                                set_text(c.lbl_pack_hint, t(lang, err_key));
                                let _ = InvalidateRect(c.lbl_pack_hint, None, true);
                                let _ = SetFocus(c.ed_pack_name);
                                None
                            }
                            None => None,
                        }
                    } else {
                        None
                    }
                }
                (ID_BTN_PACK_DUPLICATE, BN_CLICKED) => {
                    if IsWindowEnabled(c.btn_pack_duplicate).as_bool() {
                        let mut buf = [0u16; 96];
                        let len = GetWindowTextW(c.ed_pack_name, &mut buf).max(0) as usize;
                        let raw_name = String::from_utf16_lossy(&buf[..len]);
                        let check = SETTINGS.with(|cell| {
                            cell.try_borrow().ok().and_then(|g| {
                                let s = g.as_ref()?;
                                let pack_id = s.cfg.active_frame_pack.clone()?;
                                let ids: Vec<String> =
                                    s.frame_packs.iter().map(|p| p.id.clone()).collect();
                                let names: Vec<String> =
                                    s.frame_packs.iter().map(|p| p.name.clone()).collect();
                                Some((
                                    pack_id,
                                    validate_and_slugify_pack_name(&raw_name, &ids, &names),
                                    s.cfg.lang,
                                ))
                            })
                        });
                        match check {
                            Some((pack_id, Ok((_, clean_name)), _)) => {
                                set_text(c.ed_pack_name, "");
                                Some(AppCommand::DuplicateFramePack(pack_id, clean_name))
                            }
                            Some((_, Err(err), lang)) => {
                                let err_key = skin_name_error_to_key(err);
                                SETTINGS.with(|cell| {
                                    if let Ok(mut g) = cell.try_borrow_mut() {
                                        if let Some(s) = g.as_mut() {
                                            s.pack_status_key = Some((err_key, true));
                                        }
                                    }
                                });
                                set_text(c.lbl_pack_hint, t(lang, err_key));
                                let _ = InvalidateRect(c.lbl_pack_hint, None, true);
                                let _ = SetFocus(c.ed_pack_name);
                                None
                            }
                            None => None,
                        }
                    } else {
                        None
                    }
                }
                (ID_BTN_PACK_DELETE, BN_CLICKED) => {
                    if IsWindowEnabled(c.btn_pack_delete).as_bool() {
                        let info = SETTINGS.with(|cell| {
                            cell.try_borrow().ok().and_then(|g| {
                                let s = g.as_ref()?;
                                let id = s.cfg.active_frame_pack.clone()?;
                                let name = s
                                    .frame_packs
                                    .iter()
                                    .find(|p| p.id == id)
                                    .map(|p| p.name.clone())
                                    .unwrap_or_else(|| id.clone());
                                Some((s.controls.hwnd, s.cfg.lang, id, name))
                            })
                        });
                        if let Some((owner, lang, pack_id, pack_name)) = info {
                            let title_w = to_wide_null(t(lang, Key::PackDeleteConfirmTitle));
                            let body_txt = format!(
                                "{}\n\n[{}]",
                                t(lang, Key::PackDeleteConfirmBody),
                                pack_name
                            );
                            let body_w = to_wide_null(&body_txt);
                            let ans = MessageBoxW(
                                owner,
                                PCWSTR(body_w.as_ptr()),
                                PCWSTR(title_w.as_ptr()),
                                MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
                            );
                            if ans == IDYES {
                                Some(AppCommand::DeleteFramePack(pack_id))
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
                (ID_BTN_PACK_RELOAD, BN_CLICKED) => Some(AppCommand::ReloadFramePacks),
                (ID_BTN_PACK_TEMPLATE, BN_CLICKED) => {
                    let info = SETTINGS.with(|cell| {
                        cell.try_borrow().ok().and_then(|g| {
                            let s = g.as_ref()?;
                            Some((
                                s.controls.hwnd,
                                s.pack_edit_mode,
                                s.cfg.lang,
                                active_pack_is_smooth(&s.cfg, &s.frame_packs),
                            ))
                        })
                    });
                    if let Some((owner, mode, lang, desk_smooth)) = info {
                        let def_name = match (mode, desk_smooth) {
                            (FramePackMode::Desk, true) => "meomeo_desk_template_5x4.png",
                            (FramePackMode::Desk, false) => "meomeo_desk_template_5x3.png",
                            (FramePackMode::Roam, _) => "meomeo_roam_template_6x4.png",
                        };
                        if let Some(path) = pick_png_file_win32(owner, true, def_name) {
                            let ok = export_frame_template(&path, mode, desk_smooth).is_ok();
                            let status = if ok {
                                (Key::PackTemplateSaved, false)
                            } else {
                                (Key::PackImportFailed, true)
                            };
                            SETTINGS.with(|cell| {
                                if let Ok(mut g) = cell.try_borrow_mut() {
                                    if let Some(s) = g.as_mut() {
                                        s.pack_status_key = Some(status);
                                    }
                                }
                            });
                            set_text(c.lbl_pack_hint, t(lang, status.0));
                            let _ = InvalidateRect(c.lbl_pack_hint, None, true);
                        }
                    }
                    None
                }
                (ID_BTN_PACK_MODE_DESK | ID_BTN_PACK_MODE_ROAM, BN_CLICKED) => {
                    let target_mode = if id == ID_BTN_PACK_MODE_ROAM {
                        FramePackMode::Roam
                    } else {
                        FramePackMode::Desk
                    };
                    let snap_opt = SETTINGS.with(|cell| {
                        cell.try_borrow_mut().ok().and_then(|mut g| {
                            let s = g.as_mut()?;
                            s.pack_edit_mode = target_mode;
                            Some(snapshot_from_state(s))
                        })
                    });
                    if let Some(snap) = snap_opt {
                        sync_from_snapshot(&snap);
                        let _ = InvalidateRect(c.btn_pack_mode_desk, None, false);
                        let _ = InvalidateRect(c.btn_pack_mode_roam, None, false);
                        let _ = InvalidateRect(c.chk_pack_smooth, None, false);
                        let _ = InvalidateRect(c.btn_pack_grid, None, false);
                        let _ = InvalidateRect(c.lbl_pack_smooth_warn, None, true);
                    }
                    None
                }
                (ID_CHK_PACK_SMOOTH, BN_CLICKED) => {
                    if IsWindowEnabled(c.chk_pack_smooth).as_bool() {
                        SETTINGS.with(|cell| {
                            cell.try_borrow().ok().and_then(|g| {
                                let s = g.as_ref()?;
                                let pack_id = s.cfg.active_frame_pack.clone()?;
                                let next = !active_pack_is_smooth(&s.cfg, &s.frame_packs);
                                Some(AppCommand::SetFramePackDeskSmooth(pack_id, next))
                            })
                        })
                    } else {
                        None
                    }
                }
                (ID_BTN_PACK_IMPORT_SHEET, BN_CLICKED) => {
                    if IsWindowEnabled(c.btn_pack_import_sheet).as_bool() {
                        let info = SETTINGS.with(|cell| {
                            cell.try_borrow().ok().and_then(|g| {
                                let s = g.as_ref()?;
                                Some((
                                    s.controls.hwnd,
                                    s.cfg.active_frame_pack.clone(),
                                    s.pack_edit_mode,
                                    s.cfg.lang,
                                ))
                            })
                        });
                        if let Some((owner, Some(pack_id), mode, lang)) = info {
                            if let Some(path) = pick_png_file_win32(owner, false, "") {
                                match read_validated_png_bytes(&path) {
                                    Ok(bytes) => {
                                        SETTINGS.with(|cell| {
                                            if let Ok(mut g) = cell.try_borrow_mut() {
                                                if let Some(s) = g.as_mut() {
                                                    s.pack_status_key =
                                                        Some((Key::PackImportOk, false));
                                                }
                                            }
                                        });
                                        Some(AppCommand::ImportFramePackSheet(pack_id, mode, bytes))
                                    }
                                    Err(err) => {
                                        let key = import_error_to_key(err);
                                        SETTINGS.with(|cell| {
                                            if let Ok(mut g) = cell.try_borrow_mut() {
                                                if let Some(s) = g.as_mut() {
                                                    s.pack_status_key = Some((key, true));
                                                }
                                            }
                                        });
                                        set_text(c.lbl_pack_hint, t(lang, key));
                                        let _ = InvalidateRect(c.lbl_pack_hint, None, true);
                                        None
                                    }
                                }
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
                (ID_BTN_PACK_GRID, BN_CLICKED) => {
                    if IsWindowEnabled(c.btn_pack_grid).as_bool() {
                        let msg_pos = GetMessagePos();
                        let mut pt = POINT {
                            x: (msg_pos & 0xFFFF) as i16 as i32,
                            y: ((msg_pos >> 16) & 0xFFFF) as i16 as i32,
                        };
                        let _ = ScreenToClient(c.btn_pack_grid, &mut pt);
                        let mut grc = RECT::default();
                        let _ = GetClientRect(c.btn_pack_grid, &mut grc);
                        let gw = (grc.right - grc.left).max(1);
                        let gh = (grc.bottom - grc.top).max(1);

                        let info = SETTINGS.with(|cell| {
                            cell.try_borrow().ok().and_then(|g| {
                                let s = g.as_ref()?;
                                Some((
                                    s.controls.hwnd,
                                    s.cfg.active_frame_pack.clone(),
                                    s.pack_edit_mode,
                                    s.cfg.lang,
                                    active_pack_is_smooth(&s.cfg, &s.frame_packs),
                                ))
                            })
                        });
                        if let Some((owner, Some(pack_id), mode, lang, smooth)) = info {
                            let (cols, rows) = match mode {
                                FramePackMode::Desk => (
                                    DESK_PACK_COLS as i32,
                                    if smooth {
                                        DESK_PACK_SMOOTH_ROWS as i32
                                    } else {
                                        DESK_PACK_ROWS as i32
                                    },
                                ),
                                FramePackMode::Roam => {
                                    (ROAM_PACK_COLS as i32, ROAM_PACK_ROWS as i32)
                                }
                            };
                            let cell_idx = if pt.x >= 0 && pt.x < gw && pt.y >= 0 && pt.y < gh {
                                let col = ((pt.x * cols) / gw).clamp(0, cols - 1);
                                let row = ((pt.y * rows) / gh).clamp(0, rows - 1);
                                (row * cols + col) as usize
                            } else {
                                0
                            };
                            if let Some(path) = pick_png_file_win32(owner, false, "") {
                                match read_validated_png_bytes(&path) {
                                    Ok(bytes) => {
                                        SETTINGS.with(|cell| {
                                            if let Ok(mut g) = cell.try_borrow_mut() {
                                                if let Some(s) = g.as_mut() {
                                                    s.pack_status_key =
                                                        Some((Key::PackImportOk, false));
                                                }
                                            }
                                        });
                                        Some(AppCommand::ImportFramePackCell(
                                            pack_id, mode, cell_idx, bytes,
                                        ))
                                    }
                                    Err(err) => {
                                        let key = import_error_to_key(err);
                                        SETTINGS.with(|cell| {
                                            if let Ok(mut g) = cell.try_borrow_mut() {
                                                if let Some(s) = g.as_mut() {
                                                    s.pack_status_key = Some((key, true));
                                                }
                                            }
                                        });
                                        set_text(c.lbl_pack_hint, t(lang, key));
                                        let _ = InvalidateRect(c.lbl_pack_hint, None, true);
                                        None
                                    }
                                }
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
                (ID_BTN_PACK_ADD_ACC, BN_CLICKED) => {
                    if IsWindowEnabled(c.btn_pack_add_acc).as_bool() {
                        let info = SETTINGS.with(|cell| {
                            cell.try_borrow().ok().and_then(|g| {
                                let s = g.as_ref()?;
                                Some((
                                    s.controls.hwnd,
                                    s.cfg.active_frame_pack.clone(),
                                    s.pack_edit_mode,
                                    s.cfg.lang,
                                ))
                            })
                        });
                        if let Some((owner, Some(pack_id), mode, lang)) = info {
                            if let Some(path) = pick_png_file_win32(owner, false, "") {
                                let name = path
                                    .file_stem()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or("accessory")
                                    .to_string();
                                match read_validated_png_bytes(&path) {
                                    Ok(bytes) => Some(AppCommand::ImportFramePackAccessory(
                                        pack_id, mode, name, bytes,
                                    )),
                                    Err(err) => {
                                        let key = import_error_to_key(err);
                                        SETTINGS.with(|cell| {
                                            if let Ok(mut g) = cell.try_borrow_mut() {
                                                if let Some(s) = g.as_mut() {
                                                    s.pack_status_key = Some((key, true));
                                                }
                                            }
                                        });
                                        set_text(c.lbl_pack_hint, t(lang, key));
                                        let _ = InvalidateRect(c.lbl_pack_hint, None, true);
                                        None
                                    }
                                }
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
                (ID_BTN_PACK_DEL_ACC, BN_CLICKED) => {
                    if IsWindowEnabled(c.btn_pack_del_acc).as_bool() {
                        let sel = combo_sel(c.cb_pack_acc);
                        SETTINGS.with(|cell| {
                            cell.try_borrow().ok().and_then(|g| {
                                let s = g.as_ref()?;
                                let pack_id = s.cfg.active_frame_pack.clone()?;
                                let pack = s.frame_packs.iter().find(|p| p.id == pack_id)?;
                                let acc = pack.accessories(s.pack_edit_mode).get(sel)?;
                                Some(AppCommand::DeleteFramePackAccessory(
                                    pack_id,
                                    s.pack_edit_mode,
                                    acc.id.clone(),
                                ))
                            })
                        })
                    } else {
                        None
                    }
                }
                (x, BN_CLICKED)
                    if (ID_CHK_PACK_ACC_BASE..ID_CHK_PACK_ACC_BASE + 4).contains(&x) =>
                {
                    let idx = (x - ID_CHK_PACK_ACC_BASE) as usize;
                    SETTINGS.with(|cell| {
                        cell.try_borrow().ok().and_then(|g| {
                            let s = g.as_ref()?;
                            let pack_id = s.cfg.active_frame_pack.clone()?;
                            let pack = s.frame_packs.iter().find(|p| p.id == pack_id)?;
                            let acc = pack.accessories(s.pack_edit_mode).get(idx)?;
                            Some(AppCommand::ToggleFramePackAccessory(
                                pack_id,
                                s.pack_edit_mode,
                                acc.id.clone(),
                            ))
                        })
                    })
                }
                (x, BN_CLICKED) if (ID_SWATCH_BASE..ID_SWATCH_BASE + 7).contains(&x) => {
                    let idx = (x - ID_SWATCH_BASE) as usize;
                    let prep = SETTINGS.with(|cell| {
                        cell.try_borrow().ok().and_then(|g| {
                            g.as_ref().map(|s| {
                                let pal = s.draft_palette.unwrap_or_else(|| {
                                    palette_for_skin(s.cfg.skin, s.active_custom_palette.as_ref())
                                });
                                (s.controls.hwnd, pal, s.custom_colors)
                            })
                        })
                    });
                    if let Some((owner, current_pal, mut cust_colors)) = prep {
                        let initial_rgb = current_pal.as_rgb_array()[idx];
                        if let Some(new_rgb) =
                            pick_color_win32(owner, initial_rgb, &mut cust_colors)
                        {
                            let ui_update = SETTINGS.with(|cell| {
                                cell.try_borrow_mut().ok().and_then(|mut g| {
                                    let s = g.as_mut()?;
                                    let mut pal = s.draft_palette.unwrap_or_else(|| {
                                        palette_for_skin(
                                            s.cfg.skin,
                                            s.active_custom_palette.as_ref(),
                                        )
                                    });
                                    pal.set_color_at(idx, new_rgb);
                                    s.draft_palette = Some(pal);
                                    s.custom_colors = cust_colors;
                                    s.skin_status_key = Some((Key::SkinDraftHint, false));
                                    refresh_preview_in_state(s);
                                    Some((s.controls, s.cfg.lang))
                                })
                            });
                            if let Some((ctrl, lang)) = ui_update {
                                let _ = EnableWindow(ctrl.btn_skin_reset, true);
                                set_text(ctrl.lbl_skin_status, t(lang, Key::SkinDraftHint));
                                let _ = InvalidateRect(ctrl.lbl_skin_status, None, true);
                                let _ = InvalidateRect(ctrl.btn_skin_reset, None, false);
                                let _ = InvalidateRect(ctrl.btn_swatches[idx], None, false);
                                let _ = InvalidateRect(ctrl.hwnd, None, false);
                            }
                        }
                    }
                    None
                }
                (ID_BTN_SKIN_SAVE_NEW, BN_CLICKED) => {
                    let mut buf = [0u16; 96];
                    let len = GetWindowTextW(c.ed_skin_name, &mut buf).max(0) as usize;
                    let raw_name = String::from_utf16_lossy(&buf[..len]);
                    let check = SETTINGS.with(|cell| {
                        cell.try_borrow().ok().and_then(|g| {
                            let s = g.as_ref()?;
                            let pal = s.draft_palette.unwrap_or_else(|| {
                                palette_for_skin(s.cfg.skin, s.active_custom_palette.as_ref())
                            });
                            Some((
                                validate_custom_skin_name(&raw_name, &s.custom_skin_names),
                                pal,
                                s.cfg.lang,
                            ))
                        })
                    });
                    match check {
                        Some((Ok(clean_name), pal, _)) => {
                            SETTINGS.with(|cell| {
                                if let Ok(mut g) = cell.try_borrow_mut() {
                                    if let Some(s) = g.as_mut() {
                                        s.draft_palette = None;
                                        s.skin_status_key = None;
                                    }
                                }
                            });
                            set_text(c.ed_skin_name, "");
                            set_text(c.lbl_skin_status, "");
                            Some(AppCommand::SaveCustomSkin(clean_name, pal))
                        }
                        Some((Err(err), _, lang)) => {
                            let err_key = skin_name_error_to_key(err);
                            SETTINGS.with(|cell| {
                                if let Ok(mut g) = cell.try_borrow_mut() {
                                    if let Some(s) = g.as_mut() {
                                        s.skin_status_key = Some((err_key, true));
                                    }
                                }
                            });
                            set_text(c.lbl_skin_status, t(lang, err_key));
                            let _ = InvalidateRect(c.lbl_skin_status, None, true);
                            let _ = SetFocus(c.ed_skin_name);
                            None
                        }
                        None => None,
                    }
                }
                (ID_BTN_SKIN_RESET, BN_CLICKED) => {
                    if IsWindowEnabled(c.btn_skin_reset).as_bool() {
                        let ui_update = SETTINGS.with(|cell| {
                            cell.try_borrow_mut().ok().and_then(|mut g| {
                                let s = g.as_mut()?;
                                s.draft_palette = None;
                                s.skin_status_key = None;
                                refresh_preview_in_state(s);
                                Some(s.controls)
                            })
                        });
                        if let Some(ctrl) = ui_update {
                            let _ = EnableWindow(ctrl.btn_skin_reset, false);
                            set_text(ctrl.lbl_skin_status, "");
                            let _ = InvalidateRect(ctrl.lbl_skin_status, None, true);
                            let _ = InvalidateRect(ctrl.btn_skin_reset, None, false);
                            for sw in ctrl.btn_swatches {
                                let _ = InvalidateRect(sw, None, false);
                            }
                            let _ = InvalidateRect(ctrl.hwnd, None, false);
                        }
                    }
                    None
                }
                (ID_BTN_SKIN_DELETE, BN_CLICKED) => {
                    if IsWindowEnabled(c.btn_skin_delete).as_bool() {
                        let info = SETTINGS.with(|cell| {
                            cell.try_borrow().ok().and_then(|g| {
                                let s = g.as_ref()?;
                                Some((s.controls.hwnd, s.cfg.lang, s.cfg.custom_skin.clone()?))
                            })
                        });
                        if let Some((owner, lang, skin_name)) = info {
                            let title_w = to_wide_null(t(lang, Key::SkinDeleteConfirmTitle));
                            let body_txt = format!(
                                "{}\n\n[{}]",
                                t(lang, Key::SkinDeleteConfirmBody),
                                skin_name
                            );
                            let body_w = to_wide_null(&body_txt);
                            let ans = MessageBoxW(
                                owner,
                                PCWSTR(body_w.as_ptr()),
                                PCWSTR(title_w.as_ptr()),
                                MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
                            );
                            if ans == IDYES {
                                Some(AppCommand::DeleteCustomSkin(skin_name))
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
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
                _ => dispatch_page_command(&c, id, code, custom_len),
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
            let taken = SETTINGS.with(|cell| match cell.try_borrow_mut() {
                Ok(mut guard) => guard
                    .take()
                    .map(|s| (s.theme, s.recording_action.is_some(), s.on_command)),
                Err(_) => None,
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
