pub mod chart;
pub mod font;
pub mod frame_pack;
pub mod props;
pub mod sprites;

use meomeo_core::brain::{DESK_CANVAS_H, DESK_CANVAS_W, ROAM_CANVAS_H, ROAM_CANVAS_W};
use meomeo_core::pose::{DeskSubPose, Facing, LeftPawMode, RightPawMode, RoamSubPose, ViewMode};
use meomeo_core::{
    BubbleKind, CustomPalette, DeskProp, HeadAccessory, KeyPopup, KeyboardState, KeyboardTheme,
    PackTypingPose, PomodoroHud, PomodoroPhase, Pose, RgbLedMode, SkinId, DESK_PACK_AWAY_CELL,
    DESK_PACK_COLS, ROAM_PACK_COLS, ROAM_PACK_ROWS,
};
use tiny_skia::{Color, Paint, Pixmap, Transform};

pub use chart::{
    render_pomodoro_chart_bgra, render_pomodoro_chart_bgra_with_layout, PomodoroBarSlot,
    PomodoroChartLayout,
};
pub use frame_pack::{
    cell_has_visible_pixels, compose_cells_into_sheet, cut_sheet_into_cells,
    decode_and_normalize_png, decode_png_rgba, decode_png_rgba_typed, detect_pack_source_scale,
    encode_rgba_png, generate_template_grid_png, premultiply_layer, scale_rgba_nearest,
    FramePackImportError, LoadedFrameLayer, LoadedFramePack, MAX_FRAME_PNG_BYTES,
};
use props::{draw_bubble, rounded_rect_path};
use sprites::{
    blit_roam_cell_with_accessory, composite_premul_cell_onto, copy_premul_cell_onto, desk_sheet,
    draw_dynamic_desk_eyes, draw_morning_stretch_desk_eyes, draw_petting_desk_eyes,
    draw_pixel_ground_shadow, draw_relaxed_music_eyes, draw_turbo_desk_overlay,
    draw_yawn_desk_overlay, keyboard_off_strip_color, roam_sheet, DESK_CELL_H, DESK_CELL_W,
    DESK_ZOOM, ROAM_CELL_H, ROAM_CELL_W, ROAM_ZOOM,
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
    pub pack_typing: u8,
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
        let pack_typing = match pose.pack_typing {
            PackTypingPose::Auto => 0,
            PackTypingPose::Left => 1,
            PackTypingPose::Right => 2,
            PackTypingPose::Both => 3,
            PackTypingPose::Rebound => 4,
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
            pack_typing,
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

fn acquire_canvas_keep(slot: &mut Option<Pixmap>, w: u32, h: u32) -> Option<&mut Pixmap> {
    if slot
        .as_ref()
        .is_none_or(|pm| pm.width() != w || pm.height() != h)
    {
        *slot = Pixmap::new(w, h);
    }
    slot.as_mut()
}

/// Zeros only the four strips outside `[x0..x1, y0..y1]` on `pixmap`.
fn clear_canvas_margins(pixmap: &mut Pixmap, x0: u32, y0: u32, x1: u32, y1: u32) {
    let w = pixmap.width() as usize;
    let h = pixmap.height() as usize;
    let x0 = (x0 as usize).min(w);
    let x1 = (x1 as usize).min(w);
    let y0 = (y0 as usize).min(h);
    let y1 = (y1 as usize).min(h);
    if x0 >= x1 || y0 >= y1 {
        pixmap.data_mut().fill(0);
        return;
    }
    let row_bytes = w * 4;
    let data = pixmap.data_mut();
    data[..y0 * row_bytes].fill(0);
    data[y1 * row_bytes..h * row_bytes].fill(0);
    let left_end = x0 * 4;
    let right_start = x1 * 4;
    if left_end > 0 || right_start < row_bytes {
        for y in y0..y1 {
            let base = y * row_bytes;
            if left_end > 0 {
                data[base..base + left_end].fill(0);
            }
            if right_start < row_bytes {
                data[base + right_start..base + row_bytes].fill(0);
            }
        }
    }
}

/// Blits the desk native buffer onto `slot`, skipping interior clears on Nearest paths.
fn blit_desk_native<'a>(
    slot: &'a mut Option<Pixmap>,
    w: u32,
    h: u32,
    native: &Pixmap,
    pixel_scale: f32,
    zoom: f32,
    quality: tiny_skia::FilterQuality,
) -> Option<&'a mut Pixmap> {
    let total_scale = pixel_scale * zoom;
    let scale_int = total_scale.round();
    let dx_f = 30.0 * pixel_scale;
    let dy_f = 64.0 * pixel_scale;
    let dx_i = dx_f.round();
    let dy_i = dy_f.round();
    let is_exact_int = quality == tiny_skia::FilterQuality::Nearest
        && (total_scale - scale_int).abs() < 1e-4
        && scale_int >= 1.0
        && (dx_f - dx_i).abs() < 1e-4
        && (dy_f - dy_i).abs() < 1e-4
        && dx_i >= 0.0
        && dy_i >= 0.0;

    if is_exact_int {
        let s = scale_int as u32;
        let dx = dx_i as u32;
        let dy = dy_i as u32;
        let sw = native.width();
        let sh = native.height();
        let x1 = dx.saturating_add(sw.saturating_mul(s));
        let y1 = dy.saturating_add(sh.saturating_mul(s));
        if x1 <= w && y1 <= h {
            let pixmap = acquire_canvas_keep(slot, w, h)?;
            clear_canvas_margins(pixmap, dx, dy, x1, y1);
            let dst_stride = (w as usize) * 4;
            let src_stride = (sw as usize) * 4;
            let s_usize = s as usize;
            let dst_x_off = (dx as usize) * 4;
            let span_bytes = (sw as usize) * s_usize * 4;
            let src_data = native.data();
            let dst_data = pixmap.data_mut();
            for sy in 0..sh as usize {
                let srow = &src_data[sy * src_stride..(sy + 1) * src_stride];
                let dy0 = (dy as usize) + sy * s_usize;
                let first_start = dy0 * dst_stride + dst_x_off;
                if s_usize == 1 {
                    dst_data[first_start..first_start + src_stride].copy_from_slice(srow);
                } else {
                    let first_row = &mut dst_data[first_start..first_start + span_bytes];
                    let (dst_px, _) = first_row.as_chunks_mut::<4>();
                    let (src_px, _) = srow.as_chunks::<4>();
                    if s_usize == 2 {
                        for (i, &px) in src_px.iter().enumerate() {
                            dst_px[i * 2] = px;
                            dst_px[i * 2 + 1] = px;
                        }
                    } else {
                        for (i, &px) in src_px.iter().enumerate() {
                            dst_px[i * s_usize..(i + 1) * s_usize].fill(px);
                        }
                    }
                    for ry in 1..s_usize {
                        let dst_start = (dy0 + ry) * dst_stride + dst_x_off;
                        dst_data.copy_within(first_start..first_start + span_bytes, dst_start);
                    }
                }
            }
            return Some(pixmap);
        }
    }

    let tf = Transform::from_scale(pixel_scale, pixel_scale);
    let draw_tf = tf.pre_translate(30.0, 64.0).pre_scale(zoom, zoom);
    if quality == tiny_skia::FilterQuality::Nearest {
        let x0 = (30.0 * pixel_scale).ceil().max(0.0) as u32;
        let y0 = (64.0 * pixel_scale).ceil().max(0.0) as u32;
        let x1 = ((30.0 + native.width() as f32 * zoom) * pixel_scale)
            .floor()
            .max(0.0) as u32;
        let y1 = ((64.0 + native.height() as f32 * zoom) * pixel_scale)
            .floor()
            .max(0.0) as u32;
        let pixmap = acquire_canvas_keep(slot, w, h)?;
        clear_canvas_margins(pixmap, x0, y0, x1, y1);
        let paint = tiny_skia::PixmapPaint {
            quality,
            blend_mode: tiny_skia::BlendMode::Source,
            ..Default::default()
        };
        pixmap.draw_pixmap(0, 0, native.as_ref(), &paint, draw_tf, None);
        Some(pixmap)
    } else {
        let pixmap = acquire_canvas(slot, w, h)?;
        let paint = tiny_skia::PixmapPaint {
            quality,
            ..Default::default()
        };
        pixmap.draw_pixmap(0, 0, native.as_ref(), &paint, draw_tf, None);
        Some(pixmap)
    }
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
    desk_pack_hd: Option<Pixmap>,
    desk_canvas: Option<Pixmap>,
    roam_cell: Pixmap,
    roam_pack_hd: Option<Pixmap>,
    roam_canvas: Option<Pixmap>,
}

