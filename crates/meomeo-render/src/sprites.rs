use std::io::Cursor;
use std::sync::OnceLock;

use meomeo_core::{CustomPalette, DeskProp, HeadAccessory, KeyboardTheme, SkinId};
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

pub use meomeo_core::skin_static_accent;

/// Dark recess color for the LED strip when `RgbLedMode::Off` is selected.
pub const fn keyboard_off_strip_color(theme: KeyboardTheme) -> [u8; 3] {
    match theme {
        KeyboardTheme::Dark => [36, 40, 50],
        KeyboardTheme::RetroBeige => [146, 136, 118],
        KeyboardTheme::Pastel => [186, 168, 182],
        KeyboardTheme::Mono => [28, 28, 30],
    }
}

/// Selectively recolors only cell `(0,0)` (desk surface + mechanical keyboard) for `KeyboardTheme`,
/// leaving the RGB strip at `y == 73, x in 14..87` and all cat/accessory cells untouched.
#[inline]
pub(crate) fn swap_keyboard_desk_pixel(
    x: u32,
    y: u32,
    px: [u8; 4],
    theme: KeyboardTheme,
) -> [u8; 4] {
    if px[3] == 0
        || theme == KeyboardTheme::Dark
        || x >= DESK_CELL_W
        || y >= DESK_CELL_H
        || (y == 73 && (14..87).contains(&x))
    {
        return px;
    }
    let [r, g, b, a] = px;
    let in_kb = (12..=88).contains(&x) && (48..=74).contains(&y);
    let mapped = match (theme, in_kb, (r, g, b)) {
        // RetroBeige: warm wood desk + classic 90s beige keyboard
        (KeyboardTheme::RetroBeige, true, (18, 20, 26)) => [62, 54, 44],
        (KeyboardTheme::RetroBeige, true, (52, 56, 70)) => [154, 144, 124],
        (KeyboardTheme::RetroBeige, true, (112, 120, 138)) => [182, 172, 152],
        (KeyboardTheme::RetroBeige, true, (174, 182, 198)) => [222, 214, 192],
        (KeyboardTheme::RetroBeige, true, (222, 228, 238)) => [242, 236, 218],
        (KeyboardTheme::RetroBeige, true, (248, 250, 255)) => [204, 194, 174],
        (KeyboardTheme::RetroBeige, false, (18, 20, 26)) => [78, 56, 40],
        (KeyboardTheme::RetroBeige, false, (112, 120, 138)) => [168, 128, 92],
        (KeyboardTheme::RetroBeige, false, (222, 228, 238)) => [206, 168, 126],
        (KeyboardTheme::RetroBeige, false, (248, 250, 255)) => [236, 210, 176],

        // Pastel: soft lavender-pink desk + milk-white/mint/pink keyboard
        (KeyboardTheme::Pastel, true, (18, 20, 26)) => [82, 64, 92],
        (KeyboardTheme::Pastel, true, (52, 56, 70)) => [196, 176, 198],
        (KeyboardTheme::Pastel, true, (112, 120, 138)) => [162, 212, 198],
        (KeyboardTheme::Pastel, true, (174, 182, 198)) => [204, 240, 228],
        (KeyboardTheme::Pastel, true, (222, 228, 238)) => [246, 252, 250],
        (KeyboardTheme::Pastel, true, (248, 250, 255)) => [252, 198, 218],
        (KeyboardTheme::Pastel, false, (18, 20, 26)) => [92, 68, 102],
        (KeyboardTheme::Pastel, false, (112, 120, 138)) => [208, 172, 204],
        (KeyboardTheme::Pastel, false, (222, 228, 238)) => [232, 204, 228],
        (KeyboardTheme::Pastel, false, (248, 250, 255)) => [248, 228, 244],

        // Mono: neutral grey desk + matte black & crisp white keyboard
        (KeyboardTheme::Mono, true, (18, 20, 26)) => [12, 12, 14],
        (KeyboardTheme::Mono, true, (52, 56, 70)) => [26, 26, 28],
        (KeyboardTheme::Mono, true, (112, 120, 138)) => [128, 128, 132],
        (KeyboardTheme::Mono, true, (174, 182, 198)) => [194, 194, 198],
        (KeyboardTheme::Mono, true, (222, 228, 238)) => [238, 238, 242],
        (KeyboardTheme::Mono, true, (248, 250, 255)) => [255, 255, 255],
        (KeyboardTheme::Mono, false, (18, 20, 26)) => [22, 22, 24],
        (KeyboardTheme::Mono, false, (112, 120, 138)) => [118, 118, 122],
        (KeyboardTheme::Mono, false, (222, 228, 238)) => [172, 172, 176],
        (KeyboardTheme::Mono, false, (248, 250, 255)) => [210, 210, 214],

        _ => [r, g, b],
    };
    [mapped[0], mapped[1], mapped[2], a]
}

