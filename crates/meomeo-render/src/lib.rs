pub mod font;
pub mod props;
pub mod rig;
pub mod skin;

use meomeo_core::brain::{DESK_CANVAS_H, DESK_CANVAS_W, ROAM_CANVAS_H, ROAM_CANVAS_W};
use meomeo_core::{BubbleKind, KeyboardState, Pose, SkinId};
use tiny_skia::{Pixmap, Transform};

use props::{draw_bubble, draw_desk_props, draw_key_popups};
use rig::{draw_cat_desk_body, draw_cat_desk_paws, draw_cat_roam};

/// Renders the DeskWindow (props always; cat + popups when `draw_cat` is true).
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

    if draw_cat {
        draw_cat_desk_body(&mut pixmap, pose, skin, tf);
    }
    draw_desk_props(&mut pixmap, kb, pose.desk_mouse_paw, tf);
    if draw_cat {
        draw_cat_desk_paws(&mut pixmap, pose, skin, tf);
        draw_key_popups(&mut pixmap, kb, tf);
        draw_bubble(&mut pixmap, bubble, bubble_phase, (238.0, 88.0), tf);
    }

    Some(pixmap)
}

/// Renders the RoamWindow (`200x160` logical units * `pixel_scale`).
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

    draw_cat_roam(&mut pixmap, pose, skin, tf);
    draw_bubble(&mut pixmap, bubble, bubble_phase, (124.0, 44.0), tf);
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
