pub mod font;
pub mod props;
pub mod sprites;

use meomeo_core::brain::{DESK_CANVAS_H, DESK_CANVAS_W, ROAM_CANVAS_H, ROAM_CANVAS_W};
use meomeo_core::pose::{DeskSubPose, Facing, LeftPawMode, RightPawMode, RoamSubPose, ViewMode};
use meomeo_core::{
    BubbleKind, CustomPalette, DeskProp, HeadAccessory, KeyPopup, KeyboardState, PomodoroHud,
    PomodoroPhase, Pose, SkinId,
};
use tiny_skia::{Color, Paint, Pixmap, Transform};

use props::{draw_bubble, rounded_rect_path};
use sprites::{
    blit_roam_cell_with_accessory, composite_premul_cell_onto, desk_sheet, draw_dynamic_desk_eyes,
    draw_petting_desk_eyes, draw_pixel_ground_shadow, draw_relaxed_music_eyes,
    draw_turbo_desk_overlay, roam_sheet, DESK_CELL_H, DESK_CELL_W, ROAM_CELL_H, ROAM_CELL_W,
};
pub use sprites::{
    desk_prop_meta, head_accessory_meta, AccessoryLayer, DeskPropMeta, HeadAccessoryMeta,
    SkinnedAtlasCache,
};

#[derive(Debug, Clone)]
pub struct DeskRenderOpts {
    pub show_key_popups: bool,
    pub show_kpm_badge: bool,
    pub kpm: u32,
    pub rgb_phase: f32,
    pub rgb_pulse: bool,
    pub head_accessory: HeadAccessory,
    pub desk_prop: DeskProp,
    pub custom_palette: Option<CustomPalette>,
    pub pomodoro_hud: Option<PomodoroHud>,
}

impl Default for DeskRenderOpts {
    fn default() -> Self {
        Self {
            show_key_popups: true,
            show_kpm_badge: false,
            kpm: 0,
            rgb_phase: 0.0,
            rgb_pulse: true,
            head_accessory: HeadAccessory::None,
            desk_prop: DeskProp::None,
            custom_palette: None,
            pomodoro_hud: None,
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
            desk_native: Pixmap::new(DESK_CELL_W, DESK_CELL_H).expect("desk native pixmap"),
            desk_canvas: None,
            roam_cell: Pixmap::new(ROAM_CELL_W, ROAM_CELL_H).expect("roam cell pixmap"),
            roam_canvas: None,
        }
    }

