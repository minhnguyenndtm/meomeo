use meomeo_core::{
    t, AudioSyncMode, BubbleKind, CustomPalette, DeskProp, DeskSubPose, Facing, HeadAccessory, Key,
    KeyboardTheme, LeftPawMode, Pose, RgbLedMode, RightPawMode, RoamSubPose, SkinId, ViewMode,
};
use meomeo_render::{DeskRenderOpts, Renderer};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{
    FillRect, LineTo, MoveToEx, SelectObject, SetTextColor, StretchDIBits, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_RIGHT,
    DT_SINGLELINE, DT_VCENTER, HDC, SRCCOPY,
};

use super::theme::{
    draw_neo_box, draw_text_str, draw_thick_border, scale_px, COL_GREEN, COL_INK, COL_MUTED,
    COL_WHITE, HEADER_H_DIP, MID_W_DIP, SIDEBAR_W_DIP,
};
use super::{SettingsSnapshot, SettingsWindowState, BUILTIN_SKINS};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum PreviewPosePreset {
    #[default]
    Idle,
    Typing,
    Music,
    Roam,
}

impl PreviewPosePreset {
    pub(super) const ALL: [Self; 4] = [Self::Idle, Self::Typing, Self::Music, Self::Roam];

    pub(super) fn from_index(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(Self::Idle)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct PreviewVisualKey {
    skin: SkinId,
    custom_palette: Option<CustomPalette>,
    head_accessory: HeadAccessory,
    desk_prop: DeskProp,
    keyboard_theme: KeyboardTheme,
    rgb_led_mode: RgbLedMode,
    desk_flip_horizontal: bool,
    frame_pack_hash: u64,
    pose_preset: PreviewPosePreset,
}

impl PreviewVisualKey {
    pub(super) fn from_snap_with_palette(
        snap: &SettingsSnapshot,
        palette_override: Option<CustomPalette>,
        pose_preset: PreviewPosePreset,
    ) -> Self {
        Self {
            skin: snap.cfg.skin,
            custom_palette: palette_override.or(snap.active_custom_palette),
            head_accessory: snap.cfg.head_accessory,
            desk_prop: snap.cfg.desk_prop,
            keyboard_theme: snap.cfg.keyboard_theme,
            rgb_led_mode: snap.cfg.rgb_led_mode,
            desk_flip_horizontal: snap.cfg.desk_flip_horizontal,
            frame_pack_hash: snap.active_frame_pack.as_ref().map_or(0, |p| p.state_hash),
            pose_preset,
        }
    }
}

pub(super) fn render_cat_preview_bgra(
    renderer: &mut Renderer,
    snap: &SettingsSnapshot,
    palette_override: Option<CustomPalette>,
    pose_preset: PreviewPosePreset,
) -> (Vec<u8>, u32, u32) {
    renderer.set_frame_pack(snap.active_frame_pack.clone());
    let frame_pack_hash = snap.active_frame_pack.as_ref().map_or(0, |p| p.state_hash);
    let custom_palette = palette_override.or(snap.active_custom_palette);
    let opts = DeskRenderOpts {
        show_key_popups: false,
        show_kpm_badge: false,
        kpm: 0,
        rgb_phase: 0.7,
        keyboard_theme: snap.cfg.keyboard_theme,
        rgb_led_mode: snap.cfg.rgb_led_mode,
        desk_flip_horizontal: snap.cfg.desk_flip_horizontal,
        head_accessory: snap.cfg.head_accessory,
        desk_prop: snap.cfg.desk_prop,
        custom_palette,
        pomodoro_hud: None,
        frame_pack_hash,
    };
    let Some(pm) = (match pose_preset {
        PreviewPosePreset::Idle => {
            let pose = Pose {
                eye_open: 1.0,
                ..Default::default()
            };
            renderer.render_desk_with_popups(
                &pose,
                &[],
                snap.cfg.skin,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &opts,
            )
        }
        PreviewPosePreset::Typing => {
            let pose = Pose {
                desk_sub: DeskSubPose::Typing,
                left_paw_mode: LeftPawMode::SlapOuter,
                right_paw_mode: RightPawMode::Raised,
                eye_open: 1.0,
                ..Default::default()
            };
            renderer.render_desk_with_popups(
                &pose,
                &[],
                snap.cfg.skin,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &opts,
            )
        }
        PreviewPosePreset::Music => {
            let pose = Pose {
                desk_sub: DeskSubPose::ListeningMusic { beat_phase: 0.6 },
                audio_beat_pulse: 0.8,
                eye_open: 1.0,
                ..Default::default()
            };
            renderer.render_desk_with_popups(
                &pose,
                &[],
                snap.cfg.skin,
                true,
                BubbleKind::MusicNote,
                0.0,
                1.0,
                &opts,
            )
        }
        PreviewPosePreset::Roam => {
            let pose = Pose {
                view: ViewMode::Side(Facing::Right),
                roam_sub: RoamSubPose::Walk,
                walk_phase: 0.6,
                ..Default::default()
            };
            renderer.render_roam(
                &pose,
                snap.cfg.skin,
                custom_palette.as_ref(),
                snap.cfg.head_accessory,
                BubbleKind::None,
                0.0,
                1.0,
            )
        }
    }) else {
        return (Vec::new(), 0, 0);
    };
    let w = pm.width();
    let h = pm.height();
    let src = pm.data();
    let mut out = vec![0u8; (w as usize) * (h as usize) * 4];
    let bg_r: u32 = 0xE8;
    let bg_g: u32 = 0xF4;
    let bg_b: u32 = 0xEA;
    for (dst_px, src_px) in out
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(src.as_chunks::<4>().0.iter())
    {
        let a = src_px[3] as u32;
        let inv = 255 - a;
        let r = (src_px[0] as u32 + (bg_r * inv + 127) / 255).min(255) as u8;
        let g = (src_px[1] as u32 + (bg_g * inv + 127) / 255).min(255) as u8;
        let b = (src_px[2] as u32 + (bg_b * inv + 127) / 255).min(255) as u8;
        dst_px[0] = b;
        dst_px[1] = g;
        dst_px[2] = r;
        dst_px[3] = 255;
    }
    (out, w, h)
}

pub(super) unsafe fn paint_spec_sheet(mem_dc: HDC, s: &SettingsWindowState, w: i32, h: i32) {
    let theme = s.theme;
    let dpi = s.controls.dpi;
    let sd = |d: i32| scale_px(d, dpi);
    let lang = s.cfg.lang;
    let bw = sd(2).max(2);
    let sb_w = sd(SIDEBAR_W_DIP);
    let hdr_h = sd(HEADER_H_DIP);

    let right_x = sb_w + sd(MID_W_DIP);
    let div_mid = RECT {
        left: right_x,
        top: hdr_h,
        right: right_x + bw,
        bottom: h,
    };
    let _ = FillRect(mem_dc, &div_mid, theme.br_ink);

    // Graph paper grid lines inside right pane
    let prev_p = SelectObject(mem_dc, theme.pen_grid);
    let step = sd(18).max(8);
    let mut gx = right_x + step;
    while gx < w {
        let _ = MoveToEx(mem_dc, gx, hdr_h, None);
        let _ = LineTo(mem_dc, gx, h);
        gx += step;
    }
    let mut gy = hdr_h + step;
    while gy < h {
        let _ = MoveToEx(mem_dc, right_x + bw, gy, None);
        let _ = LineTo(mem_dc, w, gy);
        gy += step;
    }
    let _ = SelectObject(mem_dc, prev_p);

    // Spec Sheet white document card
    let sheet = RECT {
        left: right_x + sd(14),
        top: hdr_h + sd(14),
        right: w - sd(14),
        bottom: h - sd(14),
    };
    draw_neo_box(
        mem_dc,
        sheet,
        theme.br_white,
        theme.br_ink,
        bw,
        sd(4).max(3),
    );

    // Document Header
    let _ = SelectObject(mem_dc, theme.font_brand);
    SetTextColor(mem_dc, COL_INK);
    let mut sh_t = RECT {
        left: sheet.left + sd(14),
        top: sheet.top + sd(12),
        right: sheet.right - sd(70),
        bottom: sheet.top + sd(32),
    };
    draw_text_str(
        mem_dc,
        t(lang, Key::SettingsSpecSheetTitle),
        &mut sh_t,
        DT_LEFT.0 | DT_SINGLELINE.0,
    );
    let _ = SelectObject(mem_dc, theme.font_tag);
    SetTextColor(mem_dc, COL_GREEN);
    let mut sh_live = RECT {
        left: sheet.right - sd(84),
        top: sheet.top + sd(14),
        right: sheet.right - sd(14),
        bottom: sheet.top + sd(30),
    };
    draw_text_str(
        mem_dc,
        t(lang, Key::SettingsSpecLive),
        &mut sh_live,
        DT_RIGHT.0 | DT_SINGLELINE.0,
    );

    let hr1 = RECT {
        left: sheet.left + sd(14),
        top: sheet.top + sd(36),
        right: sheet.right - sd(14),
        bottom: sheet.top + sd(38),
    };
    let _ = FillRect(mem_dc, &hr1, theme.br_ink);

    // Live Cat Preview Box (leaves room below for the 4 pose preset buttons)
    let pv_rc = RECT {
        left: sheet.left + sd(14),
        top: sheet.top + sd(46),
        right: sheet.right - sd(14),
        bottom: sheet.top + sd(188),
    };
    let _ = FillRect(mem_dc, &pv_rc, theme.br_preview_bg);
    if s.preview_w > 0
        && s.preview_h > 0
        && s.preview_bgra.len() >= (s.preview_w as usize) * (s.preview_h as usize) * 4
    {
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: s.preview_w as i32,
                biHeight: -(s.preview_h as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let box_w = pv_rc.right - pv_rc.left - bw * 2;
        let box_h = pv_rc.bottom - pv_rc.top - bw * 2;
        let scale_fit =
            ((box_w as f32 / s.preview_w as f32).min(box_h as f32 / s.preview_h as f32)).max(0.1);
        let dst_w = (s.preview_w as f32 * scale_fit).round() as i32;
        let dst_h = (s.preview_h as f32 * scale_fit).round() as i32;
        let dst_x = pv_rc.left + bw + (box_w - dst_w) / 2;
        let dst_y = pv_rc.top + bw + (box_h - dst_h) / 2;
        let _ = StretchDIBits(
            mem_dc,
            dst_x,
            dst_y,
            dst_w,
            dst_h,
            0,
            0,
            s.preview_w as i32,
            s.preview_h as i32,
            Some(s.preview_bgra.as_ptr().cast()),
            &bmi,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
    draw_thick_border(mem_dc, pv_rc, theme.br_ink, bw);

    // Spec Ledger Table
    let base_skin_val = if let Some(ref pack_id) = s.cfg.active_frame_pack {
        let pack_name = s
            .frame_packs
            .iter()
            .find(|p| &p.id == pack_id)
            .map(|p| p.name.as_str())
            .unwrap_or(pack_id.as_str());
        format!("[Pack] {pack_name}")
    } else if let Some(ref custom) = s.cfg.custom_skin {
        custom.clone()
    } else {
        let k = BUILTIN_SKINS
            .iter()
            .find(|(sk, _)| *sk == s.cfg.skin)
            .map(|(_, k)| *k)
            .unwrap_or(Key::SkinBlack);
        t(s.cfg.lang, k).to_string()
    };
    let skin_val = if s.draft_palette.is_some() {
        format!("{base_skin_val} *")
    } else {
        base_skin_val
    };
    let acc_val = t(
        s.cfg.lang,
        match s.cfg.head_accessory {
            HeadAccessory::None => Key::AccNone,
            HeadAccessory::Glasses => Key::AccGlasses,
            HeadAccessory::Beanie => Key::AccBeanie,
            HeadAccessory::Bow => Key::AccBow,
            HeadAccessory::Crown => Key::AccCrown,
        },
    );
    let prop_val = t(
        s.cfg.lang,
        match s.cfg.desk_prop {
            DeskProp::None => Key::PropNone,
            DeskProp::CoffeeMug => Key::PropCoffeeMug,
            DeskProp::MiniPlant => Key::PropMiniPlant,
            DeskProp::DeskLamp => Key::PropDeskLamp,
            DeskProp::Cactus => Key::PropCactus,
        },
    );
    let kb_val = t(
        s.cfg.lang,
        match s.cfg.keyboard_theme {
            KeyboardTheme::Dark => Key::KeyboardThemeDark,
            KeyboardTheme::RetroBeige => Key::KeyboardThemeRetroBeige,
            KeyboardTheme::Pastel => Key::KeyboardThemePastel,
            KeyboardTheme::Mono => Key::KeyboardThemeMono,
        },
    );
    let led_val = t(
        s.cfg.lang,
        match s.cfg.rgb_led_mode {
            RgbLedMode::Off => Key::RgbLedOff,
            RgbLedMode::RainbowWave => Key::RgbLedRainbowWave,
            RgbLedMode::Breathing => Key::RgbLedBreathing,
            RgbLedMode::ReactiveFlash => Key::RgbLedReactiveFlash,
            RgbLedMode::Static => Key::RgbLedStatic,
        },
    );
    let scale_op_val = format!(
        "{}% / {}%",
        (s.cfg.scale * 100.0).round() as i32,
        (s.cfg.opacity * 100.0).round() as i32
    );
    let audio_val = if s.cfg.mute_all_sounds {
        t(lang, Key::SettingsSpecAudioMuted)
    } else {
        match s.cfg.audio_sync_mode {
            AudioSyncMode::Off => t(lang, Key::SettingsSpecAudioOff),
            AudioSyncMode::MediaOnly => t(lang, Key::SettingsSpecAudioMedia),
            AudioSyncMode::AnyAudio => t(lang, Key::SettingsSpecAudioAny),
        }
    };
    let pomo_val = format!(
        "{}/{}/{} ({}x)",
        s.cfg.pomodoro_focus_mins,
        s.cfg.pomodoro_break_mins,
        s.cfg.pomodoro_long_break_mins,
        s.cfg.pomodoro_sessions_before_long_break
    );

    let rows: [(&str, &str); 8] = [
        (t(lang, Key::SettingsSpecSkin), &skin_val),
        (t(lang, Key::SettingsSpecAccessory), acc_val),
        (t(lang, Key::SettingsSpecDeskProp), prop_val),
        (t(lang, Key::SettingsSpecKeyboard), kb_val),
        (t(lang, Key::SettingsSpecLedMode), led_val),
        (t(lang, Key::SettingsSpecScaleOpac), &scale_op_val),
        (t(lang, Key::SettingsSpecAudioSync), audio_val),
        (t(lang, Key::SettingsSpecPomodoro), &pomo_val),
    ];

    let mut ry = pv_rc.bottom + sd(40);
    let row_h = sd(26);
    let row_l = sheet.left + sd(14);
    let row_r = sheet.right - sd(14);
    let prev_div_p = SelectObject(mem_dc, theme.pen_divider);
    for (i, (k, v)) in rows.iter().enumerate() {
        let _ = SelectObject(mem_dc, theme.font_tag);
        SetTextColor(mem_dc, COL_MUTED);
        let mut krc = RECT {
            left: row_l,
            top: ry,
            right: row_l + sd(86),
            bottom: ry + row_h - 2,
        };
        draw_text_str(
            mem_dc,
            k,
            &mut krc,
            DT_LEFT.0 | DT_VCENTER.0 | DT_SINGLELINE.0,
        );

        let _ = SelectObject(mem_dc, theme.font_mono_bold);
        SetTextColor(mem_dc, COL_INK);
        let mut vrc = RECT {
            left: row_l + sd(88),
            top: ry,
            right: row_r,
            bottom: ry + row_h - 2,
        };
        draw_text_str(
            mem_dc,
            v,
            &mut vrc,
            DT_RIGHT.0 | DT_VCENTER.0 | DT_SINGLELINE.0 | DT_END_ELLIPSIS.0,
        );
        ry += row_h;
        if i + 1 < rows.len() {
            let _ = SelectObject(mem_dc, theme.pen_divider);
            let _ = MoveToEx(mem_dc, row_l, ry - 1, None);
            let _ = LineTo(mem_dc, row_r, ry - 1);
        }
    }
    let _ = SelectObject(mem_dc, prev_div_p);

    let hr2 = RECT {
        left: row_l,
        top: ry + sd(4),
        right: row_r,
        bottom: ry + sd(6),
    };
    let _ = FillRect(mem_dc, &hr2, theme.br_ink);

    // Bottom 3 Feature Status Stamps
    let stamp_y = sheet.bottom - sd(44);
    let stamp_h = sd(28);
    let stamp_w = ((row_r - row_l) - sd(12)) / 3;
    let stamps = [
        (t(lang, Key::SettingsStampPet), s.cfg.petting_enabled),
        (t(lang, Key::SettingsStampTurbo), s.cfg.turbo_typing_enabled),
        (
            t(lang, Key::SettingsStampRhythm),
            s.cfg.daily_rhythm_enabled,
        ),
    ];
    for (i, (label, on)) in stamps.iter().enumerate() {
        let sx = row_l + (i as i32) * (stamp_w + sd(6));
        let sr = RECT {
            left: sx,
            top: stamp_y,
            right: sx + stamp_w,
            bottom: stamp_y + stamp_h,
        };
        let _ = FillRect(
            mem_dc,
            &sr,
            if *on { theme.br_green } else { theme.br_white },
        );
        draw_thick_border(mem_dc, sr, theme.br_ink, bw);
        let _ = SelectObject(mem_dc, theme.font_tag);
        SetTextColor(mem_dc, if *on { COL_WHITE } else { COL_MUTED });
        let mut tr = sr;
        let txt = if *on {
            format!("{label} ✓")
        } else {
            format!("{label} ·")
        };
        draw_text_str(
            mem_dc,
            &txt,
            &mut tr,
            DT_CENTER.0 | DT_VCENTER.0 | DT_SINGLELINE.0,
        );
    }
}
