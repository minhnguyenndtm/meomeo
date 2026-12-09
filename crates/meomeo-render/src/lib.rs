pub mod font;
pub mod props;
pub mod sprites;

use meomeo_core::brain::{DESK_CANVAS_H, DESK_CANVAS_W, ROAM_CANVAS_H, ROAM_CANVAS_W};
use meomeo_core::pose::{DeskSubPose, Facing, LeftPawMode, RightPawMode, RoamSubPose, ViewMode};
use meomeo_core::{
    BubbleKind, CustomPalette, DeskProp, HeadAccessory, KeyboardState, Pose, SkinId,
};
use tiny_skia::{Color, Paint, Pixmap, Transform};

use props::{draw_bubble, rounded_rect_path};
use sprites::{
    blit_cell_nearest, composite_cell_onto, desk_sheet, draw_dynamic_desk_eyes,
    draw_pixel_ground_shadow, draw_relaxed_music_eyes, roam_sheet, DESK_CELL_H, DESK_CELL_W,
    ROAM_CELL_H, ROAM_CELL_W,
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
    pub pomodoro_bar: Option<(f32, bool, String)>,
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
            pomodoro_bar: None,
        }
    }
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
    let (w, h) = checked_canvas_dims(DESK_CANVAS_W, DESK_CANVAS_H, pixel_scale)?;
    let mut pixmap = Pixmap::new(w, h)?;
    let tf = Transform::from_scale(pixel_scale, pixel_scale);

    let mut native = Pixmap::new(DESK_CELL_W, DESK_CELL_H)?;
    let sheet = desk_sheet();

    let custom_pal = opts.custom_palette.as_ref();

    if draw_cat {
        let (body_col, body_row, flip_body, hunting, head_dx, head_dy, is_music) =
            match pose.desk_sub {
                DeskSubPose::Hunting(facing) => (3, 0, facing == Facing::Left, true, 0, 0, false),
                DeskSubPose::Dozing => (2, 0, false, false, 0, 0, false),
                DeskSubPose::ListeningMusic { beat_phase } => {
                    let s = beat_phase.sin();
                    let dy = if s > 0.25 {
                        1
                    } else if s < -0.65 {
                        -1
                    } else {
                        0
                    };
                    let dx = ((beat_phase * 0.5).sin() * 1.1).round().clamp(-1.0, 1.0) as i32;
                    (1, 0, false, false, dx, dy, true)
                }
                DeskSubPose::Typing | DeskSubPose::Idle => {
                    let row_col = if pose.eye_open < 0.25 { (2, 0) } else { (1, 0) };
                    (row_col.0, row_col.1, false, false, 0, 0, false)
                }
            };

        // Layer 1: Cat body + head (bobbing with beat in ListeningMusic; masked cleanly below y=45)
        composite_cell_onto(
            &mut native,
            sheet,
            body_col,
            body_row,
            DESK_CELL_W,
            DESK_CELL_H,
            head_dx,
            head_dy,
            flip_body,
            Some(50),
            skin,
            custom_pal,
        );

        // Layer 2: Eyes + optional LED headphones overlay
        if is_music {
            draw_relaxed_music_eyes(&mut native, skin, custom_pal, head_dx, head_dy);
            composite_cell_onto(
                &mut native,
                sheet,
                3,
                2,
                DESK_CELL_W,
                DESK_CELL_H,
                head_dx,
                head_dy,
                false,
                None,
                SkinId::Black,
                None,
            );
        } else if pose.eye_open >= 0.25 && !matches!(pose.desk_sub, DeskSubPose::Dozing) {
            draw_dynamic_desk_eyes(&mut native, skin, custom_pal, pose.gaze, hunting, flip_body);
        }

        // Optional head accessory layer (beanie skipped while wearing headphones)
        let acc_cell = match opts.head_accessory {
            HeadAccessory::None => None,
            HeadAccessory::Glasses => Some((0, 1)),
            HeadAccessory::Bow => Some((1, 1)),
            HeadAccessory::Beanie if !is_music => Some((0, 3)),
            HeadAccessory::Beanie => None,
        };
        if let Some((ac, ar)) = acc_cell {
            composite_cell_onto(
                &mut native,
                sheet,
                ac,
                ar,
                DESK_CELL_W,
                DESK_CELL_H,
                head_dx,
                head_dy,
                flip_body,
                Some(50),
                SkinId::Black,
                None,
            );
        }
    }

    // Layer 3: Desk edge + large horizontal RGB keyboard (drawn after body so y>=45 cleanly masks bobbing)
    composite_cell_onto(
        &mut native,
        sheet,
        0,
        0,
        DESK_CELL_W,
        DESK_CELL_H,
        0,
        0,
        false,
        None,
        SkinId::Black,
        None,
    );
    if opts.rgb_pulse {
        animate_keyboard_rgb_strip(&mut native, opts.rgb_phase);
    }
    let prop_cell = match opts.desk_prop {
        DeskProp::None => None,
        DeskProp::CoffeeMug => Some((1, 3)),
        DeskProp::MiniPlant => Some((2, 3)),
    };
    if let Some((pc, pr)) = prop_cell {
        composite_cell_onto(
            &mut native,
            sheet,
            pc,
            pr,
            DESK_CELL_W,
            DESK_CELL_H,
            0,
            0,
            false,
            None,
            SkinId::Black,
            None,
        );
    }

    if draw_cat {
        // Layer 4: Viewer-left paw (raised with toe beans or slapping left half of keyboard)
        let (l_col, l_row) = match pose.left_paw_mode {
            LeftPawMode::Raised => (2, 1),
            LeftPawMode::SlapKeyboard => (3, 1),
        };
        composite_cell_onto(
            &mut native,
            sheet,
            l_col,
            l_row,
            DESK_CELL_W,
            DESK_CELL_H,
            0,
            0,
            false,
            None,
            skin,
            custom_pal,
        );

        // Layer 5: Viewer-right paw (raised with toe beans or slapping keyboard)
        let (r_col, r_row) = match pose.right_paw_mode {
            RightPawMode::Raised => (0, 2),
            RightPawMode::SlapKeyboardLeft => (1, 2),
            RightPawMode::SlapKeyboardRight => (2, 2),
        };
        composite_cell_onto(
            &mut native,
            sheet,
            r_col,
            r_row,
            DESK_CELL_W,
            DESK_CELL_H,
            0,
            0,
            false,
            None,
            skin,
            custom_pal,
        );
    }

    // 100x80 at exact 3x zoom -> 300x240 centered on 360x320 at (30, 64)
    let paint = tiny_skia::PixmapPaint {
        quality: tiny_skia::FilterQuality::Nearest,
        ..Default::default()
    };
    let draw_tf = tf.pre_translate(30.0, 64.0).pre_scale(3.0, 3.0);
    pixmap.draw_pixmap(0, 0, native.as_ref(), &paint, draw_tf, None);

    if draw_cat {
        if opts.show_key_popups {
            draw_desk_key_popups(&mut pixmap, kb, tf);
        }
        let bubble_anchor = if matches!(bubble, BubbleKind::MusicNote) {
            (242.0, 78.0)
        } else {
            (246.0, 94.0)
        };
        draw_bubble(&mut pixmap, bubble, bubble_phase, bubble_anchor, tf);
    }
    if opts.show_kpm_badge {
        draw_kpm_badge(&mut pixmap, opts.kpm, tf);
    }
    if let Some((progress, is_break, ref label)) = opts.pomodoro_bar {
        draw_pomodoro_bar(&mut pixmap, progress, is_break, label, tf);
    }

    Some(pixmap)
}

