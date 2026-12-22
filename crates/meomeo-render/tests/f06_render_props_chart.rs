//! F06 — Rendering: the 7-day Pomodoro chart, prop/accessory tables, bubble
//! props, the bitmap font and the custom frame-pack pipeline.
//!
//! Everything here goes through the public `meomeo-render` API and mixes in
//! `meomeo-core` types, so it exercises the real cross-crate drawing contract
//! instead of one crate's internals.

use meomeo_core::config::PomodoroDayRecord;
use meomeo_core::{
    build_pomodoro_7day_bars, frame_pack_prompt_spec, BubbleKind, DeskProp, DeskSubPose, Facing,
    FramePackMode, HeadAccessory, KeyPopup, Lang, PomodoroChartBar, PomodoroHud, PomodoroPhase,
    Pose, RoamSubPose, SkinId, DESK_PACK_COLS, DESK_PACK_ROWS, DESK_PACK_SMOOTH_ROWS,
    ROAM_PACK_COLS, ROAM_PACK_ROWS,
};
use meomeo_render::chart::{render_pomodoro_chart_bgra, render_pomodoro_chart_bgra_with_layout};
use meomeo_render::font;
use meomeo_render::frame_pack::{
    cell_has_visible_pixels, compose_cells_into_sheet, cut_sheet_into_cells, decode_png_rgba,
    desk_pack_cell_for_pose, encode_rgba_png, generate_template_grid_png, premultiply_layer,
    scale_rgba_nearest, LoadedFrameLayer, MAX_FRAME_PNG_BYTES,
};
use meomeo_render::props::{draw_bubble, oval_path, rounded_rect_path};
use meomeo_render::roam_sprite_cell;
use meomeo_render::sprites::{
    composite_premul_cell_onto, desk_prop_meta, head_accessory_meta, AccessoryLayer, DESK_CELL_H,
    DESK_CELL_W, DESK_PROP_TABLE, HEAD_ACCESSORY_TABLE, ROAM_CELL_H, ROAM_CELL_W,
};
use meomeo_render::{DeskRenderOpts, Renderer};

const CHART_W: u32 = 224;
const CHART_H: u32 = 112;

fn bar(weekday: u8, sessions: u32, is_today: bool) -> PomodoroChartBar {
    PomodoroChartBar {
        date: format!("2026-03-{:02}", weekday + 1),
        weekday,
        sessions,
        focus_minutes: sessions * 25,
        is_today,
    }
}

fn sample_chart() -> [PomodoroChartBar; 7] {
    [
        bar(0, 4, false),
        bar(1, 2, false),
        bar(2, 0, false),
        bar(3, 1, false),
        bar(4, 0, false),
        bar(5, 0, false),
        bar(6, 1, true),
    ]
}

fn pixel(bgra: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let i = ((y as usize) * (width as usize) + (x as usize)) * 4;
    [bgra[i], bgra[i + 1], bgra[i + 2], bgra[i + 3]]
}

fn opaque_pixel_count(rgba: &[u8]) -> usize {
    rgba.as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[3] > 0)
        .count()
}

// ---------------------------------------------------------------------------
// Pomodoro chart
// ---------------------------------------------------------------------------

#[test]
fn chart_buffer_matches_the_requested_canvas() {
    let (buf, layout) =
        render_pomodoro_chart_bgra_with_layout(&sample_chart(), CHART_W, CHART_H, Lang::En, true);
    assert_eq!(buf.len(), (CHART_W * CHART_H * 4) as usize);
    assert_eq!(layout.width, CHART_W);
    assert_eq!(layout.height, CHART_H);
    assert_eq!(layout.bars.len(), 7);
    assert_eq!(layout.bars[6].sessions, 1);
    assert!(layout.bars[6].is_today);
    assert!(!layout.bars[0].is_today);
    // Four opaque bytes per pixel: nothing may stay transparent.
    assert_eq!(opaque_pixel_count(&buf), (CHART_W * CHART_H) as usize);
}

