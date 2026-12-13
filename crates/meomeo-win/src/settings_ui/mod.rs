mod controls;
mod layout;
mod pages;
mod spec_sheet;
#[cfg(test)]
mod tests;
mod theme;

use std::cell::{Cell, RefCell};
use std::sync::OnceLock;

use controls::{draw_owner_item, register_slider_class, set_text, to_wide_null, SliderData};
#[cfg(test)]
use layout::compute_effective_dpi;
use layout::{
    adjust_dpi_after_create, apply_dpi_relayout, compute_dpi_change_geometry,
    compute_initial_window_geometry, LayoutItem, SETTINGS_WINDOW_STYLE,
};
use meomeo_core::{
    build_pomodoro_7day_bars, t, AudioSyncMode, Config, CustomPalette, HotkeyAction, HotkeyBinding,
    Key, PomodoroPhase, SkinId,
};
use meomeo_render::Renderer;
use pages::{
    create_pages_and_controls, dispatch_page_command, paint_page, sync_pages_from_snapshot,
};
use spec_sheet::{paint_spec_sheet, render_cat_preview_bgra, PreviewVisualKey};
use theme::{
    draw_neo_box, draw_pill, draw_text_str, scale_px, tint_titlebar, ThemeGdi, COL_GREEN, COL_INK,
    COL_MUTED, COL_RED, COL_WHITE, HEADER_H_DIP, SIDEBAR_W_DIP,
};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject,
    EndPaint, FillRect, InvalidateRect, SelectObject, SetBkColor, SetBkMode, SetTextColor,
    StretchDIBits, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, DT_CENTER,
    DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER, HDC, OPAQUE, PAINTSTRUCT, SRCCOPY,
    TRANSPARENT,
};
use windows::Win32::UI::Controls::{
    InitCommonControlsEx, DRAWITEMSTRUCT, ICC_BAR_CLASSES, ICC_STANDARD_CLASSES, ICC_UPDOWN_CLASS,
    INITCOMMONCONTROLSEX,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, IsWindowEnabled};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, GetParent, IsChild, IsWindow,
    LoadCursorW, RegisterClassExW, SendMessageW, SetForegroundWindow, ShowWindow, BN_CLICKED,
    HMENU, IDCANCEL, IDC_ARROW, MSG, SW_HIDE, SW_RESTORE, SW_SHOW, WM_CLOSE, WM_COMMAND,
    WM_CTLCOLOREDIT, WM_CTLCOLORLISTBOX, WM_CTLCOLORSTATIC, WM_DPICHANGED, WM_DRAWITEM,
    WM_ERASEBKGND, WM_KEYDOWN, WM_NCDESTROY, WM_PAINT, WM_SYSKEYDOWN, WNDCLASSEXW,
    WS_EX_CONTROLPARENT,
};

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
        let prev_pomo_ui = (state.pomodoro_phase, state.pomodoro_paused, state.cfg.lang);
        let prev_update_ui = (state.update_check_in_progress, state.cfg.lang);
        let custom_reloaded = state.custom_skin_names != snap.custom_skin_names;
        state.cfg = snap.cfg.clone();
        state.custom_skin_names = snap.custom_skin_names.clone();
        state.active_custom_palette = snap.active_custom_palette;
        state.is_portable = snap.is_portable;
        state.portable_fallback_used = snap.portable_fallback_used;
        state.today_ymd = snap.today_ymd.clone();
        state.pomodoro_phase = snap.pomodoro_phase;
        state.pomodoro_paused = snap.pomodoro_paused;
        state.update_check_in_progress = snap.update_check_in_progress;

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

        let pomo_ui_changed =
            prev_pomo_ui != (state.pomodoro_phase, state.pomodoro_paused, state.cfg.lang);
        let update_ui_changed = prev_update_ui != (state.update_check_in_progress, state.cfg.lang);
        Some((
            state.controls,
            state.recording_action,
            state.hk_status_key,
            pomo_ui_changed,
            update_ui_changed,
        ))
    });
    let Some((c, recording_action, hk_status_key, pomo_ui_changed, update_ui_changed)) = info
    else {
        return;
    };

    IS_SYNCING_UI.with(|flag| flag.set(true));

    let chart_buf = sync_pages_from_snapshot(
        &c,
        snap,
        recording_action,
        hk_status_key,
        pomo_ui_changed,
        update_ui_changed,
    );

    IS_SYNCING_UI.with(|flag| flag.set(false));

    if let Some((bgra, cw, ch)) = chart_buf {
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
                ))
            });
            let Some((old_theme, layout_items, active_page, ctrl_pomo_chart, cfg, today_ymd)) =
                swapped
            else {
                new_theme.destroy();
                return LRESULT(0);
            };

            apply_dpi_relayout(hwnd, &geom, &layout_items, &new_theme);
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
