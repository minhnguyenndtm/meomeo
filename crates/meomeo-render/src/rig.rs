use meomeo_core::pose::{DeskSubPose, Facing, Pose, RoamSubPose, ViewMode};
use meomeo_core::SkinId;
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, Path, PathBuilder,
    Pixmap, Point, RadialGradient, SpreadMode, Stroke, Transform,
};

use crate::props::oval_path;
use crate::skin::{palette_for, SkinPalette};

// Geometry constants adapted from KuroCat shared/rig.json (MIT).
const SEAT_X: f32 = 184.0;
const SEAT_Y: f32 = 226.0;
const YAW_PER_UNIT: f32 = 0.5;
const PITCH_PER_UNIT: f32 = 0.36;
const HEAD_SHIFT_PER_YAW: f32 = 7.5;
const DOME_RX: f32 = 46.0;
const DOME_RY: f32 = 40.0;
const DOME_DEPTH: f32 = 29.6;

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

#[allow(clippy::too_many_arguments)]
fn fill_vertical_grad(
    pixmap: &mut Pixmap,
    path: &Path,
    x: f32,
    y0: f32,
    y1: f32,
    c0: Color,
    c1: Color,
    tf: Transform,
) {
    let mut paint = Paint {
        anti_alias: true,
        ..Default::default()
    };
    if let Some(sh) = LinearGradient::new(
        Point::from_xy(x, y0),
        Point::from_xy(x, y1),
        vec![GradientStop::new(0.0, c0), GradientStop::new(1.0, c1)],
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        paint.shader = sh;
    } else {
        paint.set_color(c0);
    }
    pixmap.fill_path(path, &paint, FillRule::Winding, tf, None);
}

/// Projects a local point `(lx, ly)` on the cat's head dome into rotated 2.5D offset `(ox, oy, depth_scale)`.
fn project_head(
    lx: f32,
    ly: f32,
    yaw_rad: f32,
    pitch_rad: f32,
    surface_z: Option<f32>,
) -> (f32, f32, f32) {
    let z = surface_z.unwrap_or_else(|| {
        let norm = (lx * lx) / (DOME_RX * DOME_RX) + (ly * ly) / (DOME_RY * DOME_RY);
        if norm < 1.0 {
            DOME_DEPTH * (1.0 - norm).sqrt()
        } else {
            0.0
        }
    });
    // Rotate around Y (yaw)
    let cy = yaw_rad.cos();
    let sy = yaw_rad.sin();
    let x1 = lx * cy + z * sy;
    let z1 = -lx * sy + z * cy;
    // Rotate around X (pitch)
    let cp = pitch_rad.cos();
    let sp = pitch_rad.sin();
    let y2 = ly * cp - z1 * sp;
    let z2 = ly * sp + z1 * cp;
    let persp = 1.0 + z2 * 0.0022;
    (x1 * persp, y2 * persp, z2)
}

/// Analytical 2-bone IK solver for a paw arm `(shoulder -> elbow -> target)`.
fn solve_2bone_ik(
    shoulder: (f32, f32),
    target: (f32, f32),
    l1: f32,
    l2: f32,
    bend_sign: f32,
) -> ((f32, f32), (f32, f32)) {
    let dx = target.0 - shoulder.0;
    let dy = target.1 - shoulder.1;
    let max_reach = (l1 + l2 - 0.5).max(1.0);
    let min_reach = (l1 - l2).abs() + 0.5;
    let d_raw = (dx * dx + dy * dy).sqrt().max(0.001);
    let d = d_raw.clamp(min_reach, max_reach);
    let clamped_target = (shoulder.0 + (dx / d_raw) * d, shoulder.1 + (dy / d_raw) * d);
    let cos_a = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d)).clamp(-1.0, 1.0);
    let angle_base = dy.atan2(dx);
    let angle_elbow = angle_base + bend_sign * cos_a.acos();
    let elbow = (
        shoulder.0 + l1 * angle_elbow.cos(),
        shoulder.1 + l1 * angle_elbow.sin(),
    );
    (elbow, clamped_target)
}

