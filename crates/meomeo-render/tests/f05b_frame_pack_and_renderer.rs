//! Batch 3 coverage for custom frame packs and renderer edge cases.
//!
//! Everything below is written against the public `meomeo_render` / `meomeo_core`
//! API only: packs are assembled from decoded PNG data or from hand-painted
//! sheets and then rendered through `Renderer`, so every assertion is about the
//! resulting canvas bytes rather than about internal selection helpers.

use meomeo_core::brain::{DESK_CANVAS_H, DESK_CANVAS_W, ROAM_CANVAS_H, ROAM_CANVAS_W};
use meomeo_core::{
    BubbleKind, DeskSubPose, HeadAccessory, KeyPopup, LeftPawMode, PomodoroHud, PomodoroPhase,
    Pose, RoamSubPose, SkinId, DESK_PACK_AWAY_CELL, DESK_PACK_COLS, DESK_PACK_ROWS,
    DESK_PACK_SMOOTH_ROWS, ROAM_PACK_COLS, ROAM_PACK_ROWS,
};
use meomeo_render::frame_pack::{
    cell_has_visible_pixels, compose_cells_into_sheet, decode_png_rgba, decode_png_rgba_typed,
    detect_pack_source_scale, premultiply_layer, scale_rgba_nearest, FramePackImportError,
    LoadedFrameLayer, LoadedFramePack, MAX_FRAME_PNG_BYTES, MAX_FRAME_PNG_DIM,
    MAX_FRAME_PNG_PIXELS,
};
use meomeo_render::sprites::{DESK_CELL_H, DESK_CELL_W, ROAM_CELL_H, ROAM_CELL_W};
use meomeo_render::{DeskRenderOpts, Renderer};
use tiny_skia::Pixmap;

const RED: [u8; 4] = [220, 40, 60, 255];
const GREEN: [u8; 4] = [40, 210, 90, 255];
const BLUE: [u8; 4] = [40, 90, 220, 255];
const MAGENTA: [u8; 4] = [220, 60, 210, 255];
const YELLOW: [u8; 4] = [240, 210, 60, 255];
const CYAN: [u8; 4] = [40, 220, 220, 255];
const ORANGE: [u8; 4] = [255, 140, 0, 255];
const DARK_GREEN: [u8; 4] = [20, 120, 60, 255];
const PURPLE: [u8; 4] = [150, 60, 220, 255];
const SCENE_LEFT: [u8; 4] = [0, 60, 200, 255];
const SCENE_RIGHT: [u8; 4] = [0, 160, 0, 255];
const SCENE_BAND: [u8; 4] = [200, 40, 120, 255];

const TRANSPARENT: [u8; 4] = [0, 0, 0, 0];

/// A rendered frame: canvas size plus unpremultiplied RGBA8 bytes.
struct Frame {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Frame {
    fn from_pixmap(pixmap: &Pixmap) -> Frame {
        Frame {
            width: pixmap.width(),
            height: pixmap.height(),
            rgba: pixmap.data().to_vec(),
        }
    }

    fn px(&self, x: u32, y: u32) -> [u8; 4] {
        assert!(
            x < self.width && y < self.height,
            "sample out of canvas bounds"
        );
        let idx = ((y * self.width + x) * 4) as usize;
        [
            self.rgba[idx],
            self.rgba[idx + 1],
            self.rgba[idx + 2],
            self.rgba[idx + 3],
        ]
    }

    fn opaque_count(&self) -> usize {
        self.rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|px| px[3] == 255)
            .count()
    }

    fn count_not(&self, rect: (u32, u32, u32, u32), color: [u8; 4]) -> usize {
        let mut count = 0;
        for y in rect.1..rect.3 {
            for x in rect.0..rect.2 {
                if self.px(x, y) != color {
                    count += 1;
                }
            }
        }
        count
    }

    fn assert_region_eq(&self, other: &Frame, rect: (u32, u32, u32, u32)) {
        for y in rect.1..rect.3 {
            for x in rect.0..rect.2 {
                assert_eq!(
                    self.px(x, y),
                    other.px(x, y),
                    "region pixel mismatch at ({x}, {y}) for rect {rect:?}"
                );
            }
        }
    }

    fn region_differs_from(&self, other: &Frame, rect: (u32, u32, u32, u32)) -> bool {
        (rect.1..rect.3).any(|y| (rect.0..rect.2).any(|x| self.px(x, y) != other.px(x, y)))
    }
}

/// A paint sheet laid out as an atlas of uniform cells.
struct Sheet {
    width: u32,
    height: u32,
    cell_w: u32,
    cell_h: u32,
    rgba: Vec<u8>,
}

impl Sheet {
    fn new(cols: u32, rows: u32, cell_w: u32, cell_h: u32) -> Sheet {
        let width = cols * cell_w;
        let height = rows * cell_h;
        Sheet {
            width,
            height,
            cell_w,
            cell_h,
            rgba: vec![0; (width * height * 4) as usize],
        }
    }

    fn desk(cols: u32, rows: u32) -> Sheet {
        Sheet::new(cols, rows, DESK_CELL_W, DESK_CELL_H)
    }

    fn roam(cols: u32, rows: u32) -> Sheet {
        Sheet::new(cols, rows, ROAM_CELL_W, ROAM_CELL_H)
    }

