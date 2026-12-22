use std::io::Cursor;

use meomeo_core::pose::DeskSubPose;
use meomeo_core::{
    Facing, FramePackMode, LeftPawMode, PackTypingPose, Pose, RightPawMode, DESK_PACK_AWAY_CELL,
    DESK_PACK_COLS, DESK_PACK_ROWS, DESK_PACK_SMOOTH_ROWS, ROAM_PACK_COLS, ROAM_PACK_ROWS,
};
use tiny_skia::{Color, Paint, Pixmap, Transform};

use crate::font;
use crate::sprites::{premultiply_rgba, DESK_CELL_H, DESK_CELL_W, ROAM_CELL_H, ROAM_CELL_W};

pub const MAX_FRAME_PNG_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_FRAME_PNG_DIM: u32 = 4096;
pub const MAX_FRAME_PNG_PIXELS: u64 = 16_777_216;
const MAX_PNG_DECODE_ALLOC_BYTES: usize = 64 * 1024 * 1024;

// Pixels below this alpha are treated as ghost-alpha haze (compression/defringe
// residue) rather than visible art. Tiny real pixel art with alpha >= 16 counts.
const GHOST_ALPHA_THRESHOLD: u8 = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedFrameLayer {
    pub width: u32,
    pub height: u32,
    pub premul_rgba: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedFramePack {
    pub id: String,
    pub desk: Option<LoadedFrameLayer>,
    pub has_desk_away: bool,
    pub desk_smooth: bool,
    pub roam: Option<LoadedFrameLayer>,
    pub desk_accessories: Vec<LoadedFrameLayer>,
    pub roam_accessories: Vec<LoadedFrameLayer>,
    pub state_hash: u64,
    pub source_scale: u8,
}

/// Returns `4` or `2` when sheet dimensions match an exact HiDPI multiple of the 1x grid, else `1`.
pub fn detect_pack_source_scale(
    w: u32,
    h: u32,
    cols: u32,
    rows: u32,
    cell_w: u32,
    cell_h: u32,
) -> u8 {
    let (Some(base_w), Some(base_h)) = (cols.checked_mul(cell_w), rows.checked_mul(cell_h)) else {
        return 1;
    };
    if base_w == 0 || base_h == 0 {
        return 1;
    }
    for s in [4u32, 2u32] {
        if base_w.checked_mul(s) == Some(w) && base_h.checked_mul(s) == Some(h) {
            return s as u8;
        }
    }
    1
}

pub(crate) fn pack_layer_scale(
    w: u32,
    h: u32,
    cols: u32,
    rows_opts: &[u32],
    cell_w: u32,
    cell_h: u32,
) -> u32 {
    for &rows in rows_opts {
        let s = detect_pack_source_scale(w, h, cols, rows, cell_w, cell_h);
        if s > 1 {
            return u32::from(s);
        }
    }
    1
}

pub fn premultiply_layer(rgba: &[u8], width: u32, height: u32) -> LoadedFrameLayer {
    let mut premul_rgba = Vec::with_capacity(rgba.len());
    for &px in rgba.as_chunks::<4>().0 {
        premul_rgba.extend_from_slice(&premultiply_rgba(px));
    }
    LoadedFrameLayer {
        width,
        height,
        premul_rgba,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FramePackImportError {
    FileTooLarge,
    DimensionsTooLarge,
    PixelCountTooLarge,
    InvalidPng,
    InvalidPackName,
    IoError,
    InvalidCellSize,
}

impl std::fmt::Display for FramePackImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let msg = match self {
            Self::FileTooLarge => "png file exceeds bytes limit",
            Self::DimensionsTooLarge => "png dimensions exceed safety limits",
            Self::PixelCountTooLarge => "png pixel count exceeds safety limit",
            Self::InvalidPng => "invalid png data",
            Self::InvalidPackName => "invalid frame pack name",
            Self::IoError => "frame pack io error",
            Self::InvalidCellSize => "invalid cell index or size",
        };
        f.write_str(msg)
    }
}

impl std::error::Error for FramePackImportError {}

/// Decodes an arbitrary PNG into unpremultiplied RGBA8 with typed error variants.
pub fn decode_png_rgba_typed(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), FramePackImportError> {
    if bytes.is_empty() {
        return Err(FramePackImportError::InvalidPng);
    }
    if bytes.len() > MAX_FRAME_PNG_BYTES {
        return Err(FramePackImportError::FileTooLarge);
    }

    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_limits(png::Limits {
        bytes: MAX_PNG_DECODE_ALLOC_BYTES,
    });
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);

    let mut reader = decoder
        .read_info()
        .map_err(|_| FramePackImportError::InvalidPng)?;
    let info_hdr = reader.info();
    let w = info_hdr.width;
    let h = info_hdr.height;
    if w == 0 || h == 0 || w > MAX_FRAME_PNG_DIM || h > MAX_FRAME_PNG_DIM {
        return Err(FramePackImportError::DimensionsTooLarge);
    }
    if u64::from(w) * u64::from(h) > MAX_FRAME_PNG_PIXELS {
        return Err(FramePackImportError::PixelCountTooLarge);
    }

    let out_size = reader.output_buffer_size();
    if out_size > MAX_PNG_DECODE_ALLOC_BYTES {
        return Err(FramePackImportError::InvalidPng);
    }
    let mut buf = vec![0u8; out_size];
    let frame = reader
        .next_frame(&mut buf)
        .map_err(|_| FramePackImportError::InvalidPng)?;
    let raw = &buf[..frame.buffer_size()];

    let px_count = (frame.width as usize) * (frame.height as usize);
    let rgba = match frame.color_type {
        png::ColorType::Rgba => {
            if raw.len() < px_count * 4 {
                return Err(FramePackImportError::InvalidPng);
            }
            raw[..px_count * 4].to_vec()
        }
        png::ColorType::Rgb => {
            if raw.len() < px_count * 3 {
                return Err(FramePackImportError::InvalidPng);
            }
            let mut out = Vec::with_capacity(px_count * 4);
            for rgb in raw[..px_count * 3].as_chunks::<3>().0 {
                out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            if raw.len() < px_count * 2 {
                return Err(FramePackImportError::InvalidPng);
            }
            let mut out = Vec::with_capacity(px_count * 4);
            for ga in raw[..px_count * 2].as_chunks::<2>().0 {
                out.extend_from_slice(&[ga[0], ga[0], ga[0], ga[1]]);
            }
            out
        }
        png::ColorType::Grayscale => {
            if raw.len() < px_count {
                return Err(FramePackImportError::InvalidPng);
            }
            let mut out = Vec::with_capacity(px_count * 4);
            for &g in &raw[..px_count] {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }
        png::ColorType::Indexed => return Err(FramePackImportError::InvalidPng),
    };

    Ok((frame.width, frame.height, rgba))
}

/// Decodes an arbitrary PNG into unpremultiplied RGBA8 while blocking decompression bombs.
pub fn decode_png_rgba(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    decode_png_rgba_typed(bytes).map_err(|e| e.to_string())
}

/// Scales an unpremultiplied RGBA8 buffer using crisp nearest-neighbor sampling.
pub fn scale_rgba_nearest(src: &[u8], src_w: u32, src_h: u32, dst_w: u32, dst_h: u32) -> Vec<u8> {
    if src_w == 0 || src_h == 0 || dst_w == 0 || dst_h == 0 {
        return Vec::new();
    }
    if src_w == dst_w && src_h == dst_h && src.len() >= (src_w as usize) * (src_h as usize) * 4 {
        return src[..(src_w as usize) * (src_h as usize) * 4].to_vec();
    }
    let mut out = vec![0u8; (dst_w as usize) * (dst_h as usize) * 4];
    for dy in 0..dst_h {
        let sy = ((u64::from(dy) * u64::from(src_h)) / u64::from(dst_h)).min(u64::from(src_h - 1))
            as usize;
        for dx in 0..dst_w {
            let sx = ((u64::from(dx) * u64::from(src_w)) / u64::from(dst_w))
                .min(u64::from(src_w - 1)) as usize;
            let si = (sy * (src_w as usize) + sx) * 4;
            let di = ((dy as usize) * (dst_w as usize) + (dx as usize)) * 4;
            if si + 4 <= src.len() {
                out[di..di + 4].copy_from_slice(&src[si..si + 4]);
            }
        }
    }
    out
}

pub fn decode_and_normalize_png(
    bytes: &[u8],
    target_w: u32,
    target_h: u32,
) -> Result<Vec<u8>, String> {
    let (w, h, rgba) = decode_png_rgba(bytes)?;
    Ok(scale_rgba_nearest(&rgba, w, h, target_w, target_h))
}

pub fn encode_rgba_png(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let expected = (width as usize) * (height as usize) * 4;
    if rgba.len() < expected || width == 0 || height == 0 {
        return Err("invalid rgba buffer dimensions".to_string());
    }
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|e| format!("png write header: {e}"))?;
        writer
            .write_image_data(&rgba[..expected])
            .map_err(|e| format!("png write data: {e}"))?;
    }
    Ok(out)
}

