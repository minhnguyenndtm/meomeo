use super::*;
use windows::Win32::Graphics::Gdi::HFONT;

pub(super) struct GeneralPageHwnds {
    pub(super) lbl_lang: HWND,
    pub(super) cb_lang: HWND,
    pub(super) lbl_scale: HWND,
    pub(super) tb_scale: HWND,
    pub(super) lbl_scale_val: HWND,
    pub(super) lbl_opacity: HWND,
    pub(super) tb_opacity: HWND,
    pub(super) lbl_opacity_val: HWND,
    pub(super) lbl_idle: HWND,
    pub(super) cb_idle: HWND,
    pub(super) lbl_idle_mode: HWND,
    pub(super) cb_idle_mode: HWND,
    pub(super) lbl_roam_zone: HWND,
    pub(super) cb_roam_zone: HWND,
    pub(super) chk_autohide: HWND,
    pub(super) chk_clickthrough: HWND,
    pub(super) chk_launch_login: HWND,
    pub(super) chk_auto_update: HWND,
    pub(super) chk_window_perch: HWND,
    pub(super) chk_petting: HWND,
    pub(super) chk_petting_sound: HWND,
    pub(super) chk_daily_rhythm: HWND,
    pub(super) chk_gentle_nudge: HWND,
    pub(super) lbl_gentle_nudge_mins: HWND,
    pub(super) ed_gentle_nudge_mins: HWND,
    pub(super) ud_gentle_nudge_mins: HWND,
    pub(super) btn_check_updates: HWND,
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn create_general_controls(
    p0: HWND,
    hinst: HINSTANCE,
    font_ui: HFONT,
    font_mono: HFONT,
    theme: &ThemeGdi,
    real_dpi: u32,
    lbl_x: i32,
    lbl_w: i32,
    ctrl_x: i32,
    ctrl_w: i32,
    card_x: i32,
    card_w: i32,
    full_chk_w: i32,
    cb_drop_h: i32,
) -> GeneralPageHwnds {
    let s = |d: i32| scale_px(d, real_dpi);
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

    GeneralPageHwnds {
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
    }
}

pub(super) unsafe fn sync_general_page(c: &SettingsControls, snap: &SettingsSnapshot) {
    let cfg = &snap.cfg;
    let lang = cfg.lang;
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
}

pub(super) unsafe fn paint_general_page(
    mem_dc: HDC,
    hwnd: HWND,
    dpi: u32,
    theme: ThemeGdi,
    lang: Lang,
    mk_rc: &impl Fn(i32, i32) -> RECT,
    c: &SettingsControls,
) {
    let sd = |d: i32| scale_px(d, dpi);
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