    fn set_px(&mut self, x: u32, y: u32, color: [u8; 4]) {
        let idx = ((y * self.width + x) * 4) as usize;
        self.rgba[idx..idx + 4].copy_from_slice(&color);
    }

    fn fill_cell(&mut self, col: u32, row: u32, color: [u8; 4]) {
        let (cell_w, cell_h) = (self.cell_w, self.cell_h);
        self.fill_cell_rect(col, row, (0, 0, cell_w, cell_h), color);
    }

    /// Paints `(x, y, w, h)` inside one cell of the atlas.
    fn fill_cell_rect(&mut self, col: u32, row: u32, rect: (u32, u32, u32, u32), color: [u8; 4]) {
        let (x, y, w, h) = rect;
        assert!(
            x + w <= self.cell_w && y + h <= self.cell_h,
            "cell rect must stay inside one cell"
        );
        for local_y in y..y + h {
            for local_x in x..x + w {
                let px = col * self.cell_w + local_x;
                let py = row * self.cell_h + local_y;
                self.set_px(px, py, color);
            }
        }
    }

    fn into_layer(self) -> LoadedFrameLayer {
        premultiply_layer(&self.rgba, self.width, self.height)
    }
}

fn pack(
    id: &str,
    desk: Option<LoadedFrameLayer>,
    has_desk_away: bool,
    desk_smooth: bool,
    roam: Option<LoadedFrameLayer>,
) -> LoadedFramePack {
    LoadedFramePack {
        id: id.to_string(),
        desk,
        has_desk_away,
        desk_smooth,
        roam,
        desk_accessories: Vec::new(),
        roam_accessories: Vec::new(),
        state_hash: id.len() as u64,
        source_scale: 1,
    }
}

fn desk_opts(
    flip: bool,
    show_popups: bool,
    hud: Option<PomodoroHud>,
    head_accessory: HeadAccessory,
) -> DeskRenderOpts {
    DeskRenderOpts {
        show_key_popups: show_popups,
        show_kpm_badge: false,
        kpm: 0,
        desk_flip_horizontal: flip,
        pomodoro_hud: hud,
        head_accessory,
        ..DeskRenderOpts::default()
    }
}

fn desk_render(
    renderer: &mut Renderer,
    pose: &Pose,
    popups: &[KeyPopup],
    draw_cat: bool,
    opts: &DeskRenderOpts,
) -> Frame {
    let pixmap = renderer
        .render_desk_with_popups(
            pose,
            popups,
            SkinId::Black,
            draw_cat,
            BubbleKind::None,
            0.0,
            1.0,
            opts,
        )
        .expect("desk render produces a pixmap");
    Frame::from_pixmap(pixmap)
}

fn desk_pack_render(pack: LoadedFramePack, pose: &Pose, draw_cat: bool) -> Frame {
    let mut renderer = Renderer::new();
    renderer.set_frame_pack(Some(pack));
    let opts = desk_opts(false, false, None, HeadAccessory::None);
    desk_render(&mut renderer, pose, &[], draw_cat, &opts)
}

fn roam_render(renderer: &mut Renderer, pose: &Pose, accessory: HeadAccessory) -> Frame {
    let pixmap = renderer
        .render_roam(
            pose,
            SkinId::Black,
            None,
            accessory,
            BubbleKind::None,
            0.0,
            1.0,
        )
        .expect("roam render produces a pixmap");
    Frame::from_pixmap(pixmap)
}

fn png_indexed(
    width: u32,
    height: u32,
    palette: &[[u8; 3]],
    trns: Option<u8>,
    indices: &[u8],
) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_depth(png::BitDepth::Eight);
        let flat: Vec<u8> = palette.iter().flatten().copied().collect();
        encoder.set_palette(flat);
        if let Some(alpha) = trns {
            encoder.set_trns(vec![alpha]);
        }
        let mut writer = encoder.write_header().expect("indexed png header");
        writer.write_image_data(indices).expect("indexed png data");
    }
    out
}

fn png_rgba16(width: u32, height: u32, samples: &[u16]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(samples.len() * 2);
    for sample in samples {
        bytes.extend_from_slice(&sample.to_be_bytes());
    }
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Sixteen);
        let mut writer = encoder.write_header().expect("rgba16 png header");
        writer.write_image_data(&bytes).expect("rgba16 png data");
    }
    out
}

fn png_rgba8(width: u32, height: u32, color: [u8; 4]) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for _ in 0..(width * height) {
        pixels.extend_from_slice(&color);
    }
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("rgba8 png header");
        writer.write_image_data(&pixels).expect("rgba8 png data");
    }
    out
}