pub fn cut_sheet_into_cells(
    sheet_rgba: &[u8],
    sheet_w: u32,
    sheet_h: u32,
    cols: u32,
    rows: u32,
    cell_w: u32,
    cell_h: u32,
) -> Vec<Vec<u8>> {
    let mut cells = Vec::with_capacity((cols * rows) as usize);
    if cols == 0 || rows == 0 || sheet_w == 0 || sheet_h == 0 {
        return cells;
    }
    for row in 0..rows {
        let y0 = (u64::from(row) * u64::from(sheet_h) / u64::from(rows)) as u32;
        let y1 = (u64::from(row + 1) * u64::from(sheet_h) / u64::from(rows)) as u32;
        let sh = y1.saturating_sub(y0).max(1);
        for col in 0..cols {
            let x0 = (u64::from(col) * u64::from(sheet_w) / u64::from(cols)) as u32;
            let x1 = (u64::from(col + 1) * u64::from(sheet_w) / u64::from(cols)) as u32;
            let sw = x1.saturating_sub(x0).max(1);
            let mut crop = vec![0u8; (sw as usize) * (sh as usize) * 4];
            for sy in 0..sh {
                let src_y = (y0 + sy).min(sheet_h - 1) as usize;
                for sx in 0..sw {
                    let src_x = (x0 + sx).min(sheet_w - 1) as usize;
                    let si = (src_y * (sheet_w as usize) + src_x) * 4;
                    let di = ((sy as usize) * (sw as usize) + (sx as usize)) * 4;
                    if si + 4 <= sheet_rgba.len() {
                        crop[di..di + 4].copy_from_slice(&sheet_rgba[si..si + 4]);
                    }
                }
            }
            cells.push(scale_rgba_nearest(&crop, sw, sh, cell_w, cell_h));
        }
    }
    cells
}

