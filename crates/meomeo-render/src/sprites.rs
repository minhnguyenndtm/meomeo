use std::io::Cursor;
use std::sync::OnceLock;

use meomeo_core::{CustomPalette, DeskProp, HeadAccessory, SkinId};
use tiny_skia::{Color, Paint, Pixmap, Transform};

const DESK_SHEET_BYTES: &[u8] = include_bytes!("../../../assets/sprites/desk.png");
const ROAM_SHEET_BYTES: &[u8] = include_bytes!("../../../assets/sprites/roam.png");

pub const DESK_CELL_W: u32 = 100;
pub const DESK_CELL_H: u32 = 80;
pub const ROAM_CELL_W: u32 = 56;
pub const ROAM_CELL_H: u32 = 64;

pub struct SpriteSheet {
    pub width: u32,
    pub height: u32,
    /// Unpremultiplied RGBA8 pixels.
    pub rgba: Vec<u8>,
    /// Premultiplied RGBA8 pixels for fast blitting of non-cat layers.
    pub premul_rgba: Vec<u8>,
}

#[inline]
fn premultiply_rgba(px: [u8; 4]) -> [u8; 4] {
    let a = px[3];
    if a == 0 {
        [0, 0, 0, 0]
    } else if a == 255 {
        px
    } else {
        let af = a as f32 / 255.0;
        [
            ((px[0] as f32) * af).round() as u8,
            ((px[1] as f32) * af).round() as u8,
            ((px[2] as f32) * af).round() as u8,
            a,
        ]
    }
}

impl SpriteSheet {
    fn from_png_bytes(bytes: &[u8]) -> Self {
        let decoder = png::Decoder::new(Cursor::new(bytes));
        let mut reader = decoder.read_info().expect("valid png header");
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).expect("valid png frame");
        let mut rgba = buf[..info.buffer_size()].to_vec();

        if info.color_type == png::ColorType::Rgb {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for rgb in rgba.as_chunks::<3>().0 {
                out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
            }
            rgba = out;
        }

        let mut premul_rgba = Vec::with_capacity(rgba.len());
        for &px in rgba.as_chunks::<4>().0 {
            premul_rgba.extend_from_slice(&premultiply_rgba(px));
        }

        Self {
            width: info.width,
            height: info.height,
            rgba,
            premul_rgba,
        }
    }

    #[inline]
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let idx = ((y * self.width + x) * 4) as usize;
        [
            self.rgba[idx],
            self.rgba[idx + 1],
            self.rgba[idx + 2],
            self.rgba[idx + 3],
        ]
    }
}

pub fn desk_sheet() -> &'static SpriteSheet {
    static SHEET: OnceLock<SpriteSheet> = OnceLock::new();
    SHEET.get_or_init(|| SpriteSheet::from_png_bytes(DESK_SHEET_BYTES))
}

pub fn roam_sheet() -> &'static SpriteSheet {
    static SHEET: OnceLock<SpriteSheet> = OnceLock::new();
    SHEET.get_or_init(|| SpriteSheet::from_png_bytes(ROAM_SHEET_BYTES))
}