#[test]
fn chart_layout_slots_stay_inside_the_canvas_and_in_order() {
    let (_, layout) =
        render_pomodoro_chart_bgra_with_layout(&sample_chart(), CHART_W, CHART_H, Lang::Vi, true);
    let mut last_right = 0i32;
    for (idx, slot) in layout.bars.iter().enumerate() {
        assert!(slot.x_left < slot.x_right, "slot {idx} is inverted");
        assert!(
            slot.x_left >= last_right,
            "slot {idx} overlaps its neighbour"
        );
        assert!(
            slot.x_right <= CHART_W as i32,
            "slot {idx} leaves the canvas"
        );
        assert!(
            slot.bar_top_y <= slot.bar_bottom_y,
            "slot {idx} bar is inverted"
        );
        assert!(slot.bar_bottom_y <= CHART_H as i32);
        if slot.sessions > 0 {
            assert!(
                slot.value_y < slot.bar_top_y,
                "slot {idx} value label overlaps the bar"
            );
            assert!(
                slot.bar_bottom_y - slot.bar_top_y > 2,
                "slot {idx} bar is a stub"
            );
        } else {
            // Empty days draw a 2px baseline stub with no count above it.
            assert_eq!(slot.value_y, slot.bar_bottom_y);
        }
        assert!(
            slot.label_y > slot.bar_bottom_y,
            "slot {idx} day label overlaps the bar"
        );
        last_right = slot.x_right;
    }
    let [x0, y0, x1, y1] = layout.title_rect;
    assert!(x0 >= 0 && y0 >= 0 && x1 > x0 && y1 > y0);
    assert!(x1 <= CHART_W as i32 && y1 <= CHART_H as i32);
}

#[test]
fn chart_bars_grow_with_the_session_count() {
    let (_, layout) =
        render_pomodoro_chart_bgra_with_layout(&sample_chart(), CHART_W, CHART_H, Lang::En, true);
    // Bars share a common baseline, so a taller bar means a smaller top y.
    assert!(layout.bars[0].bar_top_y < layout.bars[1].bar_top_y);
    assert!(layout.bars[1].bar_top_y < layout.bars[3].bar_top_y);
    // Empty days collapse to a two-pixel stub on the baseline.
    for idx in [2usize, 4, 5] {
        let slot = layout.bars[idx];
        assert_eq!(slot.sessions, 0);
        assert!(slot.bar_bottom_y - slot.bar_top_y <= 2);
    }
}

#[test]
fn chart_paints_white_panel_ink_border_and_bgra_bar_colours() {
    let (buf, layout) =
        render_pomodoro_chart_bgra_with_layout(&sample_chart(), CHART_W, CHART_H, Lang::En, true);
    // The outer frame is 2px of ink #141414 in BGRA order.
    for (x, y) in [
        (0u32, 0u32),
        (CHART_W - 1, 0),
        (0, CHART_H - 1),
        (CHART_W - 1, CHART_H - 1),
    ] {
        assert_eq!(
            pixel(&buf, CHART_W, x, y),
            [20, 20, 20, 255],
            "corner {x},{y}"
        );
    }
    // Inside the frame the panel is white.
    assert_eq!(pixel(&buf, CHART_W, 4, 4), [255, 255, 255, 255]);

    let mid_x = |slot: &meomeo_render::PomodoroBarSlot| -> u32 {
        ((slot.x_left + slot.x_right) / 2) as u32
    };
    // Today's bar uses the amber accent (232,157,44) -> BGRA [44,157,232,255].
    let today = &layout.bars[6];
    let y = (today.bar_bottom_y - 3) as u32;
    assert_eq!(
        pixel(&buf, CHART_W, mid_x(today), y),
        [44, 157, 232, 255],
        "today bar fill"
    );
    // Past days use the green accent (38,122,62) -> BGRA [62,122,38,255].
    let past = &layout.bars[0];
    let y = (past.bar_bottom_y - 3) as u32;
    assert_eq!(
        pixel(&buf, CHART_W, mid_x(past), y),
        [62, 122, 38, 255],
        "past bar fill"
    );
}

#[test]
fn chart_is_deterministic_for_identical_input() {
    let bars = sample_chart();
    let a = render_pomodoro_chart_bgra(&bars, CHART_W, CHART_H, Lang::En);
    let b = render_pomodoro_chart_bgra(&bars, CHART_W, CHART_H, Lang::En);
    assert_eq!(a, b);
}

#[test]
fn chart_day_labels_follow_the_language() {
    let bars = sample_chart();
    let vi = render_pomodoro_chart_bgra(&bars, CHART_W, CHART_H, Lang::Vi);
    let en = render_pomodoro_chart_bgra(&bars, CHART_W, CHART_H, Lang::En);
    assert_ne!(
        vi, en,
        "weekday labels must differ between Vietnamese and English"
    );
}

#[test]
fn chart_can_skip_bitmap_labels_without_moving_the_bars() {
    let bars = sample_chart();
    let (labelled, with_labels) =
        render_pomodoro_chart_bgra_with_layout(&bars, CHART_W, CHART_H, Lang::En, true);
    let (bare, without_labels) =
        render_pomodoro_chart_bgra_with_layout(&bars, CHART_W, CHART_H, Lang::En, false);
    assert_eq!(with_labels.bars, without_labels.bars);
    assert_eq!(with_labels.title_rect, without_labels.title_rect);
    assert_ne!(labelled, bare, "disabling labels must remove ink");
}

