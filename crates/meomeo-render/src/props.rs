use meomeo_core::input::{keyboard_layout, KeycapSpec};
use meomeo_core::{BubbleKind, KeyboardState};
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, Path, PathBuilder,
    Pixmap, Point, SpreadMode, Stroke, Transform,
};

use crate::font::draw_text_centered;

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba8(r, g, b, a)
}

fn fill_solid(pixmap: &mut Pixmap, path: &Path, color: Color, tf: Transform) {
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    pixmap.fill_path(path, &paint, FillRule::Winding, tf, None);
}

fn stroke_solid(pixmap: &mut Pixmap, path: &Path, color: Color, width: f32, tf: Transform) {
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    let stroke = Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pixmap.stroke_path(path, &paint, &stroke, tf, None);
}

fn quad_path(pts: [(f32, f32); 4]) -> Option<Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(pts[0].0, pts[0].1);
    pb.line_to(pts[1].0, pts[1].1);
    pb.line_to(pts[2].0, pts[2].1);
    pb.line_to(pts[3].0, pts[3].1);
    pb.close();
    pb.finish()
}

pub fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w * 0.5).min(h * 0.5);
    let k = r * 0.552_284_8;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

pub fn oval_path(cx: f32, cy: f32, rx: f32, ry: f32) -> Option<Path> {
    let kx = rx * 0.552_284_8;
    let ky = ry * 0.552_284_8;
    let mut pb = PathBuilder::new();
    pb.move_to(cx, cy - ry);
    pb.cubic_to(cx + kx, cy - ry, cx + rx, cy - ky, cx + rx, cy);
    pb.cubic_to(cx + rx, cy + ky, cx + kx, cy + ry, cx, cy + ry);
    pb.cubic_to(cx - kx, cy + ry, cx - rx, cy + ky, cx - rx, cy);
    pb.cubic_to(cx - rx, cy - ky, cx - kx, cy - ry, cx, cy - ry);
    pb.close();
    pb.finish()
}

pub fn draw_desk_props(
    pixmap: &mut Pixmap,
    kb: &KeyboardState,
    mouse_paw_pos: (f32, f32),
    tf: Transform,
) {
    // Soft ambient desk shadow under mouse & keyboard
    if let Some(p) = oval_path(168.0, 278.0, 140.0, 32.0) {
        fill_solid(pixmap, &p, rgba(16, 18, 26, 52), tf);
    }

    draw_mouse(pixmap, kb, mouse_paw_pos, tf);
    draw_keyboard(pixmap, kb, tf);
}