pub fn compose_cells_into_sheet(
    cells: &[Vec<u8>],
    cols: u32,
    rows: u32,
    cell_w: u32,
    cell_h: u32,
) -> Vec<u8> {
    let (Some(sheet_w), Some(sheet_h)) = (cols.checked_mul(cell_w), rows.checked_mul(cell_h))
    else {
        return Vec::new();
    };
    let Some(total_cells) = cols.checked_mul(rows) else {
        return Vec::new();
    };
    let Some(cell_bytes) = (cell_w as usize)
        .checked_mul(cell_h as usize)
        .and_then(|px| px.checked_mul(4))
    else {
        return Vec::new();
    };
    let Some(sheet_bytes) = (sheet_w as usize)
        .checked_mul(sheet_h as usize)
        .and_then(|px| px.checked_mul(4))
    else {
        return Vec::new();
    };
    if sheet_bytes == 0 || total_cells == 0 {
        return Vec::new();
    }
    let mut sheet = vec![0u8; sheet_bytes];
    let row_bytes = (cell_w as usize) * 4;
    for (idx, cell) in cells.iter().take(total_cells as usize).enumerate() {
        if cell.len() < cell_bytes {
            continue;
        }
        let col = (idx as u32) % cols;
        let row = (idx as u32) / cols;
        let ox = (col * cell_w) as usize;
        let oy = (row * cell_h) as usize;
        for y in 0..cell_h as usize {
            let si = y * row_bytes;
            let di = ((oy + y) * (sheet_w as usize) + ox) * 4;
            sheet[di..di + row_bytes].copy_from_slice(&cell[si..si + row_bytes]);
        }
    }
    sheet
}