#[test]
fn chart_handles_degenerate_canvases() {
    let bars = sample_chart();
    for (w, h) in [(0u32, 0u32), (0, 64), (64, 0)] {
        let (buf, layout) = render_pomodoro_chart_bgra_with_layout(&bars, w, h, Lang::En, true);
        assert!(buf.is_empty());
        assert_eq!(layout.width, 0);
        assert_eq!(layout.height, 0);
        assert_eq!(layout.title_rect, [0; 4]);
        assert!(layout.bars.iter().all(|s| *s == Default::default()));
    }
    // Very small canvases still produce a full buffer instead of panicking.
    for (w, h) in [(1u32, 1u32), (8, 8), (20, 12)] {
        let buf = render_pomodoro_chart_bgra(&bars, w, h, Lang::Vi);
        assert_eq!(buf.len(), (w * h * 4) as usize);
    }
}

#[test]
fn chart_agrees_with_the_core_7day_bar_builder() {
    let history = vec![
        PomodoroDayRecord {
            date: "2026-03-09".to_string(),
            sessions: 2,
            focus_minutes: 50,
        },
        PomodoroDayRecord {
            date: "2026-03-11".to_string(),
            sessions: 5,
            focus_minutes: 125,
        },
    ];
    let bars = build_pomodoro_7day_bars(&history, "2026-03-15");
    assert_eq!(bars.len(), 7);
    assert_eq!(bars[6].date, "2026-03-15");
    assert!(bars[6].is_today);

    let (buf, layout) =
        render_pomodoro_chart_bgra_with_layout(&bars, CHART_W, CHART_H, Lang::En, true);
    assert_eq!(buf.len(), (CHART_W * CHART_H * 4) as usize);
    let today_sessions = bars[6].sessions;
    assert_eq!(layout.bars[6].sessions, today_sessions);
    for (bar, slot) in bars.iter().zip(layout.bars.iter()) {
        assert_eq!(bar.sessions, slot.sessions);
        assert_eq!(bar.is_today, slot.is_today);
    }
}

// ---------------------------------------------------------------------------
// Prop / accessory tables and bubbles
// ---------------------------------------------------------------------------

#[test]
fn every_desk_prop_has_a_unique_atlas_cell() {
    assert_eq!(DESK_PROP_TABLE.len(), 4, "mug, plant, lamp, cactus");
    assert!(desk_prop_meta(DeskProp::None).is_none());
    let mut cells = Vec::new();
    for prop in [
        DeskProp::CoffeeMug,
        DeskProp::MiniPlant,
        DeskProp::DeskLamp,
        DeskProp::Cactus,
    ] {
        let meta = desk_prop_meta(prop).unwrap_or_else(|| panic!("{prop:?} has no atlas meta"));
        assert_eq!(meta.prop, prop);
        assert_eq!(meta.layer, AccessoryLayer::OnDesk);
        assert!(
            meta.desk_cell.0 < 5 && meta.desk_cell.1 < 5,
            "{prop:?} is off the atlas"
        );
        assert!(
            !cells.contains(&meta.desk_cell),
            "{prop:?} reuses cell {:?}",
            meta.desk_cell
        );
        cells.push(meta.desk_cell);
    }
}

#[test]
fn every_head_accessory_maps_to_the_head_layer() {
    assert_eq!(HEAD_ACCESSORY_TABLE.len(), 4, "glasses, bow, beanie, crown");
    assert!(head_accessory_meta(HeadAccessory::None).is_none());
    let mut cells = Vec::new();
    for accessory in [
        HeadAccessory::Glasses,
        HeadAccessory::Bow,
        HeadAccessory::Beanie,
        HeadAccessory::Crown,
    ] {
        let meta = head_accessory_meta(accessory).expect("atlas meta");
        assert_eq!(meta.accessory, accessory);
        assert_eq!(meta.layer, AccessoryLayer::OverHead);
        assert!(meta.desk_cell.0 < 5 && meta.desk_cell.1 < 5);
        assert!(
            meta.roam_offset.is_some(),
            "{accessory:?} misses a roam anchor"
        );
        assert!(!cells.contains(&meta.desk_cell));
        cells.push(meta.desk_cell);
    }
    // The beanie and crown cover the ears, so they cannot share headphones.
    for accessory in [HeadAccessory::Beanie, HeadAccessory::Crown] {
        assert!(
            head_accessory_meta(accessory)
                .unwrap()
                .conflicts_with_headphones
        );
    }
    for accessory in [HeadAccessory::Glasses, HeadAccessory::Bow] {
        assert!(
            !head_accessory_meta(accessory)
                .unwrap()
                .conflicts_with_headphones
        );
    }
}

