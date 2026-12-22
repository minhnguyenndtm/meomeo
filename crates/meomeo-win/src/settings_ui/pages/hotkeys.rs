use super::*;
use windows::Win32::Graphics::Gdi::HFONT;

pub(super) struct HotkeysPageHwnds {
    pub(super) lbl_hk: [HWND; 4],
    pub(super) ed_hk: [HWND; 4],
    pub(super) btn_hk_rec: [HWND; 4],
    pub(super) btn_hk_clr: [HWND; 4],
    pub(super) btn_hk_reset: HWND,
    pub(super) lbl_hk_status: HWND,
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn create_hotkeys_controls(
    p4: HWND,
    hinst: HINSTANCE,
    font_ui: HFONT,
    font_mono: HFONT,
    theme: &ThemeGdi,
    real_dpi: u32,
    lbl_x: i32,
    full_chk_w: i32,
) -> HotkeysPageHwnds {
    let s = |d: i32| scale_px(d, real_dpi);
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

    HotkeysPageHwnds {
        lbl_hk,
        ed_hk,
        btn_hk_rec,
        btn_hk_clr,
        btn_hk_reset,
        lbl_hk_status,
    }
}

pub(super) unsafe fn sync_hotkeys_page(
    c: &SettingsControls,
    snap: &SettingsSnapshot,
    recording_action: Option<HotkeyAction>,
    hk_status_key: Option<Key>,
) {
    let cfg = &snap.cfg;
    let lang = cfg.lang;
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
}

pub(super) unsafe fn paint_hotkeys_page(
    mem_dc: HDC,
    hwnd: HWND,
    dpi: u32,
    theme: ThemeGdi,
    lang: Lang,
    mk_rc: &impl Fn(i32, i32) -> RECT,
    c: &SettingsControls,
) {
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
