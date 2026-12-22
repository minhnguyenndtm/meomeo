use super::*;
use windows::Win32::Graphics::Gdi::HFONT;

pub(super) struct AudioPageHwnds {
    pub(super) rad_audio_off: HWND,
    pub(super) rad_audio_media: HWND,
    pub(super) rad_audio_any: HWND,
    pub(super) chk_beat_visuals: HWND,
    pub(super) lbl_beat_sens: HWND,
    pub(super) cb_beat_sens: HWND,
    pub(super) chk_mute_all_sounds: HWND,
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn create_audio_controls(
    p2: HWND,
    hinst: HINSTANCE,
    font_ui: HFONT,
    real_dpi: u32,
    lbl_x: i32,
    lbl_w: i32,
    ctrl_x: i32,
    ctrl_w: i32,
    full_chk_w: i32,
    cb_drop_h: i32,
) -> AudioPageHwnds {
    let s = |d: i32| scale_px(d, real_dpi);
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

    AudioPageHwnds {
        rad_audio_off,
        rad_audio_media,
        rad_audio_any,
        chk_beat_visuals,
        lbl_beat_sens,
        cb_beat_sens,
        chk_mute_all_sounds,
    }
}

pub(super) unsafe fn sync_audio_page(c: &SettingsControls, snap: &SettingsSnapshot) {
    let cfg = &snap.cfg;
    let lang = cfg.lang;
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
}

pub(super) unsafe fn paint_audio_page(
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