#[test]
fn path_builders_reject_degenerate_geometry() {
    assert!(rounded_rect_path(0.0, 0.0, 40.0, 24.0, 6.0).is_some());
    assert!(oval_path(10.0, 10.0, 6.0, 4.0).is_some());
    // Non-finite or negative extents cannot form a closed path.
    assert!(rounded_rect_path(f32::NAN, 0.0, 40.0, 24.0, 6.0).is_none());
    assert!(oval_path(0.0, 0.0, f32::NAN, 4.0).is_none());
}

#[test]
fn bubbles_draw_ink_only_when_requested() {
    fn bubble_ink(kind: BubbleKind) -> usize {
        let mut pm = tiny_skia::Pixmap::new(80, 80).expect("pixmap");
        draw_bubble(
            &mut pm,
            kind,
            0.0,
            (40.0, 52.0),
            tiny_skia::Transform::identity(),
        );
        pm.data()
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|px| px[3] > 0)
            .count()
    }
    assert_eq!(bubble_ink(BubbleKind::None), 0);
    for kind in [
        BubbleKind::Heart,
        BubbleKind::Zzz,
        BubbleKind::MusicNote,
        BubbleKind::WaterDrop,
    ] {
        assert!(bubble_ink(kind) > 0, "{kind:?} drew nothing");
    }
    // The bob animation only moves the bubble; it must stay visible over time.
    let mut pm = tiny_skia::Pixmap::new(80, 80).expect("pixmap");
    draw_bubble(
        &mut pm,
        BubbleKind::Heart,
        1.7,
        (40.0, 52.0),
        tiny_skia::Transform::identity(),
    );
    assert!(pm.data().as_chunks::<4>().0.iter().any(|px| px[3] > 0));
}

// ---------------------------------------------------------------------------
// Bitmap font
// ---------------------------------------------------------------------------

#[test]
fn text_width_is_linear_in_glyphs_and_pixel_size() {
    assert_eq!(font::measure_text_width("", 2.0), 0.0);
    let w1 = font::measure_text_width("A", 1.0);
    let w2 = font::measure_text_width("AB", 1.0);
    let w4 = font::measure_text_width("ABCD", 1.0);
    assert!(w1 > 0.0);
    assert!(
        (w2 - (w1 * 2.0 + 1.0)).abs() < 1e-4,
        "6px advance, 1px kerning"
    );
    assert!(w4 > w2);
    assert!((font::measure_text_width("AB", 2.0) - w2 * 2.0).abs() < 1e-4);
}

#[test]
fn continuation_glyph_renders_text_inside_the_pixmap() {
    let mut pm = tiny_skia::Pixmap::new(120, 30).expect("pixmap");
    font::draw_text_centered(
        &mut pm,
        "Best 12",
        60.0,
        15.0,
        1.0,
        tiny_skia::Color::BLACK,
        tiny_skia::Transform::identity(),
    );
    let ink = pm
        .data()
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[3] > 0)
        .count();
    assert!(ink > 20, "expected real glyph pixels, found {ink}");
    // Centred text must not touch the canvas edges.
    let width = pm.width() as usize;
    let h = pm.height();
    for y in 0..h {
        for x in 0..width {
            let a = pm.data()[(y as usize * width + x) * 4 + 3];
            if a > 0 {
                assert!(x > 0 && x < width - 1, "ink on the left/right edge");
                assert!(
                    y as usize > 0 && (y as usize) < h as usize - 1,
                    "ink on the top/bottom edge"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Frame packs
// ---------------------------------------------------------------------------

fn gradient_rgba(w: u32, h: u32) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            rgba.extend_from_slice(&[
                (x * 13) as u8,
                (y * 7) as u8,
                ((x + y) * 3) as u8,
                if (x + y) % 5 == 0 { 128 } else { 255 },
            ]);
        }
    }
    rgba
}

#[test]
fn png_round_trip_preserves_every_pixel() {
    let (w, h) = (9u32, 7u32);
    let src = gradient_rgba(w, h);
    let png = encode_rgba_png(&src, w, h).expect("encodes");
    assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));
    let (dw, dh, decoded) = decode_png_rgba(&png).expect("decodes");
    assert_eq!((dw, dh), (w, h));
    assert_eq!(decoded, src);
}

#[test]
fn png_decoder_and_encoder_reject_invalid_input() {
    assert!(decode_png_rgba(&[]).is_err(), "empty bytes");
    assert!(decode_png_rgba(b"definitely not a png").is_err());
    assert!(decode_png_rgba(&[0x89, b'P', b'N', b'G', 0, 0, 0, 0]).is_err());

    // Oversized payloads are refused before decoding.
    let huge = vec![0u8; MAX_FRAME_PNG_BYTES + 1];
    let err = decode_png_rgba(&huge).unwrap_err();
    assert!(err.contains("bytes limit"), "unexpected error: {err}");

    // Encoding validates the buffer size and the dimensions.
    assert!(encode_rgba_png(&[0u8; 4], 4, 4).is_err());
    assert!(encode_rgba_png(&[], 0, 0).is_err());
    assert!(encode_rgba_png(&[0u8; 16], 2, 2).is_ok());
}

