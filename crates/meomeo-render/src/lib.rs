pub mod chart;
pub mod font;
pub mod frame_pack;
pub mod props;
pub mod sprites;

use meomeo_core::brain::{DESK_CANVAS_H, DESK_CANVAS_W, ROAM_CANVAS_H, ROAM_CANVAS_W};
use meomeo_core::pose::{DeskSubPose, Facing, LeftPawMode, RightPawMode, RoamSubPose, ViewMode};
use meomeo_core::{
    BubbleKind, CustomPalette, DeskProp, HeadAccessory, KeyPopup, KeyboardState, KeyboardTheme,
    PomodoroHud, PomodoroPhase, Pose, RgbLedMode, SkinId, DESK_PACK_AWAY_CELL, DESK_PACK_COLS,
    ROAM_PACK_COLS, ROAM_PACK_ROWS,
};
use tiny_skia::{Color, Paint, Pixmap, Transform};

pub use chart::{
    render_pomodoro_chart_bgra, render_pomodoro_chart_bgra_with_layout, PomodoroBarSlot,
    PomodoroChartLayout,
};
pub use frame_pack::{
    cell_has_visible_pixels, compose_cells_into_sheet, cut_sheet_into_cells,
    decode_and_normalize_png, decode_png_rgba, encode_rgba_png, generate_template_grid_png,
    premultiply_layer, scale_rgba_nearest, LoadedFrameLayer, LoadedFramePack, MAX_FRAME_PNG_BYTES,
};
use props::{draw_bubble, rounded_rect_path};
use sprites::{
    blit_roam_cell_with_accessory, composite_premul_cell_onto, desk_sheet, draw_dynamic_desk_eyes,
    draw_morning_stretch_desk_eyes, draw_petting_desk_eyes, draw_pixel_ground_shadow,
    draw_relaxed_music_eyes, draw_turbo_desk_overlay, draw_yawn_desk_overlay,
    keyboard_off_strip_color, roam_sheet, DESK_CELL_H, DESK_CELL_W, DESK_ZOOM, ROAM_CELL_H,
    ROAM_CELL_W, ROAM_ZOOM,
};
pub use sprites::{
    desk_prop_meta, head_accessory_meta, palette_for_skin, skin_static_accent, AccessoryLayer,
    DeskPropMeta, HeadAccessoryMeta, SkinnedAtlasCache,
};

/// Maps a `Pose` to `(col, row)` inside the `6x4` v2 roam sprite sheet.
pub fn roam_sprite_cell(pose: &Pose) -> (u32, u32) {
    match pose.roam_sub {
        RoamSubPose::Walk => {
            let step = std::f32::consts::TAU / 6.0;
            let idx = ((pose.walk_phase / step).floor() as i32).rem_euclid(6) as u32;
            (idx, 0)
        }
        RoamSubPose::Groom => {
            let idx = ((pose.groom_phase / 1.1).floor() as i32).rem_euclid(4) as u32;
            (idx, 1)
        }
        RoamSubPose::Sit => {
            let idx = ((pose.tail_phase / 0.8).floor() as i32).rem_euclid(2) as u32;
            (4 + idx, 1)
        }
        RoamSubPose::Loaf => {
            let idx = ((pose.tail_phase / 0.55).floor() as i32).rem_euclid(2) as u32;
            (idx, 2)
        }
        RoamSubPose::Sleep => {
            let idx = ((pose.tail_phase / 0.35).floor() as i32).rem_euclid(2) as u32;
            (2 + idx, 2)
        }
        RoamSubPose::Dragged => {
            let idx = ((pose.tail_phase / 1.4).floor() as i32).rem_euclid(2) as u32;
            (4 + idx, 2)
        }
        RoamSubPose::Jump => {
            let col = if pose.action_progress < 0.25 {
                0
            } else if pose.action_progress < 0.72 {
                1
            } else {
                2
            };
            (col, 3)
        }
        RoamSubPose::Pounce => {
            let col = if pose.pounce_arc <= 0.02 {
                if pose.action_progress < 0.5 {
                    3
                } else {
                    5
                }
            } else if pose.action_progress < 0.78 {
                4
            } else {
                5
            };
            (col, 3)
        }
    }
}

#[derive(Debug, Clone)]
pub struct DeskRenderOpts {
    pub show_key_popups: bool,
    pub show_kpm_badge: bool,
    pub kpm: u32,
    pub rgb_phase: f32,
    pub keyboard_theme: KeyboardTheme,
    pub rgb_led_mode: RgbLedMode,
    pub desk_flip_horizontal: bool,
    pub head_accessory: HeadAccessory,
    pub desk_prop: DeskProp,
    pub custom_palette: Option<CustomPalette>,
    pub pomodoro_hud: Option<PomodoroHud>,
    pub frame_pack_hash: u64,
}

impl Default for DeskRenderOpts {
    fn default() -> Self {
        Self {
            show_key_popups: true,
            show_kpm_badge: false,
            kpm: 0,
            rgb_phase: 0.0,
            keyboard_theme: KeyboardTheme::Dark,
            rgb_led_mode: RgbLedMode::RainbowWave,
            desk_flip_horizontal: false,
            head_accessory: HeadAccessory::None,
            desk_prop: DeskProp::None,
            custom_palette: None,
            pomodoro_hud: None,
            frame_pack_hash: 0,
        }
    }
}

/// Dirty-check key for DeskWindow rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeskVisualKey {
    pub pos: (i32, i32),
    pub alpha: u8,
    pub pscale_bits: u32,
    pub draw_cat: bool,
    pub sub_kind: u8,
    pub eye_state: u8,
    pub beat_dx: i8,
    pub beat_dy: i8,
    pub gaze_qx: i8,
    pub gaze_qy: i8,
    pub left_paw: u8,
    pub right_paw: u8,
    pub skin: SkinId,
    pub custom_palette: Option<CustomPalette>,
    pub head_accessory: HeadAccessory,
    pub desk_prop: DeskProp,
    pub bubble: BubbleKind,
    pub bubble_step: i32,
    pub keyboard_theme: KeyboardTheme,
    pub rgb_led_mode: RgbLedMode,
    pub desk_flip_horizontal: bool,
    pub rgb_step: u16,
    pub reactive_flash_q: u8,
    pub led_pulse_q: u8,
    pub show_kpm_badge: bool,
    pub kpm: u32,
    pub pomodoro_prog_q: u16,
    pub pomodoro_hud: Option<(u8, bool, String)>,
    pub has_popups: bool,
    pub petted_q: u8,
    pub turbo_typing: bool,
    pub turbo_frame: u8,
    pub nudge_q: u8,
    pub rhythm_phase: u8,
    pub frame_pack_hash: u64,
}

impl DeskVisualKey {
    #[allow(clippy::too_many_arguments)]
    pub fn from_state(
        pos: (i32, i32),
        alpha: u8,
        pscale: f32,
        draw_cat: bool,
        pose: &Pose,
        skin: SkinId,
        bubble: BubbleKind,
        bubble_phase: f32,
        opts: &DeskRenderOpts,
        popups_empty: bool,
    ) -> Self {
        let (sub_kind, beat_dx, beat_dy, rhythm_phase) = match pose.desk_sub {
            DeskSubPose::Typing | DeskSubPose::Idle => (0, 0, 0, 0),
            DeskSubPose::Hunting(Facing::Left) => (1, 0, 0, 0),
            DeskSubPose::Hunting(Facing::Right) => (2, 0, 0, 0),
            DeskSubPose::Dozing => (3, 0, 0, 0),
            DeskSubPose::ListeningMusic { beat_phase } => {
                let (dx, dy) =
                    listening_head_offset(beat_phase, pose.audio_energy, pose.audio_beat_pulse);
                let s = beat_phase.sin();
                let beat_step = if s.abs() < 0.45 {
                    1
                } else if s >= 0.0 {
                    0
                } else {
                    2
                };
                (4, dx as i8, dy as i8, beat_step)
            }
            DeskSubPose::MorningStretch { elapsed_s } => {
                (5, 0, 0, (elapsed_s * 20.0).round().clamp(0.0, 255.0) as u8)
            }
            DeskSubPose::Yawn { elapsed_s } => {
                (6, 0, 0, (elapsed_s * 20.0).round().clamp(0.0, 255.0) as u8)
            }
        };
        let gaze_qx = (pose.gaze.0 * 2.0).round().clamp(-2.0, 2.0) as i8;
        let gaze_qy = (pose.gaze.1 * 1.4).round().clamp(-1.0, 1.0) as i8;
        let left_paw = match pose.left_paw_mode {
            LeftPawMode::Raised => 0,
            LeftPawMode::SlapOuter => 1,
            LeftPawMode::SlapInner => 2,
            LeftPawMode::Mid => 3,
        };
        let right_paw = match pose.right_paw_mode {
            RightPawMode::Raised => 0,
            RightPawMode::SlapOuter => 1,
            RightPawMode::SlapInner => 2,
            RightPawMode::Mid => 3,
        };
        let eye_state = if pose.eye_open >= 0.72 {
            0
        } else if pose.eye_open >= 0.25 {
            1
        } else {
            2
        };
        let bubble_step = if bubble == BubbleKind::None {
            0
        } else {
            (bubble_phase * 20.0).round() as i32
        };
        let rgb_step = if matches!(
            opts.rgb_led_mode,
            RgbLedMode::RainbowWave | RgbLedMode::Breathing
        ) {
            (opts.rgb_phase * 28.0).round() as u16
        } else {
            0
        };
        let reactive_flash_q = if opts.rgb_led_mode == RgbLedMode::ReactiveFlash {
            (pose.reactive_flash.clamp(0.0, 1.0) * 16.0).round() as u8
        } else {
            0
        };
        let (pomodoro_prog_q, pomodoro_hud) = match &opts.pomodoro_hud {
            Some(hud) => (
                (hud.progress.clamp(0.0, 1.0) * 224.0).round() as u16,
                Some((hud.phase as u8, hud.paused, hud.label.clone())),
            ),
            None => (0, None),
        };
        let led_pulse_q = if sub_kind == 4 {
            (pose.audio_beat_pulse.clamp(0.0, 1.0) * 12.0).round() as u8
        } else {
            0
        };
        let petted_q = if pose.petted_intensity > 0.35 {
            (pose.petted_intensity.clamp(0.0, 1.0) * 16.0).round() as u8
        } else {
            0
        };
        let turbo_frame = if pose.turbo_typing {
            (pose.turbo_phase.floor() as i32).rem_euclid(4) as u8
        } else {
            0
        };
        Self {
            pos,
            alpha,
            pscale_bits: pscale.to_bits(),
            draw_cat,
            sub_kind,
            eye_state,
            beat_dx,
            beat_dy,
            gaze_qx,
            gaze_qy,
            left_paw,
            right_paw,
            skin,
            custom_palette: opts.custom_palette,
            head_accessory: opts.head_accessory,
            desk_prop: opts.desk_prop,
            bubble,
            bubble_step,
            keyboard_theme: opts.keyboard_theme,
            rgb_led_mode: opts.rgb_led_mode,
            desk_flip_horizontal: opts.desk_flip_horizontal,
            rgb_step,
            reactive_flash_q,
            led_pulse_q,
            show_kpm_badge: opts.show_kpm_badge,
            kpm: if opts.show_kpm_badge { opts.kpm } else { 0 },
            pomodoro_prog_q,
            pomodoro_hud,
            has_popups: opts.show_key_popups && !popups_empty,
            petted_q,
            turbo_typing: pose.turbo_typing,
            turbo_frame,
            nudge_q: (pose.nudge_pulse.clamp(0.0, 1.0) * 16.0).round() as u8,
            rhythm_phase,
            frame_pack_hash: opts.frame_pack_hash,
        }
    }
}