pub fn cell_has_visible_pixels(
    rgba: &[u8],
    sheet_w: u32,
    col: u32,
    row: u32,
    cell_w: u32,
    cell_h: u32,
) -> bool {
    let (Some(ox), Some(oy)) = (col.checked_mul(cell_w), row.checked_mul(cell_h)) else {
        return false;
    };
    let Some(ox_end) = ox.checked_add(cell_w) else {
        return false;
    };
    if ox_end > sheet_w || cell_w == 0 || cell_h == 0 {
        return false;
    }
    let Some(row_bytes) = (cell_w as usize).checked_mul(4) else {
        return false;
    };
    for y in 0..cell_h {
        let Some(row_start) = oy
            .checked_add(y)
            .and_then(|ry| ry.checked_mul(sheet_w))
            .and_then(|px| px.checked_add(ox))
            .and_then(|px| (px as usize).checked_mul(4))
        else {
            return false;
        };
        let Some(row_end) = row_start.checked_add(row_bytes) else {
            return false;
        };
        if row_end > rgba.len() {
            return false;
        }
        for px in rgba[row_start..row_end].as_chunks::<4>().0 {
            if px[3] >= GHOST_ALPHA_THRESHOLD {
                return true;
            }
        }
    }
    false
}

fn first_visible_desk_cell(desk: &LoadedFrameLayer, rows: u32, cw: u32, ch: u32) -> (u32, u32) {
    if cell_has_visible_pixels(&desk.premul_rgba, desk.width, 0, 0, cw, ch) {
        return (0, 0);
    }
    let away_col = (DESK_PACK_AWAY_CELL as u32) % DESK_PACK_COLS;
    let away_row = (DESK_PACK_AWAY_CELL as u32) / DESK_PACK_COLS;
    for row in 0..rows {
        for col in 0..DESK_PACK_COLS {
            if col == away_col && row == away_row {
                continue;
            }
            if cell_has_visible_pixels(&desk.premul_rgba, desk.width, col, row, cw, ch) {
                return (col, row);
            }
        }
    }
    (0, 0)
}