#[test]
fn nearest_scaling_keeps_flat_colours_and_handles_empty_input() {
    let src = vec![
        255, 0, 0, 255, 255, 0, 0, 255, 0, 0, 255, 255, 0, 0, 255, 255,
    ];
    let up = scale_rgba_nearest(&src, 2, 2, 4, 4);
    assert_eq!(up.len(), 4 * 4 * 4);
    // Top-left quadrant stays red, bottom-right stays blue.
    assert_eq!(&up[0..4], &[255, 0, 0, 255]);
    assert_eq!(&up[up.len() - 4..], &[0, 0, 255, 255]);
    // Same-size scaling is a pass-through copy.
    assert_eq!(scale_rgba_nearest(&src, 2, 2, 2, 2), src);
    // Degenerate dimensions produce an empty buffer rather than a panic.
    assert!(scale_rgba_nearest(&src, 0, 2, 4, 4).is_empty());
    assert!(scale_rgba_nearest(&src, 2, 2, 0, 4).is_empty());
}

#[test]
fn cutting_and_recomposing_a_sheet_is_lossless() {
    let (cols, rows, cw, ch) = (3u32, 2u32, 8u32, 6u32);
    let sheet_w = cols * cw;
    let sheet_h = rows * ch;
    let mut sheet = vec![0u8; (sheet_w * sheet_h * 4) as usize];
    for row in 0..rows {
        for col in 0..cols {
            let colour = [(col * 60) as u8, (row * 100) as u8, 200, 255];
            for y in row * ch..(row + 1) * ch {
                for x in col * cw..(col + 1) * cw {
                    let i = ((y * sheet_w + x) * 4) as usize;
                    sheet[i..i + 4].copy_from_slice(&colour);
                }
            }
        }
    }
    let cells = cut_sheet_into_cells(&sheet, sheet_w, sheet_h, cols, rows, cw, ch);
    assert_eq!(cells.len(), (cols * rows) as usize);
    for cell in &cells {
        assert_eq!(cell.len(), (cw * ch * 4) as usize);
    }
    let rebuilt = compose_cells_into_sheet(&cells, cols, rows, cw, ch);
    assert_eq!(rebuilt, sheet);
    // Cutting an empty sheet yields no cells instead of panicking.
    assert!(cut_sheet_into_cells(&[], 0, 0, 3, 2, 8, 6).is_empty());
}

#[test]
fn cell_visibility_tracks_the_alpha_channel() {
    let (cw, ch) = (4u32, 3u32);
    let mut sheet = vec![0u8; (cw * 2 * ch * 4) as usize];
    assert!(!cell_has_visible_pixels(&sheet, cw * 2, 0, 0, cw, ch));
    // Paint one pixel inside the second column.
    let idx = (((ch - 1) * cw * 2) + (cw + cw - 1)) * 4;
    sheet[idx as usize + 3] = 255;
    assert!(cell_has_visible_pixels(&sheet, cw * 2, 1, 0, cw, ch));
    assert!(!cell_has_visible_pixels(&sheet, cw * 2, 0, 0, cw, ch));
    // Out-of-range cells report "empty" instead of reading out of bounds.
    assert!(!cell_has_visible_pixels(&sheet, cw * 2, 9, 9, cw, ch));
    assert!(!cell_has_visible_pixels(&sheet, cw * 2, 0, 0, cw * 8, ch));
}

#[test]
fn cell_visibility_filters_ghost_alpha_haze_but_keeps_tiny_real_art() {
    let (cw, ch) = (4u32, 3u32);
    let mut sheet = vec![0u8; (cw * 2 * ch * 4) as usize];

    // Fully transparent pixel: not visible.
    assert!(!cell_has_visible_pixels(&sheet, cw * 2, 0, 0, cw, ch));

    // Ghost-alpha haze below the threshold (alpha 8) is filtered out.
    let ghost_idx = (((ch - 1) * cw * 2) + (cw + cw - 1)) * 4;
    sheet[ghost_idx as usize + 3] = 8;
    assert!(!cell_has_visible_pixels(&sheet, cw * 2, 1, 0, cw, ch));

    // A real pixel at exactly the threshold (alpha 16) still counts.
    sheet[ghost_idx as usize + 3] = 16;
    assert!(cell_has_visible_pixels(&sheet, cw * 2, 1, 0, cw, ch));

    // Reset and paint a tiny single-pixel dot with alpha 32 — still visible art.
    sheet.iter_mut().for_each(|b| *b = 0);
    let dot_idx = 4;
    sheet[dot_idx as usize..][..4].copy_from_slice(&[10, 20, 30, 32]);
    assert!(cell_has_visible_pixels(&sheet, cw * 2, 0, 0, cw, ch));
}

