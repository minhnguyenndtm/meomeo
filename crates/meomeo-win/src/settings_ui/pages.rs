use meomeo_core::{
    build_pomodoro_7day_bars, format_streak, t, AudioSyncMode, BeatSensitivity, DeskIdleMode,
    DeskProp, HeadAccessory, HotkeyAction, Key, KeyboardTheme, Lang, PomodoroChartBar,
    PomodoroPhase, PomodoroPreset, RgbLedMode, RoamZone,
};
use meomeo_render::PomodoroChartLayout;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, FillRect,
    InvalidateRect, MapWindowPoints, SelectObject, SetBkMode, SetTextColor, DT_CENTER,
    DT_END_ELLIPSIS, DT_SINGLELINE, DT_VCENTER, HBRUSH, HDC, SRCCOPY, TRANSPARENT,
};
use windows::Win32::UI::Controls::{
    UDM_SETRANGE32, UDS_ALIGNRIGHT, UDS_ARROWKEYS, UDS_SETBUDDYINT, UPDOWN_CLASSW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, GetClientRect, GetWindowRect, IsWindow, SendMessageW, ShowWindow, BN_CLICKED,
    BS_OWNERDRAW, CBN_SELCHANGE, CBS_DROPDOWNLIST, EN_CHANGE, EN_KILLFOCUS, ES_NUMBER, ES_READONLY,
    HMENU, SW_HIDE, SW_SHOW, WINDOW_STYLE, WS_BORDER, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS,
    WS_EX_CONTROLPARENT, WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
};

use super::controls::{
    clamp_numeric_edit_on_killfocus, combo_sel, create_ctrl, populate_combo, read_updown, set_text,
    set_updown_if_unfocused, sync_dependent_controls_enabled, SLIDER_CLASS,
};
use super::layout::{capture_layout_item, LayoutItem};
use super::theme::{
    draw_neo_box, draw_text_str, draw_thick_border, scale_px, ThemeGdi, COL_INK, COL_WHITE,
    HEADER_H_DIP, MID_W_DIP, SIDEBAR_W_DIP,
};
use super::{
    with_settings, SettingsControls, SettingsSnapshot, BUILTIN_SKINS, IDLE_OPTIONS,
    ID_BTN_CHECK_UPDATES, ID_BTN_CLOSE, ID_BTN_CREATE_TEMPLATE, ID_BTN_HK_CLR_BASE,
    ID_BTN_HK_REC_BASE, ID_BTN_HK_RESET, ID_BTN_OPEN_SKINS, ID_BTN_POMO_SKIP,
    ID_BTN_POMO_START_PAUSE, ID_BTN_POMO_STOP, ID_BTN_RELOAD_SKINS, ID_CB_ACCESSORY,
    ID_CB_BEAT_SENS, ID_CB_IDLE, ID_CB_IDLE_MODE, ID_CB_KB_THEME, ID_CB_LANG, ID_CB_POMO_PRESET,
    ID_CB_PROP, ID_CB_RGB_LED, ID_CB_ROAM_ZONE, ID_CB_SKIN, ID_CHK_AUTOHIDE, ID_CHK_AUTO_UPDATE,
    ID_CHK_BEAT_VISUALS, ID_CHK_CLICKTHROUGH, ID_CHK_DAILY_RHYTHM, ID_CHK_DESK_FLIP,
    ID_CHK_GENTLE_NUDGE, ID_CHK_KEY_POPUPS, ID_CHK_KPM_BADGE, ID_CHK_LAUNCH_LOGIN,
    ID_CHK_MUTE_ALL_SOUNDS, ID_CHK_PETTING, ID_CHK_PETTING_SOUND, ID_CHK_POMO_AUTOREPEAT,
    ID_CHK_POMO_SOUND, ID_CHK_TURBO_TYPING, ID_CHK_WINDOW_PERCH, ID_ED_GENTLE_NUDGE_MINS,
    ID_ED_POMO_FOCUS, ID_ED_POMO_LONG, ID_ED_POMO_SESSIONS, ID_ED_POMO_SHORT, ID_ED_TURBO_KPM,
    ID_NAV_BASE, ID_POMO_CHART, ID_RAD_AUDIO_ANY, ID_RAD_AUDIO_MEDIA, ID_RAD_AUDIO_OFF,
    ID_TB_OPACITY, ID_TB_SCALE, ID_UD_GENTLE_NUDGE_MINS, ID_UD_POMO_FOCUS, ID_UD_POMO_LONG,
    ID_UD_POMO_SESSIONS, ID_UD_POMO_SHORT, ID_UD_TURBO_KPM, PAGE_CLASS,
};
use crate::tray::AppCommand;