#[test]
fn png_decode_expands_indexed_and_sixteen_bit_and_enforces_safety_limits() {
    assert_eq!(MAX_FRAME_PNG_BYTES, 8 * 1024 * 1024);
    assert_eq!(MAX_FRAME_PNG_DIM, 4096);
    assert_eq!(MAX_FRAME_PNG_PIXELS, 16_777_216);

    // Indexed palette + tRNS expands to RGBA; palette entry 1 keeps alpha 255.
    let palette = [[10u8, 20, 30], [200, 100, 50]];
    let indexed = png_indexed(3, 2, &palette, Some(60), &[0, 1, 0, 1, 0, 1]);
    let (idx_w, idx_h, idx_rgba) = decode_png_rgba(&indexed).expect("indexed png decodes");
    assert_eq!((idx_w, idx_h), (3, 2));
    assert_eq!(
        idx_rgba,
        [
            10, 20, 30, 60, 200, 100, 50, 255, 10, 20, 30, 60, 200, 100, 50, 255, 10, 20, 30, 60,
            200, 100, 50, 255,
        ]
    );

    // The same indexed image without tRNS stays fully opaque.
    let opaque = png_indexed(2, 1, &palette, None, &[0, 1]);
    let (op_w, op_h, op_rgba) = decode_png_rgba(&opaque).expect("opaque indexed png decodes");
    assert_eq!((op_w, op_h), (2, 1));
    assert_eq!(op_rgba, [10, 20, 30, 255, 200, 100, 50, 255]);

    // 16 bit samples are truncated to their most significant byte (STRIP_16).
    let sixteen = png_rgba16(
        2,
        1,
        &[
            0xFFFF, 0x8000, 0x0000, 0xFFFF, 0x1234, 0xABCD, 0x0001, 0xFEDC,
        ],
    );
    let (deep_w, deep_h, deep_rgba) = decode_png_rgba(&sixteen).expect("16 bit png decodes");
    assert_eq!((deep_w, deep_h), (2, 1));
    assert_eq!(deep_rgba, [255, 128, 0, 255, 0x12, 0xAB, 0x00, 0xFE]);

    // Empty input is rejected before touching the decoder.
    let empty_err = decode_png_rgba(&[]).expect_err("empty payload must fail");
    assert_eq!(empty_err, FramePackImportError::InvalidPng.to_string());

    // Oversized payloads are rejected by the 8 MiB cap before any decoding.
    let mut oversized = png_rgba8(1, 1, [1, 2, 3, 255]);
    assert!(oversized.len() < MAX_FRAME_PNG_BYTES);
    oversized.resize(MAX_FRAME_PNG_BYTES + 1, 0);
    let size_err = decode_png_rgba(&oversized).expect_err("oversized payload must fail");
    assert!(
        size_err.contains("exceeds"),
        "unexpected oversize error: {size_err}"
    );

    // Dimension bombs are rejected, the exact limit still decodes.
    let bomb = png_rgba8(MAX_FRAME_PNG_DIM + 1, 1, [0, 0, 0, 255]);
    let dim_err = decode_png_rgba(&bomb).expect_err("dimension bomb must fail");
    assert_eq!(
        dim_err,
        FramePackImportError::DimensionsTooLarge.to_string()
    );
    let limit_ok = png_rgba8(MAX_FRAME_PNG_DIM, 1, [9, 8, 7, 255]);
    let (limit_w, limit_h, limit_rgba) = decode_png_rgba(&limit_ok).expect("limit size decodes");
    assert_eq!((limit_w, limit_h), (MAX_FRAME_PNG_DIM, 1));
    assert_eq!(limit_rgba.len(), (MAX_FRAME_PNG_DIM * 4) as usize);

    // A decoded PNG is usable as pack content: the 1x1 palette pixel is scaled
    // to a full 5x3 sheet and shows up as the rendered Idle cell.
    let tint = png_indexed(1, 1, &[[12, 200, 120]], None, &[0]);
    let (tint_w, tint_h, tint_rgba) = decode_png_rgba(&tint).expect("tint png decodes");
    assert_eq!((tint_w, tint_h), (1, 1));
    assert_eq!(tint_rgba, [12, 200, 120, 255]);
    let scaled = scale_rgba_nearest(
        &tint_rgba,
        tint_w,
        tint_h,
        DESK_CELL_W * DESK_PACK_COLS,
        DESK_CELL_H * DESK_PACK_ROWS,
    );
    let layer = premultiply_layer(
        &scaled,
        DESK_CELL_W * DESK_PACK_COLS,
        DESK_CELL_H * DESK_PACK_ROWS,
    );
    let tint_frame = desk_pack_render(
        pack("tint", Some(layer), false, false, None),
        &Pose::default(),
        true,
    );
    assert_eq!(tint_frame.px(180, 180), [12, 200, 120, 255]);
}