#[test]
fn desk_pack_ignores_only_the_away_cell_and_falls_back() {
    // Cell 14 AWAY is at col 4, row 2 (DESK_PACK_COLS = 5).
    let layer = pack_layer(DESK_PACK_COLS, DESK_PACK_ROWS, &[(4, 2)]);
    // Nothing besides AWAY is painted -> no visible non-away cell.
    assert_eq!(
        desk_pack_cell_for_pose(&Pose::default(), &layer, false),
        (0, 0)
    );
}

#[test]
fn premultiply_layer_scales_colour_by_alpha() {
    let layer = premultiply_layer(&[255, 128, 64, 128, 10, 20, 30, 255, 0, 0, 0, 0], 3, 1);
    assert_eq!((layer.width, layer.height), (3, 1));
    assert_eq!(layer.premul_rgba.len(), 12);
    assert_eq!(layer.premul_rgba[0], 128); // 255 * 128 / 255
    assert_eq!(layer.premul_rgba[1], 64); // 128 * 128 / 255 = 64.25 -> 64
    assert_eq!(layer.premul_rgba[2], 32); // 64 * 128 / 255 = 32.1 -> 32
    assert_eq!(layer.premul_rgba[3], 128);
    // Fully opaque and fully transparent pixels are unchanged.
    assert_eq!(&layer.premul_rgba[4..8], &[10, 20, 30, 255]);
    assert_eq!(&layer.premul_rgba[8..12], &[0, 0, 0, 0]);
}

#[test]
fn template_grids_match_the_pack_geometry() {
    let cases = [
        (FramePackMode::Desk, false, DESK_PACK_COLS, DESK_PACK_ROWS),
        (
            FramePackMode::Desk,
            true,
            DESK_PACK_COLS,
            DESK_PACK_SMOOTH_ROWS,
        ),
        (FramePackMode::Roam, false, ROAM_PACK_COLS, ROAM_PACK_ROWS),
    ];
    for (mode, smooth, cols, rows) in cases {
        let (cw, ch) = if mode == FramePackMode::Desk {
            (DESK_CELL_W, DESK_CELL_H)
        } else {
            (ROAM_CELL_W, ROAM_CELL_H)
        };
        let png = generate_template_grid_png(mode, smooth);
        let (w, h, rgba) = decode_png_rgba(&png).expect("template decodes");
        assert_eq!((w, h), (cols * cw, rows * ch), "{mode:?} smooth={smooth}");
        assert_eq!(rgba.len(), (w * h * 4) as usize);
        // Every cell carries its checkerboard fill and centre guides.
        for row in 0..rows {
            for col in 0..cols {
                assert!(
                    cell_has_visible_pixels(&rgba, w, col, row, cw, ch),
                    "{mode:?} smooth={smooth} cell {col},{row} is blank"
                );
            }
        }
    }
}

#[test]
fn pack_prompt_spec_describes_the_same_grids() {
    let desk = frame_pack_prompt_spec(Some(FramePackMode::Desk), false);
    let smooth = frame_pack_prompt_spec(Some(FramePackMode::Desk), true);
    let roam = frame_pack_prompt_spec(Some(FramePackMode::Roam), false);
    assert!(desk.contains("5x3") || desk.contains("15"));
    assert!(smooth.contains("5x4") || smooth.contains("20"));
    assert!(roam.contains("6x4") || roam.contains("24"));
    assert_ne!(desk, smooth);
    assert_ne!(desk, roam);
}

fn pack_layer(cols: u32, rows: u32, visible: &[(u32, u32)]) -> LoadedFrameLayer {
    let (w, h) = (cols * DESK_CELL_W, rows * DESK_CELL_H);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for &(col, row) in visible {
        for y in row * DESK_CELL_H..(row + 1) * DESK_CELL_H {
            for x in col * DESK_CELL_W..(col + 1) * DESK_CELL_W {
                let i = ((y * w + x) * 4) as usize;
                rgba[i..i + 4].copy_from_slice(&[40, 80, 120, 255]);
            }
        }
    }
    premultiply_layer(&rgba, w, h)
}

