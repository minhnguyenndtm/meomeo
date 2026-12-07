pub mod font;
pub mod props;
pub mod rig;
pub mod skin;
pub mod sprites;

use meomeo_core::brain::{DESK_CANVAS_H, DESK_CANVAS_W, ROAM_CANVAS_H, ROAM_CANVAS_W};
use meomeo_core::pose::{DeskSubPose, Facing, RoamSubPose, ViewMode};
use meomeo_core::{BubbleKind, KeyboardState, Pose, SkinId};
use tiny_skia::{Color, Paint, PathBuilder, Pixmap, Transform};

use props::{draw_bubble, rounded_rect_path};
use sprites::{
    blit_cell_nearest, desk_sheet, draw_pixel_ground_shadow, roam_sheet, DESK_CELL_H, DESK_CELL_W,
    ROAM_CELL_H, ROAM_CELL_W,
};

/// Renders the DeskWindow using crisp pixel art sprites + keycap pop-ups + bubbles.
/// Output `Pixmap` is premultiplied RGBA; call `rgba_to_bgra` before `UpdateLayeredWindow`.
pub fn render_desk(
    pose: &Pose,
    kb: &KeyboardState,
    skin: SkinId,
    draw_cat: bool,
    bubble: BubbleKind,
    bubble_phase: f32,
    pixel_scale: f32,
) -> Option<Pixmap> {
    let w = (DESK_CANVAS_W * pixel_scale).round().max(1.0) as u32;
    let h = (DESK_CANVAS_H * pixel_scale).round().max(1.0) as u32;
    let mut pixmap = Pixmap::new(w, h)?;
    let tf = Transform::from_scale(pixel_scale, pixel_scale);

    // Choose desk sprite cell on the 3x2 grid:
    // (0,0) empty desk, (1,0) idle, (2,0) typing paw, (0,1) mouse click, (1,1) hunting, (2,1) dozing
    let (col, row) = if !draw_cat {
        (0, 0)
    } else {
        match pose.desk_sub {
            DeskSubPose::Hunting => (1, 1),
            DeskSubPose::Dozing => (2, 1),
            DeskSubPose::Typing => {
                if kb.mouse_left_down || kb.mouse_right_down {
                    (0, 1)
                } else if pose.desk_kb_paw_press > 0.25 {
                    (2, 0)
                } else {
                    (1, 0)
                }
            }
            DeskSubPose::Idle => {
                if pose.eye_open < 0.25 {
                    (2, 1)
                } else {
                    (1, 0)
                }
            }
        }
    };

    // 104x84 drawn at 3x -> 312x252, centered on 360x320 at (24, 52)
    blit_cell_nearest(
        &mut pixmap,
        desk_sheet(),
        col,
        row,
        DESK_CELL_W,
        DESK_CELL_H,
        24.0,
        52.0,
        3.0,
        false,
        skin,
        true,
        tf,
    );

    if draw_cat {
        draw_desk_key_popups(&mut pixmap, kb, tf);
        draw_bubble(&mut pixmap, bubble, bubble_phase, (254.0, 96.0), tf);
    }

    Some(pixmap)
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
        // Align popup horizontally above the pixel keyboard (right half of desk sprite: ~172..324)
        let px = 172.0 + ((pop.x - 103.0) / 184.0).clamp(0.0, 1.0) * 148.0;
        let py = 236.0 - t * 26.0;
        let w = (pop.label.len() as f32 * 7.5 + 12.0).max(22.0);
        let h = 16.0;
        if let Some(pill) = rounded_rect_path(px - w * 0.5, py - h * 0.5, w, h, 4.0) {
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
            pop.label,
            px,
            py + 0.5,
            1.4,
            Color::from_rgba8(248, 250, 255, a),
            tf,
        );
    }
}

/// Renders the RoamWindow (`200x160` logical units * `pixel_scale`) using pixel art sprites.
pub fn render_roam(
    pose: &Pose,
    skin: SkinId,
    bubble: BubbleKind,
    bubble_phase: f32,
    pixel_scale: f32,
) -> Option<Pixmap> {
    let w = (ROAM_CANVAS_W * pixel_scale).round().max(1.0) as u32;
    let h = (ROAM_CANVAS_H * pixel_scale).round().max(1.0) as u32;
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
            52.0
        } else {
            76.0
        };
        draw_pixel_ground_shadow(&mut pixmap, 100.0, 149.0, sw, tf);
    }

    let dy = if matches!(pose.roam_sub, RoamSubPose::Jump) {
        -10.0
    } else {
        0.0
    };

    // 64x80 drawn at 2x -> 128x160 centered on 200x160 at (36, 0)
    blit_cell_nearest(
        &mut pixmap,
        roam_sheet(),
        col,
        row,
        ROAM_CELL_W,
        ROAM_CELL_H,
        36.0,
        dy,
        2.0,
        flip_x,
        skin,
        false,
        tf,
    );

    let bx = if flip_x { 74.0 } else { 126.0 };
    let by = if matches!(pose.roam_sub, RoamSubPose::Loaf | RoamSubPose::Sleep) {
        76.0
    } else {
        38.0
    };
    draw_bubble(&mut pixmap, bubble, bubble_phase, (bx, by), tf);
    let _ = PathBuilder::new();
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