#[test]
fn smooth_five_by_four_pack_renders_intermediate_cells_and_standard_pack_falls_back() {
    let smooth = || {
        let mut sheet = Sheet::desk(DESK_PACK_COLS, DESK_PACK_SMOOTH_ROWS);
        sheet.fill_cell(0, 0, RED);
        sheet.fill_cell(2, 0, BLUE);
        sheet.fill_cell(0, 3, GREEN);
        sheet.fill_cell(1, 3, MAGENTA);
        sheet.fill_cell(4, 3, YELLOW);
        pack("smooth", Some(sheet.into_layer()), false, true, None)
    };
    let standard = || {
        let mut sheet = Sheet::desk(DESK_PACK_COLS, DESK_PACK_ROWS);
        sheet.fill_cell(0, 0, RED);
        sheet.fill_cell(2, 0, BLUE);
        pack("standard", Some(sheet.into_layer()), false, false, None)
    };

    let base_pose = Pose::default();
    let smooth_base = desk_pack_render(smooth(), &base_pose, true);
    assert_eq!(
        (smooth_base.width, smooth_base.height),
        (DESK_CANVAS_W as u32, DESK_CANVAS_H as u32)
    );
    assert_eq!(smooth_base.px(180, 180), RED);

    // Half blink uses the extra row (0,3) instead of the base cell (0,0).
    let half_blink = Pose {
        eye_open: 0.5,
        ..Pose::default()
    };
    let smooth_blink = desk_pack_render(smooth(), &half_blink, true);
    assert_eq!(smooth_blink.px(180, 180), GREEN);
    assert_ne!(smooth_blink.rgba, smooth_base.rgba);

    // A raised-but-mid left paw uses the intermediate (1,3) cell.
    let left_mid = Pose {
        left_paw_mode: LeftPawMode::Mid,
        ..Pose::default()
    };
    let smooth_mid = desk_pack_render(smooth(), &left_mid, true);
    assert_eq!(smooth_mid.px(180, 180), MAGENTA);
    assert_ne!(smooth_mid.rgba, smooth_base.rgba);

    // A music pose at beat phase 0 hits the smooth (4,3) cell.
    let music = Pose {
        desk_sub: DeskSubPose::ListeningMusic { beat_phase: 0.0 },
        ..Pose::default()
    };
    let smooth_music = desk_pack_render(smooth(), &music, true);
    assert_eq!(smooth_music.px(180, 180), YELLOW);
    assert_ne!(smooth_music.rgba, smooth_base.rgba);

    // A standard 5x3 pack has no intermediate row: every state falls back to a
    // base cell that the pack actually provides.
    let std_blink = desk_pack_render(standard(), &half_blink, true);
    assert_eq!(std_blink.px(180, 180), RED);
    let std_mid = desk_pack_render(standard(), &left_mid, true);
    assert_eq!(std_mid.px(180, 180), BLUE);
    let std_music = desk_pack_render(standard(), &music, true);
    assert_eq!(std_music.px(180, 180), RED);

    assert_ne!(smooth_mid.px(180, 180), std_mid.px(180, 180));
    assert_ne!(smooth_blink.px(180, 180), std_blink.px(180, 180));
}

#[test]
fn desk_away_cell_and_independent_desk_roam_pack_fallbacks() {
    assert_eq!(DESK_PACK_AWAY_CELL, 14);
    assert_eq!(
        (
            DESK_PACK_AWAY_CELL % DESK_PACK_COLS as usize,
            DESK_PACK_AWAY_CELL / DESK_PACK_COLS as usize
        ),
        (4, 2)
    );
    let band_pixels = ((DESK_CELL_W * 2) * (DESK_CELL_H * 2)) as usize;
    let hidden_pose = Pose::default();

    let away_pack = |flag: bool, with_cell: bool| {
        let mut sheet = Sheet::desk(DESK_PACK_COLS, DESK_PACK_ROWS);
        sheet.fill_cell(0, 0, RED);
        if with_cell {
            sheet.fill_cell(4, 2, CYAN);
        }
        pack("away", Some(sheet.into_layer()), flag, false, None)
    };

    let away_frame = desk_pack_render(away_pack(true, true), &hidden_pose, false);
    assert_eq!(
        (away_frame.width, away_frame.height),
        (DESK_CANVAS_W as u32, DESK_CANVAS_H as u32)
    );
    assert_eq!(away_frame.opaque_count(), band_pixels);
    assert_eq!(away_frame.px(30, 64), CYAN);
    assert_eq!(away_frame.px(31, 65), CYAN);
    assert_eq!(away_frame.px(329, 303), CYAN);
    assert_eq!(away_frame.px(29, 65), TRANSPARENT);
    assert_eq!(away_frame.px(30, 63)[3], 0);

    // No visible cell 14 means no away frame at all, even with the flag on.
    let blank_cell = desk_pack_render(away_pack(true, false), &hidden_pose, false);
    assert_eq!(blank_cell.opaque_count(), 0);
    // A visible cell 14 is ignored unless the pack declares the away frame.
    let no_flag = desk_pack_render(away_pack(false, true), &hidden_pose, false);
    assert_eq!(no_flag.opaque_count(), 0);
    // With a cat sprite requested the away cell is never used.
    let cat_frame = desk_pack_render(away_pack(true, true), &hidden_pose, true);
    assert_eq!(cat_frame.px(31, 65), RED);
    assert_ne!(cat_frame.rgba, away_frame.rgba);

    // Desk-only pack: the roam renderer keeps using the built-in atlas.
    let walk = Pose {
        roam_sub: RoamSubPose::Walk,
        walk_phase: 0.0,
        ..Pose::default()
    };
    let baseline_roam = roam_render(&mut Renderer::new(), &walk, HeadAccessory::None);
    assert_eq!(
        (baseline_roam.width, baseline_roam.height),
        (ROAM_CANVAS_W as u32, ROAM_CANVAS_H as u32)
    );
    assert_ne!(baseline_roam.px(100, 100), PURPLE);

    let desk_only = || {
        let mut sheet = Sheet::desk(DESK_PACK_COLS, DESK_PACK_ROWS);
        sheet.fill_cell(0, 0, RED);
        pack("desk-only", Some(sheet.into_layer()), false, false, None)
    };
    let roam_only = || {
        let mut sheet = Sheet::roam(ROAM_PACK_COLS, ROAM_PACK_ROWS);
        sheet.fill_cell(0, 0, PURPLE);
        pack("roam-only", None, false, false, Some(sheet.into_layer()))
    };

    let mut desk_only_renderer = Renderer::new();
    desk_only_renderer.set_frame_pack(Some(desk_only()));
    let desk_only_roam = roam_render(&mut desk_only_renderer, &walk, HeadAccessory::None);
    assert_eq!(desk_only_roam.rgba, baseline_roam.rgba);

    let mut roam_only_renderer = Renderer::new();
    roam_only_renderer.set_frame_pack(Some(roam_only()));
    let roam_pack_frame = roam_render(&mut roam_only_renderer, &walk, HeadAccessory::None);
    assert_eq!(roam_pack_frame.px(100, 100), PURPLE);
    assert_ne!(roam_pack_frame.rgba, baseline_roam.rgba);

    // Roam-only pack: the desk renderer keeps using the built-in sprites.
    let default_opts = desk_opts(false, false, None, HeadAccessory::None);
    let baseline_desk = desk_render(&mut Renderer::new(), &hidden_pose, &[], true, &default_opts);
    let mut roam_pack_desk_renderer = Renderer::new();
    roam_pack_desk_renderer.set_frame_pack(Some(roam_only()));
    let roam_pack_desk = desk_render(
        &mut roam_pack_desk_renderer,
        &hidden_pose,
        &[],
        true,
        &default_opts,
    );
    assert_eq!(roam_pack_desk.rgba, baseline_desk.rgba);

    let desk_pack_frame = desk_pack_render(desk_only(), &hidden_pose, true);
    assert_eq!(desk_pack_frame.px(180, 180), RED);
    assert_ne!(desk_pack_frame.rgba, baseline_desk.rgba);
}