#[test]
fn pack_cell_selection_prefers_the_pose_cell_when_present() {
    let hunting = Pose {
        desk_sub: DeskSubPose::Hunting(Facing::Left),
        ..Pose::default()
    };
    let layer = pack_layer(DESK_PACK_COLS, DESK_PACK_ROWS, &[(3, 1)]);
    assert_eq!(desk_pack_cell_for_pose(&hunting, &layer, false), (3, 1));

    // With no matching art the pack falls back to the neutral idle cell.
    let empty = pack_layer(DESK_PACK_COLS, DESK_PACK_ROWS, &[]);
    assert_eq!(desk_pack_cell_for_pose(&hunting, &empty, false), (0, 0));
    assert_eq!(
        desk_pack_cell_for_pose(&Pose::default(), &empty, false),
        (0, 0)
    );

    // Dozing maps to its own cell, and the right-facing hunt mirrors the left one.
    let doze = pack_layer(DESK_PACK_COLS, DESK_PACK_ROWS, &[(2, 1)]);
    assert_eq!(
        desk_pack_cell_for_pose(
            &Pose {
                desk_sub: DeskSubPose::Dozing,
                ..Pose::default()
            },
            &doze,
            false
        ),
        (2, 1)
    );
    let right = pack_layer(DESK_PACK_COLS, DESK_PACK_ROWS, &[(4, 1)]);
    assert_eq!(
        desk_pack_cell_for_pose(
            &Pose {
                desk_sub: DeskSubPose::Hunting(Facing::Right),
                ..Pose::default()
            },
            &right,
            false
        ),
        (4, 1)
    );
}

#[test]
fn smooth_packs_use_the_extra_intermediate_row() {
    let smooth_layer = pack_layer(DESK_PACK_COLS, DESK_PACK_SMOOTH_ROWS, &[(4, 3)]);
    let music = Pose {
        desk_sub: DeskSubPose::ListeningMusic { beat_phase: 0.0 },
        ..Pose::default()
    };
    // Near the zero crossing of the beat the smooth pack prefers the calm cell.
    assert_eq!(desk_pack_cell_for_pose(&music, &smooth_layer, true), (4, 3));
    // Without the smooth toggle the extra row is ignored.
    assert_eq!(
        desk_pack_cell_for_pose(&music, &smooth_layer, false),
        (0, 0)
    );
}

// ---------------------------------------------------------------------------
// Roam atlas mapping
// ---------------------------------------------------------------------------

#[test]
fn roam_poses_map_into_the_6x4_atlas() {
    let subs = [
        RoamSubPose::Walk,
        RoamSubPose::Sit,
        RoamSubPose::Loaf,
        RoamSubPose::Groom,
        RoamSubPose::Sleep,
        RoamSubPose::Dragged,
        RoamSubPose::Jump,
        RoamSubPose::Pounce,
    ];
    for sub in subs {
        for phase in [0.0f32, 0.6, 1.4, 2.9, 5.5] {
            let pose = Pose {
                roam_sub: sub,
                walk_phase: phase,
                tail_phase: phase * 1.7,
                ..Pose::default()
            };
            let (col, row) = roam_sprite_cell(&pose);
            assert!(
                col < ROAM_PACK_COLS && row < ROAM_PACK_ROWS,
                "{sub:?} phase {phase} mapped to out-of-range cell ({col},{row})"
            );
        }
    }
}

#[test]
fn composite_premul_cell_onto_ignores_out_of_bounds_inputs() {
    let mut dst = tiny_skia::Pixmap::new(DESK_CELL_W, DESK_CELL_H).expect("pixmap");
    let before = dst.data().to_vec();
    let short = vec![255u8; 16];
    composite_premul_cell_onto(
        &mut dst,
        &short,
        DESK_CELL_W,
        0,
        0,
        DESK_CELL_W,
        DESK_CELL_H,
        0,
        0,
        false,
        None,
    );
    assert_eq!(dst.data(), before.as_slice());
    let full = vec![255u8; (DESK_CELL_W * DESK_CELL_H * 4) as usize];
    composite_premul_cell_onto(
        &mut dst,
        &full,
        DESK_CELL_W,
        1,
        0,
        DESK_CELL_W,
        DESK_CELL_H,
        0,
        0,
        false,
        None,
    );
    assert_eq!(dst.data(), before.as_slice());
    composite_premul_cell_onto(
        &mut dst,
        &full,
        DESK_CELL_W,
        u32::MAX,
        0,
        DESK_CELL_W,
        DESK_CELL_H,
        0,
        0,
        true,
        None,
    );
    assert_eq!(dst.data(), before.as_slice());
}

