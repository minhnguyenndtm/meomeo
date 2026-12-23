use super::*;
use windows::Win32::Graphics::Gdi::HFONT;

pub(super) struct FramePackPageHwnds {
    pub(super) pack_viewport: HWND,
    pub(super) cb_pack_select: HWND,
    pub(super) btn_pack_delete: HWND,
    pub(super) btn_pack_template: HWND,
    pub(super) ed_pack_name: HWND,
    pub(super) btn_pack_create: HWND,
    pub(super) btn_pack_reload: HWND,
    pub(super) btn_pack_rename: HWND,
    pub(super) btn_pack_duplicate: HWND,
    pub(super) lbl_pack_hint: HWND,
    pub(super) btn_pack_mode_desk: HWND,
    pub(super) btn_pack_mode_roam: HWND,
    pub(super) btn_pack_import_sheet: HWND,
    pub(super) chk_pack_smooth: HWND,
    pub(super) btn_pack_grid: HWND,
    pub(super) lbl_pack_smooth_warn: HWND,
    pub(super) btn_pack_add_acc: HWND,
    pub(super) cb_pack_acc: HWND,
    pub(super) btn_pack_del_acc: HWND,
    pub(super) chk_pack_acc: [HWND; 4],
    pub(super) lbl_pack_acc_empty: HWND,
    pub(super) ed_pack_guide: HWND,
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn create_frame_pack_controls(
    p1: HWND,
    hinst: HINSTANCE,
    font_ui: HFONT,
    font_mono: HFONT,
    theme: &ThemeGdi,
    real_dpi: u32,
    pw: i32,
    ph: i32,
    lbl_x: i32,
    cb_drop_h: i32,
) -> FramePackPageHwnds {
    let s = |d: i32| scale_px(d, real_dpi);
    // Sub-tab 1: Clipped scrollable viewport below sub-tab bar (initially hidden)
    let pack_viewport = CreateWindowExW(
        WS_EX_CONTROLPARENT,
        PAGE_CLASS,
        PCWSTR::null(),
        WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS | WS_VSCROLL,
        0,
        s(PACK_VIEWPORT_Y_DIP),
        pw,
        ph - s(PACK_VIEWPORT_Y_DIP),
        p1,
        HMENU::default(),
        hinst,
        None,
    )
    .unwrap_or_default();
    let pack_w = s(374);
    let cb_pack_select = create_ctrl(
        pack_viewport,
        hinst,
        font_ui,
        w!("COMBOBOX"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        Default::default(),
        ID_CB_PACK_SELECT,
        lbl_x,
        s(28),
        s(228),
        cb_drop_h,
    );
    let btn_pack_delete = create_ctrl(
        pack_viewport,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_PACK_DELETE,
        lbl_x + s(234),
        s(28),
        s(66),
        s(22),
    );
    let btn_pack_template = create_ctrl(
        pack_viewport,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_PACK_TEMPLATE,
        lbl_x + s(306),
        s(28),
        s(68),
        s(22),
    );
    let ed_pack_name = create_ctrl(
        pack_viewport,
        hinst,
        font_mono,
        w!("EDIT"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_BORDER | WINDOW_STYLE(0x0080),
        Default::default(),
        ID_ED_PACK_NAME,
        lbl_x,
        s(56),
        s(164),
        s(22),
    );
    SendMessageW(ed_pack_name, 0x00C5, WPARAM(32), LPARAM(0));
    let btn_pack_create = create_ctrl(
        pack_viewport,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_PACK_CREATE,
        lbl_x + s(170),
        s(56),
        s(96),
        s(22),
    );
    let btn_pack_reload = create_ctrl(
        pack_viewport,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_PACK_RELOAD,
        lbl_x + s(272),
        s(56),
        s(102),
        s(22),
    );
    let btn_pack_rename = create_ctrl(
        pack_viewport,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_PACK_RENAME,
        lbl_x,
        s(84),
        s(86),
        s(22),
    );
    let btn_pack_duplicate = create_ctrl(
        pack_viewport,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_PACK_DUPLICATE,
        lbl_x + s(92),
        s(84),
        s(86),
        s(22),
    );
    let lbl_pack_hint = create_ctrl(
        pack_viewport,
        hinst,
        theme.font_tag,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        s(112),
        pack_w,
        s(28),
    );

    // Card B: FRAME GRID & IMPORT (y=158, h=282)
    let btn_pack_mode_desk = create_ctrl(
        pack_viewport,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_PACK_MODE_DESK,
        lbl_x,
        s(172),
        s(84),
        s(22),
    );
    let btn_pack_mode_roam = create_ctrl(
        pack_viewport,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_PACK_MODE_ROAM,
        lbl_x + s(90),
        s(172),
        s(84),
        s(22),
    );
    let btn_pack_import_sheet = create_ctrl(
        pack_viewport,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_PACK_IMPORT_SHEET,
        lbl_x + s(182),
        s(172),
        s(192),
        s(22),
    );
    let chk_pack_smooth = create_ctrl(
        pack_viewport,
        hinst,
        font_ui,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_CHK_PACK_SMOOTH,
        lbl_x,
        s(198),
        pack_w,
        s(20),
    );
    let btn_pack_grid = create_ctrl(
        pack_viewport,
        hinst,
        theme.font_tag,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_PACK_GRID,
        lbl_x,
        s(222),
        pack_w,
        s(180),
    );
    let lbl_pack_smooth_warn = create_ctrl(
        pack_viewport,
        hinst,
        theme.font_tag,
        w!("STATIC"),
        "",
        WS_CHILD | WS_VISIBLE,
        Default::default(),
        0,
        lbl_x,
        s(406),
        pack_w,
        s(28),
    );

    // Card C: CUSTOM ACCESSORIES (y=452, h=142)
    let btn_pack_add_acc = create_ctrl(
        pack_viewport,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_PACK_ADD_ACC,
        lbl_x,
        s(466),
        s(146),
        s(24),
    );
    let cb_pack_acc = create_ctrl(
        pack_viewport,
        hinst,
        font_ui,
        w!("COMBOBOX"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(CBS_DROPDOWNLIST as u32),
        Default::default(),
        ID_CB_PACK_ACC,
        lbl_x + s(152),
        s(466),
        s(150),
        cb_drop_h,
    );
    let btn_pack_del_acc = create_ctrl(
        pack_viewport,
        hinst,
        theme.font_ui_bold,
        w!("BUTTON"),
        "",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        Default::default(),
        ID_BTN_PACK_DEL_ACC,
        lbl_x + s(308),
        s(466),
        s(66),
        s(24),
    );
    let mut chk_pack_acc = [HWND::default(); 4];
    for (i, slot) in chk_pack_acc.iter_mut().enumerate() {
        *slot = create_ctrl(
            pack_viewport,
            hinst,
            font_ui,
            w!("BUTTON"),
            "",
            WS_CHILD | WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
            Default::default(),
            ID_CHK_PACK_ACC_BASE + i as i32,
            lbl_x,
            s(496) + (i as i32) * s(22),
            pack_w,
            s(21),
        );
    }
    let lbl_pack_acc_empty = create_ctrl(
        pack_viewport,
        hinst,
        theme.font_tag,
        w!("STATIC"),
        "",
        WS_CHILD,
        Default::default(),
        0,
        lbl_x,
        s(502),
        pack_w,
        s(18),
    );

    // Card D: ART PROMPT & SPEC GUIDE (y=606, h=228)
    let ed_pack_guide = create_ctrl(
        pack_viewport,
        hinst,
        font_mono,
        w!("EDIT"),
        "",
        WS_CHILD
            | WS_VISIBLE
            | WS_TABSTOP
            | WS_BORDER
            | WS_VSCROLL
            | WINDOW_STYLE((ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32),
        Default::default(),
        ID_ED_PACK_GUIDE,
        lbl_x,
        s(622),
        pack_w,
        s(198),
    );

    FramePackPageHwnds {
        pack_viewport,
        cb_pack_select,
        btn_pack_delete,
        btn_pack_template,
        ed_pack_name,
        btn_pack_create,
        btn_pack_reload,
        btn_pack_rename,
        btn_pack_duplicate,
        lbl_pack_hint,
        btn_pack_mode_desk,
        btn_pack_mode_roam,
        btn_pack_import_sheet,
        chk_pack_smooth,
        btn_pack_grid,
        lbl_pack_smooth_warn,
        btn_pack_add_acc,
        cb_pack_acc,
        btn_pack_del_acc,
        chk_pack_acc,
        lbl_pack_acc_empty,
        ed_pack_guide,
    }
}

pub(super) unsafe fn sync_frame_pack_page(
    c: &SettingsControls,
    snap: &SettingsSnapshot,
    pack_edit_mode: FramePackMode,
    pack_status_key: Option<(Key, bool)>,
    guide_changed: bool,
) {
    let cfg = &snap.cfg;
    let lang = cfg.lang;
    // Page 1 — Sub-tab 1: Custom Frame Pack
    set_text(c.btn_app_sub_skin, t(lang, Key::AppearanceSubSkin));
    set_text(c.btn_app_sub_pack, t(lang, Key::AppearanceSubFramePack));
    let mut pack_labels: Vec<String> = vec![t(lang, Key::PackNoneOption).to_string()];
    for p in &snap.frame_packs {
        let tag = match (p.has_desk, p.has_roam) {
            (true, true) => "Desk+Roam",
            (true, false) => "Desk",
            (false, true) => "Roam",
            (false, false) => "Empty",
        };
        pack_labels.push(format!("{} [{tag}]", p.name));
    }
    let pack_refs: Vec<&str> = pack_labels.iter().map(String::as_str).collect();
    let pack_sel = cfg
        .active_frame_pack
        .as_deref()
        .and_then(|id| snap.frame_packs.iter().position(|p| p.id == id))
        .map(|i| i + 1)
        .unwrap_or(0);
    populate_combo(c.cb_pack_select, &pack_refs, pack_sel);
    set_text(c.btn_pack_delete, t(lang, Key::PackDeleteBtn));
    set_text(c.btn_pack_template, t(lang, Key::PackExportTemplateBtn));
    set_text(c.btn_pack_create, t(lang, Key::PackCreateBtn));
    set_text(c.btn_pack_reload, t(lang, Key::PackReloadBtn));
    set_text(c.btn_pack_rename, t(lang, Key::PackRenameBtn));
    set_text(c.btn_pack_duplicate, t(lang, Key::PackDuplicateBtn));
    let pack_hint_txt = pack_status_key.map(|(k, _)| t(lang, k)).unwrap_or_else(|| {
        if cfg.active_frame_pack.is_none() {
            t(lang, Key::PackNoPackSelected)
        } else {
            t(lang, Key::PackSizeReminder)
        }
    });
    set_text(c.lbl_pack_hint, pack_hint_txt);
    set_text(c.btn_pack_mode_desk, t(lang, Key::PackModeDesk));
    set_text(c.btn_pack_mode_roam, t(lang, Key::PackModeRoam));
    set_text(c.btn_pack_import_sheet, t(lang, Key::PackImportSheetBtn));
    set_text(c.chk_pack_smooth, t(lang, Key::PackSmoothToggle));
    let active_desk_smooth = cfg
        .active_frame_pack
        .as_deref()
        .and_then(|id| snap.frame_packs.iter().find(|p| p.id == id))
        .is_some_and(|p| p.desk_smooth);
    set_text(
        c.lbl_pack_smooth_warn,
        if pack_edit_mode == FramePackMode::Desk {
            t(lang, Key::PackSmoothWarning)
        } else {
            ""
        },
    );
    set_text(c.btn_pack_add_acc, t(lang, Key::PackAddAccessoryBtn));
    set_text(c.btn_pack_del_acc, t(lang, Key::PackDeleteAccessoryBtn));
    set_text(c.lbl_pack_acc_empty, t(lang, Key::PackAccEmptyHint));
    if guide_changed {
        let prompt_crlf =
            frame_pack_prompt_spec(Some(pack_edit_mode), active_desk_smooth).replace('\n', "\r\n");
        set_text(c.ed_pack_guide, &prompt_crlf);
    }

    let acc_names: Vec<&str> = cfg
        .active_frame_pack
        .as_deref()
        .and_then(|id| snap.frame_packs.iter().find(|p| p.id == id))
        .map(|p| {
            p.accessories(pack_edit_mode)
                .iter()
                .map(|a| a.name.as_str())
                .collect()
        })
        .unwrap_or_default();
    let cur_acc_sel = combo_sel(c.cb_pack_acc).min(acc_names.len().saturating_sub(1));
    populate_combo(c.cb_pack_acc, &acc_names, cur_acc_sel);
}

pub(super) unsafe fn sync_frame_pack_visibility(
    c: &SettingsControls,
    sub_tab: usize,
    active_acc_count: usize,
) {
    let show_pack = if sub_tab == 1 { SW_SHOW } else { SW_HIDE };
    let _ = ShowWindow(c.pack_viewport, show_pack);
    for (i, chk) in c.chk_pack_acc.into_iter().enumerate() {
        let cmd = if sub_tab == 1 && i < active_acc_count {
            SW_SHOW
        } else {
            SW_HIDE
        };
        let _ = ShowWindow(chk, cmd);
    }
    let _ = ShowWindow(
        c.lbl_pack_acc_empty,
        if sub_tab == 1 && active_acc_count == 0 {
            SW_SHOW
        } else {
            SW_HIDE
        },
    );
}

pub(super) unsafe fn paint_frame_pack_page(
    mem_dc: HDC,
    hwnd: HWND,
    dpi: u32,
    theme: ThemeGdi,
    lang: Lang,
    mk_pack_rc: &impl Fn(i32, i32) -> RECT,
    c: &SettingsControls,
) {
    draw_card_with_tab(
        mem_dc,
        dpi,
        theme,
        mk_pack_rc(14, 132),
        t(lang, Key::PackCardPacks),
        theme.br_amber,
        COL_INK,
    );
    draw_card_with_tab(
        mem_dc,
        dpi,
        theme,
        mk_pack_rc(158, 282),
        t(lang, Key::PackCardGrid),
        theme.br_tag_mint,
        COL_INK,
    );
    draw_card_with_tab(
        mem_dc,
        dpi,
        theme,
        mk_pack_rc(452, 142),
        t(lang, Key::PackCardAccessories),
        theme.br_green,
        COL_WHITE,
    );
    draw_card_with_tab(
        mem_dc,
        dpi,
        theme,
        mk_pack_rc(606, 228),
        t(lang, Key::PackCardGuide),
        theme.br_amber,
        COL_INK,
    );
    for ctrl in [
        c.cb_pack_select,
        c.ed_pack_name,
        c.cb_pack_acc,
        c.ed_pack_guide,
    ] {
        frame_child_control(mem_dc, hwnd, ctrl, dpi, theme, 0);
    }
}