#[test]
fn desk_flip_mirrors_custom_pack_scene_but_keeps_hud_upright() {
    // Upper band rows 0..64 are left/right asymmetric, rows 64..120 are a
    // uniform colour so the bottom overlays stay flip invariant.
    let scene_pack = || {
        let mut sheet = Sheet::desk(DESK_PACK_COLS, DESK_PACK_ROWS);
        sheet.fill_cell_rect(0, 0, (0, 0, 75, 64), SCENE_LEFT);
        sheet.fill_cell_rect(0, 0, (75, 0, 75, 64), SCENE_RIGHT);
        sheet.fill_cell_rect(0, 0, (0, 64, 150, 56), SCENE_BAND);
        pack("scene", Some(sheet.into_layer()), false, false, None)
    };

    let hud = || PomodoroHud {
        phase: PomodoroPhase::Focus,
        paused: false,
        progress: 0.5,
        label: "25:00".to_string(),
    };
    let popup = KeyPopup {
        label: "A".to_string(),
        x: 195.0,
        y: 0.0,
        age: 0.0,
        is_modifier_only: false,
    };
    let pose = Pose::default();
    let render_with = |flip: bool, popups: &[KeyPopup], hud_value: Option<PomodoroHud>| {
        let mut renderer = Renderer::new();
        renderer.set_frame_pack(Some(scene_pack()));
        let opts = desk_opts(flip, true, hud_value, HeadAccessory::None);
        desk_render(&mut renderer, &pose, popups, true, &opts)
    };

    // Scene-only frames isolate the pack pixels from the overlays.
    let scene_base = render_with(false, &[], None);
    let scene_flip = render_with(true, &[], None);
    assert_ne!(scene_base.rgba, scene_flip.rgba);

    // The scene is mirrored horizontally: canvas column x carries the native
    // column (x - 30) / 2, which the flip maps to native column 149 - n.
    assert_eq!(scene_base.px(40, 128), SCENE_LEFT);
    assert_eq!(scene_base.px(320, 128), SCENE_RIGHT);
    assert_eq!(scene_flip.px(40, 128), SCENE_RIGHT);
    assert_eq!(scene_flip.px(320, 128), SCENE_LEFT);
    for y in 64..304u32 {
        for x in 30..330u32 {
            let native_col = (x - 30) / 2;
            let mirrored_x = 30 + 2 * (149 - native_col) + (x - 30) % 2;
            assert_eq!(
                scene_flip.px(x, y),
                scene_base.px(mirrored_x, y),
                "desk scene not mirrored at ({x}, {y})"
            );
        }
    }

    // The overlays are drawn unflipped, so they stay put in both flip modes and
    // sit on the uniform bottom band.
    let base_frame = render_with(false, std::slice::from_ref(&popup), Some(hud()));
    let flip_frame = render_with(true, std::slice::from_ref(&popup), Some(hud()));
    let hud_rect = (0, 293, 360, 320);
    base_frame.assert_region_eq(&flip_frame, hud_rect);
    let popup_rect = (150, 228, 210, 262);
    base_frame.assert_region_eq(&flip_frame, popup_rect);

    // The HUD really is there, and it disappears without a hud value.
    assert!(base_frame.px(70, 308)[3] >= 240);
    assert!(base_frame.px(250, 308)[3] >= 190);
    assert_eq!(scene_base.px(70, 308), TRANSPARENT);
    assert_eq!(scene_base.px(250, 308), TRANSPARENT);
    assert!(base_frame.region_differs_from(&scene_base, hud_rect));

    // The key popup pill is visible on the uniform band and absent from the
    // hud-only frame, which carries no key popup at all.
    let hud_only = render_with(false, &[], Some(hud()));
    assert_eq!(hud_only.count_not(popup_rect, SCENE_BAND), 0);
    assert!(base_frame.count_not(popup_rect, SCENE_BAND) > 300);
    assert!(base_frame.region_differs_from(&hud_only, popup_rect));
}

