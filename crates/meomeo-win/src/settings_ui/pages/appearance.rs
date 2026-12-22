use super::*;
use windows::Win32::Graphics::Gdi::HFONT;

pub(super) struct AppearancePageHwnds {
    pub(super) lbl_skin: HWND,
    pub(super) cb_skin: HWND,
    pub(super) lbl_acc: HWND,
    pub(super) cb_acc: HWND,
    pub(super) lbl_prop: HWND,
    pub(super) cb_prop: HWND,
    pub(super) lbl_kb_theme: HWND,
    pub(super) cb_kb_theme: HWND,
    pub(super) lbl_rgb_led: HWND,
    pub(super) cb_rgb_led: HWND,
    pub(super) chk_key_popups: HWND,
    pub(super) chk_kpm_badge: HWND,
    pub(super) chk_desk_flip: HWND,
    pub(super) chk_turbo_typing: HWND,
    pub(super) lbl_turbo_kpm: HWND,
    pub(super) ed_turbo_kpm: HWND,
    pub(super) ud_turbo_kpm: HWND,
    pub(super) btn_swatches: [HWND; 7],
    pub(super) ed_skin_name: HWND,
    pub(super) btn_skin_save_new: HWND,
    pub(super) btn_skin_reset: HWND,
    pub(super) btn_skin_delete: HWND,
    pub(super) lbl_skin_status: HWND,
    pub(super) btn_open_skins: HWND,
    pub(super) btn_create_template: HWND,
    pub(super) btn_reload_skins: HWND,
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn create_appearance_controls(
    p1: HWND,
    hinst: HINSTANCE,
    font_ui: HFONT,
    font_mono: HFONT,
    theme: &ThemeGdi,
    real_dpi: u32,
    lbl_x: i32,
    lbl_w: i32,
    ctrl_x: i32,
    ctrl_w: i32,
    card_w: i32,
    full_chk_w: i32,
    cb_drop_h: i32,
) -> AppearancePageHwnds {
    let s = |d: i32| scale_px(d, real_dpi);
    // Sub-tab 0: Card 1 CAT & DESK (y=44, h=146)
    let mut y1 = s(55);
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
    y1 += s(25);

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
    y1 += s(25);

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
    y1 += s(25);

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
    y1 += s(25);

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

    // Sub-tab 0: Card 2 EFFECTS & TURBO (y=202, h=146)
    y1 = s(215);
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
        s(21),
    );
    y1 += s(23);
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
        s(21),
    );
    y1 += s(23);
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
        s(21),
    );
    y1 += s(23);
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
        s(21),
    );
    y1 += s(26);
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

    // Sub-tab 0: Card 3 CUSTOM SKINS (y=360, h=176 -> bottom 536 < 546 DIP)
    let sw_w = s(50);
    let sw_gap = s(7);
    let sw_y = s(374);
    let sw_h = s(36);
    let mut btn_swatches = [HWND::default(); 7];
    for (i, slot) in btn_swatches.iter_mut().enumerate() {
        *slot = create_ctrl(
            p1,
            hinst,
            theme.font_tag,
            w!("BUTTON"),
            "",
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
            Default::default(),
            ID_SWATCH_BASE + i as i32,
            lbl_x + (i as i32) * (sw_w + sw_gap),
            sw_y,
            sw_w,
            sw_h,
        );
    }

    let act_y = s(418);
    let ed_name_w = s(138);
    let ed_skin_name = create_ctrl(
        p1,
        hinst,
        font_mono,
        w!("EDIT"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_BORDER | WINDOW_STYLE(0x0080),
        Default::default(),
        ID_ED_SKIN_NAME,
        lbl_x,
        act_y,
        ed_name_w,
        s(24),
    );
    SendMessageW(ed_skin_name, 0x00C5, WPARAM(32), LPARAM(0));

    let save_w = s(88);
    let reset_w = s(72);
    let del_w = s(76);
    let btn_skin_save_new = create_ctrl(
        p1,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_SKIN_SAVE_NEW,
        lbl_x + ed_name_w + s(6),
        act_y,
        save_w,
        s(24),
    );
    let btn_skin_reset = create_ctrl(
        p1,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_SKIN_RESET,
        lbl_x + ed_name_w + s(6) + save_w + s(6),
        act_y,
        reset_w,
        s(24),
    );
    let btn_skin_delete = create_ctrl(
        p1,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_SKIN_DELETE,
        lbl_x + ed_name_w + s(6) + save_w + s(6) + reset_w + s(6),
        act_y,
        del_w,
        s(24),
    );
    let lbl_skin_status = create_ctrl(
        p1,
        hinst,
        theme.font_tag,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        s(446),
        full_chk_w,
        s(16),
    );

    let btn_y1 = s(468);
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
        s(30),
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
        s(30),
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
        s(30),
    );

    AppearancePageHwnds {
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
        btn_swatches,
        ed_skin_name,
        btn_skin_save_new,
        btn_skin_reset,
        btn_skin_delete,
        lbl_skin_status,
        btn_open_skins,
        btn_create_template,
        btn_reload_skins,
    }
}

pub(super) unsafe fn sync_appearance_page(
    c: &SettingsControls,
    snap: &SettingsSnapshot,
    skin_status_key: Option<(Key, bool)>,
) {
    let cfg = &snap.cfg;
    let lang = cfg.lang;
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
    set_text(c.btn_skin_save_new, t(lang, Key::SkinSaveNew));
    set_text(c.btn_skin_reset, t(lang, Key::SkinReset));
    set_text(c.btn_skin_delete, t(lang, Key::SkinDelete));
    let skin_status_txt = skin_status_key.map(|(k, _)| t(lang, k)).unwrap_or("");
    set_text(c.lbl_skin_status, skin_status_txt);
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn paint_appearance_page(
    mem_dc: HDC,
    hwnd: HWND,
    dpi: u32,
    theme: ThemeGdi,
    lang: Lang,
    mk_rc: &impl Fn(i32, i32) -> RECT,
    c: &SettingsControls,
    appearance_sub_tab: usize,
) {
    if appearance_sub_tab != 0 {
        return;
    }
    let sd = |d: i32| scale_px(d, dpi);
    draw_card_with_tab(
        mem_dc,
        dpi,
        theme,
        mk_rc(44, 146),
        t(lang, Key::SettingsCardCatDesk),
        theme.br_amber,
        COL_INK,
    );
    draw_card_with_tab(
        mem_dc,
        dpi,
        theme,
        mk_rc(202, 146),
        t(lang, Key::SettingsCardEffectsTurbo),
        theme.br_tag_mint,
        COL_INK,
    );
    draw_card_with_tab(
        mem_dc,
        dpi,
        theme,
        mk_rc(360, 176),
        t(lang, Key::SettingsCardCustomSkins),
        theme.br_green,
        COL_WHITE,
    );
    for cb in [c.cb_skin, c.cb_acc, c.cb_prop, c.cb_kb_theme, c.cb_rgb_led] {
        frame_child_control(mem_dc, hwnd, cb, dpi, theme, 0);
    }
    frame_child_control(mem_dc, hwnd, c.ed_turbo_kpm, dpi, theme, sd(18));
    frame_child_control(mem_dc, hwnd, c.ed_skin_name, dpi, theme, 0);
}