/// Exact master-palette swap: desk props, pink ears/nose, and white highlights stay untouched.
#[inline]
pub(crate) fn swap_cat_pixel(px: [u8; 4], skin: SkinId, custom: Option<&CustomPalette>) -> [u8; 4] {
    if px[3] == 0 {
        return px;
    }
    let [r, g, b, a] = px;
    if let Some(pal) = custom {
        let mapped = match (r, g, b) {
            (14, 15, 20) => pal.outline,
            (30, 32, 42) => pal.fur_dark,
            (46, 50, 62) => pal.fur_mid,
            (66, 71, 86) => pal.fur_light,
            (112, 58, 16) => pal.eye_dark,
            (188, 108, 28) => pal.eye_mid,
            (244, 188, 68) => pal.eye_bright,
            _ => [r, g, b],
        };
        return [mapped[0], mapped[1], mapped[2], a];
    }
    if skin == SkinId::Black {
        return px;
    }
    let mapped = match (r, g, b) {
        // CAT_OUTLINE (14, 15, 20)
        (14, 15, 20) => match skin {
            SkinId::Orange => [72, 34, 16],
            SkinId::White => [76, 74, 92],
            SkinId::Grey => [34, 38, 48],
            SkinId::Tuxedo => [12, 13, 18],
            SkinId::Siamese => [58, 38, 30],
            SkinId::Calico => [52, 32, 24],
            SkinId::Black => [r, g, b],
        },
        // CAT_FUR_DARK (30, 32, 42)
        (30, 32, 42) => match skin {
            SkinId::Orange => [194, 96, 36],
            SkinId::White => [190, 192, 208],
            SkinId::Grey => [94, 100, 118],
            SkinId::Tuxedo => [18, 20, 28],
            SkinId::Siamese => [98, 68, 52],
            SkinId::Calico => [118, 72, 44],
            SkinId::Black => [r, g, b],
        },
        // CAT_FUR_MID (46, 50, 62)
        (46, 50, 62) => match skin {
            SkinId::Orange => [238, 142, 62],
            SkinId::White => [234, 235, 244],
            SkinId::Grey => [144, 150, 168],
            SkinId::Tuxedo => [32, 35, 46],
            SkinId::Siamese => [228, 210, 184],
            SkinId::Calico => [232, 148, 74],
            SkinId::Black => [r, g, b],
        },
        // CAT_FUR_LIGHT (66, 71, 86)
        (66, 71, 86) => match skin {
            SkinId::Orange => [252, 194, 122],
            SkinId::White => [254, 252, 255],
            SkinId::Grey => [194, 200, 216],
            SkinId::Tuxedo => [108, 116, 138],
            SkinId::Siamese => [248, 238, 220],
            SkinId::Calico => [250, 242, 226],
            SkinId::Black => [r, g, b],
        },
        // CAT_EYE_DARK (112, 58, 16) -> deep pupil/shadow tone
        (112, 58, 16) => match skin {
            SkinId::Orange => [28, 48, 28],
            SkinId::White => [26, 44, 72],
            SkinId::Grey => [28, 52, 36],
            SkinId::Tuxedo => [22, 56, 34],
            SkinId::Siamese => [28, 58, 112],
            SkinId::Calico => [68, 44, 18],
            SkinId::Black => [r, g, b],
        },
        // CAT_EYE_MID (188, 108, 28)
        (188, 108, 28) => match skin {
            SkinId::Orange => [74, 178, 86],
            SkinId::White => [78, 162, 240],
            SkinId::Grey => [86, 188, 120],
            SkinId::Tuxedo => [62, 186, 98],
            SkinId::Siamese => [72, 148, 236],
            SkinId::Calico => [156, 112, 42],
            SkinId::Black => [r, g, b],
        },
        // CAT_EYE_BRIGHT (244, 188, 68)
        (244, 188, 68) => match skin {
            SkinId::Orange => [142, 232, 128],
            SkinId::White => [146, 218, 255],
            SkinId::Grey => [156, 234, 170],
            SkinId::Tuxedo => [138, 238, 152],
            SkinId::Siamese => [156, 216, 255],
            SkinId::Calico => [226, 188, 88],
            SkinId::Black => [r, g, b],
        },
        // Leave DESK_*, PAD_*, KB_*, CAT_PINK_*, CAT_EYE_WHITE, CAT_EYE_BLUE untouched
        _ => [r, g, b],
    };
    [mapped[0], mapped[1], mapped[2], a]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SkinKey {
    skin: SkinId,
    custom: Option<CustomPalette>,
}

/// Pre-baked premultiplied RGBA8 atlases for the active cat skin, rebuilt only when skin changes.
pub struct SkinnedAtlasCache {
    key: Option<SkinKey>,
    desk_premul: Vec<u8>,
    roam_premul: Vec<u8>,
}

impl Default for SkinnedAtlasCache {
    fn default() -> Self {
        Self::new()
    }
}

impl SkinnedAtlasCache {
    pub fn new() -> Self {
        Self {
            key: None,
            desk_premul: Vec::new(),
            roam_premul: Vec::new(),
        }
    }

    fn bake_sheet(
        sheet: &SpriteSheet,
        dst: &mut Vec<u8>,
        skin: SkinId,
        custom: Option<&CustomPalette>,
    ) {
        dst.clear();
        dst.reserve(sheet.rgba.len());
        for &px in sheet.rgba.as_chunks::<4>().0 {
            let swapped = swap_cat_pixel(px, skin, custom);
            dst.extend_from_slice(&premultiply_rgba(swapped));
        }
    }

    pub fn ensure(&mut self, skin: SkinId, custom: Option<&CustomPalette>) {
        let desired = SkinKey {
            skin,
            custom: custom.copied(),
        };
        if self.key == Some(desired) {
            return;
        }
        Self::bake_sheet(desk_sheet(), &mut self.desk_premul, skin, custom);
        Self::bake_sheet(roam_sheet(), &mut self.roam_premul, skin, custom);
        self.key = Some(desired);
    }

    #[inline]
    pub fn desk_premul(&self) -> &[u8] {
        &self.desk_premul
    }

    #[inline]
    pub fn roam_premul(&self) -> &[u8] {
        &self.roam_premul
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessoryLayer {
    BehindHead,
    OverHead,
    OnDesk,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeadAccessoryMeta {
    pub accessory: HeadAccessory,
    pub desk_cell: (u32, u32),
    pub desk_offset: (i32, i32),
    pub roam_offset: Option<(i32, i32)>,
    pub layer: AccessoryLayer,
    pub conflicts_with_headphones: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeskPropMeta {
    pub prop: DeskProp,
    pub desk_cell: (u32, u32),
    pub desk_offset: (i32, i32),
    pub layer: AccessoryLayer,
}

pub const HEAD_ACCESSORY_TABLE: &[HeadAccessoryMeta] = &[
    HeadAccessoryMeta {
        accessory: HeadAccessory::Glasses,
        desk_cell: (0, 1),
        desk_offset: (0, 0),
        roam_offset: Some((0, 0)),
        layer: AccessoryLayer::OverHead,
        conflicts_with_headphones: false,
    },
    HeadAccessoryMeta {
        accessory: HeadAccessory::Bow,
        desk_cell: (1, 1),
        desk_offset: (0, 0),
        roam_offset: Some((0, -2)),
        layer: AccessoryLayer::OverHead,
        conflicts_with_headphones: false,
    },
    HeadAccessoryMeta {
        accessory: HeadAccessory::Beanie,
        desk_cell: (0, 3),
        desk_offset: (0, 0),
        roam_offset: Some((0, -2)),
        layer: AccessoryLayer::OverHead,
        conflicts_with_headphones: true,
    },
];

pub const DESK_PROP_TABLE: &[DeskPropMeta] = &[
    DeskPropMeta {
        prop: DeskProp::CoffeeMug,
        desk_cell: (1, 3),
        desk_offset: (0, 0),
        layer: AccessoryLayer::OnDesk,
    },
    DeskPropMeta {
        prop: DeskProp::MiniPlant,
        desk_cell: (2, 3),
        desk_offset: (0, 0),
        layer: AccessoryLayer::OnDesk,
    },
];

pub fn head_accessory_meta(accessory: HeadAccessory) -> Option<&'static HeadAccessoryMeta> {
    HEAD_ACCESSORY_TABLE
        .iter()
        .find(|m| m.accessory == accessory)
}

pub fn desk_prop_meta(prop: DeskProp) -> Option<&'static DeskPropMeta> {
    DESK_PROP_TABLE.iter().find(|m| m.prop == prop)
}

#[inline]
fn put_premul_pixel(dst: &mut Pixmap, x: i32, y: i32, rgba: [u8; 4]) {
    let w = dst.width() as i32;
    let h = dst.height() as i32;
    if x < 0 || y < 0 || x >= w || y >= h || rgba[3] == 0 {
        return;
    }
    let idx = ((y * w + x) * 4) as usize;
    let data = dst.data_mut();
    if rgba[3] == 255 {
        data[idx] = rgba[0];
        data[idx + 1] = rgba[1];
        data[idx + 2] = rgba[2];
        data[idx + 3] = 255;
    } else {
        let sa = rgba[3] as f32 / 255.0;
        let inv = 1.0 - sa;
        // src is already premultiplied; standard Porter-Duff source-over
        data[idx] = (rgba[0] as f32 + data[idx] as f32 * inv).round().min(255.0) as u8;
        data[idx + 1] = (rgba[1] as f32 + data[idx + 1] as f32 * inv)
            .round()
            .min(255.0) as u8;
        data[idx + 2] = (rgba[2] as f32 + data[idx + 2] as f32 * inv)
            .round()
            .min(255.0) as u8;
        data[idx + 3] = (rgba[3] as f32 + data[idx + 3] as f32 * inv)
            .round()
            .min(255.0) as u8;
    }
}

/// Alpha-composites a premultiplied sprite cell onto a native-grid `Pixmap`.
#[allow(clippy::too_many_arguments)]
pub fn composite_premul_cell_onto(
    dst: &mut Pixmap,
    src_premul: &[u8],
    sheet_w: u32,
    cell_col: u32,
    cell_row: u32,
    cell_w: u32,
    cell_h: u32,
    offset_x: i32,
    offset_y: i32,
    flip_x: bool,
    flip_pivot_x: Option<i32>,
) {
    let ox = cell_col * cell_w;
    let oy = cell_row * cell_h;
    let cw = cell_w as i32;
    let pivot = flip_pivot_x.unwrap_or(cw / 2);
    let sw = sheet_w as usize;

    for y in 0..cell_h as i32 {
        let sy = (oy + y as u32) as usize;
        for x in 0..cw {
            let sx = if flip_x { 2 * pivot - x } else { x };
            if sx < 0 || sx >= cw {
                continue;
            }
            let idx = (sy * sw + (ox + sx as u32) as usize) * 4;
            let px = [
                src_premul[idx],
                src_premul[idx + 1],
                src_premul[idx + 2],
                src_premul[idx + 3],
            ];
            put_premul_pixel(dst, x + offset_x, y + offset_y, px);
        }
    }
}

/// Nearest-neighbor blits a premultiplied sprite cell using a reusable scratch `Pixmap`.
#[allow(clippy::too_many_arguments)]
pub fn blit_premul_cell_nearest(
    pixmap: &mut Pixmap,
    scratch_cell: &mut Pixmap,
    src_premul: &[u8],
    sheet_w: u32,
    cell_col: u32,
    cell_row: u32,
    cell_w: u32,
    cell_h: u32,
    dst_x: f32,
    dst_y: f32,
    zoom: f32,
    flip_x: bool,
    tf: Transform,
) {
    let cell_data = scratch_cell.data_mut();
    let ox = cell_col * cell_w;
    let oy = cell_row * cell_h;
    let sw = sheet_w as usize;

    for y in 0..cell_h {
        let src_row_start = ((oy + y) as usize * sw + ox as usize) * 4;
        let dst_row_start = (y * cell_w * 4) as usize;
        if !flip_x {
            let row_bytes = (cell_w * 4) as usize;
            cell_data[dst_row_start..dst_row_start + row_bytes]
                .copy_from_slice(&src_premul[src_row_start..src_row_start + row_bytes]);
        } else {
            for x in 0..cell_w {
                let sx = cell_w - 1 - x;
                let sidx = src_row_start + (sx * 4) as usize;
                let didx = dst_row_start + (x * 4) as usize;
                cell_data[didx..didx + 4].copy_from_slice(&src_premul[sidx..sidx + 4]);
            }
        }
    }

    let paint = tiny_skia::PixmapPaint {
        quality: tiny_skia::FilterQuality::Nearest,
        ..Default::default()
    };
    let draw_tf = tf.pre_translate(dst_x, dst_y).pre_scale(zoom, zoom);
    pixmap.draw_pixmap(0, 0, scratch_cell.as_ref(), &paint, draw_tf, None);
}

/// Draws crisp pixel-art skin-colored eyes directly onto the `100x80` desk grid before 3x scaling.
pub fn draw_dynamic_desk_eyes(
    dst: &mut Pixmap,
    skin: SkinId,
    custom: Option<&CustomPalette>,
    gaze: (f32, f32),
    hunting: bool,
    flip_hunting_left: bool,
) {
    const CAT_OUTLINE: [u8; 4] = [14, 15, 20, 255];
    const CAT_EYE_DARK: [u8; 4] = [112, 58, 16, 255];
    const CAT_EYE_MID: [u8; 4] = [188, 108, 28, 255];
    const CAT_EYE_BRIGHT: [u8; 4] = [244, 188, 68, 255];
    const CAT_EYE_WHITE: [u8; 4] = [252, 252, 255, 255];
    const CAT_EYE_BLUE: [u8; 4] = [156, 174, 232, 255];

    let c_out = swap_cat_pixel(CAT_OUTLINE, skin, custom);
    let c_dark = swap_cat_pixel(CAT_EYE_DARK, skin, custom);
    let c_mid = swap_cat_pixel(CAT_EYE_MID, skin, custom);
    let c_bright = swap_cat_pixel(CAT_EYE_BRIGHT, skin, custom);

    let (lx, ly, rx, ry) = if hunting {
        if flip_hunting_left {
            (37i32, 32i32, 59i32, 32i32)
        } else {
            (41i32, 32i32, 63i32, 32i32)
        }
    } else {
        (39i32, 30i32, 61i32, 30i32)
    };

    let gx = (gaze.0 * 1.4).round().clamp(-1.0, 1.0) as i32;
    let gy = (gaze.1 * 1.2).round().clamp(-1.0, 1.0) as i32;

    for (ex, ey) in [(lx, ly), (rx, ry)] {
        if hunting {
            // 5x5 big glossy hunting boba eyes
            for dy in -2i32..=2 {
                for dx in -2i32..=2 {
                    if dx.abs() == 2 && dy.abs() == 2 {
                        continue;
                    }
                    let col = if dy == 2 || (dy == 1 && dx.abs() == 2) {
                        c_mid
                    } else {
                        c_out
                    };
                    put_premul_pixel(dst, ex + dx, ey + dy, col);
                }
            }
            // Inner iris tint & shifted catchlights
            put_premul_pixel(dst, ex + gx, ey + gy + 1, c_dark);
            put_premul_pixel(dst, ex - 1 + gx.min(0), ey - 1 + gy.min(0), CAT_EYE_WHITE);
            put_premul_pixel(dst, ex + 1 + gx.max(0), ey + 1, CAT_EYE_BLUE);
        } else {
            // Upper lash rim
            for dx in -1i32..=1 {
                put_premul_pixel(dst, ex + dx, ey - 2, c_out);
            }
            put_premul_pixel(dst, ex - 2, ey - 1, c_out);
            put_premul_pixel(dst, ex + 2, ey - 1, c_out);

            // Iris body (5x3 core)
            for dx in -2i32..=2 {
                let col_top = if dx.abs() == 2 { c_dark } else { c_mid };
                put_premul_pixel(dst, ex + dx, ey, col_top);
            }
            for dx in -1i32..=1 {
                put_premul_pixel(dst, ex + dx, ey + 1, c_bright);
            }
            put_premul_pixel(dst, ex - 2, ey + 1, c_dark);
            put_premul_pixel(dst, ex + 2, ey + 1, c_dark);

            // Vertical cat pupil shifted by gaze inside socket
            let px = ex + gx;
            let py0 = (ey - 1 + gy).clamp(ey - 1, ey);
            put_premul_pixel(dst, px, py0, c_out);
            put_premul_pixel(dst, px, py0 + 1, c_out);

            // 1px specular catchlight
            let cx = if gx < 0 { ex + 1 } else { ex - 1 };
            put_premul_pixel(dst, cx, ey - 1, CAT_EYE_WHITE);
        }
    }
}

/// Draws happy relaxed closed eyes + subtle pink cheek blush for `ListeningMusic`.
pub fn draw_relaxed_music_eyes(
    dst: &mut Pixmap,
    skin: SkinId,
    custom: Option<&CustomPalette>,
    head_dx: i32,
    head_dy: i32,
) {
    const CAT_OUTLINE: [u8; 4] = [14, 15, 20, 255];
    const CAT_PINK_LIGHT: [u8; 4] = [228, 140, 154, 255];
    let c_out = swap_cat_pixel(CAT_OUTLINE, skin, custom);

    for ex in [39 + head_dx, 61 + head_dx] {
        let ey = 30 + head_dy;
        for (ox, oy) in [(-2, 1), (-1, 0), (0, 0), (1, 0), (2, 1)] {
            put_premul_pixel(dst, ex + ox, ey + oy, c_out);
        }
    }
    // Cute blush marks on outer cheeks
    for bx in [33 + head_dx, 65 + head_dx] {
        let by = 33 + head_dy;
        put_premul_pixel(dst, bx, by, CAT_PINK_LIGHT);
        put_premul_pixel(dst, bx + 1, by, CAT_PINK_LIGHT);
    }
}

/// Draws a subtle crisp pixel shadow under the roaming cat.
pub fn draw_pixel_ground_shadow(pixmap: &mut Pixmap, cx: f32, cy: f32, w: f32, tf: Transform) {
    if let Some(rect) = tiny_skia::Rect::from_xywh(cx - w * 0.5, cy, w, 6.0) {
        let mut p = Paint {
            anti_alias: false,
            ..Default::default()
        };
        p.set_color(Color::from_rgba8(16, 18, 26, 65));
        pixmap.fill_rect(rect, &p, tf, None);
    }
}