#[test]
fn custom_pack_accessory_layers_toggle_and_follow_the_selected_cell() {
    let plain_pack = || {
        let mut sheet = Sheet::desk(DESK_PACK_COLS, DESK_PACK_SMOOTH_ROWS);
        sheet.fill_cell(0, 0, RED);
        sheet.fill_cell(0, 3, DARK_GREEN);
        pack("plain", Some(sheet.into_layer()), false, true, None)
    };
    let accessory_pack = || {
        let mut base = Sheet::desk(DESK_PACK_COLS, DESK_PACK_SMOOTH_ROWS);
        base.fill_cell(0, 0, RED);
        base.fill_cell(0, 3, DARK_GREEN);
        // Full sheet accessory: each cell carries its own patch.
        let mut sheet_acc = Sheet::desk(DESK_PACK_COLS, DESK_PACK_SMOOTH_ROWS);
        sheet_acc.fill_cell_rect(0, 0, (10, 10, 20, 20), CYAN);
        sheet_acc.fill_cell_rect(0, 3, (10, 10, 20, 20), ORANGE);
        // Single cell accessory: always drawn over cell (0,0) local coords.
        let mut cell_acc = Sheet::desk(1, 1);
        cell_acc.fill_cell_rect(0, 0, (100, 80, 20, 20), YELLOW);
        LoadedFramePack {
            id: "accessory".to_string(),
            desk: Some(base.into_layer()),
            has_desk_away: false,
            desk_smooth: true,
            roam: None,
            desk_accessories: vec![sheet_acc.into_layer(), cell_acc.into_layer()],
            roam_accessories: Vec::new(),
            state_hash: 7,
            source_scale: 1,
        }
    };

    // Canvas samples: (55, 90) is the 10..30 native patch, (235, 230) the
    // 100..120 native patch of the single cell accessory.
    let idle_plain = desk_pack_render(plain_pack(), &Pose::default(), true);
    let idle_accessory = desk_pack_render(accessory_pack(), &Pose::default(), true);
    assert_eq!(idle_plain.px(55, 90), RED);
    assert_eq!(idle_accessory.px(55, 90), CYAN);
    assert_eq!(idle_plain.px(235, 230), RED);
    assert_eq!(idle_accessory.px(235, 230), YELLOW);
    assert_ne!(idle_accessory.rgba, idle_plain.rgba);

    // The sheet accessory follows the selected cell, the single cell one does not.
    let half_blink = Pose {
        eye_open: 0.5,
        ..Pose::default()
    };
    let blink_plain = desk_pack_render(plain_pack(), &half_blink, true);
    let blink_accessory = desk_pack_render(accessory_pack(), &half_blink, true);
    assert_eq!(blink_plain.px(55, 90), DARK_GREEN);
    assert_eq!(blink_accessory.px(55, 90), ORANGE);
    assert_eq!(blink_accessory.px(235, 230), YELLOW);
    assert_ne!(blink_accessory.rgba, blink_plain.rgba);
    assert_ne!(blink_accessory.px(55, 90), idle_accessory.px(55, 90));
}