pub fn draw_cat_desk_body(pixmap: &mut Pixmap, pose: &Pose, skin: SkinId, tf: Transform) {
    let pal = palette_for(skin);
    let squash = pose.body_squash;
    let sy = squash;
    let sx = 1.0 + (1.0 - squash) * 0.55;
    let body_cx = SEAT_X + pose.body_dx;
    let body_cy = SEAT_Y - 12.0 + pose.body_dy;

    // 1. Tail behind body (curls out on viewer-right)
    draw_desk_tail(
        pixmap,
        &pal,
        (body_cx + 32.0 * sx, body_cy + 14.0 * sy),
        pose.tail_phase,
        pose.tail_amp,
        tf,
    );

    // 2. Seated torso
    let torso_w = 50.0 * sx;
    let torso_h = 50.0 * sy;
    let mut pb = PathBuilder::new();
    pb.move_to(body_cx - torso_w * 0.72, body_cy - torso_h * 0.75);
    pb.cubic_to(
        body_cx - torso_w * 1.15,
        body_cy + torso_h * 0.1,
        body_cx - torso_w * 1.02,
        body_cy + torso_h * 0.92,
        body_cx,
        body_cy + torso_h * 0.92,
    );
    pb.cubic_to(
        body_cx + torso_w * 1.02,
        body_cy + torso_h * 0.92,
        body_cx + torso_w * 1.15,
        body_cy + torso_h * 0.1,
        body_cx + torso_w * 0.72,
        body_cy - torso_h * 0.75,
    );
    pb.close();
    if let Some(torso) = pb.finish() {
        fill_vertical_grad(
            pixmap,
            &torso,
            body_cx,
            body_cy - torso_h * 0.75,
            body_cy + torso_h * 0.92,
            pal.fur_highlight,
            pal.fur_shade,
            tf,
        );
        stroke_solid(pixmap, &torso, pal.outline, 2.2, tf);
    }

    // Belly bib
    if let Some(belly) = oval_path(body_cx, body_cy + 10.0 * sy, 23.0 * sx, 26.0 * sy) {
        fill_solid(pixmap, &belly, pal.belly, tf);
    }

    // 3. Spherical 2.5D Head
    let yaw_rad = pose.head_yaw * YAW_PER_UNIT;
    let pitch_rad = pose.head_pitch * PITCH_PER_UNIT;
    let head_cx = body_cx + pose.head_yaw * HEAD_SHIFT_PER_YAW;
    let head_cy = body_cy - 68.0 * sy
        + pose.head_pitch * 4.5
        + if pose.desk_sub == DeskSubPose::Hunting {
            8.0
        } else {
            0.0
        };

    draw_head_25d(pixmap, &pal, head_cx, head_cy, yaw_rad, pitch_rad, pose, tf);
}

pub fn draw_cat_desk_paws(pixmap: &mut Pixmap, pose: &Pose, skin: SkinId, tf: Transform) {
    let pal = palette_for(skin);
    let squash = pose.body_squash;
    let sy = squash;
    let sx = 1.0 + (1.0 - squash) * 0.55;
    let body_cx = SEAT_X + pose.body_dx;
    let body_cy = SEAT_Y - 12.0 + pose.body_dy;

    // Optional hind paw reaching to 3rd key
    if let Some((hx, hy)) = pose.desk_hind_paw {
        draw_limb_tube(
            pixmap,
            &pal,
            (body_cx + 22.0, body_cy + 26.0),
            (body_cx + 34.0, body_cy + 14.0),
            (hx, hy),
            11.0,
            tf,
        );
    }

    // Front arms + paws (viewer-left on mouse, viewer-right on keyboard)
    let sh_l = (body_cx - 34.0 * sx, body_cy - 16.0 * sy);
    let (el_l, paw_l) = solve_2bone_ik(sh_l, pose.desk_mouse_paw, 38.0, 44.0, 1.0);
    draw_limb_tube(pixmap, &pal, sh_l, el_l, paw_l, 13.5, tf);

    let sh_r = (body_cx + 34.0 * sx, body_cy - 16.0 * sy);
    let (el_r, paw_r) = solve_2bone_ik(sh_r, pose.desk_kb_paw, 38.0, 46.0, -1.0);
    draw_limb_tube(pixmap, &pal, sh_r, el_r, paw_r, 13.5, tf);
}

fn draw_desk_tail(
    pixmap: &mut Pixmap,
    pal: &SkinPalette,
    root: (f32, f32),
    phase: f32,
    amp: f32,
    tf: Transform,
) {
    let wag = phase.sin() * 14.0 * amp;
    let wag2 = (phase + 0.8).cos() * 18.0 * amp;
    let c1 = (root.0 + 36.0, root.1 + 10.0 + wag * 0.4);
    let c2 = (root.0 + 58.0 + wag * 0.5, root.1 - 32.0 + wag2 * 0.6);
    let tip = (root.0 + 44.0 + wag, root.1 - 66.0 + wag2 * 0.5);

    let mut pb = PathBuilder::new();
    pb.move_to(root.0, root.1);
    pb.cubic_to(c1.0, c1.1, c2.0, c2.1, tip.0, tip.1);
    if let Some(p) = pb.finish() {
        stroke_solid(pixmap, &p, pal.outline, 16.5, tf);
        stroke_solid(pixmap, &p, pal.fur_main, 12.0, tf);
    }
}

