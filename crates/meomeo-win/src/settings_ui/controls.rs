use meomeo_core::{
    palette_for_skin, t, weekday_short, AudioSyncMode, Config, FramePackMode, HotkeyAction, Key,
    Lang, PomodoroPhase, DESK_PACK_AWAY_CELL, DESK_PACK_COLS, DESK_PACK_ROWS,
    DESK_PACK_SMOOTH_ROWS, MAX_PACK_ACCESSORIES, ROAM_PACK_COLS, ROAM_PACK_ROWS,
};
use meomeo_render::cell_has_visible_pixels;
use meomeo_render::sprites::{DESK_CELL_H, DESK_CELL_W, ROAM_CELL_H, ROAM_CELL_W};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreatePen, CreateSolidBrush,
    DeleteDC, DeleteObject, EndPaint, FillRect, InvalidateRect, LineTo, MoveToEx, SelectObject,
    SetBkMode, SetTextColor, StretchDIBits, BACKGROUND_MODE, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    DIB_RGB_COLORS, DT_BOTTOM, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER, HDC,
    HFONT, PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows::Win32::UI::Controls::{
    DRAWITEMSTRUCT, ODS_DISABLED, ODS_FOCUS, ODS_SELECTED, UDM_GETPOS32, UDM_SETPOS32,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    EnableWindow, GetFocus, ReleaseCapture, SetCapture, SetFocus, VK_DOWN, VK_END, VK_HOME,
    VK_LEFT, VK_RIGHT, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GetClientRect, GetDlgCtrlID, GetWindowTextW, RegisterClassExW,
    SendMessageW, SetWindowTextW, CB_ADDSTRING, CB_GETCURSEL, CB_RESETCONTENT, CB_SETCURSEL,
    HCURSOR, HMENU, WINDOW_EX_STYLE, WINDOW_STYLE, WM_CAPTURECHANGED, WM_ERASEBKGND, WM_KEYDOWN,
    WM_KILLFOCUS, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_PAINT, WM_SETFOCUS, WNDCLASSEXW,
};

use super::layout::set_font;
use super::spec_sheet::PreviewPosePreset;
use super::theme::{
    draw_neo_box, draw_text_str, draw_thick_border, rgb, scale_px, COL_INK, COL_MUTED, COL_RED,
    COL_WHITE,
};
use super::{
    set_syncing_ui, with_settings, with_settings_mut, SettingsControls, SettingsSnapshot,
    BUILTIN_SKINS, ID_BTN_APP_SUB_PACK, ID_BTN_APP_SUB_SKIN, ID_BTN_CHECK_UPDATES, ID_BTN_CLOSE,
    ID_BTN_CREATE_TEMPLATE, ID_BTN_HK_CLR_BASE, ID_BTN_HK_REC_BASE, ID_BTN_HK_RESET,
    ID_BTN_OPEN_SKINS, ID_BTN_PACK_ADD_ACC, ID_BTN_PACK_CREATE, ID_BTN_PACK_DELETE,
    ID_BTN_PACK_DEL_ACC, ID_BTN_PACK_DUPLICATE, ID_BTN_PACK_GRID, ID_BTN_PACK_IMPORT_SHEET,
    ID_BTN_PACK_MODE_DESK, ID_BTN_PACK_MODE_ROAM, ID_BTN_PACK_RELOAD, ID_BTN_PACK_RENAME,
    ID_BTN_PACK_TEMPLATE, ID_BTN_POMO_SKIP, ID_BTN_POMO_START_PAUSE, ID_BTN_POMO_STOP,
    ID_BTN_RELOAD_SKINS, ID_BTN_SKIN_DELETE, ID_BTN_SKIN_RESET, ID_BTN_SKIN_SAVE_NEW,
    ID_BTN_SPEC_POSE_BASE, ID_CHK_AUTOHIDE, ID_CHK_AUTO_UPDATE, ID_CHK_BEAT_VISUALS,
    ID_CHK_CLICKTHROUGH, ID_CHK_DAILY_RHYTHM, ID_CHK_DESK_FLIP, ID_CHK_GENTLE_NUDGE,
    ID_CHK_KEY_POPUPS, ID_CHK_KPM_BADGE, ID_CHK_LAUNCH_LOGIN, ID_CHK_MUTE_ALL_SOUNDS,
    ID_CHK_PACK_ACC_BASE, ID_CHK_PACK_SMOOTH, ID_CHK_PETTING, ID_CHK_PETTING_SOUND,
    ID_CHK_POMO_AUTOREPEAT, ID_CHK_POMO_SOUND, ID_CHK_TURBO_TYPING, ID_CHK_WINDOW_PERCH,
    ID_ED_GENTLE_NUDGE_MINS, ID_ED_POMO_FOCUS, ID_ED_POMO_LONG, ID_ED_POMO_SESSIONS,
    ID_ED_POMO_SHORT, ID_ED_TURBO_KPM, ID_NAV_BASE, ID_RAD_AUDIO_ANY, ID_RAD_AUDIO_MEDIA,
    ID_RAD_AUDIO_OFF, ID_SWATCH_BASE, ID_TB_SCALE,
};
use crate::tray::AppCommand;