pub fn desk_pack_cell_for_pose(
    pose: &Pose,
    desk: &LoadedFrameLayer,
    desk_smooth: bool,
) -> (u32, u32) {
    let scale = pack_layer_scale(
        desk.width,
        desk.height,
        DESK_PACK_COLS,
        &[DESK_PACK_SMOOTH_ROWS, DESK_PACK_ROWS],
        DESK_CELL_W,
        DESK_CELL_H,
    );
    let cw = DESK_CELL_W.checked_mul(scale).unwrap_or(DESK_CELL_W);
    let ch = DESK_CELL_H.checked_mul(scale).unwrap_or(DESK_CELL_H);
    let smooth_ready = desk_smooth
        && ch
            .checked_mul(DESK_PACK_SMOOTH_ROWS)
            .is_some_and(|h| desk.height >= h);
    let has = |col: u32, row: u32| -> bool {
        cell_has_visible_pixels(&desk.premul_rgba, desk.width, col, row, cw, ch)
    };
    let preferred = match pose.desk_sub {
        DeskSubPose::Hunting(Facing::Left) => (3, 1),
        DeskSubPose::Hunting(Facing::Right) => (4, 1),
        DeskSubPose::Dozing => (2, 1),
        DeskSubPose::ListeningMusic { beat_phase } => {
            let s = beat_phase.sin();
            if smooth_ready && s.abs() < 0.45 && has(4, 3) {
                (4, 3)
            } else if s >= 0.0 {
                (0, 1)
            } else {
                (1, 1)
            }
        }
        DeskSubPose::MorningStretch { .. } => (1, 2),
        DeskSubPose::Yawn { .. } => (2, 2),
        DeskSubPose::Typing | DeskSubPose::Idle => {
            if pose.petted_intensity > 0.35 {
                (0, 2)
            } else {
                match pose.pack_typing {
                    PackTypingPose::Left => (2, 0),
                    PackTypingPose::Right => (3, 0),
                    PackTypingPose::Both => {
                        if pose.turbo_typing && has(3, 2) {
                            (3, 2)
                        } else {
                            (4, 0)
                        }
                    }
                    PackTypingPose::Rebound => {
                        if pose.turbo_typing && has(3, 2) {
                            (3, 2)
                        } else if smooth_ready {
                            let l = pose.left_paw_mode != LeftPawMode::Raised;
                            let r = pose.right_paw_mode != RightPawMode::Raised;
                            if l && r && has(3, 3) {
                                (3, 3)
                            } else if l && has(1, 3) {
                                (1, 3)
                            } else if r && has(2, 3) {
                                (2, 3)
                            } else {
                                (0, 0)
                            }
                        } else {
                            (0, 0)
                        }
                    }
                    PackTypingPose::Auto => {
                        if smooth_ready {
                            let l_mid = pose.left_paw_mode == LeftPawMode::Mid;
                            let r_mid = pose.right_paw_mode == RightPawMode::Mid;
                            let l_down = matches!(
                                pose.left_paw_mode,
                                LeftPawMode::SlapOuter | LeftPawMode::SlapInner
                            );
                            let r_down = matches!(
                                pose.right_paw_mode,
                                RightPawMode::SlapOuter | RightPawMode::SlapInner
                            );
                            if l_mid && r_mid {
                                if has(3, 3) {
                                    (3, 3)
                                } else {
                                    (4, 0)
                                }
                            } else if l_down && r_mid {
                                (2, 0)
                            } else if l_mid && r_down {
                                (3, 0)
                            } else if l_mid {
                                if has(1, 3) {
                                    (1, 3)
                                } else {
                                    (2, 0)
                                }
                            } else if r_mid {
                                if has(2, 3) {
                                    (2, 3)
                                } else {
                                    (3, 0)
                                }
                            } else {
                                match (l_down, r_down) {
                                    (true, true) => {
                                        if pose.turbo_typing && has(3, 2) {
                                            (3, 2)
                                        } else {
                                            (4, 0)
                                        }
                                    }
                                    (true, false) => (2, 0),
                                    (false, true) => (3, 0),
                                    (false, false) => {
                                        if pose.turbo_typing && has(3, 2) {
                                            (3, 2)
                                        } else if pose.eye_open < 0.25 {
                                            (1, 0)
                                        } else if pose.eye_open < 0.72 && has(0, 3) {
                                            (0, 3)
                                        } else {
                                            (0, 0)
                                        }
                                    }
                                }
                            }
                        } else {
                            let left_down = pose.left_paw_mode != LeftPawMode::Raised;
                            let right_down = pose.right_paw_mode != RightPawMode::Raised;
                            match (left_down, right_down) {
                                (true, true) => {
                                    if pose.turbo_typing && has(3, 2) {
                                        (3, 2)
                                    } else {
                                        (4, 0)
                                    }
                                }
                                (true, false) => (2, 0),
                                (false, true) => (3, 0),
                                (false, false) => {
                                    if pose.turbo_typing && has(3, 2) {
                                        (3, 2)
                                    } else if pose.eye_open < 0.5 {
                                        (1, 0)
                                    } else {
                                        (0, 0)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    if has(preferred.0, preferred.1) {
        preferred
    } else {
        let rows = if smooth_ready {
            DESK_PACK_SMOOTH_ROWS
        } else {
            DESK_PACK_ROWS
        };
        first_visible_desk_cell(desk, rows, cw, ch)
    }
}

pub fn generate_template_grid_png(mode: FramePackMode, desk_smooth: bool) -> Vec<u8> {
    const DESK_LABELS_ALL: [&str; 20] = [
        "00 IDLE",
        "01 BLINK",
        "02 L-PAW",
        "03 R-PAW",
        "04 BOTH",
        "05 MUSIC-L",
        "06 MUSIC-R",
        "07 DOZE",
        "08 HUNT-L",
        "09 HUNT-R",
        "10 PET",
        "11 STRETCH",
        "12 YAWN",
        "13 TURBO",
        "14 AWAY",
        "15 HALF-BLINK",
        "16 L-MID",
        "17 R-MID",
        "18 BOTH-MID",
        "19 MUSIC-MID",
    ];
    const ROAM_LABELS: [&str; 24] = [
        "00 WALK0",
        "01 WALK1",
        "02 WALK2",
        "03 WALK3",
        "04 WALK4",
        "05 WALK5",
        "06 GROOM0",
        "07 GROOM1",
        "08 GROOM2",
        "09 GROOM3",
        "10 SIT0",
        "11 SIT1",
        "12 LOAF0",
        "13 LOAF1",
        "14 SLEEP0",
        "15 SLEEP1",
        "16 DRAG0",
        "17 DRAG1",
        "18 JUMP0",
        "19 JUMP1",
        "20 JUMP2",
        "21 POUNCE0",
        "22 POUNCE1",
        "23 POUNCE2",
    ];
    let (cols, rows, cw, ch, labels): (u32, u32, u32, u32, &[&str]) = match mode {
        FramePackMode::Desk => {
            let rows = if desk_smooth {
                DESK_PACK_SMOOTH_ROWS
            } else {
                DESK_PACK_ROWS
            };
            let count = (DESK_PACK_COLS * rows) as usize;
            (
                DESK_PACK_COLS,
                rows,
                DESK_CELL_W,
                DESK_CELL_H,
                &DESK_LABELS_ALL[..count],
            )
        }
        FramePackMode::Roam => (
            ROAM_PACK_COLS,
            ROAM_PACK_ROWS,
            ROAM_CELL_W,
            ROAM_CELL_H,
            &ROAM_LABELS,
        ),
    };

    let w = cols * cw;
    let h = rows * ch;
    let mut pm = Pixmap::new(w, h).expect("template pixmap");
    let mut p_even = Paint {
        anti_alias: false,
        ..Default::default()
    };
    p_even.set_color(Color::from_rgba8(244, 248, 245, 255));
    let mut p_odd = Paint {
        anti_alias: false,
        ..Default::default()
    };
    p_odd.set_color(Color::from_rgba8(226, 238, 230, 255));
    let mut p_border = Paint {
        anti_alias: false,
        ..Default::default()
    };
    p_border.set_color(Color::from_rgba8(64, 96, 76, 255));
    let mut p_guide = Paint {
        anti_alias: false,
        ..Default::default()
    };
    p_guide.set_color(Color::from_rgba8(152, 194, 168, 175));
    let stroke = tiny_skia::Stroke {
        width: 1.0,
        ..Default::default()
    };
    let tf = Transform::identity();

    for r in 0..rows {
        for c in 0..cols {
            let idx = (r * cols + c) as usize;
            let x = (c * cw) as f32;
            let y = (r * ch) as f32;
            if let Some(rect) = tiny_skia::Rect::from_xywh(x, y, cw as f32, ch as f32) {
                let fill = if (r + c) % 2 == 0 { &p_even } else { &p_odd };
                pm.fill_rect(rect, fill, tf, None);
                // Proportion alignment guides (center X + desk edge y=68 or roam ground y=84)
                let cx = x + (cw as f32) * 0.5;
                let gy = y + if mode == FramePackMode::Desk {
                    68.0
                } else {
                    84.0
                };
                if let Some(v_guide) =
                    tiny_skia::Rect::from_xywh(cx, y + 20.0, 1.0, (ch as f32) - 24.0)
                {
                    pm.fill_rect(v_guide, &p_guide, tf, None);
                }
                if let Some(h_guide) =
                    tiny_skia::Rect::from_xywh(x + 6.0, gy, (cw as f32) - 12.0, 1.0)
                {
                    pm.fill_rect(h_guide, &p_guide, tf, None);
                }
                // Scruff grab anchor crosshair marker for DRAG0 and DRAG1
                if mode == FramePackMode::Roam && (idx == 16 || idx == 17) {
                    let sx = x + 42.0;
                    let sy = y + 20.0;
                    if let Some(ch_v) = tiny_skia::Rect::from_xywh(sx, sy - 4.0, 1.0, 9.0) {
                        pm.fill_rect(ch_v, &p_border, tf, None);
                    }
                    if let Some(ch_h) = tiny_skia::Rect::from_xywh(sx - 4.0, sy, 9.0, 1.0) {
                        pm.fill_rect(ch_h, &p_border, tf, None);
                    }
                }
                let pb = tiny_skia::PathBuilder::from_rect(rect);
                pm.stroke_path(&pb, &p_border, &stroke, tf, None);
            }
            if let Some(lbl) = labels.get(idx) {
                font::draw_text_centered(
                    &mut pm,
                    lbl,
                    x + cw as f32 * 0.5,
                    y + 10.0,
                    1.0,
                    Color::from_rgba8(32, 48, 38, 255),
                    tf,
                );
            }
        }
    }

    encode_rgba_png(pm.data(), w, h).unwrap_or_default()
}