/// Pre-baked premultiplied RGBA8 atlases for the active cat skin and keyboard theme.
pub struct SkinnedAtlasCache {
    desk_key: Option<(SkinKey, KeyboardTheme)>,
    roam_key: Option<SkinKey>,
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
            desk_key: None,
            roam_key: None,
            desk_premul: Vec::new(),
            roam_premul: Vec::new(),
        }
    }

    fn bake_desk_sheet(
        sheet: &SpriteSheet,
        dst: &mut Vec<u8>,
        skin: SkinId,
        custom: Option<&CustomPalette>,
        theme: KeyboardTheme,
    ) {
        dst.clear();
        dst.reserve(sheet.rgba.len());
        let w = sheet.width;
        for (i, &px) in sheet.rgba.as_chunks::<4>().0.iter().enumerate() {
            let x = (i as u32) % w;
            let y = (i as u32) / w;
            let swapped = if x < DESK_CELL_W && y < DESK_CELL_H {
                swap_keyboard_desk_pixel(x, y, px, theme)
            } else if y >= DESK_CELL_H * 4 {
                px
            } else {
                swap_cat_pixel(px, skin, custom)
            };
            dst.extend_from_slice(&premultiply_rgba(swapped));
        }
    }

    fn bake_roam_sheet(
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

    pub fn ensure(&mut self, skin: SkinId, custom: Option<&CustomPalette>, theme: KeyboardTheme) {
        let skin_key = SkinKey {
            skin,
            custom: custom.copied(),
        };
        if self.desk_key != Some((skin_key, theme)) {
            Self::bake_desk_sheet(desk_sheet(), &mut self.desk_premul, skin, custom, theme);
            self.desk_key = Some((skin_key, theme));
        }
        if self.roam_key != Some(skin_key) {
            Self::bake_roam_sheet(roam_sheet(), &mut self.roam_premul, skin, custom);
            self.roam_key = Some(skin_key);
        }
    }

    #[inline]
    pub fn desk_premul(&self) -> &[u8] {
        &self.desk_premul
    }

    #[inline]
    pub fn roam_premul(&self) -> &[u8] {
        &self.roam_premul
    }

    pub fn invalidate(&mut self) {
        self.desk_key = None;
        self.roam_key = None;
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
    HeadAccessoryMeta {
        accessory: HeadAccessory::Crown,
        desk_cell: (0, 4),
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
    DeskPropMeta {
        prop: DeskProp::DeskLamp,
        desk_cell: (1, 4),
        desk_offset: (0, 0),
        layer: AccessoryLayer::OnDesk,
    },
    DeskPropMeta {
        prop: DeskProp::Cactus,
        desk_cell: (2, 4),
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

/// Nearest-neighbor blits a premultiplied roam cell, overlays head accessories on the
/// unflipped `56x64` grid, and mirrors horizontally if `flip_x` is set.
#[allow(clippy::too_many_arguments)]
pub fn blit_roam_cell_with_accessory(
    pixmap: &mut Pixmap,
    scratch_cell: &mut Pixmap,
    src_premul: &[u8],
    sheet_w: u32,
    cell_col: u32,
    cell_row: u32,
    head_accessory: HeadAccessory,
    petted_intensity: f32,
    dst_x: f32,
    dst_y: f32,
    zoom: f32,
    flip_x: bool,
    tf: Transform,
) {
    let ox = cell_col * ROAM_CELL_W;
    let oy = cell_row * ROAM_CELL_H;
    let sw = sheet_w as usize;
    let row_bytes = (ROAM_CELL_W * 4) as usize;

    {
        let cell_data = scratch_cell.data_mut();
        for y in 0..ROAM_CELL_H {
            let src_row_start = ((oy + y) as usize * sw + ox as usize) * 4;
            let dst_row_start = (y * ROAM_CELL_W * 4) as usize;
            cell_data[dst_row_start..dst_row_start + row_bytes]
                .copy_from_slice(&src_premul[src_row_start..src_row_start + row_bytes]);
        }
    }

    if petted_intensity > 0.35 {
        draw_roam_petting_overlay(scratch_cell, cell_col, cell_row, petted_intensity);
    }

    if head_accessory != HeadAccessory::None {
        draw_roam_head_accessory(scratch_cell, cell_col, cell_row, head_accessory);
    }

    if flip_x {
        let cell_data = scratch_cell.data_mut();
        for y in 0..ROAM_CELL_H {
            let row_start = (y * ROAM_CELL_W * 4) as usize;
            let row_slice = &mut cell_data[row_start..row_start + row_bytes];
            let (chunks, _) = row_slice.as_chunks_mut::<4>();
            let w = chunks.len();
            for x in 0..w / 2 {
                chunks.swap(x, w - 1 - x);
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

#[derive(Debug, Clone, Copy)]
struct RoamHeadAnchor {
    crown_cx: i32,
    crown_y: i32,
    eye_cx: i32,
    eye_y: i32,
    is_sleep: bool,
}

fn roam_head_anchor(col: u32, row: u32) -> Option<RoamHeadAnchor> {
    match (col, row) {
        // Walk0
        (0, 0) => Some(RoamHeadAnchor {
            crown_cx: 38,
            crown_y: 31,
            eye_cx: 40,
            eye_y: 38,
            is_sleep: false,
        }),
        // Walk1
        (1, 0) => Some(RoamHeadAnchor {
            crown_cx: 39,
            crown_y: 30,
            eye_cx: 41,
            eye_y: 35,
            is_sleep: false,
        }),
        // Walk2 / Jump
        (2, 0) => Some(RoamHeadAnchor {
            crown_cx: 39,
            crown_y: 31,
            eye_cx: 41,
            eye_y: 38,
            is_sleep: false,
        }),
        // Walk3
        (3, 0) => Some(RoamHeadAnchor {
            crown_cx: 41,
            crown_y: 31,
            eye_cx: 43,
            eye_y: 38,
            is_sleep: false,
        }),
        // Sit
        (4, 0) => Some(RoamHeadAnchor {
            crown_cx: 33,
            crown_y: 25,
            eye_cx: 35,
            eye_y: 32,
            is_sleep: false,
        }),
        // Loaf
        (0, 1) => Some(RoamHeadAnchor {
            crown_cx: 37,
            crown_y: 39,
            eye_cx: 39,
            eye_y: 46,
            is_sleep: false,
        }),
        // Groom0
        (1, 1) => Some(RoamHeadAnchor {
            crown_cx: 34,
            crown_y: 28,
            eye_cx: 35,
            eye_y: 35,
            is_sleep: false,
        }),
        // Groom1
        (2, 1) => Some(RoamHeadAnchor {
            crown_cx: 33,
            crown_y: 28,
            eye_cx: 35,
            eye_y: 35,
            is_sleep: false,
        }),
        // Sleep (curled)
        (3, 1) => Some(RoamHeadAnchor {
            crown_cx: 18,
            crown_y: 41,
            eye_cx: 16,
            eye_y: 50,
            is_sleep: true,
        }),
        // Dragged (front-facing)
        (4, 1) => Some(RoamHeadAnchor {
            crown_cx: 26,
            crown_y: 8,
            eye_cx: 26,
            eye_y: 12,
            is_sleep: false,
        }),
        _ => None,
    }
}

/// Draws crisp native-grid (`56x64`) head accessories onto an unflipped roam cell.
pub fn draw_roam_head_accessory(cell: &mut Pixmap, col: u32, row: u32, accessory: HeadAccessory) {
    const OUTLINE: [u8; 4] = [18, 20, 26, 255];
    const LENS: [u8; 4] = [52, 56, 70, 255];
    const GLINT_CYAN: [u8; 4] = [72, 212, 248, 255];
    const WHITE: [u8; 4] = [248, 250, 255, 255];
    const BOW_DARK: [u8; 4] = [182, 48, 86, 255];
    const BOW_LIGHT: [u8; 4] = [242, 98, 138, 255];
    const KNIT_MID: [u8; 4] = [206, 76, 86, 255];
    const KNIT_DARK: [u8; 4] = [152, 48, 58, 255];
    const KNIT_CUFF: [u8; 4] = [238, 126, 134, 255];

    let Some(meta) = head_accessory_meta(accessory) else {
        return;
    };
    let Some((ox, oy)) = meta.roam_offset else {
        return;
    };
    let Some(anchor) = roam_head_anchor(col, row) else {
        return;
    };

    match accessory {
        HeadAccessory::None => {}
        HeadAccessory::Glasses => {
            if anchor.is_sleep {
                return;
            }
            let cx = anchor.eye_cx + ox;
            let cy = anchor.eye_y + oy;
            // Two 5x4 rounded frames separated by a 2px bridge
            for lx0 in [cx - 6, cx + 2] {
                for dy in -1i32..=2 {
                    for dx in 0i32..=4 {
                        if (dx == 0 || dx == 4) && (dy == -1 || dy == 2) {
                            continue;
                        }
                        let is_rim = dx == 0 || dx == 4 || dy == -1 || dy == 2;
                        let col = if is_rim { OUTLINE } else { LENS };
                        put_premul_pixel(cell, lx0 + dx, cy + dy, col);
                    }
                }
                put_premul_pixel(cell, lx0 + 1, cy, GLINT_CYAN);
                put_premul_pixel(cell, lx0 + 2, cy, WHITE);
            }
            // Bridge & short temples
            put_premul_pixel(cell, cx - 1, cy, OUTLINE);
            put_premul_pixel(cell, cx, cy, OUTLINE);
            put_premul_pixel(cell, cx + 1, cy, OUTLINE);
            put_premul_pixel(cell, cx - 7, cy, OUTLINE);
            put_premul_pixel(cell, cx + 7, cy, OUTLINE);
        }
        HeadAccessory::Bow => {
            let (bx, by) = if anchor.is_sleep {
                (22 + ox, 39 + oy)
            } else {
                (anchor.crown_cx + 4 + ox, anchor.crown_y + oy)
            };
            // 7x5 cute bow with dark outline
            for dy in -2i32..=2 {
                for dx in -3i32..=3 {
                    let is_bow_body = matches!(
                        (dx.abs(), dy.abs()),
                        (0, 0) | (0, 1) | (1, 0) | (2, 0) | (2, 1)
                    );
                    if is_bow_body {
                        let col = if dx == 0 { BOW_DARK } else { BOW_LIGHT };
                        put_premul_pixel(cell, bx + dx, by + dy, col);
                    } else if (dx.abs() == 3 && dy.abs() <= 1)
                        || (dx.abs() == 2 && dy.abs() == 2)
                        || (dx.abs() == 1 && dy.abs() == 1)
                    {
                        put_premul_pixel(cell, bx + dx, by + dy, OUTLINE);
                    }
                }
            }
            put_premul_pixel(cell, bx, by - 1, OUTLINE);
            put_premul_pixel(cell, bx, by + 1, OUTLINE);
        }
        HeadAccessory::Beanie => {
            if anchor.is_sleep {
                return;
            }
            let cx = anchor.crown_cx + ox;
            let cy = anchor.crown_y + oy;
            // Pom-pom (3x2 white with outline)
            for dx in -1i32..=1 {
                put_premul_pixel(cell, cx + dx, cy - 6, OUTLINE);
                put_premul_pixel(cell, cx + dx, cy - 5, WHITE);
            }
            put_premul_pixel(cell, cx - 2, cy - 5, OUTLINE);
            put_premul_pixel(cell, cx + 2, cy - 5, OUTLINE);

            // Knit dome
            for dy in -4i32..=-1 {
                let half_w: i32 = match dy {
                    -4 => 3,
                    -3 => 4,
                    _ => 5,
                };
                for dx in -(half_w + 1)..=(half_w + 1) {
                    let is_edge = dx.abs() == half_w + 1 || (dy == -4 && dx.abs() >= half_w);
                    let col = if is_edge { OUTLINE } else { KNIT_MID };
                    put_premul_pixel(cell, cx + dx, cy + dy, col);
                }
            }
            // Ribbed cuff (2px tall)
            for dy in 0i32..=1 {
                for dx in -6i32..=6 {
                    let col = if dx.abs() == 6 {
                        OUTLINE
                    } else if (dx + 6) % 2 == 0 {
                        KNIT_CUFF
                    } else {
                        KNIT_DARK
                    };
                    put_premul_pixel(cell, cx + dx, cy + dy, col);
                }
            }
            for dx in -5i32..=5 {
                put_premul_pixel(cell, cx + dx, cy + 2, OUTLINE);
            }
        }
        HeadAccessory::Crown => {
            if anchor.is_sleep {
                return;
            }
            const GOLD_LIGHT: [u8; 4] = [245, 197, 66, 255];
            const GOLD_DARK: [u8; 4] = [201, 138, 27, 255];
            const RUBY: [u8; 4] = [228, 66, 86, 255];
            let cx = anchor.crown_cx + ox;
            let cy = anchor.crown_y + oy;

            // Outline border around 9x5 crown
            for dx in -5i32..=5 {
                put_premul_pixel(cell, cx + dx, cy + 2, OUTLINE);
            }
            for dy in -2i32..=1 {
                put_premul_pixel(cell, cx - 5, cy + dy, OUTLINE);
                put_premul_pixel(cell, cx + 5, cy + dy, OUTLINE);
            }
            put_premul_pixel(cell, cx - 4, cy - 3, OUTLINE);
            put_premul_pixel(cell, cx - 2, cy - 2, OUTLINE);
            put_premul_pixel(cell, cx - 1, cy - 3, OUTLINE);
            put_premul_pixel(cell, cx, cy - 4, OUTLINE);
            put_premul_pixel(cell, cx + 1, cy - 3, OUTLINE);
            put_premul_pixel(cell, cx + 2, cy - 2, OUTLINE);
            put_premul_pixel(cell, cx + 4, cy - 3, OUTLINE);

            // Base band
            for dx in -4i32..=4 {
                put_premul_pixel(cell, cx + dx, cy, GOLD_LIGHT);
                put_premul_pixel(cell, cx + dx, cy + 1, GOLD_DARK);
            }
            // Three peaks
            for dx in [-4i32, -3, 3, 4] {
                put_premul_pixel(cell, cx + dx, cy - 1, GOLD_LIGHT);
            }
            put_premul_pixel(cell, cx - 4, cy - 2, GOLD_LIGHT);
            put_premul_pixel(cell, cx + 4, cy - 2, GOLD_LIGHT);
            for dy in -3i32..=-1 {
                put_premul_pixel(cell, cx, cy + dy, GOLD_LIGHT);
            }
            put_premul_pixel(cell, cx - 1, cy - 1, GOLD_DARK);
            put_premul_pixel(cell, cx + 1, cy - 1, GOLD_DARK);
            // Ruby jewel
            put_premul_pixel(cell, cx, cy + 1, RUBY);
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

#[inline]
fn sample_premul_pixel(src: &Pixmap, x: i32, y: i32) -> [u8; 4] {
    let w = src.width() as i32;
    let h = src.height() as i32;
    if x < 0 || y < 0 || x >= w || y >= h {
        return [0, 0, 0, 0];
    }
    let idx = ((y * w + x) * 4) as usize;
    let data = src.data();
    [data[idx], data[idx + 1], data[idx + 2], data[idx + 3]]
}

/// Draws `^ ^` happy eyes and rosy cheeks for gentle petting on the `100x80` desk grid.
/// Colors intentionally bypass `swap_cat_pixel` so they stay consistent on every custom skin.
pub fn draw_petting_desk_eyes(dst: &mut Pixmap, head_dx: i32, head_dy: i32, intensity: f32) {
    const SMILE_INK: [u8; 4] = [18, 20, 26, 255];
    let blush_alpha = (155.0 + 100.0 * intensity.clamp(0.0, 1.0)).round() as u8;
    let blush = premultiply_rgba([248, 152, 176, blush_alpha]);

    for ex in [39 + head_dx, 61 + head_dx] {
        let ey = 30 + head_dy;
        for (ox, oy) in [(-2, 1), (-1, 0), (0, -1), (1, 0), (2, 1)] {
            put_premul_pixel(dst, ex + ox, ey + oy, SMILE_INK);
        }
    }

    for bx_start in [32 + head_dx, 65 + head_dx] {
        for dy in 33..=34 {
            for dx in 0..=2 {
                put_premul_pixel(dst, bx_start + dx, dy + head_dy, blush);
            }
        }
    }
}

/// Draws focused squint brows (when not petted) and animated pixel spark/sweat particles for Turbo Typing.
pub fn draw_turbo_desk_overlay(dst: &mut Pixmap, turbo_phase: f32, draw_focused_eyes: bool) {
    const BROW_INK: [u8; 4] = [18, 20, 26, 255];
    const SPARK_AMBER: [u8; 4] = [255, 224, 96, 255];
    const SPARK_ORANGE: [u8; 4] = [255, 148, 72, 255];
    const SPARK_CYAN: [u8; 4] = [110, 232, 255, 255];

    if draw_focused_eyes {
        for (px, py) in [(37, 29), (38, 29), (41, 30), (63, 29), (62, 29), (59, 30)] {
            put_premul_pixel(dst, px, py, BROW_INK);
        }
    }

    let step = (turbo_phase.floor() as i32).rem_euclid(4);
    let left_y = 17 + (step % 2) * 3;
    let right_y = 20 + ((step + 1) % 2) * 3;

    // Left spark cluster
    put_premul_pixel(dst, 26, left_y, SPARK_AMBER);
    put_premul_pixel(dst, 25, left_y + 1, SPARK_ORANGE);
    put_premul_pixel(dst, 27, left_y + 1, SPARK_AMBER);
    put_premul_pixel(dst, 26, left_y + 2, SPARK_ORANGE);

    // Right spark / sweat drop cluster
    put_premul_pixel(dst, 73, right_y, SPARK_CYAN);
    put_premul_pixel(dst, 72, right_y + 1, SPARK_CYAN);
    put_premul_pixel(dst, 74, right_y + 1, SPARK_AMBER);
    put_premul_pixel(dst, 73, right_y + 2, SPARK_ORANGE);

    // Extra side glint alternating per frame
    if step % 2 == 0 {
        put_premul_pixel(dst, 29, 14, SPARK_CYAN);
        put_premul_pixel(dst, 70, 26, SPARK_AMBER);
    } else {
        put_premul_pixel(dst, 24, 24, SPARK_ORANGE);
        put_premul_pixel(dst, 75, 15, SPARK_CYAN);
    }
}

/// Draws happy `^ ^` eyes and `[248, 152, 176]` blush onto an unflipped `56x64` roam cell.
pub fn draw_roam_petting_overlay(cell: &mut Pixmap, col: u32, row: u32, intensity: f32) {
    const SMILE_INK: [u8; 4] = [18, 20, 26, 255];
    let Some(anchor) = roam_head_anchor(col, row) else {
        return;
    };
    let blush_alpha = (160.0 + 95.0 * intensity.clamp(0.0, 1.0)).round() as u8;
    let blush = premultiply_rgba([248, 152, 176, blush_alpha]);

    if !anchor.is_sleep {
        let fur_px = sample_premul_pixel(cell, anchor.eye_cx, (anchor.eye_y - 2).max(0));
        let cx = anchor.eye_cx;
        let cy = anchor.eye_y;

        if fur_px[3] > 0 {
            for ex in [cx - 4, cx + 4] {
                for dy in -1..=0 {
                    for dx in -1..=1 {
                        if sample_premul_pixel(cell, ex + dx, cy + dy)[3] > 0 {
                            put_premul_pixel(cell, ex + dx, cy + dy, fur_px);
                        }
                    }
                }
            }
        }

        for ex in [cx - 4, cx + 4] {
            for (ox, oy) in [(-1, 0), (0, -1), (1, 0)] {
                if sample_premul_pixel(cell, ex + ox, cy + oy)[3] > 0 {
                    put_premul_pixel(cell, ex + ox, cy + oy, SMILE_INK);
                }
            }
        }

        for bx in [cx - 6, cx + 5] {
            for dx in 0..=1 {
                if sample_premul_pixel(cell, bx + dx, cy + 2)[3] > 0 {
                    put_premul_pixel(cell, bx + dx, cy + 2, blush);
                }
            }
        }
    } else {
        let cy = anchor.eye_y;
        for bx in [anchor.eye_cx - 3, anchor.eye_cx + 2] {
            if sample_premul_pixel(cell, bx, cy)[3] > 0 {
                put_premul_pixel(cell, bx, cy, blush);
            }
        }
    }
}

/// Draws happy curved `^ ^` eyes for `MorningStretch` on the `100x80` desk grid.
pub fn draw_morning_stretch_desk_eyes(dst: &mut Pixmap, head_dx: i32, head_dy: i32) {
    const SMILE_INK: [u8; 4] = [18, 20, 26, 255];
    for ex in [39 + head_dx, 61 + head_dx] {
        let ey = 30 + head_dy;
        for (ox, oy) in [(-2, 1), (-1, 0), (0, -1), (1, 0), (2, 1)] {
            put_premul_pixel(dst, ex + ox, ey + oy, SMILE_INK);
        }
    }
}

/// Draws drowsy squint eyes and an animated oval yawn mouth for late-night `Yawn` on the `100x80` desk grid.
pub fn draw_yawn_desk_overlay(
    dst: &mut Pixmap,
    head_dx: i32,
    head_dy: i32,
    open_amount: f32,
    draw_drowsy_eyes: bool,
) {
    const INK: [u8; 4] = [18, 20, 26, 255];
    const MOUTH_INNER: [u8; 4] = [220, 110, 130, 255];

    if draw_drowsy_eyes {
        for ex in [39 + head_dx, 61 + head_dx] {
            let ey = 30 + head_dy;
            for ox in -2..=2 {
                put_premul_pixel(dst, ex + ox, ey, INK);
            }
        }
    }

    let open = open_amount.clamp(0.0, 1.0);
    if open <= 0.15 {
        return;
    }
    let rx = if open > 0.65 { 2 } else { 1 };
    let ry = if open > 0.72 {
        3
    } else if open > 0.35 {
        2
    } else {
        1
    };
    let cx = 50 + head_dx;
    let cy = 35 + head_dy;
    for dy in -(ry + 1)..=(ry + 1) {
        for dx in -(rx + 1)..=(rx + 1) {
            let norm =
                (dx as f32 / (rx as f32 + 0.3)).powi(2) + (dy as f32 / (ry as f32 + 0.3)).powi(2);
            if norm <= 1.0 {
                put_premul_pixel(dst, cx + dx, cy + dy, MOUTH_INNER);
            } else if norm <= 1.95 {
                put_premul_pixel(dst, cx + dx, cy + dy, INK);
            }
        }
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
