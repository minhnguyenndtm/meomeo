use meomeo_core::BubbleKind;
use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke, Transform,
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