fn draw_mouse(pixmap: &mut Pixmap, kb: &KeyboardState, paw_pos: (f32, f32), tf: Transform) {
    // Mouse pad under viewer-left side
    if let Some(pad) = quad_path([(34.0, 244.0), (104.0, 244.0), (96.0, 294.0), (24.0, 294.0)]) {
        fill_solid(pixmap, &pad, rgba(46, 50, 62, 235), tf);
        stroke_solid(pixmap, &pad, rgba(22, 24, 32, 240), 1.8, tf);
    }

    // Mouse body follows paw micro-offset around (70, 264)
    let mx = 66.0 + (paw_pos.0 - 76.0) * 0.55;
    let my = 266.0 + (paw_pos.1 - 252.0) * 0.55;

    // Shadow
    if let Some(sh) = oval_path(mx, my + 6.0, 19.0, 13.0) {
        fill_solid(pixmap, &sh, rgba(12, 14, 20, 95), tf);
    }

    // Shell with gradient
    if let Some(body) = oval_path(mx, my, 17.5, 13.5) {
        let mut paint = Paint {
            anti_alias: true,
            shader: LinearGradient::new(
                Point::from_xy(mx, my - 13.5),
                Point::from_xy(mx, my + 13.5),
                vec![
                    GradientStop::new(0.0, rgba(238, 241, 248, 255)),
                    GradientStop::new(1.0, rgba(182, 188, 204, 255)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            )
            .unwrap(),
            ..Default::default()
        };
        let _ = &mut paint;
        pixmap.fill_path(&body, &paint, FillRule::Winding, tf, None);
        stroke_solid(pixmap, &body, rgba(36, 40, 50, 255), 1.8, tf);
    }

    // Button seam + scroll wheel (facing the cat = front/bottom edge)
    let mut pb = PathBuilder::new();
    pb.move_to(mx - 15.5, my + 2.0);
    pb.line_to(mx + 15.5, my + 2.0);
    pb.move_to(mx, my + 2.0);
    pb.line_to(mx, my + 13.0);
    if let Some(seam) = pb.finish() {
        stroke_solid(pixmap, &seam, rgba(96, 102, 118, 200), 1.1, tf);
    }
    if kb.mouse_left_down {
        if let Some(hl) = oval_path(mx + 6.0, my + 6.5, 5.5, 3.2) {
            fill_solid(pixmap, &hl, rgba(114, 184, 248, 170), tf);
        }
    }
    if kb.mouse_right_down {
        if let Some(hl) = oval_path(mx - 6.0, my + 6.5, 5.5, 3.2) {
            fill_solid(pixmap, &hl, rgba(246, 162, 108, 170), tf);
        }
    }
    if let Some(wheel) = rounded_rect_path(mx - 2.0, my + 3.0, 4.0, 6.0, 1.5) {
        fill_solid(pixmap, &wheel, rgba(64, 70, 84, 255), tf);
    }
}

fn draw_keyboard(pixmap: &mut Pixmap, kb: &KeyboardState, tf: Transform) {
    // 3D beveled case
    if let Some(base_side) =
        quad_path([(99.0, 286.0), (291.0, 286.0), (291.0, 297.0), (99.0, 297.0)])
    {
        fill_solid(pixmap, &base_side, rgba(60, 64, 78, 255), tf);
        stroke_solid(pixmap, &base_side, rgba(22, 24, 32, 255), 1.6, tf);
    }
    if let Some(case_top) = quad_path([
        (105.0, 237.0),
        (285.0, 237.0),
        (292.0, 291.0),
        (98.0, 291.0),
    ]) {
        let paint = Paint {
            anti_alias: true,
            shader: LinearGradient::new(
                Point::from_xy(195.0, 237.0),
                Point::from_xy(195.0, 291.0),
                vec![
                    GradientStop::new(0.0, rgba(226, 230, 240, 255)),
                    GradientStop::new(1.0, rgba(190, 196, 210, 255)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            )
            .unwrap(),
            ..Default::default()
        };
        pixmap.fill_path(&case_top, &paint, FillRule::Winding, tf, None);
        stroke_solid(pixmap, &case_top, rgba(26, 28, 36, 255), 1.8, tf);
    }

    // Recessed dark switch well
    if let Some(well) = quad_path([
        (108.0, 241.0),
        (282.0, 241.0),
        (288.0, 288.0),
        (102.0, 288.0),
    ]) {
        fill_solid(pixmap, &well, rgba(44, 48, 58, 255), tf);
    }

    // Draw rows from back to front (closest to cat = row 4 at top -> row 0 at bottom)
    // Wait: canvas_point_on_desk rotates 180 deg, so row 4 has smaller Y (246) and row 0 has larger Y (283).
    // Draw row 4 -> row 0 so front keycaps overlap nicely!
    for r in (0..5u8).rev() {
        for cap in keyboard_layout().iter().filter(|c| c.row == r) {
            let pressed = kb.pressed_visual.contains(&cap.key);
            draw_keycap(pixmap, cap, pressed, tf);
        }
    }
}

fn draw_keycap(pixmap: &mut Pixmap, cap: &KeycapSpec, pressed: bool, tf: Transform) {
    let pad_u = 0.0045;
    let pad_v = 0.016;
    let u0 = cap.u_x + pad_u;
    let u1 = (cap.u_x + cap.u_w - pad_u).max(u0 + 0.01);
    let v0 = (cap.row as f32) / 5.0 + pad_v;
    let v1 = ((cap.row as f32) + 1.0) / 5.0 - pad_v;

    // Facing cat -> u1,v1 is top-left on screen; u0,v0 is bottom-right on screen
    let p_tl = KeycapSpec::canvas_point_on_desk(u1, v1);
    let p_tr = KeycapSpec::canvas_point_on_desk(u0, v1);
    let p_br = KeycapSpec::canvas_point_on_desk(u0, v0);
    let p_bl = KeycapSpec::canvas_point_on_desk(u1, v0);

    let sink = if pressed { 2.3 } else { 0.0 };
    let lift = 2.6 - sink;

    let (base_col, top_col) = if pressed {
        (rgba(74, 134, 198, 255), rgba(132, 202, 255, 255))
    } else if cap.accent {
        (rgba(184, 108, 44, 255), rgba(244, 168, 92, 255))
    } else {
        (rgba(146, 152, 168, 255), rgba(242, 244, 250, 255))
    };

    // Skirt
    if let Some(skirt) = quad_path([
        (p_tl.0, p_tl.1 - lift * 0.4),
        (p_tr.0, p_tr.1 - lift * 0.4),
        (p_br.0, p_br.1 + 0.6),
        (p_bl.0, p_bl.1 + 0.6),
    ]) {
        fill_solid(pixmap, &skirt, base_col, tf);
    }

    // Top face
    let t_tl = (p_tl.0 + 0.6, p_tl.1 - lift);
    let t_tr = (p_tr.0 - 0.6, p_tr.1 - lift);
    let t_br = (p_br.0 - 0.5, p_br.1 - lift * 0.65);
    let t_bl = (p_bl.0 + 0.5, p_bl.1 - lift * 0.65);
    if let Some(top) = quad_path([t_tl, t_tr, t_br, t_bl]) {
        fill_solid(pixmap, &top, top_col, tf);
        stroke_solid(pixmap, &top, rgba(52, 56, 68, 120), 0.7, tf);
    }
}

pub fn draw_key_popups(pixmap: &mut Pixmap, kb: &KeyboardState, tf: Transform) {
    for pop in &kb.popups {
        let t = (pop.age / 0.65).clamp(0.0, 1.0);
        let alpha = if t < 0.08 {
            0.85 + 0.15 * (t / 0.08)
        } else {
            1.0 - ((t - 0.08) / 0.92)
        };
        let a = (alpha * 240.0).clamp(0.0, 255.0) as u8;
        if a < 8 {
            continue;
        }
        let y = pop.y - t * 24.0;
        let text_w = crate::font::measure_text_width(&pop.label, 1.4);
        let w = (text_w + 14.0).max(24.0);
        let h = 16.0;
        if let Some(pill) = rounded_rect_path(pop.x - w * 0.5, y - h * 0.5, w, h, 6.0) {
            fill_solid(pixmap, &pill, rgba(30, 34, 46, a), tf);
            stroke_solid(pixmap, &pill, rgba(132, 202, 255, a), 1.2, tf);
        }
        draw_text_centered(
            pixmap,
            &pop.label,
            pop.x,
            y + 0.5,
            1.4,
            rgba(246, 248, 255, a),
            tf,
        );
    }
}

pub fn draw_bubble(
    pixmap: &mut Pixmap,
    kind: BubbleKind,
    phase: f32,
    anchor: (f32, f32),
    tf: Transform,
) {
    match kind {
        BubbleKind::None => {}
        BubbleKind::Heart => {
            let bob = (phase * 2.0).sin() * 3.0;
            let cx = anchor.0;
            let cy = anchor.1 - 8.0 + bob;
            if let Some(bg) = oval_path(cx, cy, 13.0, 11.0) {
                fill_solid(pixmap, &bg, rgba(255, 250, 252, 235), tf);
                stroke_solid(pixmap, &bg, rgba(232, 112, 136, 230), 1.3, tf);
            }
            // Heart inside
            let mut pb = PathBuilder::new();
            pb.move_to(cx, cy + 4.5);
            pb.cubic_to(cx - 7.5, cy + 0.5, cx - 7.5, cy - 5.5, cx - 3.2, cy - 5.5);
            pb.cubic_to(cx - 1.0, cy - 5.5, cx, cy - 3.0, cx, cy - 2.6);
            pb.cubic_to(cx, cy - 3.0, cx + 1.0, cy - 5.5, cx + 3.2, cy - 5.5);
            pb.cubic_to(cx + 7.5, cy - 5.5, cx + 7.5, cy + 0.5, cx, cy + 4.5);
            pb.close();
            if let Some(heart) = pb.finish() {
                fill_solid(pixmap, &heart, rgba(238, 86, 118, 255), tf);
            }
        }
        BubbleKind::Zzz => {
            for i in 0..3 {
                let p = ((phase * 0.45 + i as f32 * 0.33) % 1.0 + 1.0) % 1.0;
                let zx = anchor.0 + i as f32 * 9.0 + (p * std::f32::consts::PI).sin() * 3.0;
                let zy = anchor.1 - p * 26.0;
                let a = ((1.0 - p) * 235.0).clamp(0.0, 255.0) as u8;
                let sz = 0.9 + p * 0.6;
                draw_text_centered(pixmap, "Z", zx, zy, sz, rgba(168, 206, 255, a), tf);
            }
        }
        BubbleKind::MusicNote => {
            let palette = [(92, 224, 255), (242, 116, 214), (250, 224, 108)];
            for i in 0..3 {
                let p = ((phase * 0.55 + i as f32 * 0.33) % 1.0 + 1.0) % 1.0;
                let nx = anchor.0
                    + (i as f32 - 1.0) * 14.0
                    + (p * std::f32::consts::TAU + i as f32).sin() * 4.0;
                let ny = anchor.1 - p * 32.0;
                let a = ((1.0 - p * p) * 245.0).clamp(0.0, 255.0) as u8;
                if a < 12 {
                    continue;
                }
                let (r, g, b) = palette[i % palette.len()];
                let col = rgba(r, g, b, a);
                if i % 2 == 0 {
                    // Single eighth note
                    if let Some(head) = oval_path(nx - 2.0, ny + 3.5, 2.8, 2.2) {
                        fill_solid(pixmap, &head, col, tf);
                    }
                    if let Some(stem) = rounded_rect_path(nx - 0.2, ny - 5.5, 1.8, 9.0, 0.5) {
                        fill_solid(pixmap, &stem, col, tf);
                    }
                    if let Some(flag) = rounded_rect_path(nx + 0.5, ny - 5.5, 4.5, 2.2, 0.8) {
                        fill_solid(pixmap, &flag, col, tf);
                    }
                } else {
                    // Beamed double eighth note
                    if let Some(h1) = oval_path(nx - 4.0, ny + 3.5, 2.6, 2.0) {
                        fill_solid(pixmap, &h1, col, tf);
                    }
                    if let Some(h2) = oval_path(nx + 3.0, ny + 2.5, 2.6, 2.0) {
                        fill_solid(pixmap, &h2, col, tf);
                    }
                    if let Some(s1) = rounded_rect_path(nx - 2.2, ny - 5.0, 1.6, 8.5, 0.4) {
                        fill_solid(pixmap, &s1, col, tf);
                    }
                    if let Some(s2) = rounded_rect_path(nx + 4.8, ny - 6.0, 1.6, 8.5, 0.4) {
                        fill_solid(pixmap, &s2, col, tf);
                    }
                    if let Some(beam) = rounded_rect_path(nx - 2.2, ny - 6.2, 8.6, 2.2, 0.5) {
                        fill_solid(pixmap, &beam, col, tf);
                    }
                }
            }
        }
        BubbleKind::WaterDrop => {
            let bob = (phase * 1.4).sin() * 2.5;
            let cx = anchor.0;
            let cy = anchor.1 - 9.0 + bob;
            if let Some(bg) = oval_path(cx, cy, 11.5, 11.5) {
                fill_solid(pixmap, &bg, rgba(244, 251, 255, 235), tf);
                stroke_solid(pixmap, &bg, rgba(96, 210, 255, 230), 1.3, tf);
            }
            let mut pb = PathBuilder::new();
            pb.move_to(cx, cy - 6.0);
            pb.cubic_to(cx + 4.8, cy - 0.8, cx + 5.2, cy + 5.2, cx, cy + 5.2);
            pb.cubic_to(cx - 5.2, cy + 5.2, cx - 4.8, cy - 0.8, cx, cy - 6.0);
            pb.close();
            if let Some(drop) = pb.finish() {
                fill_solid(pixmap, &drop, rgba(96, 210, 255, 255), tf);
                stroke_solid(pixmap, &drop, rgba(24, 58, 86, 235), 0.9, tf);
            }
            if let Some(hi) = oval_path(cx - 1.6, cy + 1.0, 1.1, 1.4) {
                fill_solid(pixmap, &hi, rgba(248, 252, 255, 255), tf);
            }
        }
    }
}