pub(super) const SLIDER_CLASS: PCWSTR = w!("MeoMeoNeoSlider");

#[derive(Clone, Copy)]
pub(super) struct SliderData {
    pub(super) min: i32,
    pub(super) max: i32,
    pub(super) val: i32,
    pub(super) dragging: bool,
}

pub(super) fn to_wide_null(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = s.encode_utf16().collect();
    v.push(0);
    v
}

pub(super) fn slider_val_from_x(x: i32, track_left: i32, track_w: i32, min: i32, max: i32) -> i32 {
    if max <= min || track_w <= 0 {
        return min;
    }
    let rel = (x - track_left).clamp(0, track_w) as f32 / track_w as f32;
    (min as f32 + rel * (max - min) as f32)
        .round()
        .clamp(min as f32, max as f32) as i32
}

pub(super) fn slider_x_from_val(
    val: i32,
    track_left: i32,
    track_w: i32,
    min: i32,
    max: i32,
) -> i32 {
    if max <= min || track_w <= 0 {
        return track_left;
    }
    let ratio = (val.clamp(min, max) - min) as f32 / (max - min) as f32;
    track_left + (ratio * track_w as f32).round() as i32
}

pub(super) unsafe fn set_text(hwnd: HWND, text: &str) {
    let w = to_wide_null(text);
    let _ = SetWindowTextW(hwnd, PCWSTR(w.as_ptr()));
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn create_ctrl(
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

pub(super) unsafe fn populate_combo(cb: HWND, items: &[&str], selected: usize) {
    SendMessageW(cb, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
    for item in items {
        let w = to_wide_null(item);
        SendMessageW(cb, CB_ADDSTRING, WPARAM(0), LPARAM(w.as_ptr() as isize));
    }
    SendMessageW(cb, CB_SETCURSEL, WPARAM(selected), LPARAM(0));
}

pub(super) unsafe fn combo_sel(cb: HWND) -> usize {
    let idx = SendMessageW(cb, CB_GETCURSEL, WPARAM(0), LPARAM(0)).0;
    if idx < 0 {
        0
    } else {
        idx as usize
    }
}

pub(super) unsafe fn read_updown(ud: HWND, min: u32, max: u32) -> Option<u32> {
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

pub(super) unsafe fn set_updown_if_unfocused(ed: HWND, ud: HWND, val: u32) {
    if GetFocus() != ed {
        SendMessageW(ud, UDM_SETPOS32, WPARAM(0), LPARAM(val as isize));
    }
}

pub(super) unsafe fn read_edit_clamped(ed: HWND, min: u32, max: u32, fallback: u32) -> u32 {
    let mut buf = [0u16; 32];
    let len = GetWindowTextW(ed, &mut buf).max(0) as usize;
    let text = String::from_utf16_lossy(&buf[..len]);
    text.trim()
        .parse::<u32>()
        .unwrap_or(fallback)
        .clamp(min, max)
}

pub(super) unsafe fn sync_edit_and_updown(ed: HWND, ud: HWND, val: u32) {
    set_syncing_ui(true);
    set_text(ed, &val.to_string());
    SendMessageW(ud, UDM_SETPOS32, WPARAM(0), LPARAM(val as isize));
    set_syncing_ui(false);
}

pub(super) unsafe fn clamp_numeric_edit_on_killfocus(
    c: &SettingsControls,
    id: i32,
) -> Option<AppCommand> {
    match id {
        ID_ED_GENTLE_NUDGE_MINS => {
            let v = read_edit_clamped(c.ed_gentle_nudge_mins, 15, 180, 50);
            sync_edit_and_updown(c.ed_gentle_nudge_mins, c.ud_gentle_nudge_mins, v);
            Some(AppCommand::SetGentleNudgeMinutes(v as u16))
        }
        ID_ED_TURBO_KPM => {
            let v = read_edit_clamped(c.ed_turbo_kpm, 100, 500, 200);
            sync_edit_and_updown(c.ed_turbo_kpm, c.ud_turbo_kpm, v);
            Some(AppCommand::SetTurboKpmThreshold(v))
        }
        ID_ED_POMO_FOCUS | ID_ED_POMO_SHORT | ID_ED_POMO_LONG | ID_ED_POMO_SESSIONS => {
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
        _ => None,
    }
}

pub(super) unsafe fn sync_dependent_controls_enabled(
    c: &SettingsControls,
    snap: &SettingsSnapshot,
    has_draft_palette: bool,
    pack_edit_mode: FramePackMode,
) {
    let cfg = &snap.cfg;
    let _ = EnableWindow(c.btn_check_updates, !snap.update_check_in_progress);
    let _ = EnableWindow(c.btn_skin_reset, has_draft_palette);
    let _ = EnableWindow(c.btn_skin_delete, cfg.custom_skin.is_some());
    let has_pack = cfg.active_frame_pack.is_some();
    let acc_len = cfg
        .active_frame_pack
        .as_deref()
        .and_then(|id| snap.frame_packs.iter().find(|p| p.id == id))
        .map(|p| p.accessories(pack_edit_mode).len())
        .unwrap_or(0);
    let _ = EnableWindow(c.btn_pack_delete, has_pack);
    let _ = EnableWindow(c.btn_pack_rename, has_pack);
    let _ = EnableWindow(c.btn_pack_duplicate, has_pack);
    let _ = EnableWindow(c.btn_pack_import_sheet, has_pack);
    let _ = EnableWindow(
        c.chk_pack_smooth,
        has_pack && pack_edit_mode == FramePackMode::Desk,
    );
    let _ = EnableWindow(c.btn_pack_grid, has_pack);
    let _ = EnableWindow(
        c.btn_pack_add_acc,
        has_pack && acc_len < MAX_PACK_ACCESSORIES,
    );
    let _ = EnableWindow(c.cb_pack_acc, has_pack && acc_len > 0);
    let _ = EnableWindow(c.btn_pack_del_acc, has_pack && acc_len > 0);
    let pomo_active = snap.pomodoro_phase != PomodoroPhase::Off;
    let _ = EnableWindow(c.btn_pomo_skip, pomo_active);
    let _ = EnableWindow(c.btn_pomo_stop, pomo_active);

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
}

pub(super) fn is_checkbox_checked(cfg: &Config, id: i32) -> bool {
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

pub(super) fn is_radio_selected(cfg: &Config, id: i32) -> bool {
    matches!(
        (id, cfg.audio_sync_mode),
        (ID_RAD_AUDIO_OFF, AudioSyncMode::Off)
            | (ID_RAD_AUDIO_MEDIA, AudioSyncMode::MediaOnly)
            | (ID_RAD_AUDIO_ANY, AudioSyncMode::AnyAudio)
    )
}

pub(super) fn owner_button_label(
    lang: Lang,
    id: i32,
    update_in_progress: bool,
    pomodoro_phase: PomodoroPhase,
    pomodoro_paused: bool,
    is_rec: bool,
) -> &'static str {
    match id {
        ID_BTN_CLOSE => t(lang, Key::SettingsClose),
        ID_BTN_CHECK_UPDATES => {
            if update_in_progress {
                t(lang, Key::SettingsCheckingUpdates)
            } else {
                t(lang, Key::CheckForUpdates)
            }
        }
        ID_BTN_OPEN_SKINS => t(lang, Key::OpenSkinsFolder),
        ID_BTN_CREATE_TEMPLATE => t(lang, Key::CreateSkinTemplate),
        ID_BTN_RELOAD_SKINS => t(lang, Key::ReloadSkins),
        ID_BTN_SKIN_SAVE_NEW => t(lang, Key::SkinSaveNew),
        ID_BTN_SKIN_RESET => t(lang, Key::SkinReset),
        ID_BTN_SKIN_DELETE => t(lang, Key::SkinDelete),
        ID_BTN_APP_SUB_SKIN => t(lang, Key::AppearanceSubSkin),
        ID_BTN_APP_SUB_PACK => t(lang, Key::AppearanceSubFramePack),
        ID_BTN_PACK_DELETE => t(lang, Key::PackDeleteBtn),
        ID_BTN_PACK_TEMPLATE => t(lang, Key::PackExportTemplateBtn),
        ID_BTN_PACK_CREATE => t(lang, Key::PackCreateBtn),
        ID_BTN_PACK_RENAME => t(lang, Key::PackRenameBtn),
        ID_BTN_PACK_DUPLICATE => t(lang, Key::PackDuplicateBtn),
        ID_BTN_PACK_RELOAD => t(lang, Key::PackReloadBtn),
        ID_BTN_PACK_MODE_DESK => t(lang, Key::PackModeDesk),
        ID_BTN_PACK_MODE_ROAM => t(lang, Key::PackModeRoam),
        ID_BTN_PACK_IMPORT_SHEET => t(lang, Key::PackImportSheetBtn),
        ID_BTN_PACK_ADD_ACC => t(lang, Key::PackAddAccessoryBtn),
        ID_BTN_PACK_DEL_ACC => t(lang, Key::PackDeleteAccessoryBtn),
        ID_BTN_POMO_START_PAUSE => match pomodoro_phase {
            PomodoroPhase::Off => t(lang, Key::SettingsPomoStart),
            _ if pomodoro_paused => t(lang, Key::PomodoroResume),
            _ => t(lang, Key::PomodoroPause),
        },
        ID_BTN_POMO_SKIP => t(lang, Key::SettingsPomoSkip),
        ID_BTN_POMO_STOP => t(lang, Key::SettingsPomoStop),
        ID_BTN_HK_RESET => t(lang, Key::HotkeyResetDefaults),
        x if (ID_BTN_HK_REC_BASE..ID_BTN_HK_REC_BASE + 4).contains(&x) => {
            if is_rec {
                t(lang, Key::HotkeyPressKeys)
            } else {
                t(lang, Key::HotkeyRecord)
            }
        }
        x if (ID_BTN_SPEC_POSE_BASE..ID_BTN_SPEC_POSE_BASE + 4).contains(&x) => {
            match PreviewPosePreset::from_index((x - ID_BTN_SPEC_POSE_BASE) as usize) {
                PreviewPosePreset::Idle => t(lang, Key::SpecPoseIdle),
                PreviewPosePreset::Typing => t(lang, Key::SpecPoseTyping),
                PreviewPosePreset::Music => t(lang, Key::SpecPoseMusic),
                PreviewPosePreset::Roam => t(lang, Key::SpecPoseRoam),
            }
        }
        x if (ID_BTN_HK_CLR_BASE..ID_BTN_HK_CLR_BASE + 4).contains(&x) => t(lang, Key::HotkeyClear),
        _ => "",
    }
}

pub(super) unsafe fn draw_owner_item(dis: &DRAWITEMSTRUCT) {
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

    with_settings(|s| {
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
        } else if (ID_SWATCH_BASE..ID_SWATCH_BASE + 7).contains(&id) {
            const SWATCH_KEYS: [Key; 7] = [
                Key::SkinColorOutline,
                Key::SkinColorFurDark,
                Key::SkinColorFurMid,
                Key::SkinColorFurLight,
                Key::SkinColorEyeDark,
                Key::SkinColorEyeMid,
                Key::SkinColorEyeBright,
            ];
            let idx = (id - ID_SWATCH_BASE) as usize;
            let pal = s
                .draft_palette
                .unwrap_or_else(|| palette_for_skin(s.cfg.skin, s.active_custom_palette.as_ref()));
            let c = pal.as_rgb_array()[idx];
            let _ = FillRect(mem_dc, &local_rc, theme.br_white);

            let off = if pressed { sd(1) } else { 0 };
            let bw = sd(2).max(2);
            let card_rc = RECT {
                left: off,
                top: off,
                right: w - sd(1) + off,
                bottom: h - sd(1) + off,
            };
            let tag_h = sd(13);
            let color_rc = RECT {
                left: card_rc.left + bw,
                top: card_rc.top + bw,
                right: card_rc.right - bw,
                bottom: (card_rc.bottom - tag_h - bw).max(card_rc.top + bw + 4),
            };
            let br = CreateSolidBrush(rgb(c[0], c[1], c[2]));
            let _ = FillRect(mem_dc, &color_rc, br);
            let _ = DeleteObject(br);

            let tag_rc = RECT {
                left: card_rc.left + bw,
                top: color_rc.bottom,
                right: card_rc.right - bw,
                bottom: card_rc.bottom - bw,
            };
            let _ = FillRect(mem_dc, &tag_rc, theme.br_white);
            let sep_rc = RECT {
                left: card_rc.left,
                top: color_rc.bottom,
                right: card_rc.right,
                bottom: color_rc.bottom + 1,
            };
            let _ = FillRect(mem_dc, &sep_rc, theme.br_ink);
            draw_thick_border(mem_dc, card_rc, theme.br_ink, bw);

            let prev_f = SelectObject(mem_dc, theme.font_tag);
            SetBkMode(mem_dc, TRANSPARENT);
            SetTextColor(mem_dc, COL_INK);
            let mut tr = tag_rc;
            draw_text_str(
                mem_dc,
                t(s.cfg.lang, SWATCH_KEYS[idx]),
                &mut tr,
                DT_CENTER.0 | DT_VCENTER.0 | DT_SINGLELINE.0 | DT_END_ELLIPSIS.0,
            );
            let _ = SelectObject(mem_dc, prev_f);
        } else if id == ID_BTN_PACK_GRID {
            let disabled = (dis.itemState.0 & ODS_DISABLED.0) != 0;
            let _ = FillRect(mem_dc, &local_rc, theme.br_white);
            let desk_smooth = s
                .cfg
                .active_frame_pack
                .as_deref()
                .and_then(|pid| s.frame_packs.iter().find(|p| p.id == pid))
                .is_some_and(|p| p.desk_smooth);
            let (cols, rows, cw, ch, layer_opt) = match s.pack_edit_mode {
                FramePackMode::Desk => (
                    DESK_PACK_COLS,
                    if desk_smooth {
                        DESK_PACK_SMOOTH_ROWS
                    } else {
                        DESK_PACK_ROWS
                    },
                    DESK_CELL_W,
                    DESK_CELL_H,
                    s.active_frame_pack.as_ref().and_then(|p| p.desk.as_ref()),
                ),
                FramePackMode::Roam => (
                    ROAM_PACK_COLS,
                    ROAM_PACK_ROWS,
                    ROAM_CELL_W,
                    ROAM_CELL_H,
                    s.active_frame_pack.as_ref().and_then(|p| p.roam.as_ref()),
                ),
            };
            let gap = sd(2).max(2);
            let cell_w_px = ((w - gap * (cols as i32 - 1)) / cols as i32).max(8);
            let cell_h_px = ((h - gap * (rows as i32 - 1)) / rows as i32).max(8);
            let prev_f = SelectObject(mem_dc, theme.font_tag);
            SetBkMode(mem_dc, TRANSPARENT);

            for r in 0..rows {
                for c in 0..cols {
                    let idx = (r * cols + c) as usize;
                    let cx = c as i32 * (cell_w_px + gap);
                    let cy = r as i32 * (cell_h_px + gap);
                    let cell_rc = RECT {
                        left: cx,
                        top: cy,
                        right: cx + cell_w_px,
                        bottom: cy + cell_h_px,
                    };
                    let fill_br = if disabled {
                        theme.br_hover
                    } else if (r + c) % 2 == 0 {
                        theme.br_white
                    } else {
                        theme.br_hover
                    };
                    let _ = FillRect(mem_dc, &cell_rc, fill_br);

                    if let Some(layer) = layer_opt {
                        if (r + 1) * ch <= layer.height
                            && cell_has_visible_pixels(
                                &layer.premul_rgba,
                                layer.width,
                                c,
                                r,
                                cw,
                                ch,
                            )
                        {
                            let mut bgra = vec![0u8; (cw as usize) * (ch as usize) * 4];
                            let ox = c * cw;
                            let oy = r * ch;
                            let (bg_r, bg_g, bg_b) = if (r + c) % 2 == 0 {
                                (0xFFu32, 0xFFu32, 0xFFu32)
                            } else {
                                (0xEDu32, 0xF6u32, 0xEEu32)
                            };
                            for py in 0..ch {
                                for px in 0..cw {
                                    let si = (((oy + py) * layer.width + (ox + px)) * 4) as usize;
                                    let di = ((py * cw + px) * 4) as usize;
                                    let sp = &layer.premul_rgba[si..si + 4];
                                    let a = sp[3] as u32;
                                    let inv = 255 - a;
                                    bgra[di] =
                                        ((sp[2] as u32 + (bg_b * inv + 127) / 255).min(255)) as u8;
                                    bgra[di + 1] =
                                        ((sp[1] as u32 + (bg_g * inv + 127) / 255).min(255)) as u8;
                                    bgra[di + 2] =
                                        ((sp[0] as u32 + (bg_r * inv + 127) / 255).min(255)) as u8;
                                    bgra[di + 3] = 255;
                                }
                            }
                            let bmi = BITMAPINFO {
                                bmiHeader: BITMAPINFOHEADER {
                                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                                    biWidth: cw as i32,
                                    biHeight: -(ch as i32),
                                    biPlanes: 1,
                                    biBitCount: 32,
                                    biCompression: BI_RGB.0,
                                    ..Default::default()
                                },
                                ..Default::default()
                            };
                            let inner_w = (cell_w_px - 4).max(4);
                            let inner_h = (cell_h_px - 4).max(4);
                            let fit = (inner_w as f32 / cw as f32).min(inner_h as f32 / ch as f32);
                            let dw = (cw as f32 * fit).round().max(1.0) as i32;
                            let dh = (ch as f32 * fit).round().max(1.0) as i32;
                            let dx = cell_rc.left + (cell_w_px - dw) / 2;
                            let dy = cell_rc.top + (cell_h_px - dh) / 2;
                            let _ = StretchDIBits(
                                mem_dc,
                                dx,
                                dy,
                                dw,
                                dh,
                                0,
                                0,
                                cw as i32,
                                ch as i32,
                                Some(bgra.as_ptr().cast()),
                                &bmi,
                                DIB_RGB_COLORS,
                                SRCCOPY,
                            );
                        }
                    }

                    draw_thick_border(
                        mem_dc,
                        cell_rc,
                        if disabled {
                            theme.br_muted
                        } else {
                            theme.br_ink
                        },
                        1,
                    );
                    SetTextColor(mem_dc, if disabled { COL_MUTED } else { COL_INK });
                    let tag =
                        if s.pack_edit_mode == FramePackMode::Desk && idx == DESK_PACK_AWAY_CELL {
                            "14*".to_string()
                        } else {
                            format!("{idx:02}")
                        };
                    let mut tr = RECT {
                        left: cell_rc.left + 2,
                        top: cell_rc.top + 1,
                        right: cell_rc.right - 2,
                        bottom: cell_rc.bottom - 1,
                    };
                    draw_text_str(mem_dc, &tag, &mut tr, DT_LEFT.0 | DT_SINGLELINE.0);
                }
            }
            let _ = SelectObject(mem_dc, prev_f);
        } else if id == ID_BTN_CLOSE
            || id == ID_BTN_CHECK_UPDATES
            || id == ID_BTN_OPEN_SKINS
            || id == ID_BTN_CREATE_TEMPLATE
            || id == ID_BTN_RELOAD_SKINS
            || id == ID_BTN_SKIN_SAVE_NEW
            || id == ID_BTN_SKIN_RESET
            || id == ID_BTN_SKIN_DELETE
            || id == ID_BTN_APP_SUB_SKIN
            || id == ID_BTN_APP_SUB_PACK
            || id == ID_BTN_PACK_DELETE
            || id == ID_BTN_PACK_TEMPLATE
            || id == ID_BTN_PACK_CREATE
            || id == ID_BTN_PACK_RENAME
            || id == ID_BTN_PACK_DUPLICATE
            || id == ID_BTN_PACK_RELOAD
            || id == ID_BTN_PACK_MODE_DESK
            || id == ID_BTN_PACK_MODE_ROAM
            || id == ID_BTN_PACK_IMPORT_SHEET
            || id == ID_BTN_PACK_ADD_ACC
            || id == ID_BTN_PACK_DEL_ACC
            || id == ID_BTN_POMO_START_PAUSE
            || id == ID_BTN_POMO_SKIP
            || id == ID_BTN_POMO_STOP
            || id == ID_BTN_HK_RESET
            || (ID_BTN_HK_REC_BASE..ID_BTN_HK_REC_BASE + 4).contains(&id)
            || (ID_BTN_HK_CLR_BASE..ID_BTN_HK_CLR_BASE + 4).contains(&id)
            || (ID_BTN_SPEC_POSE_BASE..ID_BTN_SPEC_POSE_BASE + 4).contains(&id)
        {
            let disabled = (dis.itemState.0 & ODS_DISABLED.0) != 0;
            let bg_outer = if id == ID_BTN_CLOSE
                || id == ID_BTN_CHECK_UPDATES
                || id == ID_BTN_APP_SUB_SKIN
                || id == ID_BTN_APP_SUB_PACK
            {
                theme.br_mint
            } else {
                theme.br_white
            };
            let _ = FillRect(mem_dc, &local_rc, bg_outer);

            let is_rec = (ID_BTN_HK_REC_BASE..ID_BTN_HK_REC_BASE + 4).contains(&id)
                && s.recording_action
                    == Some(HotkeyAction::ALL[(id - ID_BTN_HK_REC_BASE) as usize]);
            let is_clr = (ID_BTN_HK_CLR_BASE..ID_BTN_HK_CLR_BASE + 4).contains(&id);
            let is_spec_pose = (ID_BTN_SPEC_POSE_BASE..ID_BTN_SPEC_POSE_BASE + 4).contains(&id);
            let pose_active = is_spec_pose
                && s.preview_pose
                    == PreviewPosePreset::from_index((id - ID_BTN_SPEC_POSE_BASE) as usize);
            let sub_active = (id == ID_BTN_APP_SUB_SKIN && s.appearance_sub_tab == 0)
                || (id == ID_BTN_APP_SUB_PACK && s.appearance_sub_tab == 1);
            let mode_active = (id == ID_BTN_PACK_MODE_DESK
                && s.pack_edit_mode == FramePackMode::Desk)
                || (id == ID_BTN_PACK_MODE_ROAM && s.pack_edit_mode == FramePackMode::Roam);

            let (fill, border_br, txt_col) = if disabled {
                (theme.br_hover, theme.br_muted, COL_MUTED)
            } else if id == ID_BTN_CLOSE {
                (theme.br_ink, theme.br_ink, COL_WHITE)
            } else if sub_active || pose_active {
                (theme.br_amber, theme.br_ink, COL_INK)
            } else if mode_active {
                (theme.br_tag_mint, theme.br_ink, COL_INK)
            } else if id == ID_BTN_SKIN_SAVE_NEW
                || id == ID_BTN_PACK_CREATE
                || id == ID_BTN_PACK_ADD_ACC
            {
                (theme.br_green, theme.br_ink, COL_WHITE)
            } else if id == ID_BTN_SKIN_DELETE
                || id == ID_BTN_PACK_DELETE
                || id == ID_BTN_PACK_DEL_ACC
            {
                (theme.br_red, theme.br_ink, COL_WHITE)
            } else if id == ID_BTN_POMO_START_PAUSE && s.pomodoro_phase != PomodoroPhase::Off {
                if s.pomodoro_paused {
                    (theme.br_amber, theme.br_ink, COL_INK)
                } else {
                    (theme.br_tag_mint, theme.br_ink, COL_INK)
                }
            } else if is_rec {
                (theme.br_amber, theme.br_ink, COL_INK)
            } else if is_clr {
                (theme.br_tag_mint, theme.br_ink, COL_INK)
            } else {
                (theme.br_white, theme.br_ink, COL_INK)
            };

            let off = if pressed && !disabled { sd(2) } else { 0 };
            let sh = if pressed || disabled || sub_active || pose_active {
                0
            } else {
                sd(2).max(2)
            };
            let box_rc = RECT {
                left: off,
                top: off,
                right: w - sd(2) + off,
                bottom: h - sd(2) + off,
            };
            draw_neo_box(mem_dc, box_rc, fill, border_br, sd(2).max(2), sh);

            let text = owner_button_label(
                s.cfg.lang,
                id,
                s.update_check_in_progress,
                s.pomodoro_phase,
                s.pomodoro_paused,
                is_rec,
            );
            let prev_f = SelectObject(
                mem_dc,
                if is_spec_pose {
                    theme.font_tag
                } else {
                    theme.font_ui_bold
                },
            );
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
            let pack_acc_opt = if (ID_CHK_PACK_ACC_BASE..ID_CHK_PACK_ACC_BASE + 4).contains(&id) {
                let acc_idx = (id - ID_CHK_PACK_ACC_BASE) as usize;
                s.cfg
                    .active_frame_pack
                    .as_deref()
                    .and_then(|pid| s.frame_packs.iter().find(|p| p.id == pid))
                    .and_then(|p| p.accessories(s.pack_edit_mode).get(acc_idx))
            } else {
                None
            };
            let checked = if id == ID_CHK_PACK_SMOOTH {
                s.cfg
                    .active_frame_pack
                    .as_deref()
                    .and_then(|pid| s.frame_packs.iter().find(|p| p.id == pid))
                    .is_some_and(|p| p.desk_smooth)
            } else if let Some(acc) = pack_acc_opt {
                acc.enabled
            } else {
                is_checkbox_checked(&s.cfg, id)
            };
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
                ID_CHK_PACK_SMOOTH => Some(Key::PackSmoothToggle),
                ID_CHK_POMO_AUTOREPEAT => Some(Key::PomodoroAutoRepeat),
                ID_CHK_POMO_SOUND => Some(Key::PomodoroSoundEnabled),
                _ => None,
            };
            if let Some(label_str) = pack_acc_opt
                .map(|acc| acc.name.as_str())
                .or_else(|| label_key.map(|k| t(s.cfg.lang, k)))
            {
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
                    label_str,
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

pub(super) unsafe fn draw_pomo_chart(dis: &DRAWITEMSTRUCT) {
    with_settings(|s| {
        let Some(layout) = s.pomo_chart_layout.as_ref() else {
            return;
        };
        let cw = layout.width as i32;
        let ch = layout.height as i32;
        if cw <= 0 || ch <= 0 || s.pomo_chart_bgra.len() < (cw as usize) * (ch as usize) * 4 {
            return;
        }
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

        let sx = dst_w as f32 / cw as f32;
        let sy = dst_h as f32 / ch as f32;
        let map_x = |x: i32| dis.rcItem.left + ((x as f32) * sx).round() as i32;
        let map_y = |y: i32| dis.rcItem.top + ((y as f32) * sy).round() as i32;
        let dpi = s.controls.dpi;
        let lang = s.cfg.lang;

        let old_bk = SetBkMode(dis.hDC, TRANSPARENT);
        let old_font = SelectObject(dis.hDC, s.theme.font_chart_val);
        let old_color = SetTextColor(dis.hDC, COL_INK);

        for slot in &layout.bars {
            if slot.sessions == 0 {
                continue;
            }
            let mut vrc = RECT {
                left: map_x(slot.x_left),
                top: map_y(2),
                right: map_x(slot.x_right),
                bottom: (map_y(slot.bar_top_y) - scale_px(1, dpi)).max(map_y(4)),
            };
            draw_text_str(
                dis.hDC,
                &slot.sessions.to_string(),
                &mut vrc,
                DT_CENTER.0 | DT_BOTTOM.0 | DT_SINGLELINE.0,
            );
        }

        let _ = SelectObject(dis.hDC, s.theme.font_chart_label);
        if layout.bars.iter().all(|b| b.sessions == 0) {
            let _ = SetTextColor(dis.hDC, COL_MUTED);
            let mut erc = RECT {
                left: map_x(layout.title_rect[0]),
                top: map_y(layout.title_rect[3]),
                right: map_x(layout.title_rect[2]),
                bottom: map_y(layout.bars[0].bar_bottom_y),
            };
            draw_text_str(
                dis.hDC,
                t(lang, Key::SettingsPomoChartEmpty),
                &mut erc,
                DT_CENTER.0 | DT_VCENTER.0 | DT_SINGLELINE.0,
            );
        }

        for (bar, slot) in s.pomo_chart_bars.iter().zip(layout.bars.iter()) {
            let _ = SetTextColor(dis.hDC, if slot.is_today { COL_RED } else { COL_INK });
            let mut lrc = RECT {
                left: map_x(slot.x_left),
                top: map_y(slot.label_y),
                right: map_x(slot.x_right),
                bottom: map_y((ch - 2).max(slot.label_y + 1)),
            };
            draw_text_str(
                dis.hDC,
                weekday_short(lang, bar.weekday),
                &mut lrc,
                DT_CENTER.0 | DT_VCENTER.0 | DT_SINGLELINE.0,
            );
        }

        let _ = SelectObject(dis.hDC, old_font);
        let _ = SetTextColor(dis.hDC, old_color);
        if old_bk != 0 {
            let _ = SetBkMode(dis.hDC, BACKGROUND_MODE(old_bk as u32));
        }
    });
}

unsafe fn paint_slider(hwnd: HWND, id: i32, hdc: HDC) {
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);
    let w = (rc.right - rc.left).max(1);
    let h = (rc.bottom - rc.top).max(1);

    let mem_dc = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old_bmp = SelectObject(mem_dc, bmp);

    with_settings(|s| {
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

pub(super) unsafe fn register_slider_class(hinst: HINSTANCE, cursor: HCURSOR) {
    let wc_slider = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(slider_wnd_proc),
        hInstance: hinst,
        hCursor: cursor,
        lpszClassName: SLIDER_CLASS,
        ..Default::default()
    };
    RegisterClassExW(&wc_slider);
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

            let action = with_settings_mut(|s| {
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
            })
            .flatten();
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
            let action = with_settings_mut(|s| {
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
            })
            .flatten();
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
                let action = with_settings_mut(|s| {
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
                })
                .flatten();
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