/// Flips a tight `width x height` RGBA8 pixel buffer horizontally in-place.
pub fn flip_rgba_horizontal_in_place(pixels: &mut [u8], width: u32, height: u32) {
    let w = width as usize;
    let h = height as usize;
    let row_bytes = w.saturating_mul(4);
    if w <= 1 || h == 0 || pixels.len() < h.saturating_mul(row_bytes) {
        return;
    }
    for y in 0..h {
        let row = &mut pixels[y * row_bytes..(y + 1) * row_bytes];
        for x in 0..(w / 2) {
            let lx = x * 4;
            let rx = (w - 1 - x) * 4;
            for c in 0..4 {
                row.swap(lx + c, rx + c);
            }
        }
    }
}

pub fn listening_head_offset(
    beat_phase: f32,
    audio_energy: f32,
    audio_beat_pulse: f32,
) -> (i32, i32) {
    let amp = 0.6 + 0.6 * audio_energy.clamp(0.0, 1.0);
    let nod = if audio_beat_pulse > 0.55 { 1 } else { 0 };
    let dy = ((beat_phase.sin() * amp).round() as i32 + nod).clamp(-1, 2);
    let dx = ((beat_phase * 0.5).sin() * 1.1 * amp)
        .round()
        .clamp(-2.0, 2.0) as i32;
    (dx, dy)
}

fn checked_canvas_dims(base_w: f32, base_h: f32, pixel_scale: f32) -> Option<(u32, u32)> {
    if !pixel_scale.is_finite() || pixel_scale <= 0.0 {
        return None;
    }
    let w = (base_w * pixel_scale).round();
    let h = (base_h * pixel_scale).round();
    if !w.is_finite() || !h.is_finite() || w < 1.0 || h < 1.0 || w > 8192.0 || h > 8192.0 {
        return None;
    }
    Some((w as u32, h as u32))
}

fn acquire_canvas(slot: &mut Option<Pixmap>, w: u32, h: u32) -> Option<&mut Pixmap> {
    let needs_alloc = slot
        .as_ref()
        .is_none_or(|pm| pm.width() != w || pm.height() != h);
    if needs_alloc {
        *slot = Pixmap::new(w, h);
    } else if let Some(pm) = slot.as_mut() {
        pm.data_mut().fill(0);
    }
    slot.as_mut()
}