fn draw_limb_tube(
    pixmap: &mut Pixmap,
    pal: &SkinPalette,
    shoulder: (f32, f32),
    elbow: (f32, f32),
    paw: (f32, f32),
    thickness: f32,
    tf: Transform,
) {
    let mut pb = PathBuilder::new();
    pb.move_to(shoulder.0, shoulder.1);
    pb.quad_to(elbow.0, elbow.1, paw.0, paw.1);
    if let Some(arm) = pb.finish() {
        stroke_solid(pixmap, &arm, pal.outline, thickness + 4.2, tf);
        // Seamless shoulder blend so no circular outline seam appears inside torso
        if let Some(cap) = oval_path(shoulder.0, shoulder.1, thickness * 0.68, thickness * 0.68) {
            fill_solid(pixmap, &cap, pal.fur_main, tf);
        }
        stroke_solid(pixmap, &arm, pal.fur_main, thickness, tf);
    }
    // Cute rounded paw mitten
    if let Some(mitt) = oval_path(paw.0, paw.1, thickness * 0.64, thickness * 0.52) {
        fill_solid(pixmap, &mitt, pal.belly, tf);
        stroke_solid(pixmap, &mitt, pal.outline, 1.8, tf);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_head_25d(
    pixmap: &mut Pixmap,
    pal: &SkinPalette,
    cx: f32,
    cy: f32,
    yaw_rad: f32,
    pitch_rad: f32,
    pose: &Pose,
    tf: Transform,
) {
    // Ears behind/top of dome
    let ear_perk_y = -pose.ear_perk * 3.0;
    for side in [-1.0f32, 1.0f32] {
        let base_in = project_head(side * 15.0, -34.0, yaw_rad, pitch_rad, Some(8.0));
        let base_out = project_head(side * 38.0, -14.0, yaw_rad, pitch_rad, Some(2.0));
        let tip = project_head(
            side * 34.0,
            -58.0 + ear_perk_y,
            yaw_rad,
            pitch_rad,
            Some(4.0),
        );

        let mut pb = PathBuilder::new();
        pb.move_to(cx + base_in.0, cy + base_in.1);
        pb.quad_to(cx + tip.0 * 0.92, cy + tip.1 * 1.02, cx + tip.0, cy + tip.1);
        pb.quad_to(
            cx + base_out.0 * 1.03,
            cy + (tip.1 + base_out.1) * 0.48,
            cx + base_out.0,
            cy + base_out.1,
        );
        pb.close();
        if let Some(ear) = pb.finish() {
            fill_solid(pixmap, &ear, pal.fur_main, tf);
            stroke_solid(pixmap, &ear, pal.outline, 2.2, tf);
        }

        // Inner pink ear
        let in_in = project_head(side * 19.0, -31.0, yaw_rad, pitch_rad, Some(10.0));
        let in_out = project_head(side * 33.0, -17.0, yaw_rad, pitch_rad, Some(5.0));
        let in_tip = project_head(
            side * 30.0,
            -49.0 + ear_perk_y,
            yaw_rad,
            pitch_rad,
            Some(6.0),
        );
        let mut ipb = PathBuilder::new();
        ipb.move_to(cx + in_in.0, cy + in_in.1);
        ipb.line_to(cx + in_tip.0, cy + in_tip.1);
        ipb.line_to(cx + in_out.0, cy + in_out.1);
        ipb.close();
        if let Some(iear) = ipb.finish() {
            fill_solid(pixmap, &iear, pal.ear_inner, tf);
        }
    }

    // Head dome shape (slightly cheek-fluffed cat silhouette)
    let rx = DOME_RX;
    let ry = DOME_RY;
    let mut hpb = PathBuilder::new();
    hpb.move_to(cx, cy - ry);
    hpb.cubic_to(
        cx + rx * 0.72,
        cy - ry,
        cx + rx * 1.06,
        cy - ry * 0.3,
        cx + rx * 1.02,
        cy + ry * 0.25,
    );
    hpb.cubic_to(
        cx + rx * 0.98,
        cy + ry * 0.85,
        cx + rx * 0.48,
        cy + ry,
        cx,
        cy + ry * 0.96,
    );
    hpb.cubic_to(
        cx - rx * 0.48,
        cy + ry,
        cx - rx * 0.98,
        cy + ry * 0.85,
        cx - rx * 1.02,
        cy + ry * 0.25,
    );
    hpb.cubic_to(
        cx - rx * 1.06,
        cy - ry * 0.3,
        cx - rx * 0.72,
        cy - ry,
        cx,
        cy - ry,
    );
    hpb.close();
    if let Some(head_path) = hpb.finish() {
        let mut paint = Paint {
            anti_alias: true,
            ..Default::default()
        };
        if let Some(grad) = RadialGradient::new(
            Point::from_xy(cx - 10.0, cy - 16.0),
            Point::from_xy(cx - 10.0, cy - 16.0),
            rx * 1.35,
            vec![
                GradientStop::new(0.0, pal.fur_highlight),
                GradientStop::new(0.7, pal.fur_main),
                GradientStop::new(1.0, pal.fur_shade),
            ],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            paint.shader = grad;
        } else {
            paint.set_color(pal.fur_main);
        }
        pixmap.fill_path(&head_path, &paint, FillRule::Winding, tf, None);
        stroke_solid(pixmap, &head_path, pal.outline, 2.3, tf);
    }

    // Tabby forehead stripes (for orange / grey tabby skins)
    if let Some(stripe_col) = pal.stripe {
        for dx in [-9.0f32, 0.0, 9.0] {
            let p0 = project_head(dx, -33.0, yaw_rad, pitch_rad, None);
            let p1 = project_head(dx * 0.85, -21.0, yaw_rad, pitch_rad, None);
            let mut spb = PathBuilder::new();
            spb.move_to(cx + p0.0, cy + p0.1);
            spb.line_to(cx + p1.0, cy + p1.1);
            if let Some(sp) = spb.finish() {
                stroke_solid(pixmap, &sp, stripe_col, 3.0, tf);
            }
        }
    }

    // Soft muzzle puff
    let muz = project_head(0.0, 14.0, yaw_rad, pitch_rad, None);
    if let Some(mp) = oval_path(cx + muz.0, cy + muz.1, 16.0, 10.5) {
        fill_solid(pixmap, &mp, pal.muzzle, tf);
    }

    // Blush cheeks
    for side in [-1.0f32, 1.0f32] {
        let b = project_head(side * 25.0, 10.0, yaw_rad, pitch_rad, None);
        if let Some(bl) = oval_path(cx + b.0, cy + b.1, 7.5, 4.4) {
            fill_solid(pixmap, &bl, pal.blush, tf);
        }
    }

    // Eyes
    for side in [-1.0f32, 1.0f32] {
        let e = project_head(side * 19.0, -3.5, yaw_rad, pitch_rad, None);
        let ex = cx + e.0;
        let ey = cy + e.1;
        draw_eye(
            pixmap,
            pal,
            ex,
            ey,
            pose.eye_open,
            pose.pupil_scale,
            1.0,
            tf,
        );
    }

    // Cute nose
    let n = project_head(0.0, 7.5, yaw_rad, pitch_rad, None);
    let nx = cx + n.0;
    let ny = cy + n.1;
    let mut npb = PathBuilder::new();
    npb.move_to(nx - 3.8, ny - 1.8);
    npb.line_to(nx + 3.8, ny - 1.8);
    npb.line_to(nx, ny + 2.4);
    npb.close();
    if let Some(nose) = npb.finish() {
        fill_solid(pixmap, &nose, pal.nose, tf);
    }

    // :3 mouth
    let m_c = project_head(0.0, 12.0, yaw_rad, pitch_rad, None);
    let m_l = project_head(-7.5, 13.5, yaw_rad, pitch_rad, None);
    let m_r = project_head(7.5, 13.5, yaw_rad, pitch_rad, None);
    let mut mpb = PathBuilder::new();
    mpb.move_to(cx + n.0, cy + n.1 + 2.2);
    mpb.line_to(cx + m_c.0, cy + m_c.1);
    mpb.quad_to(
        cx + (m_c.0 + m_l.0) * 0.5,
        cy + m_c.1 + 4.5,
        cx + m_l.0,
        cy + m_l.1,
    );
    mpb.move_to(cx + m_c.0, cy + m_c.1);
    mpb.quad_to(
        cx + (m_c.0 + m_r.0) * 0.5,
        cy + m_c.1 + 4.5,
        cx + m_r.0,
        cy + m_r.1,
    );
    if let Some(mouth) = mpb.finish() {
        stroke_solid(pixmap, &mouth, pal.outline, 1.6, tf);
    }

    // Whiskers (3 per side)
    for side in [-1.0f32, 1.0f32] {
        for (idx, dy) in [-2.0f32, 2.5, 7.0].iter().enumerate() {
            let w0 = project_head(side * 28.0, 6.0 + dy, yaw_rad, pitch_rad, None);
            let w1 = project_head(
                side * 49.0,
                3.0 + dy * 1.4 + idx as f32 * 1.5,
                yaw_rad,
                pitch_rad,
                Some(-6.0),
            );
            let mut wpb = PathBuilder::new();
            wpb.move_to(cx + w0.0, cy + w0.1);
            wpb.line_to(cx + w1.0, cy + w1.1);
            if let Some(wp) = wpb.finish() {
                stroke_solid(pixmap, &wp, pal.outline, 1.2, tf);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_eye(
    pixmap: &mut Pixmap,
    pal: &SkinPalette,
    ex: f32,
    ey: f32,
    eye_open: f32,
    pupil_scale: f32,
    scale: f32,
    tf: Transform,
) {
    if eye_open < 0.25 {
        // Happy / sleepy closed eye arc
        let hw = 7.2 * scale;
        let mut pb = PathBuilder::new();
        pb.move_to(ex - hw, ey + 1.0 * scale);
        pb.quad_to(ex, ey - 4.0 * scale, ex + hw, ey + 1.0 * scale);
        if let Some(arc) = pb.finish() {
            stroke_solid(pixmap, &arc, pal.outline, (2.2 * scale).max(1.5), tf);
        }
        return;
    }

    let ry = 8.4 * scale * eye_open.clamp(0.25, 1.05);
    let rx = 8.4 * scale;

    // Iris
    if let Some(iris) = oval_path(ex, ey, rx, ry) {
        fill_vertical_grad(
            pixmap,
            &iris,
            ex,
            ey - ry,
            ey + ry,
            pal.iris,
            pal.iris_highlight,
            tf,
        );
        stroke_solid(pixmap, &iris, pal.outline, (1.6 * scale).max(1.2), tf);
    }

    // Pupil: slit in calm mode, big boba round pupil in hunting mode
    let p_t = ((pupil_scale - 1.0) / 1.15).clamp(0.0, 1.0);
    let prx = (2.6 + p_t * 4.2) * scale;
    let pry = ((6.4 + p_t * 0.8) * scale).min(ry - 0.8);
    if let Some(pup) = oval_path(ex, ey, prx, pry) {
        fill_solid(pixmap, &pup, pal.pupil, tf);
    }

    // Glossy white catchlights
    if let Some(c1) = oval_path(
        ex - 2.6 * scale,
        ey - 2.8 * scale,
        (2.3 + p_t * 0.7) * scale,
        (2.3 + p_t * 0.7) * scale,
    ) {
        fill_solid(pixmap, &c1, rgba(255, 255, 255, 250), tf);
    }
    if let Some(c2) = oval_path(
        ex + 2.5 * scale,
        ey + 2.4 * scale,
        (1.2 + p_t * 0.3) * scale,
        (1.2 + p_t * 0.3) * scale,
    ) {
        fill_solid(pixmap, &c2, rgba(255, 255, 255, 225), tf);
    }
}

/// Renders the roaming cat in side view onto the 200x160 RoamCanvas.
pub fn draw_cat_roam(pixmap: &mut Pixmap, pose: &Pose, skin: SkinId, tf: Transform) {
    let pal = palette_for(skin);
    let facing = match pose.view {
        ViewMode::Side(f) => f,
        ViewMode::Front3Q => Facing::Right,
    };

    // Flip horizontally around x = 100 when facing Left
    let cat_tf = if facing == Facing::Left {
        tf.pre_translate(100.0, 0.0)
            .pre_scale(-1.0, 1.0)
            .pre_translate(-100.0, 0.0)
    } else {
        tf
    };

    // Ground shadow
    let shadow_w = match pose.roam_sub {
        RoamSubPose::Dragged => 0.0,
        RoamSubPose::Jump => 26.0,
        RoamSubPose::Loaf | RoamSubPose::Sleep => 44.0,
        _ => 38.0,
    };
    if shadow_w > 1.0 {
        if let Some(sh) = oval_path(100.0, 144.0, shadow_w, 6.5) {
            fill_solid(pixmap, &sh, rgba(16, 18, 26, 56), cat_tf);
        }
    }

    match pose.roam_sub {
        RoamSubPose::Sleep => draw_roam_sleep(pixmap, &pal, pose, cat_tf),
        RoamSubPose::Loaf => draw_roam_loaf(pixmap, &pal, pose, cat_tf),
        RoamSubPose::Sit => draw_roam_sit(pixmap, &pal, pose, cat_tf),
        RoamSubPose::Groom => draw_roam_groom(pixmap, &pal, pose, cat_tf),
        RoamSubPose::Dragged => draw_roam_dragged(pixmap, &pal, pose, cat_tf),
        RoamSubPose::Walk | RoamSubPose::Jump => draw_roam_walk_or_jump(pixmap, &pal, pose, cat_tf),
    }
}

fn draw_side_head(
    pixmap: &mut Pixmap,
    pal: &SkinPalette,
    cx: f32,
    cy: f32,
    eye_open: f32,
    pupil_scale: f32,
    tf: Transform,
) {
    // Far ear
    let mut ep1 = PathBuilder::new();
    ep1.move_to(cx + 2.0, cy - 20.0);
    ep1.line_to(cx + 13.0, cy - 39.0);
    ep1.line_to(cx + 18.0, cy - 16.0);
    ep1.close();
    if let Some(e) = ep1.finish() {
        fill_solid(pixmap, &e, pal.fur_shade, tf);
        stroke_solid(pixmap, &e, pal.outline, 2.0, tf);
    }

    // Head oval
    if let Some(head) = oval_path(cx, cy, 27.0, 23.0) {
        fill_vertical_grad(
            pixmap,
            &head,
            cx,
            cy - 23.0,
            cy + 23.0,
            pal.fur_highlight,
            pal.fur_main,
            tf,
        );
        stroke_solid(pixmap, &head, pal.outline, 2.2, tf);
    }

    // Near ear
    let mut ep2 = PathBuilder::new();
    ep2.move_to(cx - 14.0, cy - 16.0);
    ep2.line_to(cx - 10.0, cy - 40.0);
    ep2.line_to(cx + 4.0, cy - 21.0);
    ep2.close();
    if let Some(e) = ep2.finish() {
        fill_solid(pixmap, &e, pal.fur_main, tf);
        stroke_solid(pixmap, &e, pal.outline, 2.1, tf);
    }
    let mut iep = PathBuilder::new();
    iep.move_to(cx - 11.0, cy - 18.0);
    iep.line_to(cx - 9.0, cy - 34.0);
    iep.line_to(cx, cy - 21.0);
    iep.close();
    if let Some(ie) = iep.finish() {
        fill_solid(pixmap, &ie, pal.ear_inner, tf);
    }

    // Tabby forehead stripes
    if let Some(stripe_col) = pal.stripe {
        for dx in [2.0f32, 8.0] {
            let mut spb = PathBuilder::new();
            spb.move_to(cx + dx, cy - 21.0);
            spb.line_to(cx + dx - 1.5, cy - 13.0);
            if let Some(sp) = spb.finish() {
                stroke_solid(pixmap, &sp, stripe_col, 2.4, tf);
            }
        }
    }

    // Muzzle / blush (facing right)
    if let Some(muz) = oval_path(cx + 15.0, cy + 7.5, 9.5, 6.5) {
        fill_solid(pixmap, &muz, pal.muzzle, tf);
    }
    if let Some(bl) = oval_path(cx + 2.0, cy + 7.5, 4.8, 2.8) {
        fill_solid(pixmap, &bl, pal.blush, tf);
    }

    // Nose + cute kitty mouth
    if let Some(nose) = oval_path(cx + 22.0, cy + 4.5, 2.8, 2.0) {
        fill_solid(pixmap, &nose, pal.nose, tf);
    }
    let mut mpb = PathBuilder::new();
    mpb.move_to(cx + 21.5, cy + 6.5);
    mpb.quad_to(cx + 19.0, cy + 10.5, cx + 16.0, cy + 8.5);
    if let Some(mouth) = mpb.finish() {
        stroke_solid(pixmap, &mouth, pal.outline, 1.3, tf);
    }

    // Eyes (3/4 side view, nicely spaced and proportioned)
    draw_eye(
        pixmap,
        pal,
        cx + 18.5,
        cy - 2.5,
        eye_open,
        pupil_scale,
        0.70,
        tf,
    );
    draw_eye(
        pixmap,
        pal,
        cx + 3.5,
        cy - 2.0,
        eye_open,
        pupil_scale,
        0.74,
        tf,
    );

    // Whiskers
    for dy in [-1.0f32, 3.0] {
        let mut wp = PathBuilder::new();
        wp.move_to(cx + 18.0, cy + 8.0 + dy);
        wp.line_to(cx + 32.0, cy + 6.5 + dy * 1.4);
        if let Some(p) = wp.finish() {
            stroke_solid(pixmap, &p, pal.outline, 1.1, tf);
        }
    }
}

fn draw_side_leg(
    pixmap: &mut Pixmap,
    pal: &SkinPalette,
    hip: (f32, f32),
    paw: (f32, f32),
    far: bool,
    tf: Transform,
) {
    let mid = ((hip.0 + paw.0) * 0.5 - 2.0, (hip.1 + paw.1) * 0.5);
    let mut pb = PathBuilder::new();
    pb.move_to(hip.0, hip.1);
    pb.quad_to(mid.0, mid.1, paw.0, paw.1);
    let fill = if far { pal.fur_shade } else { pal.fur_main };
    if let Some(p) = pb.finish() {
        stroke_solid(pixmap, &p, pal.outline, 11.5, tf);
        if !far {
            if let Some(cap) = oval_path(hip.0, hip.1, 6.2, 6.2) {
                fill_solid(pixmap, &cap, fill, tf);
            }
        }
        stroke_solid(pixmap, &p, fill, 8.0, tf);
    }
    if let Some(mitt) = oval_path(paw.0 + 1.5, paw.1, 5.2, 3.8) {
        fill_solid(pixmap, &mitt, pal.belly, tf);
        stroke_solid(pixmap, &mitt, pal.outline, 1.5, tf);
    }
}

fn draw_roam_walk_or_jump(pixmap: &mut Pixmap, pal: &SkinPalette, pose: &Pose, tf: Transform) {
    let is_jump = pose.roam_sub == RoamSubPose::Jump;
    let ph = pose.walk_phase;
    let bob = if is_jump { -8.0 } else { ph.sin().abs() * -3.5 };
    let body_cx = 92.0;
    let body_cy = 112.0 + bob;

    // Tail
    let wag = pose.tail_phase.sin() * 12.0 * pose.tail_amp;
    let mut tpb = PathBuilder::new();
    tpb.move_to(body_cx - 30.0, body_cy - 2.0);
    tpb.cubic_to(
        body_cx - 48.0,
        body_cy - 14.0 + wag * 0.3,
        body_cx - 56.0,
        body_cy - 34.0 + wag,
        body_cx - 42.0,
        body_cy - 44.0 + wag,
    );
    if let Some(tp) = tpb.finish() {
        stroke_solid(pixmap, &tp, pal.outline, 12.5, tf);
        stroke_solid(pixmap, &tp, pal.fur_main, 8.8, tf);
    }

    // Far legs
    let (fl_dx, fl_dy, bl_dx, bl_dy) = if is_jump {
        (16.0, -4.0, -16.0, -2.0)
    } else {
        (
            ph.sin() * 11.0,
            ph.cos().max(0.0) * -6.0,
            (ph + std::f32::consts::PI).sin() * 11.0,
            (ph + std::f32::consts::PI).cos().max(0.0) * -6.0,
        )
    };
    draw_side_leg(
        pixmap,
        pal,
        (body_cx + 18.0, body_cy + 8.0),
        (body_cx + 22.0 + fl_dx, 141.0 + fl_dy),
        true,
        tf,
    );
    draw_side_leg(
        pixmap,
        pal,
        (body_cx - 20.0, body_cy + 8.0),
        (body_cx - 22.0 + bl_dx, 141.0 + bl_dy),
        true,
        tf,
    );

    // Body
    if let Some(body) = oval_path(body_cx, body_cy, 33.0, 19.0) {
        fill_vertical_grad(
            pixmap,
            &body,
            body_cx,
            body_cy - 19.0,
            body_cy + 19.0,
            pal.fur_highlight,
            pal.fur_shade,
            tf,
        );
        stroke_solid(pixmap, &body, pal.outline, 2.2, tf);
    }

    // Near legs
    let (nr_dx, nr_dy, br_dx, br_dy) = if is_jump {
        (22.0, -8.0, -22.0, -6.0)
    } else {
        (
            (ph + std::f32::consts::PI).sin() * 11.0,
            (ph + std::f32::consts::PI).cos().max(0.0) * -6.0,
            ph.sin() * 11.0,
            ph.cos().max(0.0) * -6.0,
        )
    };
    draw_side_leg(
        pixmap,
        pal,
        (body_cx + 14.0, body_cy + 10.0),
        (body_cx + 16.0 + nr_dx, 142.0 + nr_dy),
        false,
        tf,
    );
    draw_side_leg(
        pixmap,
        pal,
        (body_cx - 16.0, body_cy + 10.0),
        (body_cx - 18.0 + br_dx, 142.0 + br_dy),
        false,
        tf,
    );

    // Head
    draw_side_head(
        pixmap,
        pal,
        body_cx + 28.0,
        body_cy - 22.0,
        pose.eye_open,
        pose.pupil_scale,
        tf,
    );
}

fn draw_roam_sit(pixmap: &mut Pixmap, pal: &SkinPalette, pose: &Pose, tf: Transform) {
    let cx = 96.0;
    let cy = 116.0 + pose.body_dy;

    let wag = pose.tail_phase.sin() * 10.0 * pose.tail_amp;
    let mut tpb = PathBuilder::new();
    tpb.move_to(cx - 20.0, cy + 20.0);
    tpb.cubic_to(
        cx - 46.0,
        cy + 22.0,
        cx - 50.0,
        cy - 6.0 + wag,
        cx - 36.0,
        cy - 16.0 + wag,
    );
    if let Some(tp) = tpb.finish() {
        stroke_solid(pixmap, &tp, pal.outline, 12.5, tf);
        stroke_solid(pixmap, &tp, pal.fur_main, 8.8, tf);
    }

    // Seated pear body
    if let Some(body) = oval_path(cx - 2.0, cy + 4.0, 25.0, 26.0) {
        fill_vertical_grad(
            pixmap,
            &body,
            cx,
            cy - 22.0,
            cy + 30.0,
            pal.fur_highlight,
            pal.fur_shade,
            tf,
        );
        stroke_solid(pixmap, &body, pal.outline, 2.2, tf);
    }
    if let Some(belly) = oval_path(cx + 8.0, cy + 7.0, 12.0, 16.0) {
        fill_solid(pixmap, &belly, pal.belly, tf);
    }

    draw_side_leg(
        pixmap,
        pal,
        (cx + 12.0, cy + 4.0),
        (cx + 16.0, 142.0),
        false,
        tf,
    );
    draw_side_head(
        pixmap,
        pal,
        cx + 10.0,
        cy - 28.0,
        pose.eye_open,
        pose.pupil_scale,
        tf,
    );
}

fn draw_roam_loaf(pixmap: &mut Pixmap, pal: &SkinPalette, pose: &Pose, tf: Transform) {
    let cx = 98.0;
    let cy = 124.0 + pose.body_dy * 0.5;

    let wag = pose.tail_phase.sin() * 6.0 * pose.tail_amp;
    let mut tpb = PathBuilder::new();
    tpb.move_to(cx - 32.0, cy + 12.0);
    tpb.quad_to(cx - 48.0, cy + 4.0 + wag, cx - 38.0, cy - 8.0 + wag);
    if let Some(tp) = tpb.finish() {
        stroke_solid(pixmap, &tp, pal.outline, 12.0, tf);
        stroke_solid(pixmap, &tp, pal.fur_main, 8.4, tf);
    }

    if let Some(loaf) = oval_path(cx - 4.0, cy + 2.0, 36.0, 20.0) {
        fill_vertical_grad(
            pixmap,
            &loaf,
            cx,
            cy - 18.0,
            cy + 22.0,
            pal.fur_highlight,
            pal.fur_shade,
            tf,
        );
        stroke_solid(pixmap, &loaf, pal.outline, 2.2, tf);
    }

    draw_side_head(
        pixmap,
        pal,
        cx + 22.0,
        cy - 12.0,
        pose.eye_open,
        pose.pupil_scale,
        tf,
    );
}

fn draw_roam_groom(pixmap: &mut Pixmap, pal: &SkinPalette, pose: &Pose, tf: Transform) {
    let cx = 96.0;
    let cy = 116.0;
    if let Some(body) = oval_path(cx - 2.0, cy + 4.0, 25.0, 26.0) {
        fill_vertical_grad(
            pixmap,
            &body,
            cx,
            cy - 22.0,
            cy + 30.0,
            pal.fur_highlight,
            pal.fur_shade,
            tf,
        );
        stroke_solid(pixmap, &body, pal.outline, 2.2, tf);
    }
    draw_side_head(pixmap, pal, cx + 10.0, cy - 28.0, 0.0, 1.0, tf);
    let lick = pose.groom_phase.sin() * 6.0;
    draw_side_leg(
        pixmap,
        pal,
        (cx + 12.0, cy + 4.0),
        (cx + 22.0, cy - 14.0 + lick),
        false,
        tf,
    );
}

fn draw_roam_sleep(pixmap: &mut Pixmap, pal: &SkinPalette, pose: &Pose, tf: Transform) {
    let cx = 100.0;
    let cy = 128.0;
    let breathe = (pose.tail_phase * 1.4).sin() * 1.2;

    if let Some(ball) = oval_path(cx, cy, 36.0, 19.0 + breathe) {
        fill_vertical_grad(
            pixmap,
            &ball,
            cx,
            cy - 20.0,
            cy + 20.0,
            pal.fur_highlight,
            pal.fur_shade,
            tf,
        );
        stroke_solid(pixmap, &ball, pal.outline, 2.2, tf);
    }
    // Tail wrapped smoothly around front
    let mut tpb = PathBuilder::new();
    tpb.move_to(cx - 28.0, cy + 6.0);
    tpb.cubic_to(
        cx - 10.0,
        cy + 22.0,
        cx + 24.0,
        cy + 20.0,
        cx + 32.0,
        cy + 6.0,
    );
    if let Some(tp) = tpb.finish() {
        stroke_solid(pixmap, &tp, pal.outline, 12.0, tf);
        stroke_solid(pixmap, &tp, pal.fur_main, 8.5, tf);
    }
    draw_side_head(
        pixmap,
        pal,
        cx + 16.0,
        cy - 7.0 + breathe * 0.5,
        0.0,
        1.0,
        tf,
    );
}

fn draw_roam_dragged(pixmap: &mut Pixmap, pal: &SkinPalette, pose: &Pose, tf: Transform) {
    let cx = 100.0;
    let cy = 88.0;
    let sway = pose.tail_phase.sin() * 5.0;

    // Stretched long-cat torso
    if let Some(body) = oval_path(cx, cy + 8.0, 21.0, 36.0) {
        fill_vertical_grad(
            pixmap,
            &body,
            cx,
            cy - 28.0,
            cy + 44.0,
            pal.fur_highlight,
            pal.fur_shade,
            tf,
        );
        stroke_solid(pixmap, &body, pal.outline, 2.2, tf);
    }
    if let Some(belly) = oval_path(cx + 5.0, cy + 12.0, 11.0, 24.0) {
        fill_solid(pixmap, &belly, pal.belly, tf);
    }
    // Dangling hind legs
    draw_side_leg(
        pixmap,
        pal,
        (cx - 8.0, cy + 38.0),
        (cx - 10.0 + sway, cy + 64.0),
        true,
        tf,
    );
    draw_side_leg(
        pixmap,
        pal,
        (cx + 6.0, cy + 38.0),
        (cx + 8.0 + sway, cy + 65.0),
        false,
        tf,
    );
    // Dangling front legs
    draw_side_leg(
        pixmap,
        pal,
        (cx + 12.0, cy - 6.0),
        (cx + 16.0 - sway * 0.7, cy + 20.0),
        false,
        tf,
    );

    draw_side_head(pixmap, pal, cx + 4.0, cy - 30.0, 1.0, 1.7, tf);
}
