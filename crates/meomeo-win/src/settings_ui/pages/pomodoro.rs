use super::*;
use windows::Win32::Graphics::Gdi::HFONT;

pub(super) struct PomodoroPageHwnds {
    pub(super) lbl_pomo_preset: HWND,
    pub(super) cb_pomo_preset: HWND,
    pub(super) lbl_pomo_focus: HWND,
    pub(super) ed_pomo_focus: HWND,
    pub(super) ud_pomo_focus: HWND,
    pub(super) lbl_pomo_short: HWND,
    pub(super) ed_pomo_short: HWND,
    pub(super) ud_pomo_short: HWND,
    pub(super) lbl_pomo_long: HWND,
    pub(super) ed_pomo_long: HWND,
    pub(super) ud_pomo_long: HWND,
    pub(super) lbl_pomo_sessions: HWND,
    pub(super) ed_pomo_sessions: HWND,
    pub(super) ud_pomo_sessions: HWND,
    pub(super) chk_pomo_autorepeat: HWND,
    pub(super) chk_pomo_sound: HWND,
    pub(super) btn_pomo_start_pause: HWND,
    pub(super) btn_pomo_skip: HWND,
    pub(super) btn_pomo_stop: HWND,
    pub(super) lbl_pomo_stats: HWND,
    pub(super) lbl_pomo_streak: HWND,
    pub(super) lbl_pomo_chart: HWND,
    pub(super) ctrl_pomo_chart: HWND,
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn create_pomodoro_controls(
    p3: HWND,
    hinst: HINSTANCE,
    font_ui: HFONT,
    font_mono: HFONT,
    theme: &ThemeGdi,
    real_dpi: u32,
    lbl_x: i32,
    lbl_w: i32,
    ctrl_x: i32,
    ctrl_w: i32,
    full_chk_w: i32,
    cb_drop_h: i32,
) -> PomodoroPageHwnds {
    let s = |d: i32| scale_px(d, real_dpi);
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

    PomodoroPageHwnds {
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
    }
}

pub(super) unsafe fn sync_pomodoro_page(
    c: &SettingsControls,
    snap: &SettingsSnapshot,
) -> Option<(Vec<u8>, PomodoroChartLayout, [PomodoroChartBar; 7])> {
    let cfg = &snap.cfg;
    let lang = cfg.lang;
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
    chart_buf
}

pub(super) unsafe fn paint_pomodoro_page(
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