#[test]
fn head_accessories_hide_in_music_and_sleep_poses() {
    let desk_head_frame = |pose: &Pose, accessory: HeadAccessory| {
        let mut renderer = Renderer::new();
        let opts = desk_opts(false, false, None, accessory);
        desk_render(&mut renderer, pose, &[], true, &opts)
    };

    let music = Pose {
        desk_sub: DeskSubPose::ListeningMusic { beat_phase: 0.0 },
        ..Pose::default()
    };
    let music_none = desk_head_frame(&music, HeadAccessory::None);
    let music_glasses = desk_head_frame(&music, HeadAccessory::Glasses);
    assert_ne!(music_glasses.rgba, music_none.rgba);
    // Beanie and Crown conflict with the headphones drawn in the music pose.
    assert_eq!(
        desk_head_frame(&music, HeadAccessory::Beanie).rgba,
        music_none.rgba
    );
    assert_eq!(
        desk_head_frame(&music, HeadAccessory::Crown).rgba,
        music_none.rgba
    );

    // Control: in the idle pose every head accessory is actually drawn.
    let idle = Pose::default();
    let idle_none = desk_head_frame(&idle, HeadAccessory::None);
    assert_ne!(
        desk_head_frame(&idle, HeadAccessory::Glasses).rgba,
        idle_none.rgba
    );
    assert_ne!(
        desk_head_frame(&idle, HeadAccessory::Beanie).rgba,
        idle_none.rgba
    );
    assert_ne!(
        desk_head_frame(&idle, HeadAccessory::Crown).rgba,
        idle_none.rgba
    );

    // Roam: sleeping cats hide head accessories; walking cats show them.
    let sleep = Pose {
        roam_sub: RoamSubPose::Sleep,
        tail_phase: 0.0,
        ..Pose::default()
    };
    let sleep_none = roam_render(&mut Renderer::new(), &sleep, HeadAccessory::None);
    assert_eq!(
        roam_render(&mut Renderer::new(), &sleep, HeadAccessory::Glasses).rgba,
        sleep_none.rgba
    );
    assert_eq!(
        roam_render(&mut Renderer::new(), &sleep, HeadAccessory::Beanie).rgba,
        sleep_none.rgba
    );
    assert_eq!(
        roam_render(&mut Renderer::new(), &sleep, HeadAccessory::Crown).rgba,
        sleep_none.rgba
    );

    let walk = Pose {
        roam_sub: RoamSubPose::Walk,
        walk_phase: 0.0,
        ..Pose::default()
    };
    let walk_none = roam_render(&mut Renderer::new(), &walk, HeadAccessory::None);
    assert_ne!(
        roam_render(&mut Renderer::new(), &walk, HeadAccessory::Glasses).rgba,
        walk_none.rgba
    );
    assert_ne!(
        roam_render(&mut Renderer::new(), &walk, HeadAccessory::Beanie).rgba,
        walk_none.rgba
    );
    assert_ne!(
        roam_render(&mut Renderer::new(), &walk, HeadAccessory::Crown).rgba,
        walk_none.rgba
    );
    assert_ne!(walk_none.rgba, sleep_none.rgba);
}

#[test]
fn detect_pack_source_scale_matches_exact_hidpi_grids_and_checked_math() {
    assert_eq!(detect_pack_source_scale(750, 360, 5, 3, 150, 120), 1);
    assert_eq!(detect_pack_source_scale(1500, 720, 5, 3, 150, 120), 2);
    assert_eq!(detect_pack_source_scale(3000, 1440, 5, 3, 150, 120), 4);
    assert_eq!(detect_pack_source_scale(750, 480, 5, 4, 150, 120), 1);
    assert_eq!(detect_pack_source_scale(1500, 960, 5, 4, 150, 120), 2);
    assert_eq!(detect_pack_source_scale(3000, 1920, 5, 4, 150, 120), 4);
    assert_eq!(detect_pack_source_scale(504, 384, 6, 4, 84, 96), 1);
    assert_eq!(detect_pack_source_scale(1008, 768, 6, 4, 84, 96), 2);
    assert_eq!(detect_pack_source_scale(2016, 1536, 6, 4, 84, 96), 4);
    assert_eq!(detect_pack_source_scale(1500, 480, 5, 4, 150, 120), 1);
    assert_eq!(detect_pack_source_scale(0, 0, 5, 3, 0, 0), 1);
    assert_eq!(detect_pack_source_scale(100, 100, u32::MAX, 3, 150, 120), 1);
    assert!(!cell_has_visible_pixels(
        &[255; 16],
        u32::MAX,
        u32::MAX,
        1,
        10,
        10
    ));
    assert!(compose_cells_into_sheet(&[], u32::MAX, 2, 10, 10).is_empty());
}