    pub fn invalidate_atlas_cache(&mut self) {
        self.atlas_cache.invalidate();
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
        self.atlas_cache.ensure(skin, opts.custom_palette.as_ref());

        let tf = Transform::from_scale(pixel_scale, pixel_scale);
        let custom_pal = opts.custom_palette.as_ref();
        let desk_sheet = desk_sheet();
        let desk_sheet_w = desk_sheet.width;
        let desk_cat_premul = self.atlas_cache.desk_premul();
        let desk_raw_premul = &desk_sheet.premul_rgba;

        let native = &mut self.desk_native;
        native.data_mut().fill(0);

        if draw_cat {
            let is_petted = pose.petted_intensity > 0.35;
            let (mut body_col, body_row, flip_body, hunting, head_dx, head_dy, is_music) =
                match pose.desk_sub {
                    DeskSubPose::Hunting(facing) => {
                        (3, 0, facing == Facing::Left, true, 0, 0, false)
                    }
                    DeskSubPose::Dozing => (2, 0, false, false, 0, 0, false),
                    DeskSubPose::ListeningMusic { beat_phase } => {
                        let (dx, dy) = listening_head_offset(
                            beat_phase,
                            pose.audio_energy,
                            pose.audio_beat_pulse,
                        );
                        (1, 0, false, false, dx, dy, true)
                    }
                    DeskSubPose::Typing | DeskSubPose::Idle => {
                        let row_col = if pose.eye_open < 0.25 { (2, 0) } else { (1, 0) };
                        (row_col.0, row_col.1, false, false, 0, 0, false)
                    }
                };
            if is_petted && body_col == 2 {
                body_col = 1;
            }

            // Layer 1: Cat body + head (bobbing with beat in ListeningMusic; masked cleanly below y=45)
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
                Some(50),
            );

            // Layer 2: Eyes + optional LED headphones overlay + Turbo Typing overlay
            if is_music {
                if is_petted {
                    draw_petting_desk_eyes(native, head_dx, head_dy, pose.petted_intensity);
                } else {
                    draw_relaxed_music_eyes(native, skin, custom_pal, head_dx, head_dy);
                }
                composite_premul_cell_onto(
                    native,
                    desk_raw_premul,
                    desk_sheet_w,
                    3,
                    2,
                    DESK_CELL_W,
                    DESK_CELL_H,
                    head_dx,
                    head_dy,
                    false,
                    None,
                );
                if pose.audio_beat_pulse > 0.01 {
                    boost_headphone_leds(native, pose.audio_beat_pulse);
                }
            } else if is_petted {
                draw_petting_desk_eyes(native, head_dx, head_dy, pose.petted_intensity);
            } else if pose.eye_open >= 0.25 && !matches!(pose.desk_sub, DeskSubPose::Dozing) {
                draw_dynamic_desk_eyes(native, skin, custom_pal, pose.gaze, hunting, flip_body);
            }

            if pose.turbo_typing && !is_music {
                draw_turbo_desk_overlay(native, pose.turbo_phase, !is_petted);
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
                        Some(50),
                    );
                }
            }
        }

        // Layer 3: Desk edge + large horizontal RGB keyboard (drawn after body so y>=45 cleanly masks bobbing)
        composite_premul_cell_onto(
            native,
            desk_raw_premul,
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
        if opts.rgb_pulse {
            animate_keyboard_rgb_strip(
                native,
                opts.rgb_phase,
                pose.audio_beat_pulse,
                pose.turbo_typing,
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
            // Layer 4: Viewer-left paw (raised with toe beans or slapping outer/inner left keys)
            let (l_col, l_row) = match pose.left_paw_mode {
                LeftPawMode::Raised => (2, 1),
                LeftPawMode::SlapOuter => (3, 1),
                LeftPawMode::SlapInner => (3, 3),
            };
            composite_premul_cell_onto(
                native,
                desk_cat_premul,
                desk_sheet_w,
                l_col,
                l_row,
                DESK_CELL_W,
                DESK_CELL_H,
                0,
                0,
                false,
                None,
            );

            // Layer 5: Viewer-right paw (raised with toe beans or slapping inner/outer right keys)
            let (r_col, r_row) = match pose.right_paw_mode {
                RightPawMode::Raised => (0, 2),
                RightPawMode::SlapInner => (1, 2),
                RightPawMode::SlapOuter => (2, 2),
            };
            composite_premul_cell_onto(
                native,
                desk_cat_premul,
                desk_sheet_w,
                r_col,
                r_row,
                DESK_CELL_W,
                DESK_CELL_H,
                0,
                0,
                false,
                None,
            );
        }

        let pixmap = acquire_canvas(&mut self.desk_canvas, w, h)?;

        // 100x80 at exact 3x zoom -> 300x240 centered on 360x320 at (30, 64)
        let paint = tiny_skia::PixmapPaint {
            quality: tiny_skia::FilterQuality::Nearest,
            ..Default::default()
        };
        let draw_tf = tf.pre_translate(30.0, 64.0).pre_scale(3.0, 3.0);
        pixmap.draw_pixmap(0, 0, native.as_ref(), &paint, draw_tf, None);

        if draw_cat {
            if opts.show_key_popups {
                draw_desk_key_popups(pixmap, popups, tf);
            }
            let bubble_anchor = if matches!(bubble, BubbleKind::MusicNote) {
                (242.0, 78.0)
            } else {
                (246.0, 94.0)
            };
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
        self.atlas_cache.ensure(skin, custom_palette);

        let roam_sheet_w = roam_sheet().width;
        let roam_premul = self.atlas_cache.roam_premul();
        let pixmap = acquire_canvas(&mut self.roam_canvas, w, h)?;
        let tf = Transform::from_scale(pixel_scale, pixel_scale);

        let flip_x = matches!(pose.view, ViewMode::Side(Facing::Left));

        // 5x2 grid:
        // Row 0: Walk0(0,0), Walk1(1,0), Walk2(2,0), Walk3(3,0), Sit(4,0)
        // Row 1: Loaf(0,1), Groom0(1,1), Groom1(2,1), Sleep(3,1), Dragged(4,1)
        let (col, row) = match pose.roam_sub {
            RoamSubPose::Walk => {
                let idx = ((pose.walk_phase / std::f32::consts::FRAC_PI_2).floor() as i32)
                    .rem_euclid(4) as u32;
                (idx, 0)
            }
            RoamSubPose::Jump => (2, 0),
            RoamSubPose::Pounce => {
                if pose.pounce_arc <= 0.02 {
                    (0, 1)
                } else {
                    (2, 0)
                }
            }
            RoamSubPose::Sit => (4, 0),
            RoamSubPose::Loaf => (0, 1),
            RoamSubPose::Groom => {
                let idx = ((pose.groom_phase / 1.8).floor() as i32).rem_euclid(2) as u32;
                (1 + idx, 1)
            }
            RoamSubPose::Sleep => (3, 1),
            RoamSubPose::Dragged => (4, 1),
        };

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

        // 56x64 at exact 3x zoom -> 168x192 centered on 200x200 at (16, 4)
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
            3.0,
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
    let h = native.height().min(45);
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

fn animate_keyboard_rgb_strip(native: &mut Pixmap, phase: f32, beat_pulse: f32, turbo: bool) {
    const CYCLE: [[u8; 3]; 4] = [
        [72, 212, 248], // Cyan
        [92, 224, 136], // Green
        [244, 212, 84], // Yellow
        [232, 92, 208], // Magenta
    ];
    let w = native.width();
    let h = native.height();
    let y = 73u32;
    if y >= h || w <= 87 {
        return;
    }
    let turbo_mult = if turbo { 1.18 } else { 1.0 };
    let pulse_mult = (1.0 + 0.22 * beat_pulse.clamp(0.0, 1.0)) * turbo_mult;
    let data = native.data_mut();
    for x in 14u32..87u32 {
        let t = ((x - 14) as f32 / 14.0 + phase).rem_euclid(4.0);
        let idx0 = t.floor() as usize % 4;
        let idx1 = (idx0 + 1) % 4;
        let frac = t - t.floor();
        let c0 = CYCLE[idx0];
        let c1 = CYCLE[idx1];
        let r = ((c0[0] as f32 + (c1[0] as f32 - c0[0] as f32) * frac) * pulse_mult)
            .round()
            .min(255.0) as u8;
        let g = ((c0[1] as f32 + (c1[1] as f32 - c0[1] as f32) * frac) * pulse_mult)
            .round()
            .min(255.0) as u8;
        let b = ((c0[2] as f32 + (c1[2] as f32 - c0[2] as f32) * frac) * pulse_mult)
            .round()
            .min(255.0) as u8;
        let off = ((y * w + x) * 4) as usize;
        data[off] = r;
        data[off + 1] = g;
        data[off + 2] = b;
        data[off + 3] = 255;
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

fn draw_desk_key_popups(pixmap: &mut Pixmap, popups: &[KeyPopup], tf: Transform) {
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
        let raw_px = 172.0 + ((pop.x - 103.0) / 184.0).clamp(0.0, 1.0) * 144.0;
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
    fn desk_paw_sprites_are_exact_mirror_images_across_x50() {
        let sheet = desk_sheet();
        for ((l_col, l_row), (r_col, r_row), label) in [
            ((2, 1), (0, 2), "raised"),
            ((3, 1), (2, 2), "slap_outer"),
            ((3, 3), (1, 2), "slap_inner"),
        ] {
            let l_ox = l_col * DESK_CELL_W;
            let l_oy = l_row * DESK_CELL_H;
            let r_ox = r_col * DESK_CELL_W;
            let r_oy = r_row * DESK_CELL_H;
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
}