#[allow(clippy::too_many_arguments)]
fn composite_pack_accessory(
    dst: &mut Pixmap,
    acc: &LoadedFrameLayer,
    base_cw: u32,
    base_ch: u32,
    cols: u32,
    col: u32,
    row: u32,
    target_rows: u32,
    dst_cw: u32,
    dst_ch: u32,
    scale: u32,
) {
    let acc_scale = if (acc.width == base_cw * cols * scale && acc.height >= base_ch * scale)
        || (acc.width == base_cw * scale && acc.height == base_ch * scale)
    {
        scale
    } else {
        1
    };
    let acc_cw = base_cw * acc_scale;
    let acc_ch = base_ch * acc_scale;
    let is_sheet = acc.width >= acc_cw * cols && acc.height >= acc_ch * target_rows;
    let (ac, ar) = if is_sheet { (col, row) } else { (0, 0) };
    if acc_cw == dst_cw && acc_ch == dst_ch {
        composite_premul_cell_onto(
            dst,
            &acc.premul_rgba,
            acc.width,
            ac,
            ar,
            dst_cw,
            dst_ch,
            0,
            0,
            false,
            None,
        );
    } else if let Some(mut cell_pm) = Pixmap::new(acc_cw, acc_ch) {
        composite_premul_cell_onto(
            &mut cell_pm,
            &acc.premul_rgba,
            acc.width,
            ac,
            ar,
            acc_cw,
            acc_ch,
            0,
            0,
            false,
            None,
        );
        let scaled = scale_rgba_nearest(cell_pm.data(), acc_cw, acc_ch, dst_cw, dst_ch);
        composite_premul_cell_onto(
            dst, &scaled, dst_cw, 0, 0, dst_cw, dst_ch, 0, 0, false, None,
        );
    }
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
            desk_pack_hd: None,
            desk_canvas: None,
            roam_cell: Pixmap::new(ROAM_CELL_W, ROAM_CELL_H).expect("roam cell pixmap"),
            roam_pack_hd: None,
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
                let s = frame_pack::pack_layer_scale(
                    desk_layer.width,
                    desk_layer.height,
                    DESK_PACK_COLS,
                    &[
                        meomeo_core::DESK_PACK_SMOOTH_ROWS,
                        meomeo_core::DESK_PACK_ROWS,
                    ],
                    DESK_CELL_W,
                    DESK_CELL_H,
                );
                let cw = DESK_CELL_W * s;
                let ch = DESK_CELL_H * s;
                let native: &mut Pixmap = if s > 1 {
                    acquire_canvas_keep(&mut self.desk_pack_hd, cw, ch)?
                } else {
                    &mut self.desk_native
                };
                if draw_cat {
                    let (col, row) = frame_pack::desk_pack_cell_for_pose(
                        &effective_pose,
                        desk_layer,
                        pack.desk_smooth,
                    );
                    if !copy_premul_cell_onto(
                        native,
                        &desk_layer.premul_rgba,
                        desk_layer.width,
                        col,
                        row,
                        cw,
                        ch,
                    ) {
                        native.data_mut().fill(0);
                    }
                    for acc in &pack.desk_accessories {
                        composite_pack_accessory(
                            native,
                            acc,
                            DESK_CELL_W,
                            DESK_CELL_H,
                            DESK_PACK_COLS,
                            col,
                            row,
                            row + 1,
                            cw,
                            ch,
                            s,
                        );
                    }
                } else if pack.has_desk_away {
                    let away_col = (DESK_PACK_AWAY_CELL as u32) % DESK_PACK_COLS;
                    let away_row = (DESK_PACK_AWAY_CELL as u32) / DESK_PACK_COLS;
                    if !copy_premul_cell_onto(
                        native,
                        &desk_layer.premul_rgba,
                        desk_layer.width,
                        away_col,
                        away_row,
                        cw,
                        ch,
                    ) {
                        native.data_mut().fill(0);
                    }
                } else {
                    native.data_mut().fill(0);
                }
                if opts.desk_flip_horizontal {
                    flip_rgba_horizontal_in_place(native.data_mut(), cw, ch);
                }

                let quality = if s > 1 && pixel_scale * DESK_ZOOM < s as f32 {
                    tiny_skia::FilterQuality::Bilinear
                } else {
                    tiny_skia::FilterQuality::Nearest
                };
                let zoom = DESK_ZOOM / s as f32;
                let pixmap = blit_desk_native(
                    &mut self.desk_canvas,
                    w,
                    h,
                    native,
                    pixel_scale,
                    zoom,
                    quality,
                )?;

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
            if !flip_body && head_dx == 0 && head_dy == 0 {
                if !copy_premul_cell_onto(
                    native,
                    desk_cat_premul,
                    desk_sheet_w,
                    body_col,
                    body_row,
                    DESK_CELL_W,
                    DESK_CELL_H,
                ) {
                    native.data_mut().fill(0);
                }
            } else {
                native.data_mut().fill(0);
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
            }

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
        } else {
            native.data_mut().fill(0);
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

        // 150x120 at exact 2x zoom -> 300x240 centered on 360x320 at (30, 64)
        let pixmap = blit_desk_native(
            &mut self.desk_canvas,
            w,
            h,
            native,
            pixel_scale,
            DESK_ZOOM,
            tiny_skia::FilterQuality::Nearest,
        )?;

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
                let s = frame_pack::pack_layer_scale(
                    roam_layer.width,
                    roam_layer.height,
                    ROAM_PACK_COLS,
                    &[ROAM_PACK_ROWS],
                    ROAM_CELL_W,
                    ROAM_CELL_H,
                );
                let cw = ROAM_CELL_W * s;
                let ch = ROAM_CELL_H * s;
                if !cell_has_visible_pixels(
                    &roam_layer.premul_rgba,
                    roam_layer.width,
                    col,
                    row,
                    cw,
                    ch,
                ) {
                    if cell_has_visible_pixels(
                        &roam_layer.premul_rgba,
                        roam_layer.width,
                        4,
                        1,
                        cw,
                        ch,
                    ) {
                        col = 4;
                        row = 1;
                    } else {
                        let mut found = None;
                        'scan: for r in 0..ROAM_PACK_ROWS {
                            for c in 0..ROAM_PACK_COLS {
                                if cell_has_visible_pixels(
                                    &roam_layer.premul_rgba,
                                    roam_layer.width,
                                    c,
                                    r,
                                    cw,
                                    ch,
                                ) {
                                    found = Some((c, r));
                                    break 'scan;
                                }
                            }
                        }
                        (col, row) = found.unwrap_or((4, 1));
                    }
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

                let cell_pm: &mut Pixmap = if s > 1 {
                    acquire_canvas_keep(&mut self.roam_pack_hd, cw, ch)?
                } else {
                    &mut self.roam_cell
                };
                if !copy_premul_cell_onto(
                    cell_pm,
                    &roam_layer.premul_rgba,
                    roam_layer.width,
                    col,
                    row,
                    cw,
                    ch,
                ) {
                    cell_pm.data_mut().fill(0);
                }
                for acc in &pack.roam_accessories {
                    composite_pack_accessory(
                        cell_pm,
                        acc,
                        ROAM_CELL_W,
                        ROAM_CELL_H,
                        ROAM_PACK_COLS,
                        col,
                        row,
                        ROAM_PACK_ROWS,
                        cw,
                        ch,
                        s,
                    );
                }
                if flip_x {
                    flip_rgba_horizontal_in_place(cell_pm.data_mut(), cw, ch);
                }
                let quality = if s > 1 && pixel_scale * ROAM_ZOOM < s as f32 {
                    tiny_skia::FilterQuality::Bilinear
                } else {
                    tiny_skia::FilterQuality::Nearest
                };
                let paint = tiny_skia::PixmapPaint {
                    quality,
                    ..Default::default()
                };
                let zoom = ROAM_ZOOM / s as f32;
                let draw_tf = tf.pre_translate(16.0 + dx, 4.0 + dy).pre_scale(zoom, zoom);
                pixmap.draw_pixmap(0, 0, cell_pm.as_ref(), &paint, draw_tf, None);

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
#[path = "../tests/unit/lib.rs"]
mod tests;