#[test]
fn hidpi_2x_and_4x_frame_packs_render_cleanly_and_keep_1x_nearest() {
    let paint_stripes = |rgba: &mut [u8], sheet_w: u32, col: u32, row: u32, cw: u32, ch: u32| {
        let ox = col * cw;
        let oy = row * ch;
        for y in 0..ch {
            for x in 0..cw {
                let px = if x % 2 == 0 { RED } else { BLUE };
                let i = (((oy + y) * sheet_w + (ox + x)) * 4) as usize;
                rgba[i..i + 4].copy_from_slice(&px);
            }
        }
    };

    // 1x desk stays crisp Nearest-Neighbor (each 1x pixel doubles into 2 identical canvas pixels).
    let (w1, h1) = (DESK_CELL_W * DESK_PACK_COLS, DESK_CELL_H * DESK_PACK_ROWS);
    let mut d1 = vec![0u8; (w1 * h1 * 4) as usize];
    paint_stripes(&mut d1, w1, 0, 0, DESK_CELL_W, DESK_CELL_H);
    let p1 = pack(
        "d1",
        Some(premultiply_layer(&d1, w1, h1)),
        false,
        false,
        None,
    );
    let f1 = desk_pack_render(p1, &Pose::default(), true);
    assert_eq!(f1.px(30, 64), RED);
    assert_eq!(f1.px(31, 64), RED);
    assert_eq!(f1.px(32, 64), BLUE);
    assert_eq!(f1.px(33, 64), BLUE);

    // 2x desk renders 1:1 with canvas pixels at pixel_scale=1.0, supports AWAY cell at 2x,
    // and scales a 1x single-cell accessory up cleanly to 2x.
    let (cw2, ch2) = (DESK_CELL_W * 2, DESK_CELL_H * 2);
    let (w2, h2) = (cw2 * DESK_PACK_COLS, ch2 * DESK_PACK_ROWS);
    let mut d2 = vec![0u8; (w2 * h2 * 4) as usize];
    paint_stripes(&mut d2, w2, 0, 0, cw2, ch2);
    let away_col = (DESK_PACK_AWAY_CELL as u32) % DESK_PACK_COLS;
    let away_row = (DESK_PACK_AWAY_CELL as u32) / DESK_PACK_COLS;
    for y in 0..ch2 {
        for x in 0..cw2 {
            let i = (((away_row * ch2 + y) * w2 + (away_col * cw2 + x)) * 4) as usize;
            d2[i..i + 4].copy_from_slice(&GREEN);
        }
    }
    let mut acc1 = Sheet::desk(1, 1);
    acc1.fill_cell_rect(0, 0, (10, 10, 4, 4), YELLOW);

    // Roam stays 1x while desk is 2x to verify per-layer scale handling.
    let mut r1 = Sheet::roam(ROAM_PACK_COLS, ROAM_PACK_ROWS);
    r1.fill_cell(4, 1, ORANGE);
    let p2 = LoadedFramePack {
        id: "d2-r1".to_string(),
        desk: Some(premultiply_layer(&d2, w2, h2)),
        has_desk_away: true,
        desk_smooth: false,
        roam: Some(r1.into_layer()),
        desk_accessories: vec![acc1.into_layer()],
        roam_accessories: Vec::new(),
        state_hash: 22,
        source_scale: 2,
    };
    let mut renderer = Renderer::new();
    renderer.set_frame_pack(Some(p2));
    let opts = desk_opts(false, false, None, HeadAccessory::None);
    let f2 = desk_render(&mut renderer, &Pose::default(), &[], true, &opts);
    assert_eq!(f2.px(30, 64), RED);
    assert_eq!(f2.px(31, 64), BLUE);
    assert_eq!(f2.px(32, 64), RED);
    // 1x accessory (10..14, 10..14) scaled 2x -> canvas (50..58, 84..92).
    assert_eq!(f2.px(52, 86), YELLOW);
    let f2_away = desk_render(&mut renderer, &Pose::default(), &[], false, &opts);
    assert_eq!(f2_away.px(30, 64), GREEN);
    assert_eq!(f2_away.px(30 + 299, 64 + 239), GREEN);
    let fr1 = roam_render(&mut renderer, &Pose::default(), HeadAccessory::None);
    assert_eq!(fr1.px(16 + 20, 4 + 20), ORANGE);

    // 4x desk downscales smoothly via Bilinear when pixel_scale * DESK_ZOOM < 4.0.
    let (cw4, ch4) = (DESK_CELL_W * 4, DESK_CELL_H * 4);
    let (w4, h4) = (cw4 * DESK_PACK_COLS, ch4 * DESK_PACK_ROWS);
    let mut d4 = vec![0u8; (w4 * h4 * 4) as usize];
    paint_stripes(&mut d4, w4, 0, 0, cw4, ch4);
    let mut p4 = pack(
        "d4",
        Some(premultiply_layer(&d4, w4, h4)),
        false,
        false,
        None,
    );
    p4.source_scale = 4;
    let f4 = desk_pack_render(p4, &Pose::default(), true);
    let sample = f4.px(31, 65);
    assert_eq!(sample[3], 255);
    assert_ne!(sample, RED);
    assert_ne!(sample, BLUE);
    assert!(sample[0] > 0 && sample[2] > 0);
}

#[test]
fn decode_png_rgba_typed_reports_structured_error_variants() {
    assert_eq!(
        decode_png_rgba_typed(&[]),
        Err(FramePackImportError::InvalidPng)
    );
    assert_eq!(
        decode_png_rgba_typed(b"not a png"),
        Err(FramePackImportError::InvalidPng)
    );

    let oversized = vec![0u8; MAX_FRAME_PNG_BYTES + 1];
    assert_eq!(
        decode_png_rgba_typed(&oversized),
        Err(FramePackImportError::FileTooLarge)
    );

    // Crafted IHDR with width = MAX_FRAME_PNG_DIM + 1 triggers DimensionsTooLarge.
    let mut bad_dim = png_rgba8(1, 1, RED);
    bad_dim[16..20].copy_from_slice(&(MAX_FRAME_PNG_DIM + 1).to_be_bytes());
    let crc = {
        let mut c = 0xffff_ffffu32;
        for &b in &bad_dim[12..29] {
            c ^= u32::from(b);
            for _ in 0..8 {
                c = if (c & 1) != 0 {
                    (c >> 1) ^ 0xedb8_8320
                } else {
                    c >> 1
                };
            }
        }
        !c
    };
    bad_dim[29..33].copy_from_slice(&crc.to_be_bytes());
    assert_eq!(
        decode_png_rgba_typed(&bad_dim),
        Err(FramePackImportError::DimensionsTooLarge)
    );

    for variant in [
        FramePackImportError::FileTooLarge,
        FramePackImportError::DimensionsTooLarge,
        FramePackImportError::PixelCountTooLarge,
        FramePackImportError::InvalidPng,
        FramePackImportError::InvalidPackName,
        FramePackImportError::IoError,
        FramePackImportError::InvalidCellSize,
    ] {
        assert!(!variant.to_string().is_empty(), "{variant:?} Display empty");
    }
    assert_eq!(
        decode_png_rgba(&[]).unwrap_err(),
        FramePackImportError::InvalidPng.to_string()
    );
}