fn draw_pomodoro_bar(
    pixmap: &mut Pixmap,
    progress: f32,
    is_break: bool,
    label: &str,
    tf: Transform,
) {
    let accent = if is_break {
        Color::from_rgba8(92, 224, 136, 235)
    } else {
        Color::from_rgba8(244, 188, 68, 235)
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
    let fill_w = (bar_w * progress.clamp(0.0, 1.0)).max(2.0);
    if let Some(fg) = tiny_skia::Rect::from_xywh(bar_x, bar_y, fill_w, 3.0) {
        let mut p = Paint {
            anti_alias: false,
            ..Default::default()
        };
        p.set_color(accent);
        pixmap.fill_rect(fg, &p, tf, None);
    }
    let px = 78.0;
    let py = 299.0;
    let w = 36.0;
    let h = 12.0;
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
        label,
        px,
        py + 0.5,
        1.05,
        Color::from_rgba8(244, 248, 255, 240),
        tf,
    );
}

fn animate_keyboard_rgb_strip(native: &mut Pixmap, phase: f32) {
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
    let data = native.data_mut();
    for x in 14u32..87u32 {
        let t = ((x - 14) as f32 / 14.0 + phase).rem_euclid(4.0);
        let idx0 = t.floor() as usize % 4;
        let idx1 = (idx0 + 1) % 4;
        let frac = t - t.floor();
        let c0 = CYCLE[idx0];
        let c1 = CYCLE[idx1];
        let r = (c0[0] as f32 + (c1[0] as f32 - c0[0] as f32) * frac).round() as u8;
        let g = (c0[1] as f32 + (c1[1] as f32 - c0[1] as f32) * frac).round() as u8;
        let b = (c0[2] as f32 + (c1[2] as f32 - c0[2] as f32) * frac).round() as u8;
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

fn draw_desk_key_popups(pixmap: &mut Pixmap, kb: &KeyboardState, tf: Transform) {
    for pop in &kb.popups {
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
    bubble: BubbleKind,
    bubble_phase: f32,
    pixel_scale: f32,
) -> Option<Pixmap> {
    let (w, h) = checked_canvas_dims(ROAM_CANVAS_W, ROAM_CANVAS_H, pixel_scale)?;
    let mut pixmap = Pixmap::new(w, h)?;
    let tf = Transform::from_scale(pixel_scale, pixel_scale);

    let flip_x = matches!(pose.view, ViewMode::Side(Facing::Left));

    // 5x2 grid:
    // Row 0: Walk0(0,0), Walk1(1,0), Walk2(2,0), Walk3(3,0), Sit(4,0)
    // Row 1: Loaf(0,1), Groom0(1,1), Groom1(2,1), Sleep(3,1), Dragged(4,1)
    let (col, row) = match pose.roam_sub {
        RoamSubPose::Walk => {
            let idx = ((pose.walk_phase / std::f32::consts::FRAC_PI_2).floor() as i32).rem_euclid(4)
                as u32;
            (idx, 0)
        }
        RoamSubPose::Jump => (2, 0),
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
        let sw = if matches!(pose.roam_sub, RoamSubPose::Jump) {
            66.0
        } else {
            96.0
        };
        draw_pixel_ground_shadow(&mut pixmap, 100.0, 186.0, sw, tf);
    }

    let dy = if matches!(pose.roam_sub, RoamSubPose::Jump) {
        -12.0
    } else {
        0.0
    };

    // 56x64 at exact 3x zoom -> 168x192 centered on 200x200 at (16, 4)
    blit_cell_nearest(
        &mut pixmap,
        roam_sheet(),
        col,
        row,
        ROAM_CELL_W,
        ROAM_CELL_H,
        16.0,
        4.0 + dy,
        3.0,
        flip_x,
        skin,
        custom_palette,
        tf,
    );

    let bx = if flip_x { 68.0 } else { 132.0 };
    let by = if matches!(pose.roam_sub, RoamSubPose::Loaf | RoamSubPose::Sleep) {
        84.0
    } else {
        42.0
    };
    draw_bubble(&mut pixmap, bubble, bubble_phase, (bx, by), tf);
    Some(pixmap)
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