pub(super) unsafe fn create_pages_and_controls(
    hwnd: HWND,
    hinst: HINSTANCE,
    real_dpi: u32,
    client_w: i32,
    client_h: i32,
    theme: &ThemeGdi,
    snap: &SettingsSnapshot,
) -> (SettingsControls, Vec<LayoutItem>) {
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
    // Card 1: DISPLAY (y=14, h=110)
    let mut y = s(26);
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
    y += s(30);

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

    // Card 2: IDLE & SYSTEM (y=138, h=162)
    y = s(152);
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
    y += s(28);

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
    y += s(28);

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
    y += s(32);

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

    // Card 3: LIVING PET (y=314, h=180)
    y = s(330);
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
    y += s(25);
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
    y += s(25);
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
    y += s(25);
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
    y += s(25);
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
    y += s(26);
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
    let btn_check_updates = create_ctrl(
        p0,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_CHECK_UPDATES,
        card_x,
        s(506),
        s(196),
        s(28),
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
    // Card 1: TIMER CONFIG (y=14, h=226)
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
        s(31),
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
        s(28),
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
        make_spin_cell(lbl_x, s(64), ID_ED_POMO_FOCUS, ID_UD_POMO_FOCUS, 1, 120);
    let (lbl_pomo_short, ed_pomo_short, ud_pomo_short) =
        make_spin_cell(col_r_x, s(64), ID_ED_POMO_SHORT, ID_UD_POMO_SHORT, 1, 60);
    let (lbl_pomo_long, ed_pomo_long, ud_pomo_long) =
        make_spin_cell(lbl_x, s(100), ID_ED_POMO_LONG, ID_UD_POMO_LONG, 1, 90);
    let (lbl_pomo_sessions, ed_pomo_sessions, ud_pomo_sessions) = make_spin_cell(
        col_r_x,
        s(100),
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
        s(136),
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
        s(164),
        full_chk_w,
        s(24),
    );
    let pomo_btn_y = s(198);
    let pomo_btn_h = s(28);
    let pomo_gap = s(8);
    let pomo_avail = full_chk_w - pomo_gap * 2;
    let pomo_start_w = (pomo_avail * 44) / 100;
    let pomo_skip_w = (pomo_avail * 28) / 100;
    let pomo_stop_w = pomo_avail - pomo_start_w - pomo_skip_w;
    let btn_pomo_start_pause = create_ctrl(
        p3,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_POMO_START_PAUSE,
        lbl_x,
        pomo_btn_y,
        pomo_start_w,
        pomo_btn_h,
    );
    let btn_pomo_skip = create_ctrl(
        p3,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_POMO_SKIP,
        lbl_x + pomo_start_w + pomo_gap,
        pomo_btn_y,
        pomo_skip_w,
        pomo_btn_h,
    );
    let btn_pomo_stop = create_ctrl(
        p3,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_POMO_STOP,
        lbl_x + pomo_start_w + pomo_gap + pomo_skip_w + pomo_gap,
        pomo_btn_y,
        pomo_stop_w,
        pomo_btn_h,
    );

    // Card 2: 7-DAY LEDGER (y=254, h=274)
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
        s(272),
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
        s(294),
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
        s(160),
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
        btn_check_updates,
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
        btn_pomo_start_pause,
        btn_pomo_skip,
        btn_pomo_stop,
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

    let mut layout_items = Vec::with_capacity(96);
    let mut capture = |ctrl: HWND, parent: HWND, is_combo: bool, buddy_ed: Option<HWND>| {
        capture_layout_item(
            &mut layout_items,
            ctrl,
            parent,
            real_dpi,
            theme,
            is_combo,
            buddy_ed,
        );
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
        (controls.btn_check_updates, false, None),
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
        (controls.btn_pomo_start_pause, false, None),
        (controls.btn_pomo_skip, false, None),
        (controls.btn_pomo_stop, false, None),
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

    (controls, layout_items)
}

pub(super) unsafe fn sync_pages_from_snapshot(
    c: &SettingsControls,
    snap: &SettingsSnapshot,
    recording_action: Option<HotkeyAction>,
    hk_status_key: Option<Key>,
    pomo_ui_changed: bool,
    update_ui_changed: bool,
) -> Option<(Vec<u8>, PomodoroChartLayout, [PomodoroChartBar; 7])> {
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
    let check_updates_key = if snap.update_check_in_progress {
        Key::SettingsCheckingUpdates
    } else {
        Key::CheckForUpdates
    };
    set_text(c.btn_check_updates, t(lang, check_updates_key));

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
    let pomo_start_key = match snap.pomodoro_phase {
        PomodoroPhase::Off => Key::SettingsPomoStart,
        _ if snap.pomodoro_paused => Key::PomodoroResume,
        _ => Key::PomodoroPause,
    };
    set_text(c.btn_pomo_start_pause, t(lang, pomo_start_key));
    set_text(c.btn_pomo_skip, t(lang, Key::SettingsPomoSkip));
    set_text(c.btn_pomo_stop, t(lang, Key::SettingsPomoStop));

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
    let mut chart_buf = None;
    if !c.ctrl_pomo_chart.0.is_null() && IsWindow(c.ctrl_pomo_chart).as_bool() {
        let mut rc = RECT::default();
        if GetClientRect(c.ctrl_pomo_chart, &mut rc).is_ok() {
            let cw = (rc.right - rc.left).max(1) as u32;
            let ch = (rc.bottom - rc.top).max(1) as u32;
            let bars = build_pomodoro_7day_bars(&cfg.pomodoro_history, &snap.today_ymd);
            let (bgra, layout) =
                meomeo_render::render_pomodoro_chart_bgra_with_layout(&bars, cw, ch, lang, false);
            chart_buf = Some((bgra, layout, bars));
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
    sync_dependent_controls_enabled(c, snap);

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
    if update_ui_changed {
        let _ = InvalidateRect(c.btn_check_updates, None, false);
    }
    if pomo_ui_changed {
        for btn in [c.btn_pomo_start_pause, c.btn_pomo_skip, c.btn_pomo_stop] {
            let _ = InvalidateRect(btn, None, false);
        }
    }
    let _ = InvalidateRect(c.hwnd, None, false);

    chart_buf
}

pub(super) unsafe fn dispatch_page_command(
    c: &SettingsControls,
    id: i32,
    code: u32,
    custom_len: usize,
) -> Option<AppCommand> {
    match (id, code) {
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
        (ID_ED_GENTLE_NUDGE_MINS, EN_CHANGE) => read_updown(c.ud_gentle_nudge_mins, 15, 180)
            .map(|v| AppCommand::SetGentleNudgeMinutes(v as u16)),
        (
            ID_ED_GENTLE_NUDGE_MINS
            | ID_ED_TURBO_KPM
            | ID_ED_POMO_FOCUS
            | ID_ED_POMO_SHORT
            | ID_ED_POMO_LONG
            | ID_ED_POMO_SESSIONS,
            EN_KILLFOCUS,
        ) => clamp_numeric_edit_on_killfocus(c, id),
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
        (ID_RAD_AUDIO_OFF, BN_CLICKED) => Some(AppCommand::SetAudioSyncMode(AudioSyncMode::Off)),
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
        (ID_CHK_POMO_AUTOREPEAT, BN_CLICKED) => Some(AppCommand::TogglePomodoroAutoRepeat),
        (ID_CHK_POMO_SOUND, BN_CLICKED) => Some(AppCommand::TogglePomodoroSound),
        (ID_BTN_POMO_START_PAUSE, BN_CLICKED) => {
            if IsWindowEnabled(c.btn_pomo_start_pause).as_bool() {
                Some(AppCommand::PomodoroStartOrTogglePause)
            } else {
                None
            }
        }
        (ID_BTN_POMO_SKIP, BN_CLICKED) => {
            if IsWindowEnabled(c.btn_pomo_skip).as_bool() {
                Some(AppCommand::PomodoroSkipPhase)
            } else {
                None
            }
        }
        (ID_BTN_POMO_STOP, BN_CLICKED) => {
            if IsWindowEnabled(c.btn_pomo_stop).as_bool() {
                Some(AppCommand::PomodoroStop)
            } else {
                None
            }
        }
        (ID_BTN_CHECK_UPDATES, BN_CLICKED) => {
            if IsWindowEnabled(c.btn_check_updates).as_bool() {
                Some(AppCommand::CheckUpdates)
            } else {
                None
            }
        }
        _ => None,
    }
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

pub(super) unsafe fn paint_page(hwnd: HWND, hdc: HDC) {
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);
    let w = (rc.right - rc.left).max(1);
    let h = (rc.bottom - rc.top).max(1);

    let mem_dc = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old_bmp = SelectObject(mem_dc, bmp);

    with_settings(|s| {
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
                    mk_rc(14, 110),
                    t(lang, Key::SettingsCardDisplay),
                    theme.br_amber,
                    COL_INK,
                );
                draw_card_with_tab(
                    mem_dc,
                    dpi,
                    theme,
                    mk_rc(138, 162),
                    t(lang, Key::SettingsCardIdleSystem),
                    theme.br_tag_mint,
                    COL_INK,
                );
                draw_card_with_tab(
                    mem_dc,
                    dpi,
                    theme,
                    mk_rc(314, 180),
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
                    mk_rc(14, 226),
                    t(lang, Key::SettingsCardTimerConfig),
                    theme.br_amber,
                    COL_INK,
                );
                draw_card_with_tab(
                    mem_dc,
                    dpi,
                    theme,
                    mk_rc(254, 274),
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