/// Stateful renderer that caches skin-swapped atlases and reuses scratch `Pixmap` buffers across frames.
pub struct Renderer {
    atlas_cache: SkinnedAtlasCache,
    active_frame_pack: Option<LoadedFramePack>,
    desk_native: Pixmap,
    desk_canvas: Option<Pixmap>,
    roam_cell: Pixmap,
    roam_canvas: Option<Pixmap>,
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer {
    pub fn new() -> Self {
        Self {
            atlas_cache: SkinnedAtlasCache::new(),
            active_frame_pack: None,
            desk_native: Pixmap::new(DESK_CELL_W, DESK_CELL_H).expect("desk native pixmap"),
            desk_canvas: None,
            roam_cell: Pixmap::new(ROAM_CELL_W, ROAM_CELL_H).expect("roam cell pixmap"),
            roam_canvas: None,
        }
    }

    pub fn invalidate_atlas_cache(&mut self) {
        self.atlas_cache.invalidate();
    }

    pub fn set_frame_pack(&mut self, pack: Option<LoadedFramePack>) {
        self.active_frame_pack = pack;
    }

    pub fn active_frame_pack_hash(&self) -> u64 {
        self.active_frame_pack.as_ref().map_or(0, |p| p.state_hash)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_desk(
        &mut self,
        pose: &Pose,
        kb: &KeyboardState,
        skin: SkinId,
        draw_cat: bool,
        bubble: BubbleKind,
        bubble_phase: f32,
        pixel_scale: f32,
        opts: &DeskRenderOpts,
    ) -> Option<&Pixmap> {
        self.render_desk_with_popups(
            pose,
            &kb.popups,
            skin,
            draw_cat,
            bubble,
            bubble_phase,
            pixel_scale,
            opts,
        )
    }

    /// Renders the DeskWindow using cached skin-swapped atlases and reusable scratch buffers.
    #[allow(clippy::too_many_arguments)]
    pub fn render_desk_with_popups(
        &mut self,
        pose: &Pose,
        popups: &[KeyPopup],
        skin: SkinId,
        draw_cat: bool,
        bubble: BubbleKind,
        bubble_phase: f32,
        pixel_scale: f32,
        opts: &DeskRenderOpts,
    ) -> Option<&Pixmap> {
        let (w, h) = checked_canvas_dims(DESK_CANVAS_W, DESK_CANVAS_H, pixel_scale)?;
        let tf = Transform::from_scale(pixel_scale, pixel_scale);
        let effective_pose = pose.for_desk_render(opts.desk_flip_horizontal);

        // Chốt 2A & 3B: Full-scene Frame Pack Desk mode when pack provides desk.png
        if let Some(pack) = self.active_frame_pack.as_ref() {
            if let Some(desk_layer) = pack.desk.as_ref() {
                let native = &mut self.desk_native;
                native.data_mut().fill(0);
                if draw_cat {
                    let (col, row) = frame_pack::desk_pack_cell_for_pose(
                        &effective_pose,
                        desk_layer,
                        pack.desk_smooth,
                    );
                    composite_premul_cell_onto(
                        native,
                        &desk_layer.premul_rgba,
                        desk_layer.width,
                        col,
                        row,
                        DESK_CELL_W,
                        DESK_CELL_H,
                        0,
                        0,
                        false,
                        None,
                    );
                    for acc in &pack.desk_accessories {
                        let is_sheet = acc.width >= DESK_CELL_W * DESK_PACK_COLS
                            && acc.height >= DESK_CELL_H * (row + 1);
                        let (ac, ar) = if is_sheet { (col, row) } else { (0, 0) };
                        composite_premul_cell_onto(
                            native,
                            &acc.premul_rgba,
                            acc.width,
                            ac,
                            ar,
                            DESK_CELL_W,
                            DESK_CELL_H,
                            0,
                            0,
                            false,
                            None,
                        );
                    }
                } else if pack.has_desk_away {
                    let away_col = (DESK_PACK_AWAY_CELL as u32) % DESK_PACK_COLS;
                    let away_row = (DESK_PACK_AWAY_CELL as u32) / DESK_PACK_COLS;
                    composite_premul_cell_onto(
                        native,
                        &desk_layer.premul_rgba,
                        desk_layer.width,
                        away_col,
                        away_row,
                        DESK_CELL_W,
                        DESK_CELL_H,
                        0,
                        0,
                        false,
                        None,
                    );
                }
                if opts.desk_flip_horizontal {
                    flip_rgba_horizontal_in_place(native.data_mut(), DESK_CELL_W, DESK_CELL_H);
                }

                let pixmap = acquire_canvas(&mut self.desk_canvas, w, h)?;
                let paint = tiny_skia::PixmapPaint {
                    quality: tiny_skia::FilterQuality::Nearest,
                    ..Default::default()
                };
                let draw_tf = tf.pre_translate(30.0, 64.0).pre_scale(DESK_ZOOM, DESK_ZOOM);
                pixmap.draw_pixmap(0, 0, native.as_ref(), &paint, draw_tf, None);

                if draw_cat {
                    if opts.show_key_popups {
                        draw_desk_key_popups(pixmap, popups, opts.desk_flip_horizontal, tf);
                    }
                    let bubble_anchor = desk_bubble_anchor(bubble, opts.desk_flip_horizontal);
                    draw_bubble(pixmap, bubble, bubble_phase, bubble_anchor, tf);
                }
                if opts.show_kpm_badge {
                    draw_kpm_badge(pixmap, opts.kpm, tf);
                }
                if let Some(ref hud) = opts.pomodoro_hud {
                    draw_pomodoro_bar(pixmap, hud, tf);
                }
                return self.desk_canvas.as_ref();
            }
        }

        self.atlas_cache
            .ensure(skin, opts.custom_palette.as_ref(), opts.keyboard_theme);

        let custom_pal = opts.custom_palette.as_ref();
        let desk_sheet = desk_sheet();
        let desk_sheet_w = desk_sheet.width;
        let desk_cat_premul = self.atlas_cache.desk_premul();
        let desk_raw_premul = &desk_sheet.premul_rgba;

        let native = &mut self.desk_native;
        native.data_mut().fill(0);

        if draw_cat {
            let is_petted = effective_pose.petted_intensity > 0.35;
            let (mut body_col, body_row, flip_body, hunting, head_dx, head_dy, is_music) =
                match effective_pose.desk_sub {
                    DeskSubPose::Hunting(facing) => {
                        (4, 0, facing == Facing::Left, true, 0, 0, false)
                    }
                    DeskSubPose::Dozing => (3, 0, false, false, 0, 0, false),
                    DeskSubPose::ListeningMusic { beat_phase } => {
                        let (dx, dy) = listening_head_offset(
                            beat_phase,
                            effective_pose.audio_energy,
                            effective_pose.audio_beat_pulse,
                        );
                        (1, 0, false, false, dx, dy, true)
                    }
                    DeskSubPose::MorningStretch { elapsed_s } => {
                        let t = (elapsed_s / 2.4).clamp(0.0, 1.0);
                        let env = if t < 0.25 {
                            t / 0.25
                        } else if t > 0.75 {
                            (1.0 - t) / 0.25
                        } else {
                            1.0
                        };
                        let dy = if env > 0.35 { -1 } else { 0 };
                        (1, 0, false, false, 0, dy, false)
                    }
                    DeskSubPose::Yawn { .. } => (1, 0, false, false, 0, 0, false),
                    DeskSubPose::Typing | DeskSubPose::Idle => {
                        let col = if effective_pose.eye_open < 0.25 {
                            3
                        } else if effective_pose.eye_open < 0.72 {
                            2
                        } else {
                            1
                        };
                        (col, 0, false, false, 0, 0, false)
                    }
                };
            if is_petted && matches!(body_col, 2 | 3) {
                body_col = 1;
            }

            // Layer 1: Cat body + head (bobbing with beat in ListeningMusic; clipped strictly above y=68)
            composite_premul_cell_onto(
                native,
                desk_cat_premul,
                desk_sheet_w,
                body_col,
                body_row,
                DESK_CELL_W,
                DESK_CELL_H,
                head_dx,
                head_dy,
                flip_body,
                Some(75),
            );

            // Layer 2: Eyes + optional LED headphones overlay + Turbo Typing overlay
            if is_music {
                if is_petted {
                    draw_petting_desk_eyes(
                        native,
                        head_dx,
                        head_dy,
                        effective_pose.petted_intensity,
                    );
                } else {
                    draw_relaxed_music_eyes(native, skin, custom_pal, head_dx, head_dy);
                }
                composite_premul_cell_onto(
                    native,
                    desk_raw_premul,
                    desk_sheet_w,
                    0,
                    3,
                    DESK_CELL_W,
                    DESK_CELL_H,
                    head_dx,
                    head_dy,
                    false,
                    None,
                );
                if effective_pose.audio_beat_pulse > 0.01 {
                    boost_headphone_leds(native, effective_pose.audio_beat_pulse);
                }
            } else if is_petted {
                draw_petting_desk_eyes(native, head_dx, head_dy, effective_pose.petted_intensity);
            } else if matches!(effective_pose.desk_sub, DeskSubPose::MorningStretch { .. }) {
                draw_morning_stretch_desk_eyes(native, head_dx, head_dy);
            } else if let DeskSubPose::Yawn { elapsed_s } = effective_pose.desk_sub {
                let open = (std::f32::consts::PI * (elapsed_s / 1.6).clamp(0.0, 1.0)).sin();
                draw_yawn_desk_overlay(native, head_dx, head_dy, open, true);
            } else if effective_pose.eye_open >= 0.72
                && !matches!(effective_pose.desk_sub, DeskSubPose::Dozing)
            {
                draw_dynamic_desk_eyes(
                    native,
                    skin,
                    custom_pal,
                    effective_pose.gaze,
                    hunting,
                    flip_body,
                );
            }

            if effective_pose.turbo_typing && !is_music {
                draw_turbo_desk_overlay(native, effective_pose.turbo_phase, !is_petted);
            }

            // Optional head accessory layer driven by static anchor metadata
            if let Some(meta) = head_accessory_meta(opts.head_accessory) {
                if !(is_music && meta.conflicts_with_headphones) {
                    composite_premul_cell_onto(
                        native,
                        desk_raw_premul,
                        desk_sheet_w,
                        meta.desk_cell.0,
                        meta.desk_cell.1,
                        DESK_CELL_W,
                        DESK_CELL_H,
                        head_dx + meta.desk_offset.0,
                        head_dy + meta.desk_offset.1,
                        flip_body,
                        Some(75),
                    );
                }
            }
        }

        // Layer 3: Desk edge + large horizontal RGB keyboard (drawn from themed cache)
        composite_premul_cell_onto(
            native,
            desk_cat_premul,
            desk_sheet_w,
            0,
            0,
            DESK_CELL_W,
            DESK_CELL_H,
            0,
            0,
            false,
            None,
        );
        let static_accent = skin_static_accent(skin, custom_pal);
        animate_keyboard_rgb_strip(
            native,
            opts.rgb_led_mode,
            opts.keyboard_theme,
            opts.rgb_phase,
            effective_pose.audio_beat_pulse,
            effective_pose.turbo_typing,
            effective_pose.reactive_flash,
            static_accent,
        );
        if effective_pose.nudge_pulse > 0.01 && !effective_pose.turbo_typing {
            apply_gentle_nudge_rim_glow(
                native,
                effective_pose.nudge_pulse,
                opts.rgb_led_mode == RgbLedMode::Off,
            );
        }
        if let Some(meta) = desk_prop_meta(opts.desk_prop) {
            composite_premul_cell_onto(
                native,
                desk_raw_premul,
                desk_sheet_w,
                meta.desk_cell.0,
                meta.desk_cell.1,
                DESK_CELL_W,
                DESK_CELL_H,
                meta.desk_offset.0,
                meta.desk_offset.1,
                false,
                None,
            );
        }

        if draw_cat {
            let stretch_paw_dy = match effective_pose.desk_sub {
                DeskSubPose::MorningStretch { elapsed_s } => {
                    let t = (elapsed_s / 2.4).clamp(0.0, 1.0);
                    let env = if t < 0.25 {
                        t / 0.25
                    } else if t > 0.75 {
                        (1.0 - t) / 0.25
                    } else {
                        1.0
                    };
                    -(2.0 * env).round() as i32
                }
                _ => 0,
            };
            // Layer 4: Viewer-left paw (raised with toe beans, mid-air, or slapping outer/inner left keys)
            let l_col = match effective_pose.left_paw_mode {
                LeftPawMode::Raised => 0,
                LeftPawMode::Mid => 1,
                LeftPawMode::SlapOuter => 2,
                LeftPawMode::SlapInner => 3,
            };
            composite_premul_cell_onto(
                native,
                desk_cat_premul,
                desk_sheet_w,
                l_col,
                1,
                DESK_CELL_W,
                DESK_CELL_H,
                0,
                stretch_paw_dy,
                false,
                None,
            );

            // Layer 5: Viewer-right paw (exact mirror of row 1 around cx=75)
            let r_col = match effective_pose.right_paw_mode {
                RightPawMode::Raised => 0,
                RightPawMode::Mid => 1,
                RightPawMode::SlapOuter => 2,
                RightPawMode::SlapInner => 3,
            };
            composite_premul_cell_onto(
                native,
                desk_cat_premul,
                desk_sheet_w,
                r_col,
                2,
                DESK_CELL_W,
                DESK_CELL_H,
                0,
                stretch_paw_dy,
                false,
                None,
            );
        }

        if opts.desk_flip_horizontal {
            flip_rgba_horizontal_in_place(native.data_mut(), DESK_CELL_W, DESK_CELL_H);
        }

        let pixmap = acquire_canvas(&mut self.desk_canvas, w, h)?;

        // 150x120 at exact 2x zoom -> 300x240 centered on 360x320 at (30, 64)
        let paint = tiny_skia::PixmapPaint {
            quality: tiny_skia::FilterQuality::Nearest,
            ..Default::default()
        };
        let draw_tf = tf.pre_translate(30.0, 64.0).pre_scale(DESK_ZOOM, DESK_ZOOM);
        pixmap.draw_pixmap(0, 0, native.as_ref(), &paint, draw_tf, None);

        if draw_cat {
            if opts.show_key_popups {
                draw_desk_key_popups(pixmap, popups, opts.desk_flip_horizontal, tf);
            }
            let bubble_anchor = desk_bubble_anchor(bubble, opts.desk_flip_horizontal);
            draw_bubble(pixmap, bubble, bubble_phase, bubble_anchor, tf);
        }
        if opts.show_kpm_badge {
            draw_kpm_badge(pixmap, opts.kpm, tf);
        }
        if let Some(ref hud) = opts.pomodoro_hud {
            draw_pomodoro_bar(pixmap, hud, tf);
        }

        self.desk_canvas.as_ref()
    }

    /// Renders the RoamWindow (`200x200` logical units * `pixel_scale`) using cached atlases.
    #[allow(clippy::too_many_arguments)]
    pub fn render_roam(
        &mut self,
        pose: &Pose,
        skin: SkinId,
        custom_palette: Option<&CustomPalette>,
        head_accessory: HeadAccessory,
        bubble: BubbleKind,
        bubble_phase: f32,
        pixel_scale: f32,
    ) -> Option<&Pixmap> {
        let (w, h) = checked_canvas_dims(ROAM_CANVAS_W, ROAM_CANVAS_H, pixel_scale)?;
        let tf = Transform::from_scale(pixel_scale, pixel_scale);
        let flip_x = matches!(pose.view, ViewMode::Side(Facing::Left));
        let (mut col, mut row) = roam_sprite_cell(pose);

        if let Some(pack) = self.active_frame_pack.as_ref() {
            if let Some(roam_layer) = pack.roam.as_ref() {
                if !cell_has_visible_pixels(
                    &roam_layer.premul_rgba,
                    roam_layer.width,
                    col,
                    row,
                    ROAM_CELL_W,
                    ROAM_CELL_H,
                ) {
                    col = 4;
                    row = 1;
                }
                let pixmap = acquire_canvas(&mut self.roam_canvas, w, h)?;
                if !matches!(pose.roam_sub, RoamSubPose::Dragged) {
                    let sw = match pose.roam_sub {
                        RoamSubPose::Jump => 66.0,
                        RoamSubPose::Pounce => 96.0 - 34.0 * pose.pounce_arc.clamp(0.0, 1.0),
                        _ => 96.0,
                    };
                    draw_pixel_ground_shadow(pixmap, 100.0, 186.0, sw, tf);
                }
                let (dx, dy) = match pose.roam_sub {
                    RoamSubPose::Jump => (0.0, -12.0),
                    RoamSubPose::Pounce => {
                        let arc = pose.pounce_arc.clamp(0.0, 1.0);
                        let lean = if flip_x { -2.0 * arc } else { 2.0 * arc };
                        (lean, -14.0 * arc)
                    }
                    _ => (0.0, 0.0),
                };

                self.roam_cell.data_mut().fill(0);
                composite_premul_cell_onto(
                    &mut self.roam_cell,
                    &roam_layer.premul_rgba,
                    roam_layer.width,
                    col,
                    row,
                    ROAM_CELL_W,
                    ROAM_CELL_H,
                    0,
                    0,
                    false,
                    None,
                );
                for acc in &pack.roam_accessories {
                    let is_sheet = acc.width >= ROAM_CELL_W * ROAM_PACK_COLS
                        && acc.height >= ROAM_CELL_H * ROAM_PACK_ROWS;
                    let (ac, ar) = if is_sheet { (col, row) } else { (0, 0) };
                    composite_premul_cell_onto(
                        &mut self.roam_cell,
                        &acc.premul_rgba,
                        acc.width,
                        ac,
                        ar,
                        ROAM_CELL_W,
                        ROAM_CELL_H,
                        0,
                        0,
                        false,
                        None,
                    );
                }
                if flip_x {
                    flip_rgba_horizontal_in_place(
                        self.roam_cell.data_mut(),
                        ROAM_CELL_W,
                        ROAM_CELL_H,
                    );
                }
                let paint = tiny_skia::PixmapPaint {
                    quality: tiny_skia::FilterQuality::Nearest,
                    ..Default::default()
                };
                let draw_tf = tf
                    .pre_translate(16.0 + dx, 4.0 + dy)
                    .pre_scale(ROAM_ZOOM, ROAM_ZOOM);
                pixmap.draw_pixmap(0, 0, self.roam_cell.as_ref(), &paint, draw_tf, None);

                let bx = if flip_x { 68.0 } else { 132.0 };
                let by = if matches!(pose.roam_sub, RoamSubPose::Loaf | RoamSubPose::Sleep) {
                    84.0
                } else {
                    42.0
                };
                draw_bubble(pixmap, bubble, bubble_phase, (bx, by), tf);
                return self.roam_canvas.as_ref();
            }
        }

        self.atlas_cache.ensure_roam(skin, custom_palette);

        let roam_sheet_w = roam_sheet().width;
        let roam_premul = self.atlas_cache.roam_premul();
        let pixmap = acquire_canvas(&mut self.roam_canvas, w, h)?;

        if !matches!(pose.roam_sub, RoamSubPose::Dragged) {
            let sw = match pose.roam_sub {
                RoamSubPose::Jump => 66.0,
                RoamSubPose::Pounce => 96.0 - 34.0 * pose.pounce_arc.clamp(0.0, 1.0),
                _ => 96.0,
            };
            draw_pixel_ground_shadow(pixmap, 100.0, 186.0, sw, tf);
        }

        let (dx, dy) = match pose.roam_sub {
            RoamSubPose::Jump => (0.0, -12.0),
            RoamSubPose::Pounce => {
                let arc = pose.pounce_arc.clamp(0.0, 1.0);
                let lean = if flip_x { -2.0 * arc } else { 2.0 * arc };
                (lean, -14.0 * arc)
            }
            _ => (0.0, 0.0),
        };

        // 84x96 at exact 2x zoom -> 168x192 centered on 200x200 at (16, 4)
        blit_roam_cell_with_accessory(
            pixmap,
            &mut self.roam_cell,
            roam_premul,
            roam_sheet_w,
            col,
            row,
            head_accessory,
            pose.petted_intensity,
            16.0 + dx,
            4.0 + dy,
            ROAM_ZOOM,
            flip_x,
            tf,
        );

        let bx = if flip_x { 68.0 } else { 132.0 };
        let by = if matches!(pose.roam_sub, RoamSubPose::Loaf | RoamSubPose::Sleep) {
            84.0
        } else {
            42.0
        };
        draw_bubble(pixmap, bubble, bubble_phase, (bx, by), tf);
        self.roam_canvas.as_ref()
    }
}

/// Renders the DeskWindow using crisp 3x integer-scaled pixel art sprites + keycap pop-ups.
/// Output `Pixmap` is premultiplied RGBA; call `rgba_to_bgra` before `UpdateLayeredWindow`.
#[allow(clippy::too_many_arguments)]
pub fn render_desk(
    pose: &Pose,
    kb: &KeyboardState,
    skin: SkinId,
    draw_cat: bool,
    bubble: BubbleKind,
    bubble_phase: f32,
    pixel_scale: f32,
    opts: &DeskRenderOpts,
) -> Option<Pixmap> {
    let mut renderer = Renderer::new();
    renderer
        .render_desk(
            pose,
            kb,
            skin,
            draw_cat,
            bubble,
            bubble_phase,
            pixel_scale,
            opts,
        )
        .cloned()
}

fn draw_pomodoro_bar(pixmap: &mut Pixmap, hud: &PomodoroHud, tf: Transform) {
    let accent = if hud.paused {
        Color::from_rgba8(204, 192, 132, 235)
    } else {
        match hud.phase {
            PomodoroPhase::Off => return,
            PomodoroPhase::Focus => Color::from_rgba8(244, 134, 92, 235),
            PomodoroPhase::ShortBreak => Color::from_rgba8(92, 224, 136, 235),
            PomodoroPhase::LongBreak => Color::from_rgba8(72, 212, 248, 235),
        }
    };
    let bar_x = 68.0;
    let bar_y = 307.0;
    let bar_w = 224.0;
    if let Some(bg) = tiny_skia::Rect::from_xywh(bar_x, bar_y, bar_w, 3.0) {
        let mut p = Paint {
            anti_alias: false,
            ..Default::default()
        };
        p.set_color(Color::from_rgba8(20, 22, 32, 200));
        pixmap.fill_rect(bg, &p, tf, None);
    }
    let fill_w = (bar_w * hud.progress.clamp(0.0, 1.0)).max(2.0);
    if let Some(fg) = tiny_skia::Rect::from_xywh(bar_x, bar_y, fill_w, 3.0) {
        let mut p = Paint {
            anti_alias: false,
            ..Default::default()
        };
        p.set_color(accent);
        pixmap.fill_rect(fg, &p, tf, None);
    }
    let px_size = 1.05;
    let text_w = font::measure_text_width(&hud.label, px_size);
    let w = (text_w + 10.0).max(40.0);
    let h = 12.0;
    let px = bar_x + w * 0.5;
    let py = 299.0;
    if let Some(pill) = rounded_rect_path(px - w * 0.5, py - h * 0.5, w, h, 3.0) {
        let mut p = Paint {
            anti_alias: false,
            ..Default::default()
        };
        p.set_color(Color::from_rgba8(20, 22, 32, 220));
        pixmap.fill_path(&pill, &p, tiny_skia::FillRule::Winding, tf, None);
        let mut sp = Paint {
            anti_alias: false,
            ..Default::default()
        };
        sp.set_color(accent);
        let stroke = tiny_skia::Stroke {
            width: 1.2,
            ..Default::default()
        };
        pixmap.stroke_path(&pill, &sp, &stroke, tf, None);
    }
    font::draw_text_centered(
        pixmap,
        &hud.label,
        px,
        py + 0.5,
        px_size,
        Color::from_rgba8(244, 248, 255, 240),
        tf,
    );
}

fn boost_headphone_leds(native: &mut Pixmap, beat_pulse: f32) {
    let mult = 1.0 + 0.25 * beat_pulse.clamp(0.0, 1.0);
    let w = native.width();
    let h = native.height().min(68);
    let data = native.data_mut();
    for y in 0..h {
        let row_off = (y * w * 4) as usize;
        for x in 0..w {
            let off = row_off + (x * 4) as usize;
            if data[off + 3] == 255
                && ((data[off] == 72 && data[off + 1] == 212 && data[off + 2] == 248)
                    || (data[off] == 232 && data[off + 1] == 92 && data[off + 2] == 208))
            {
                data[off] = (data[off] as f32 * mult).round().min(255.0) as u8;
                data[off + 1] = (data[off + 1] as f32 * mult).round().min(255.0) as u8;
                data[off + 2] = (data[off + 2] as f32 * mult).round().min(255.0) as u8;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn animate_keyboard_rgb_strip(
    native: &mut Pixmap,
    led_mode: RgbLedMode,
    theme: KeyboardTheme,
    phase: f32,
    beat_pulse: f32,
    turbo: bool,
    reactive_flash: f32,
    static_accent: [u8; 3],
) {
    const CYCLE: [[u8; 3]; 4] = [
        [72, 212, 248], // Cyan
        [92, 224, 136], // Green
        [244, 212, 84], // Yellow
        [232, 92, 208], // Magenta
    ];
    let w = native.width();
    let h = native.height();
    let y = 107u32;
    if y >= h || w <= 128 {
        return;
    }
    let turbo_mult = if turbo { 1.18 } else { 1.0 };
    let pulse_mult = (1.0 + 0.22 * beat_pulse.clamp(0.0, 1.0)) * turbo_mult;
    let flash = reactive_flash.clamp(0.0, 1.0);
    let data = native.data_mut();
    for x in 21u32..=128u32 {
        let [r, g, b] = match led_mode {
            RgbLedMode::Off => keyboard_off_strip_color(theme),
            RgbLedMode::RainbowWave => {
                let t = ((x - 21) as f32 / 21.0 + phase).rem_euclid(4.0);
                let idx0 = t.floor() as usize % 4;
                let idx1 = (idx0 + 1) % 4;
                let frac = t - t.floor();
                let c0 = CYCLE[idx0];
                let c1 = CYCLE[idx1];
                [
                    ((c0[0] as f32 + (c1[0] as f32 - c0[0] as f32) * frac) * pulse_mult)
                        .round()
                        .min(255.0) as u8,
                    ((c0[1] as f32 + (c1[1] as f32 - c0[1] as f32) * frac) * pulse_mult)
                        .round()
                        .min(255.0) as u8,
                    ((c0[2] as f32 + (c1[2] as f32 - c0[2] as f32) * frac) * pulse_mult)
                        .round()
                        .min(255.0) as u8,
                ]
            }
            RgbLedMode::Breathing => {
                let breath = 0.35 + 0.65 * (0.5 + 0.5 * (phase * 1.4).sin());
                let mult = breath * pulse_mult;
                [
                    (static_accent[0] as f32 * mult).round().min(255.0) as u8,
                    (static_accent[1] as f32 * mult).round().min(255.0) as u8,
                    (static_accent[2] as f32 * mult).round().min(255.0) as u8,
                ]
            }
            RgbLedMode::ReactiveFlash => {
                let center_dist = ((x as f32) - 75.0).abs() / 54.0;
                let spread = (1.0 - center_dist * 0.55).max(0.2);
                let intensity = if turbo {
                    (0.65 + 0.35 * spread) * turbo_mult
                } else {
                    (0.20 + 0.80 * flash * spread) * (1.0 + 0.18 * beat_pulse.clamp(0.0, 1.0))
                };
                [
                    (static_accent[0] as f32 * intensity).round().min(255.0) as u8,
                    (static_accent[1] as f32 * intensity).round().min(255.0) as u8,
                    (static_accent[2] as f32 * intensity).round().min(255.0) as u8,
                ]
            }
            RgbLedMode::Static => static_accent,
        };
        let off = ((y * w + x) * 4) as usize;
        data[off] = r;
        data[off + 1] = g;
        data[off + 2] = b;
        data[off + 3] = 255;
    }
}

fn apply_gentle_nudge_rim_glow(native: &mut Pixmap, pulse: f32, rgb_is_off: bool) {
    let blend = (0.45 * pulse.clamp(0.0, 1.0)).clamp(0.0, 0.45);
    if blend <= 0.01 {
        return;
    }
    let w = native.width();
    let h = native.height();
    if w <= 131 || h <= 108 {
        return;
    }
    let data = native.data_mut();
    let target = [96.0f32, 210.0f32, 255.0f32];

    let mut tint_px = |x: u32, y: u32| {
        let off = ((y * w + x) * 4) as usize;
        if data[off + 3] == 255 {
            data[off] = (data[off] as f32 * (1.0 - blend) + target[0] * blend).round() as u8;
            data[off + 1] =
                (data[off + 1] as f32 * (1.0 - blend) + target[1] * blend).round() as u8;
            data[off + 2] =
                (data[off + 2] as f32 * (1.0 - blend) + target[2] * blend).round() as u8;
        }
    };

    for x in 19u32..=130u32 {
        tint_px(x, 72);
    }
    for y in 73u32..=108u32 {
        tint_px(18, y);
        tint_px(131, y);
    }
    if rgb_is_off {
        for x in 21u32..=128u32 {
            tint_px(x, 107);
        }
    }
}

fn draw_kpm_badge(pixmap: &mut Pixmap, kpm: u32, tf: Transform) {
    let label = format!("{kpm} KPM");
    let px_size = 1.1;
    let text_w = font::measure_text_width(&label, px_size);
    let w = (text_w + 10.0).max(40.0);
    let h = 13.0;
    let px = (DESK_CANVAS_W - w * 0.5 - 32.0).clamp(w * 0.5 + 4.0, DESK_CANVAS_W - w * 0.5 - 4.0);
    let py = 300.0;
    if let Some(pill) = rounded_rect_path(px - w * 0.5, py - h * 0.5, w, h, 3.0) {
        let mut p = Paint {
            anti_alias: false,
            ..Default::default()
        };
        p.set_color(Color::from_rgba8(20, 22, 32, 220));
        pixmap.fill_path(&pill, &p, tiny_skia::FillRule::Winding, tf, None);
        let mut sp = Paint {
            anti_alias: false,
            ..Default::default()
        };
        sp.set_color(Color::from_rgba8(72, 212, 248, 220));
        let stroke = tiny_skia::Stroke {
            width: 1.2,
            ..Default::default()
        };
        pixmap.stroke_path(&pill, &sp, &stroke, tf, None);
    }
    font::draw_text_centered(
        pixmap,
        &label,
        px,
        py + 0.5,
        px_size,
        Color::from_rgba8(244, 248, 255, 240),
        tf,
    );
}

#[inline]
fn desk_bubble_anchor(bubble: BubbleKind, flip_horizontal: bool) -> (f32, f32) {
    let (x, y) = if matches!(bubble, BubbleKind::MusicNote) {
        (242.0, 78.0)
    } else {
        (246.0, 94.0)
    };
    if flip_horizontal {
        (DESK_CANVAS_W - x, y)
    } else {
        (x, y)
    }
}

#[inline]
fn desk_key_popup_x(pop_x: f32, flip_horizontal: bool) -> f32 {
    // `KeycapSpec::canvas_point_on_desk` rotates 180 deg (`su = 1 - u`), so invert back to viewer-aligned [74, 286] over v2 keyboard.
    let u_viewer = 1.0 - ((pop_x - 103.0) / 184.0).clamp(0.0, 1.0);
    let raw_px = 74.0 + u_viewer * 212.0;
    if flip_horizontal {
        DESK_CANVAS_W - raw_px
    } else {
        raw_px
    }
}

fn draw_desk_key_popups(
    pixmap: &mut Pixmap,
    popups: &[KeyPopup],
    flip_horizontal: bool,
    tf: Transform,
) {
    for pop in popups {
        let t = (pop.age / 0.65).clamp(0.0, 1.0);
        let alpha = if t < 0.08 {
            0.85 + 0.15 * (t / 0.08)
        } else {
            1.0 - ((t - 0.08) / 0.92)
        };
        let a = (alpha * 245.0).clamp(0.0, 255.0) as u8;
        if a < 8 {
            continue;
        }
        let raw_px = desk_key_popup_x(pop.x, flip_horizontal);
        let py = 240.0 - t * 26.0;
        let text_w = font::measure_text_width(&pop.label, 1.4);
        let w = (text_w + 14.0).max(24.0);
        let half_w = w * 0.5;
        let min_x = half_w + 6.0;
        let max_x = DESK_CANVAS_W - half_w - 6.0;
        let px = if min_x <= max_x {
            raw_px.clamp(min_x, max_x)
        } else {
            DESK_CANVAS_W * 0.5
        };
        let h = 16.0;
        if let Some(pill) = rounded_rect_path(px - half_w, py - h * 0.5, w, h, 3.0) {
            let mut p = Paint {
                anti_alias: false,
                ..Default::default()
            };
            p.set_color(Color::from_rgba8(24, 26, 36, a));
            pixmap.fill_path(&pill, &p, tiny_skia::FillRule::Winding, tf, None);
            let mut sp = Paint {
                anti_alias: false,
                ..Default::default()
            };
            sp.set_color(Color::from_rgba8(142, 206, 255, a));
            let stroke = tiny_skia::Stroke {
                width: 1.5,
                ..Default::default()
            };
            pixmap.stroke_path(&pill, &sp, &stroke, tf, None);
        }
        font::draw_text_centered(
            pixmap,
            &pop.label,
            px,
            py + 0.5,
            1.4,
            Color::from_rgba8(248, 250, 255, a),
            tf,
        );
    }
}

/// Renders the RoamWindow (`200x200` logical units * `pixel_scale`) using exact 3x pixel sprites.
pub fn render_roam(
    pose: &Pose,
    skin: SkinId,
    custom_palette: Option<&CustomPalette>,
    head_accessory: HeadAccessory,
    bubble: BubbleKind,
    bubble_phase: f32,
    pixel_scale: f32,
) -> Option<Pixmap> {
    let mut renderer = Renderer::new();
    renderer
        .render_roam(
            pose,
            skin,
            custom_palette,
            head_accessory,
            bubble,
            bubble_phase,
            pixel_scale,
        )
        .cloned()
}

/// Converts premultiplied RGBA bytes from `tiny_skia::Pixmap` to premultiplied BGRA for Windows GDI DIBs.
pub fn rgba_to_bgra(src_rgba: &[u8], dst_bgra: &mut [u8]) {
    let (src_chunks, _) = src_rgba.as_chunks::<4>();
    let (dst_chunks, _) = dst_bgra.as_chunks_mut::<4>();
    for (s, d) in src_chunks.iter().zip(dst_chunks.iter_mut()) {
        d[0] = s[2];
        d[1] = s[1];
        d[2] = s[0];
        d[3] = s[3];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use meomeo_core::InputEvent;
    use meomeo_core::DESK_PACK_ROWS;

    #[test]
    fn renderer_reuses_buffers_and_matches_free_functions() {
        let mut renderer = Renderer::new();
        let mut kb = KeyboardState::default();
        kb.push_event(InputEvent::KeyDown {
            scan: 0x11,
            vk: b'W' as u16,
            extended: false,
        });
        let _ = kb.take_snapshot();

        let pose = Pose {
            desk_sub: DeskSubPose::Typing,
            gaze: (0.4, -0.3),
            left_paw_mode: LeftPawMode::SlapOuter,
            right_paw_mode: RightPawMode::SlapOuter,
            ..Pose::default()
        };

        for (skin, acc, prop) in [
            (SkinId::Black, HeadAccessory::None, DeskProp::None),
            (SkinId::Orange, HeadAccessory::Glasses, DeskProp::CoffeeMug),
            (SkinId::Tuxedo, HeadAccessory::Beanie, DeskProp::MiniPlant),
        ] {
            let opts = DeskRenderOpts {
                head_accessory: acc,
                desk_prop: prop,
                show_kpm_badge: true,
                kpm: 72,
                ..DeskRenderOpts::default()
            };
            let free = render_desk(&pose, &kb, skin, true, BubbleKind::Heart, 0.5, 1.0, &opts)
                .expect("free desk");
            let cached = renderer
                .render_desk(&pose, &kb, skin, true, BubbleKind::Heart, 0.5, 1.0, &opts)
                .expect("cached desk");
            assert_eq!(cached.data(), free.data());
        }

        let roam_pose = Pose {
            view: ViewMode::Side(Facing::Left),
            roam_sub: RoamSubPose::Walk,
            walk_phase: 1.6,
            ..Pose::default()
        };
        let free_roam = render_roam(
            &roam_pose,
            SkinId::Siamese,
            None,
            HeadAccessory::Glasses,
            BubbleKind::Zzz,
            0.3,
            1.0,
        )
        .expect("free roam");
        let cached_roam = renderer
            .render_roam(
                &roam_pose,
                SkinId::Siamese,
                None,
                HeadAccessory::Glasses,
                BubbleKind::Zzz,
                0.3,
                1.0,
            )
            .expect("cached roam");
        assert_eq!(cached_roam.data(), free_roam.data());
    }

    #[test]
    fn renderer_rejects_invalid_scales_and_hides_beanie_in_music_mode() {
        let mut renderer = Renderer::new();
        let kb = KeyboardState::default();
        let music_pose = Pose {
            desk_sub: DeskSubPose::ListeningMusic { beat_phase: 0.4 },
            ..Pose::default()
        };
        for invalid in [0.0, -1.0, f32::NAN, 100.0] {
            assert!(renderer
                .render_desk(
                    &music_pose,
                    &kb,
                    SkinId::Black,
                    true,
                    BubbleKind::MusicNote,
                    0.2,
                    invalid,
                    &DeskRenderOpts::default(),
                )
                .is_none());
        }

        let with_beanie = renderer
            .render_desk(
                &music_pose,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::MusicNote,
                0.2,
                1.0,
                &DeskRenderOpts {
                    head_accessory: HeadAccessory::Beanie,
                    ..DeskRenderOpts::default()
                },
            )
            .expect("beanie music")
            .data()
            .to_vec();
        let without_beanie = renderer
            .render_desk(
                &music_pose,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::MusicNote,
                0.2,
                1.0,
                &DeskRenderOpts::default(),
            )
            .expect("plain music")
            .data()
            .to_vec();
        assert_eq!(with_beanie, without_beanie);
    }

    #[test]
    fn beat_pulse_brightens_headphones_and_pomodoro_hud_renders_all_states() {
        let mut renderer = Renderer::new();
        let kb = KeyboardState::default();

        let calm_music = Pose {
            desk_sub: DeskSubPose::ListeningMusic { beat_phase: 0.0 },
            audio_energy: 0.5,
            audio_beat_pulse: 0.0,
            ..Pose::default()
        };
        let beat_music = Pose {
            desk_sub: DeskSubPose::ListeningMusic { beat_phase: 0.0 },
            audio_energy: 0.5,
            audio_beat_pulse: 0.9,
            ..Pose::default()
        };
        let calm_bytes = renderer
            .render_desk(
                &calm_music,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &DeskRenderOpts::default(),
            )
            .expect("calm music")
            .data()
            .to_vec();
        let beat_bytes = renderer
            .render_desk(
                &beat_music,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &DeskRenderOpts::default(),
            )
            .expect("beat music")
            .data()
            .to_vec();
        assert_ne!(calm_bytes, beat_bytes);

        let idle_pose = Pose::default();
        for (phase, paused, label) in [
            (PomodoroPhase::Focus, false, "24:59 #2/4"),
            (PomodoroPhase::ShortBreak, false, "BRK 04:30"),
            (PomodoroPhase::LongBreak, false, "LONG 14:20"),
            (PomodoroPhase::Focus, true, "PAUSE 18:42"),
        ] {
            let pm = renderer.render_desk(
                &idle_pose,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &DeskRenderOpts {
                    pomodoro_hud: Some(PomodoroHud {
                        phase,
                        paused,
                        progress: 0.45,
                        label: label.to_string(),
                    }),
                    ..DeskRenderOpts::default()
                },
            );
            assert!(pm.is_some());
        }
    }

    #[test]
    fn roam_renders_head_accessories_and_mirrors_cleanly() {
        let mut renderer = Renderer::new();
        let right_pose = Pose {
            view: ViewMode::Side(Facing::Right),
            roam_sub: RoamSubPose::Sit,
            ..Pose::default()
        };
        let left_pose = Pose {
            view: ViewMode::Side(Facing::Left),
            roam_sub: RoamSubPose::Sit,
            ..Pose::default()
        };

        let plain = renderer
            .render_roam(
                &right_pose,
                SkinId::Orange,
                None,
                HeadAccessory::None,
                BubbleKind::None,
                0.0,
                1.0,
            )
            .expect("plain roam")
            .data()
            .to_vec();

        for acc in [
            HeadAccessory::Glasses,
            HeadAccessory::Bow,
            HeadAccessory::Beanie,
        ] {
            let with_acc = renderer
                .render_roam(
                    &right_pose,
                    SkinId::Orange,
                    None,
                    acc,
                    BubbleKind::None,
                    0.0,
                    1.0,
                )
                .expect("acc roam")
                .data()
                .to_vec();
            assert_ne!(with_acc, plain, "expected {acc:?} to modify roam output");
        }

        let glasses_right = renderer
            .render_roam(
                &right_pose,
                SkinId::Orange,
                None,
                HeadAccessory::Glasses,
                BubbleKind::None,
                0.0,
                1.0,
            )
            .expect("right glasses")
            .data()
            .to_vec();
        let glasses_left = renderer
            .render_roam(
                &left_pose,
                SkinId::Orange,
                None,
                HeadAccessory::Glasses,
                BubbleKind::None,
                0.0,
                1.0,
            )
            .expect("left glasses")
            .data()
            .to_vec();
        assert_ne!(glasses_right, glasses_left);
    }

    #[test]
    fn petting_modifies_desk_and_roam_pixels_across_skins() {
        let mut renderer = Renderer::new();
        let kb = KeyboardState::default();
        let custom = CustomPalette {
            outline: [12, 12, 18],
            fur_dark: [60, 40, 90],
            fur_mid: [120, 90, 170],
            fur_light: [190, 165, 230],
            eye_dark: [20, 60, 60],
            eye_mid: [60, 180, 170],
            eye_bright: [140, 240, 230],
        };

        let normal_desk = Pose::default();
        let petted_desk = Pose {
            petted_intensity: 0.9,
            ..Pose::default()
        };
        let opts = DeskRenderOpts {
            custom_palette: Some(custom),
            ..DeskRenderOpts::default()
        };

        let d0 = renderer
            .render_desk(
                &normal_desk,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &opts,
            )
            .expect("normal desk")
            .data()
            .to_vec();
        let d1 = renderer
            .render_desk(
                &petted_desk,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &opts,
            )
            .expect("petted desk")
            .data()
            .to_vec();
        assert_ne!(d0, d1);

        let normal_roam = Pose {
            view: ViewMode::Side(Facing::Right),
            roam_sub: RoamSubPose::Sit,
            ..Pose::default()
        };
        let petted_roam = Pose {
            view: ViewMode::Side(Facing::Right),
            roam_sub: RoamSubPose::Sit,
            petted_intensity: 0.9,
            ..Pose::default()
        };
        let r0 = renderer
            .render_roam(
                &normal_roam,
                SkinId::Orange,
                Some(&custom),
                HeadAccessory::Bow,
                BubbleKind::None,
                0.0,
                1.0,
            )
            .expect("normal roam")
            .data()
            .to_vec();
        let r1 = renderer
            .render_roam(
                &petted_roam,
                SkinId::Orange,
                Some(&custom),
                HeadAccessory::Bow,
                BubbleKind::None,
                0.0,
                1.0,
            )
            .expect("petted roam")
            .data()
            .to_vec();
        assert_ne!(r0, r1);
    }

    #[test]
    fn turbo_typing_modifies_desk_pixels_and_animates_sparks() {
        let mut renderer = Renderer::new();
        let kb = KeyboardState::default();
        let calm = Pose {
            desk_sub: DeskSubPose::Typing,
            ..Pose::default()
        };
        let turbo0 = Pose {
            desk_sub: DeskSubPose::Typing,
            turbo_typing: true,
            turbo_phase: 0.2,
            ..Pose::default()
        };
        let turbo1 = Pose {
            desk_sub: DeskSubPose::Typing,
            turbo_typing: true,
            turbo_phase: 1.5,
            ..Pose::default()
        };
        let b_calm = renderer
            .render_desk(
                &calm,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &DeskRenderOpts::default(),
            )
            .expect("calm")
            .data()
            .to_vec();
        let b_t0 = renderer
            .render_desk(
                &turbo0,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &DeskRenderOpts::default(),
            )
            .expect("turbo0")
            .data()
            .to_vec();
        let b_t1 = renderer
            .render_desk(
                &turbo1,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &DeskRenderOpts::default(),
            )
            .expect("turbo1")
            .data()
            .to_vec();
        assert_ne!(b_calm, b_t0);
        assert_ne!(b_t0, b_t1);
    }

    #[test]
    fn pounce_lifts_roam_sprite_parabolically() {
        let mut renderer = Renderer::new();
        let crouch = Pose {
            view: ViewMode::Side(Facing::Right),
            roam_sub: RoamSubPose::Pounce,
            pounce_arc: 0.0,
            ..Pose::default()
        };
        let midair = Pose {
            view: ViewMode::Side(Facing::Right),
            roam_sub: RoamSubPose::Pounce,
            pounce_arc: 1.0,
            ..Pose::default()
        };
        let p0 = renderer
            .render_roam(
                &crouch,
                SkinId::Black,
                None,
                HeadAccessory::None,
                BubbleKind::None,
                0.0,
                1.0,
            )
            .expect("crouch")
            .data()
            .to_vec();
        let p1 = renderer
            .render_roam(
                &midair,
                SkinId::Black,
                None,
                HeadAccessory::None,
                BubbleKind::None,
                0.0,
                1.0,
            )
            .expect("midair")
            .data()
            .to_vec();
        assert_ne!(p0, p1);
    }

    #[test]
    fn desk_paw_sprites_are_exact_mirror_images_across_x75() {
        let sheet = desk_sheet();
        for (col, label) in [
            (0, "raised"),
            (1, "mid"),
            (2, "slap_outer"),
            (3, "slap_inner"),
        ] {
            let l_ox = col * DESK_CELL_W;
            let l_oy = DESK_CELL_H;
            let r_ox = col * DESK_CELL_W;
            let r_oy = 2 * DESK_CELL_H;
            for y in 0..DESK_CELL_H {
                assert_eq!(sheet.pixel(l_ox, l_oy + y)[3], 0, "{label} left col 0");
                assert_eq!(sheet.pixel(r_ox, r_oy + y)[3], 0, "{label} right col 0");
                for x in 1..DESK_CELL_W {
                    let mx = DESK_CELL_W - x;
                    assert_eq!(
                        sheet.pixel(l_ox + x, l_oy + y),
                        sheet.pixel(r_ox + mx, r_oy + y),
                        "{label} mismatch at ({x}, {y}) vs ({mx}, {y})"
                    );
                }
            }
        }
    }

    #[test]
    fn swap_keyboard_desk_pixel_leaves_other_cells_and_rgb_strip_untouched() {
        let sample = [52, 56, 70, 255];
        // Cell (0,0) non-RGB pixel changes in RetroBeige
        let swapped = sprites::swap_keyboard_desk_pixel(25, 76, sample, KeyboardTheme::RetroBeige);
        assert_ne!(swapped, sample);

        // RGB strip at y == 107, x in 21..=128 stays untouched
        let rgb_px = [72, 212, 248, 255];
        assert_eq!(
            sprites::swap_keyboard_desk_pixel(45, 107, rgb_px, KeyboardTheme::Pastel),
            rgb_px
        );

        // Pixels outside cell (0,0) stay untouched
        assert_eq!(
            sprites::swap_keyboard_desk_pixel(160, 20, sample, KeyboardTheme::Mono),
            sample
        );
        assert_eq!(
            sprites::swap_keyboard_desk_pixel(25, 130, sample, KeyboardTheme::Mono),
            sample
        );
    }

    #[test]
    fn flip_rgba_horizontal_twice_restores_exact_bytes() {
        let mut buf = vec![0u8; (DESK_CELL_W * DESK_CELL_H * 4) as usize];
        for (i, b) in buf.iter_mut().enumerate() {
            *b = ((i * 37 + 11) % 251) as u8;
        }
        let orig = buf.clone();
        flip_rgba_horizontal_in_place(&mut buf, DESK_CELL_W, DESK_CELL_H);
        assert_ne!(buf, orig);
        flip_rgba_horizontal_in_place(&mut buf, DESK_CELL_W, DESK_CELL_H);
        assert_eq!(buf, orig);
    }

    #[test]
    fn animate_keyboard_rgb_strip_handles_all_five_modes() {
        let mut pm = Pixmap::new(DESK_CELL_W, DESK_CELL_H).expect("pixmap");
        for mode in [
            RgbLedMode::Off,
            RgbLedMode::RainbowWave,
            RgbLedMode::Breathing,
            RgbLedMode::ReactiveFlash,
            RgbLedMode::Static,
        ] {
            animate_keyboard_rgb_strip(
                &mut pm,
                mode,
                KeyboardTheme::Dark,
                1.25,
                0.7,
                true,
                0.85,
                [244, 188, 68],
            );
        }
    }

    #[test]
    fn test_keyboard_theme_isolates_cat_master_palette() {
        let mut cache = SkinnedAtlasCache::new();
        cache.ensure(SkinId::Orange, None, KeyboardTheme::Dark);
        let dark_atlas = cache.desk_premul().to_vec();
        let sheet_w = desk_sheet().width;

        for theme in [
            KeyboardTheme::RetroBeige,
            KeyboardTheme::Pastel,
            KeyboardTheme::Mono,
        ] {
            cache.ensure(SkinId::Orange, None, theme);
            let themed_atlas = cache.desk_premul();
            let mut changed_cell00 = false;

            for (i, (&a, &b)) in dark_atlas
                .as_chunks::<4>()
                .0
                .iter()
                .zip(themed_atlas.as_chunks::<4>().0.iter())
                .enumerate()
            {
                let x = (i as u32) % sheet_w;
                let y = (i as u32) / sheet_w;
                let in_cell00 = x < DESK_CELL_W && y < DESK_CELL_H;
                let in_rgb_strip = y == 107 && (21..=128).contains(&x);
                if !in_cell00 || in_rgb_strip {
                    assert_eq!(
                        a, b,
                        "pixel outside cell(0,0) or in RGB strip changed at ({x},{y})"
                    );
                } else if a != b {
                    changed_cell00 = true;
                }
            }
            assert!(changed_cell00, "theme {theme:?} did not change cell(0,0)");
        }

        // Also verify rendered cat head & CoffeeMug above desk (y < 200 on 360x320 canvas) are identical
        let mut renderer = Renderer::new();
        let kb = KeyboardState::default();
        let pose = Pose::default();
        let render_for = |theme: KeyboardTheme, r: &mut Renderer| -> Vec<u8> {
            let opts = DeskRenderOpts {
                keyboard_theme: theme,
                desk_prop: DeskProp::CoffeeMug,
                rgb_led_mode: RgbLedMode::Static,
                ..DeskRenderOpts::default()
            };
            r.render_desk(
                &pose,
                &kb,
                SkinId::Orange,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &opts,
            )
            .expect("render")
            .data()
            .to_vec()
        };
        let dark_img = render_for(KeyboardTheme::Dark, &mut renderer);
        let stride = (DESK_CANVAS_W as usize) * 4;
        for theme in [
            KeyboardTheme::RetroBeige,
            KeyboardTheme::Pastel,
            KeyboardTheme::Mono,
        ] {
            let img = render_for(theme, &mut renderer);
            // Cat head & CoffeeMug top region (y in 0..195 -> above desk edge y=45*3+64=199)
            assert_eq!(&dark_img[..195 * stride], &img[..195 * stride]);
        }
    }

    #[test]
    fn test_skinned_atlas_cache_key_includes_theme() {
        let mut renderer = Renderer::new();
        let kb = KeyboardState::default();
        let pose = Pose::default();

        let render_theme = |theme: KeyboardTheme, r: &mut Renderer| -> Vec<u8> {
            let opts = DeskRenderOpts {
                keyboard_theme: theme,
                rgb_led_mode: RgbLedMode::Off,
                ..DeskRenderOpts::default()
            };
            r.render_desk(
                &pose,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &opts,
            )
            .expect("render")
            .data()
            .to_vec()
        };

        let dark_1 = render_theme(KeyboardTheme::Dark, &mut renderer);
        let retro = render_theme(KeyboardTheme::RetroBeige, &mut renderer);
        let dark_2 = render_theme(KeyboardTheme::Dark, &mut renderer);

        assert_ne!(dark_1, retro);
        assert_eq!(dark_1, dark_2);
    }

    #[test]
    fn test_rgb_led_modes_pixel_strip_behavior() {
        let accent = [244, 188, 68];
        let strip_px = |mode: RgbLedMode, phase: f32, flash: f32, x: u32| -> [u8; 4] {
            let mut pm = Pixmap::new(DESK_CELL_W, DESK_CELL_H).expect("pixmap");
            animate_keyboard_rgb_strip(
                &mut pm,
                mode,
                KeyboardTheme::Dark,
                phase,
                0.0,
                false,
                flash,
                accent,
            );
            let off = ((107 * DESK_CELL_W + x) * 4) as usize;
            let d = pm.data();
            [d[off], d[off + 1], d[off + 2], d[off + 3]]
        };

        // Off matches dark recess
        assert_eq!(strip_px(RgbLedMode::Off, 0.0, 1.0, 75), [36, 40, 50, 255]);
        // Static uniformly matches accent
        assert_eq!(
            strip_px(RgbLedMode::Static, 0.0, 0.0, 25),
            [accent[0], accent[1], accent[2], 255]
        );
        assert_eq!(
            strip_px(RgbLedMode::Static, 2.0, 0.0, 120),
            [accent[0], accent[1], accent[2], 255]
        );
        // ReactiveFlash brighter at 1.0 than 0.0
        let f_hi = strip_px(RgbLedMode::ReactiveFlash, 0.0, 1.0, 75);
        let f_lo = strip_px(RgbLedMode::ReactiveFlash, 0.0, 0.0, 75);
        assert!(f_hi[0] > f_lo[0]);
        // RainbowWave shifts with phase
        assert_ne!(
            strip_px(RgbLedMode::RainbowWave, 0.0, 0.0, 40),
            strip_px(RgbLedMode::RainbowWave, 1.2, 0.0, 40)
        );
        // Breathing varies with phase
        assert_ne!(
            strip_px(RgbLedMode::Breathing, 0.0, 0.0, 75),
            strip_px(RgbLedMode::Breathing, 1.1, 0.0, 75)
        );
    }

    #[test]
    fn test_desk_visual_key_static_no_redundant_redraw() {
        let pose = Pose::default();
        for mode in [RgbLedMode::Off, RgbLedMode::Static] {
            let opts1 = DeskRenderOpts {
                rgb_led_mode: mode,
                rgb_phase: 0.1,
                ..DeskRenderOpts::default()
            };
            let opts2 = DeskRenderOpts {
                rgb_led_mode: mode,
                rgb_phase: 1.9,
                ..DeskRenderOpts::default()
            };
            let k1 = DeskVisualKey::from_state(
                (100, 100),
                255,
                1.0,
                true,
                &pose,
                SkinId::Black,
                BubbleKind::None,
                0.0,
                &opts1,
                true,
            );
            let k2 = DeskVisualKey::from_state(
                (100, 100),
                255,
                1.0,
                true,
                &pose,
                SkinId::Black,
                BubbleKind::None,
                0.0,
                &opts2,
                true,
            );
            assert_eq!(k1, k2);
        }
    }

    #[test]
    fn test_flip_rgba_horizontal_roundtrip() {
        let mut buf = vec![0u8; (DESK_CELL_W * DESK_CELL_H * 4) as usize];
        for (i, b) in buf.iter_mut().enumerate() {
            *b = ((i * 53 + 17) % 251) as u8;
        }
        let orig = buf.clone();
        flip_rgba_horizontal_in_place(&mut buf, DESK_CELL_W, DESK_CELL_H);
        assert_ne!(buf, orig);
        flip_rgba_horizontal_in_place(&mut buf, DESK_CELL_W, DESK_CELL_H);
        assert_eq!(buf, orig);
    }

    #[test]
    fn test_desk_flip_horizontal_preserves_text_overlays() {
        let mut renderer = Renderer::new();
        let mut kb = KeyboardState::default();
        kb.push_event(meomeo_core::InputEvent::KeyDown {
            scan: 0x38,
            vk: 0x12,
            extended: false,
        });
        kb.push_event(meomeo_core::InputEvent::KeyDown {
            scan: 0x0F,
            vk: 0x09,
            extended: false,
        });
        let _ = kb.take_snapshot();

        let pose = Pose::default();
        let hud = PomodoroHud {
            phase: PomodoroPhase::Focus,
            paused: false,
            progress: 0.5,
            label: "24:59 #2/4".to_string(),
        };
        let opts_norm = DeskRenderOpts {
            show_key_popups: true,
            show_kpm_badge: true,
            kpm: 90,
            desk_prop: DeskProp::CoffeeMug,
            desk_flip_horizontal: false,
            pomodoro_hud: Some(hud.clone()),
            rgb_led_mode: RgbLedMode::Static,
            ..DeskRenderOpts::default()
        };
        let opts_flip = DeskRenderOpts {
            desk_flip_horizontal: true,
            ..opts_norm.clone()
        };

        let img_norm = renderer
            .render_desk(
                &pose,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &opts_norm,
            )
            .expect("normal")
            .data()
            .to_vec();
        let img_flip = renderer
            .render_desk(
                &pose,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &opts_flip,
            )
            .expect("flipped")
            .data()
            .to_vec();

        // Sprite area (CoffeeMug on desk) changed due to flip
        assert_ne!(img_norm, img_flip);
        // Bottom Pomodoro HUD + KPM badge overlay region below DeskBg (y = 297..311) is unflipped and byte-identical
        let stride = (DESK_CANVAS_W as usize) * 4;
        assert_eq!(
            &img_norm[297 * stride..311 * stride],
            &img_flip[297 * stride..311 * stride]
        );
    }

    #[test]
    fn test_desk_visual_key_changes_on_flip_toggle() {
        let pose = Pose::default();
        let opts_a = DeskRenderOpts {
            desk_flip_horizontal: false,
            ..DeskRenderOpts::default()
        };
        let opts_b = DeskRenderOpts {
            desk_flip_horizontal: true,
            ..DeskRenderOpts::default()
        };
        let k0 = DeskVisualKey::from_state(
            (0, 0),
            255,
            1.0,
            true,
            &pose,
            SkinId::Black,
            BubbleKind::None,
            0.0,
            &opts_a,
            true,
        );
        let k1 = DeskVisualKey::from_state(
            (0, 0),
            255,
            1.0,
            true,
            &pose,
            SkinId::Black,
            BubbleKind::None,
            0.0,
            &opts_b,
            true,
        );
        assert_ne!(k0, k1);
    }

    #[test]
    fn desk_atlas_5x5_roam_6x4_and_non_swapped_rows_3_4() {
        let sheet = desk_sheet();
        assert_eq!(sheet.width, 750);
        assert_eq!(sheet.height, 600);

        let rsheet = roam_sheet();
        assert_eq!(rsheet.width, 504);
        assert_eq!(rsheet.height, 384);

        let mut cache = SkinnedAtlasCache::new();
        for skin in [
            SkinId::Black,
            SkinId::Orange,
            SkinId::White,
            SkinId::Grey,
            SkinId::Tuxedo,
            SkinId::Siamese,
            SkinId::Calico,
        ] {
            cache.ensure(skin, None, KeyboardTheme::Dark);
            let baked = cache.desk_premul();
            let row3_start = (DESK_CELL_H * 3 * sheet.width * 4) as usize;
            assert_eq!(
                &baked[row3_start..],
                &sheet.premul_rgba[row3_start..],
                "rows 3 and 4 must bypass palette swap for {skin:?}"
            );
        }
    }

    #[test]
    fn roam_crown_renders_pixels() {
        let mut renderer = Renderer::new();
        for facing in [Facing::Right, Facing::Left] {
            let pose = Pose {
                view: ViewMode::Side(facing),
                roam_sub: RoamSubPose::Sit,
                ..Pose::default()
            };
            let plain = renderer
                .render_roam(
                    &pose,
                    SkinId::Orange,
                    None,
                    HeadAccessory::None,
                    BubbleKind::None,
                    0.0,
                    1.0,
                )
                .expect("plain roam")
                .data()
                .to_vec();
            let with_crown = renderer
                .render_roam(
                    &pose,
                    SkinId::Orange,
                    None,
                    HeadAccessory::Crown,
                    BubbleKind::None,
                    0.0,
                    1.0,
                )
                .expect("crown roam")
                .data()
                .to_vec();
            assert_ne!(plain, with_crown);
        }
    }

    #[test]
    fn desk_pack2_flipped_no_panic() {
        let mut renderer = Renderer::new();
        let kb = KeyboardState::default();
        let stretch = Pose {
            desk_sub: DeskSubPose::MorningStretch { elapsed_s: 1.0 },
            nudge_pulse: 0.8,
            ..Pose::default()
        };
        let yawn = Pose {
            desk_sub: DeskSubPose::Yawn { elapsed_s: 0.8 },
            nudge_pulse: 0.5,
            ..Pose::default()
        };
        for (pose, prop) in [(&stretch, DeskProp::DeskLamp), (&yawn, DeskProp::Cactus)] {
            let opts = DeskRenderOpts {
                head_accessory: HeadAccessory::Crown,
                desk_prop: prop,
                desk_flip_horizontal: true,
                rgb_led_mode: RgbLedMode::Off,
                ..DeskRenderOpts::default()
            };
            let pm = renderer
                .render_desk(
                    pose,
                    &kb,
                    SkinId::Siamese,
                    true,
                    BubbleKind::WaterDrop,
                    0.5,
                    1.0,
                    &opts,
                )
                .expect("render pack2 flipped");
            assert_eq!(pm.width(), 360);
            assert_eq!(pm.height(), 320);
        }
    }

    #[test]
    fn pomodoro_chart_bgra_bounds() {
        use meomeo_core::{build_pomodoro_7day_bars, Lang, PomodoroDayRecord};

        let empty_bars = build_pomodoro_7day_bars(&[], "2026-12-09");
        let buf_empty = render_pomodoro_chart_bgra(&empty_bars, 280, 92, Lang::Vi);
        assert_eq!(buf_empty.len(), 280 * 92 * 4);

        let high_history = vec![PomodoroDayRecord {
            date: "2026-12-09".to_string(),
            sessions: 99,
            focus_minutes: 2475,
        }];
        let high_bars = build_pomodoro_7day_bars(&high_history, "2026-12-09");
        let buf_high = render_pomodoro_chart_bgra(&high_bars, 360, 100, Lang::En);
        assert_eq!(buf_high.len(), 360 * 100 * 4);
        assert_ne!(
            buf_empty,
            render_pomodoro_chart_bgra(&high_bars, 280, 92, Lang::Vi)
        );

        assert!(render_pomodoro_chart_bgra(&empty_bars, 0, 92, Lang::Vi).is_empty());
        assert!(render_pomodoro_chart_bgra(&empty_bars, 280, 0, Lang::En).is_empty());

        let (no_lbl_buf, layout) =
            render_pomodoro_chart_bgra_with_layout(&high_bars, 360, 160, Lang::Vi, false);
        assert_eq!(layout.width, 360);
        assert_eq!(layout.height, 160);
        assert_eq!(no_lbl_buf.len(), 360 * 160 * 4);
        assert_ne!(
            no_lbl_buf,
            render_pomodoro_chart_bgra(&high_bars, 360, 160, Lang::Vi)
        );
        assert_eq!(layout.bars[6].sessions, 99);
        assert!(layout.bars[6].is_today);
        for slot in &layout.bars {
            assert!(slot.x_left < slot.x_right);
            assert!(slot.bar_top_y <= slot.bar_bottom_y);
        }
        // Bottom label row (except 2px black border) stays pure white when bitmap labels are off.
        let label_y = (layout.bars[0].label_y + 6) as usize;
        let sample_off = (label_y * 360 + 180) * 4;
        assert_eq!(
            &no_lbl_buf[sample_off..sample_off + 4],
            &[255, 255, 255, 255]
        );
    }

    #[test]
    fn test_desk_key_popup_and_bubble_coords_v2_and_flipped() {
        use meomeo_core::input::find_keycap;
        use meomeo_core::PhysicalKey;

        let qx = find_keycap(PhysicalKey::Q).expect("Q").desk_center().0;
        let sx = find_keycap(PhysicalKey::Space)
            .expect("Space")
            .desk_center()
            .0;
        let px = find_keycap(PhysicalKey::P).expect("P").desk_center().0;

        // Viewer-aligned normal mode: Q on left (< 180), Space near center, P on right (> 180)
        let q_norm = desk_key_popup_x(qx, false);
        let s_norm = desk_key_popup_x(sx, false);
        let p_norm = desk_key_popup_x(px, false);
        assert!(q_norm < 140.0, "Q should sit on left side: {q_norm}");
        assert!((s_norm - 180.0).abs() < 40.0, "Space near center: {s_norm}");
        assert!(p_norm > 220.0, "P should sit on right side: {p_norm}");

        // Flipped mirrors cleanly around canvas center 180
        assert!((desk_key_popup_x(qx, true) - (DESK_CANVAS_W - q_norm)).abs() < 1e-4);
        assert!((desk_key_popup_x(px, true) - (DESK_CANVAS_W - p_norm)).abs() < 1e-4);

        // Bubble anchors mirror around X=180
        assert_eq!(
            desk_bubble_anchor(BubbleKind::MusicNote, false),
            (242.0, 78.0)
        );
        assert_eq!(
            desk_bubble_anchor(BubbleKind::MusicNote, true),
            (118.0, 78.0)
        );
        assert_eq!(desk_bubble_anchor(BubbleKind::Heart, false), (246.0, 94.0));
        assert_eq!(desk_bubble_anchor(BubbleKind::Heart, true), (114.0, 94.0));
    }

    #[test]
    fn test_roam_render_does_not_invalidate_desk_pastel_cache() {
        let mut renderer = Renderer::new();
        let kb = KeyboardState::default();
        let desk_pose = Pose::default();
        let roam_pose = Pose {
            view: ViewMode::Side(Facing::Right),
            roam_sub: RoamSubPose::Walk,
            ..Pose::default()
        };
        let opts = DeskRenderOpts {
            keyboard_theme: KeyboardTheme::Pastel,
            ..DeskRenderOpts::default()
        };

        assert!(renderer
            .render_desk(
                &desk_pose,
                &kb,
                SkinId::Orange,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &opts,
            )
            .is_some());
        assert_eq!(renderer.atlas_cache.desk_bake_count(), 1);

        assert!(renderer
            .render_roam(
                &roam_pose,
                SkinId::Orange,
                None,
                HeadAccessory::None,
                BubbleKind::None,
                0.0,
                1.0,
            )
            .is_some());
        assert!(renderer
            .render_desk(
                &desk_pose,
                &kb,
                SkinId::Orange,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &opts,
            )
            .is_some());
        assert_eq!(
            renderer.atlas_cache.desk_bake_count(),
            1,
            "render_roam must not evict desk_premul cache"
        );
    }

    #[test]
    fn water_drop_bubble_anchor_and_dirty_key_normal_and_flipped() {
        let normal = desk_bubble_anchor(BubbleKind::WaterDrop, false);
        let flipped = desk_bubble_anchor(BubbleKind::WaterDrop, true);
        assert_eq!(normal, (246.0, 94.0));
        assert_eq!(flipped, (114.0, 94.0));
        assert!((normal.0 + flipped.0 - DESK_CANVAS_W).abs() < 1e-4);
        assert!(normal.0 > 0.0 && normal.0 < DESK_CANVAS_W);
        assert!(flipped.0 > 0.0 && flipped.0 < DESK_CANVAS_W);
        assert!(normal.1 > 0.0 && normal.1 < DESK_CANVAS_H);

        let mut renderer = Renderer::new();
        let kb = KeyboardState::default();
        let pose = Pose {
            desk_sub: DeskSubPose::ListeningMusic { beat_phase: 0.6 },
            nudge_pulse: 0.9,
            ..Pose::default()
        };
        for flip in [false, true] {
            let opts = DeskRenderOpts {
                desk_flip_horizontal: flip,
                ..DeskRenderOpts::default()
            };
            let plain = renderer
                .render_desk(
                    &pose,
                    &kb,
                    SkinId::Black,
                    true,
                    BubbleKind::None,
                    0.0,
                    1.0,
                    &opts,
                )
                .expect("render plain")
                .data()
                .to_vec();
            let with_drop = renderer
                .render_desk(
                    &pose,
                    &kb,
                    SkinId::Black,
                    true,
                    BubbleKind::WaterDrop,
                    0.35,
                    1.0,
                    &opts,
                )
                .expect("render waterdrop")
                .data()
                .to_vec();
            assert_eq!(with_drop.len(), 360 * 320 * 4);
            assert_ne!(plain, with_drop);
        }

        let opts = DeskRenderOpts::default();
        let key_music = DeskVisualKey::from_state(
            (0, 0),
            255,
            1.0,
            true,
            &pose,
            SkinId::Black,
            BubbleKind::MusicNote,
            0.35,
            &opts,
            true,
        );
        let key_drop = DeskVisualKey::from_state(
            (0, 0),
            255,
            1.0,
            true,
            &pose,
            SkinId::Black,
            BubbleKind::WaterDrop,
            0.35,
            &opts,
            true,
        );
        assert_ne!(key_music, key_drop);
    }

    #[test]
    fn palette_for_skin_matches_master_colors_and_updates_atlas_cache() {
        let skins = [
            SkinId::Black,
            SkinId::Orange,
            SkinId::White,
            SkinId::Grey,
            SkinId::Tuxedo,
            SkinId::Siamese,
            SkinId::Calico,
        ];
        for sk in skins {
            let pal = palette_for_skin(sk, None);
            assert_eq!(pal.as_rgb_array().len(), 7);
            let swapped_outline = sprites::swap_cat_pixel([14, 15, 20, 255], sk, None);
            assert_eq!(
                [swapped_outline[0], swapped_outline[1], swapped_outline[2]],
                pal.outline
            );
            let swapped_eye = sprites::swap_cat_pixel([244, 188, 68, 255], sk, None);
            assert_eq!(
                [swapped_eye[0], swapped_eye[1], swapped_eye[2]],
                pal.eye_bright
            );
        }

        let mut custom = palette_for_skin(SkinId::Black, None);
        let mut cache = SkinnedAtlasCache::new();
        cache.ensure(SkinId::Black, Some(&custom), KeyboardTheme::Dark);
        let before = cache.desk_premul().to_vec();
        custom.set_color_at(2, [250, 40, 120]);
        cache.ensure(SkinId::Black, Some(&custom), KeyboardTheme::Dark);
        assert_ne!(before, cache.desk_premul());
    }

    #[test]
    fn frame_pack_png_decode_scale_bomb_and_template_tests() {
        // Valid 2x2 RGBA PNG -> scales cleanly to 150x120
        let small_rgba = [
            255u8, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 128,
        ];
        let small_png = encode_rgba_png(&small_rgba, 2, 2).expect("encode 2x2");
        let norm = decode_and_normalize_png(&small_png, 150, 120).expect("normalize");
        assert_eq!(norm.len(), 150 * 120 * 4);

        // PNG decompression bomb guard: forge IHDR with huge width/height (8000x8000)
        let mut bomb = small_png.clone();
        bomb[16..20].copy_from_slice(&8000u32.to_be_bytes());
        bomb[20..24].copy_from_slice(&8000u32.to_be_bytes());
        assert!(decode_and_normalize_png(&bomb, 150, 120).is_err());
        assert!(decode_and_normalize_png(&[1, 2, 3, 4], 150, 120).is_err());

        // Cut & compose sheet roundtrip (standard 5x3 & smooth 5x4)
        let tpl_desk = generate_template_grid_png(meomeo_core::FramePackMode::Desk, false);
        let (tw, th, trgba) = decode_png_rgba(&tpl_desk).expect("decode desk template");
        assert_eq!(
            (tw, th),
            (DESK_CELL_W * DESK_PACK_COLS, DESK_CELL_H * DESK_PACK_ROWS)
        );
        let tpl_smooth = generate_template_grid_png(meomeo_core::FramePackMode::Desk, true);
        let (sw, sh, _) = decode_png_rgba(&tpl_smooth).expect("decode smooth template");
        assert_eq!(
            (sw, sh),
            (
                DESK_CELL_W * DESK_PACK_COLS,
                DESK_CELL_H * meomeo_core::DESK_PACK_SMOOTH_ROWS
            )
        );
        let cells = cut_sheet_into_cells(
            &trgba,
            tw,
            th,
            DESK_PACK_COLS,
            DESK_PACK_ROWS,
            DESK_CELL_W,
            DESK_CELL_H,
        );
        assert_eq!(cells.len(), 15);
        let recomposed = compose_cells_into_sheet(
            &cells,
            DESK_PACK_COLS,
            DESK_PACK_ROWS,
            DESK_CELL_W,
            DESK_CELL_H,
        );
        assert_eq!(recomposed, trgba);
    }

    #[test]
    fn frame_pack_independent_fallback_and_accessory_layers() {
        let mut cell_main = vec![0u8; (DESK_CELL_W * DESK_CELL_H * 4) as usize];
        // Paint solid red pixel at (20, 20)
        let p_idx = ((20 * DESK_CELL_W + 20) * 4) as usize;
        cell_main[p_idx..p_idx + 4].copy_from_slice(&[220, 40, 40, 255]);
        let mut cells = vec![vec![0u8; cell_main.len()]; 15];
        cells[0] = cell_main;
        let sheet = compose_cells_into_sheet(
            &cells,
            DESK_PACK_COLS,
            DESK_PACK_ROWS,
            DESK_CELL_W,
            DESK_CELL_H,
        );
        let desk_layer = premultiply_layer(
            &sheet,
            DESK_CELL_W * DESK_PACK_COLS,
            DESK_CELL_H * DESK_PACK_ROWS,
        );

        let mut acc_rgba = vec![0u8; (DESK_CELL_W * DESK_CELL_H * 4) as usize];
        let a_idx = ((25 * DESK_CELL_W + 25) * 4) as usize;
        acc_rgba[a_idx..a_idx + 4].copy_from_slice(&[40, 200, 240, 255]);
        let acc_layer = premultiply_layer(&acc_rgba, DESK_CELL_W, DESK_CELL_H);

        let mut renderer = Renderer::new();
        // Pack with ONLY desk (no roam -> roam falls back to built-in)
        renderer.set_frame_pack(Some(LoadedFramePack {
            id: "test".to_string(),
            desk: Some(desk_layer.clone()),
            has_desk_away: false,
            desk_smooth: false,
            roam: None,
            desk_accessories: vec![],
            roam_accessories: vec![],
            state_hash: 1,
        }));

        let pose = Pose::default();
        let kb = KeyboardState::default();
        let opts = DeskRenderOpts {
            frame_pack_hash: 1,
            ..DeskRenderOpts::default()
        };
        let without_acc = renderer
            .render_desk(
                &pose,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &opts,
            )
            .expect("desk without acc")
            .data()
            .to_vec();

        // Check keyboard pixel (at native x=50,y=90 -> canvas x=30+100=130,y=64+180=244) is transparent (built-in desk skipped!)
        let kb_px_off = ((244 * 360 + 130) * 4) as usize;
        assert_eq!(without_acc[kb_px_off + 3], 0);

        // Roam falls back cleanly to built-in sprite
        let roam_fb = renderer
            .render_roam(
                &pose,
                SkinId::Black,
                None,
                HeadAccessory::None,
                BubbleKind::None,
                0.0,
                1.0,
            )
            .expect("roam fallback");
        assert!(roam_fb.data().as_chunks::<4>().0.iter().any(|px| px[3] > 0));

        // Now enable custom accessory layer
        renderer.set_frame_pack(Some(LoadedFramePack {
            id: "test".to_string(),
            desk: Some(desk_layer),
            has_desk_away: false,
            desk_smooth: false,
            roam: None,
            desk_accessories: vec![acc_layer],
            roam_accessories: vec![],
            state_hash: 2,
        }));
        let with_acc = renderer
            .render_desk(
                &pose,
                &kb,
                SkinId::Black,
                true,
                BubbleKind::None,
                0.0,
                1.0,
                &DeskRenderOpts {
                    frame_pack_hash: 2,
                    ..opts
                },
            )
            .expect("desk with acc")
            .data()
            .to_vec();
        assert_ne!(without_acc, with_acc);
    }

    #[test]
    fn frame_pack_smooth_5x4_uses_intermediate_cells_and_falls_back() {
        let cell_len = (DESK_CELL_W * DESK_CELL_H * 4) as usize;
        let mut cells = vec![vec![0u8; cell_len]; 20];
        let paint_cell = |buf: &mut [u8], rgb: [u8; 3]| {
            let off = ((10 * DESK_CELL_W + 10) * 4) as usize;
            buf[off..off + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        };
        paint_cell(&mut cells[0], [200, 200, 200]); // 00 IDLE
        paint_cell(&mut cells[2], [200, 50, 50]); // 02 L-PAW
        paint_cell(&mut cells[15], [50, 200, 50]); // 15 HALF-BLINK
        paint_cell(&mut cells[16], [50, 50, 200]); // 16 L-MID
        paint_cell(&mut cells[19], [200, 200, 50]); // 19 MUSIC-MID
        let sheet = compose_cells_into_sheet(
            &cells,
            DESK_PACK_COLS,
            meomeo_core::DESK_PACK_SMOOTH_ROWS,
            DESK_CELL_W,
            DESK_CELL_H,
        );
        let layer = premultiply_layer(
            &sheet,
            DESK_CELL_W * DESK_PACK_COLS,
            DESK_CELL_H * meomeo_core::DESK_PACK_SMOOTH_ROWS,
        );

        let mut pose = Pose {
            eye_open: 0.5,
            ..Pose::default()
        };
        assert_eq!(
            frame_pack::desk_pack_cell_for_pose(&pose, &layer, false),
            (0, 0)
        );
        assert_eq!(
            frame_pack::desk_pack_cell_for_pose(&pose, &layer, true),
            (0, 3)
        );

        pose.eye_open = 1.0;
        pose.left_paw_mode = LeftPawMode::Mid;
        assert_eq!(
            frame_pack::desk_pack_cell_for_pose(&pose, &layer, true),
            (1, 3)
        );

        // Missing smooth cell 17 R-MID falls back cleanly to 03 R-PAW (or 00 if empty)
        pose.left_paw_mode = LeftPawMode::Raised;
        pose.right_paw_mode = RightPawMode::Mid;
        assert_eq!(
            frame_pack::desk_pack_cell_for_pose(&pose, &layer, true),
            (0, 0)
        );

        pose.right_paw_mode = RightPawMode::Raised;
        pose.desk_sub = DeskSubPose::ListeningMusic { beat_phase: 0.0 };
        assert_eq!(
            frame_pack::desk_pack_cell_for_pose(&pose, &layer, true),
            (4, 3)
        );
    }
}