#[test]
fn renderer_reuses_desk_and_roam_buffers_without_stale_pixels() {
    let mut renderer = Renderer::new();
    let pose = Pose::default();
    let base_opts = DeskRenderOpts {
        show_key_popups: false,
        show_kpm_badge: false,
        pomodoro_hud: None,
        head_accessory: HeadAccessory::None,
        desk_prop: DeskProp::None,
        ..DeskRenderOpts::default()
    };
    let ref_desk = renderer
        .render_desk_with_popups(
            &pose,
            &[],
            SkinId::Orange,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &base_opts,
        )
        .expect("ref desk")
        .data()
        .to_vec();

    // Render a busy frame (popup + HUD + KPM + bubble + flip) to dirty margins & interior.
    let busy_opts = DeskRenderOpts {
        show_key_popups: true,
        show_kpm_badge: true,
        kpm: 120,
        desk_flip_horizontal: true,
        head_accessory: HeadAccessory::Crown,
        desk_prop: DeskProp::CoffeeMug,
        pomodoro_hud: Some(PomodoroHud {
            phase: PomodoroPhase::Focus,
            paused: false,
            progress: 0.8,
            label: "25:00".to_string(),
        }),
        ..DeskRenderOpts::default()
    };
    let popups = [KeyPopup {
        label: "W".to_string(),
        x: 150.0,
        y: 200.0,
        age: 0.1,
        is_modifier_only: false,
    }];
    let _ = renderer.render_desk_with_popups(
        &pose,
        &popups,
        SkinId::Orange,
        true,
        BubbleKind::Heart,
        0.5,
        1.0,
        &busy_opts,
    );
    // Also render away frame (draw_cat = false) and come back.
    let _ = renderer.render_desk_with_popups(
        &pose,
        &[],
        SkinId::Orange,
        false,
        BubbleKind::None,
        0.0,
        1.0,
        &base_opts,
    );

    let after_desk = renderer
        .render_desk_with_popups(
            &pose,
            &[],
            SkinId::Orange,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &base_opts,
        )
        .expect("after desk")
        .data()
        .to_vec();
    assert_eq!(after_desk, ref_desk, "stale pixels leaked on desk reuse");

    // Verify 1.0x vs fresh Renderer pixel equality on roam (with flip/bubble/accessory).
    let roam_pose = Pose {
        roam_sub: RoamSubPose::Walk,
        ..Pose::default()
    };
    let mut fresh = Renderer::new();
    let ref_roam = fresh
        .render_roam(
            &roam_pose,
            SkinId::Orange,
            None,
            HeadAccessory::None,
            BubbleKind::None,
            0.0,
            1.0,
        )
        .expect("ref roam")
        .data()
        .to_vec();
    let _ = renderer.render_roam(
        &roam_pose,
        SkinId::Orange,
        None,
        HeadAccessory::Crown,
        BubbleKind::Heart,
        1.0,
        1.0,
    );
    let after_roam = renderer
        .render_roam(
            &roam_pose,
            SkinId::Orange,
            None,
            HeadAccessory::None,
            BubbleKind::None,
            0.0,
            1.0,
        )
        .expect("after roam")
        .data()
        .to_vec();
    assert_eq!(after_roam, ref_roam, "stale pixels leaked on roam reuse");
}

#[test]
fn renderer_desk_flip_horizontal_reuses_buffers_deterministically() {
    let mut renderer = Renderer::new();
    let pose = Pose::default();
    let flip_opts = DeskRenderOpts {
        desk_flip_horizontal: true,
        show_key_popups: false,
        show_kpm_badge: false,
        pomodoro_hud: None,
        head_accessory: HeadAccessory::None,
        desk_prop: DeskProp::None,
        ..DeskRenderOpts::default()
    };
    let ref_flip = renderer
        .render_desk_with_popups(
            &pose,
            &[],
            SkinId::Orange,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &flip_opts,
        )
        .expect("ref flip desk")
        .data()
        .to_vec();

    // Render a different Desk frame (unflipped + bubble + popup) to reuse the buffers.
    let other_opts = DeskRenderOpts {
        desk_flip_horizontal: false,
        show_key_popups: true,
        ..DeskRenderOpts::default()
    };
    let popups = [KeyPopup {
        label: "W".to_string(),
        x: 150.0,
        y: 200.0,
        age: 0.1,
        is_modifier_only: false,
    }];
    let _ = renderer
        .render_desk_with_popups(
            &pose,
            &popups,
            SkinId::Orange,
            true,
            BubbleKind::Heart,
            0.5,
            1.0,
            &other_opts,
        )
        .expect("other desk");

    let after_flip = renderer
        .render_desk_with_popups(
            &pose,
            &[],
            SkinId::Orange,
            true,
            BubbleKind::None,
            0.0,
            1.0,
            &flip_opts,
        )
        .expect("after flip desk")
        .data()
        .to_vec();
    assert_eq!(
        after_flip, ref_flip,
        "flipped desk buffer reuse not deterministic"
    );
}
