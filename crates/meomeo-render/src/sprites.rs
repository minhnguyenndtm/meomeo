use std::io::Cursor;
use std::sync::OnceLock;

use meomeo_core::SkinId;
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
        Self {
            width: info.width,
            height: info.height,
            rgba,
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
fn swap_cat_pixel(px: [u8; 4], skin: SkinId) -> [u8; 4] {
    if px[3] == 0 || skin == SkinId::Black {
        return px;
    }
    let [r, g, b, a] = px;
    let mapped = match (r, g, b) {
        // CAT_OUTLINE (14, 15, 20)
        (14, 15, 20) => match skin {
            SkinId::Orange => [72, 34, 16],
            SkinId::White => [76, 74, 92],
            SkinId::Grey => [34, 38, 48],
            SkinId::Black => [r, g, b],
        },
        // CAT_FUR_DARK (30, 32, 42)
        (30, 32, 42) => match skin {
            SkinId::Orange => [194, 96, 36],
            SkinId::White => [190, 192, 208],
            SkinId::Grey => [94, 100, 118],
            SkinId::Black => [r, g, b],
        },
        // CAT_FUR_MID (46, 50, 62)
        (46, 50, 62) => match skin {
            SkinId::Orange => [238, 142, 62],
            SkinId::White => [234, 235, 244],
            SkinId::Grey => [144, 150, 168],
            SkinId::Black => [r, g, b],
        },
        // CAT_FUR_LIGHT (66, 71, 86)
        (66, 71, 86) => match skin {
            SkinId::Orange => [252, 194, 122],
            SkinId::White => [254, 252, 255],
            SkinId::Grey => [194, 200, 216],
            SkinId::Black => [r, g, b],
        },
        // CAT_EYE_DARK (112, 58, 16) -> deep pupil/shadow tone
        (112, 58, 16) => match skin {
            SkinId::Orange => [28, 48, 28],
            SkinId::White => [26, 44, 72],
            SkinId::Grey => [28, 52, 36],
            SkinId::Black => [r, g, b],
        },
        // CAT_EYE_MID (188, 108, 28)
        (188, 108, 28) => match skin {
            SkinId::Orange => [74, 178, 86],
            SkinId::White => [78, 162, 240],
            SkinId::Grey => [86, 188, 120],
            SkinId::Black => [r, g, b],
        },
        // CAT_EYE_BRIGHT (244, 188, 68)
        (244, 188, 68) => match skin {
            SkinId::Orange => [142, 232, 128],
            SkinId::White => [146, 218, 255],
            SkinId::Grey => [156, 234, 170],
            SkinId::Black => [r, g, b],
        },
        // Leave DESK_*, PAD_*, KB_*, CAT_PINK_*, CAT_EYE_WHITE, CAT_EYE_BLUE untouched
        _ => [r, g, b],
    };
    [mapped[0], mapped[1], mapped[2], a]
}

#[allow(clippy::too_many_arguments)]
pub fn blit_cell_nearest(
    pixmap: &mut Pixmap,
    sheet: &SpriteSheet,
    cell_col: u32,
    cell_row: u32,
    cell_w: u32,
    cell_h: u32,
    dst_x: f32,
    dst_y: f32,
    zoom: f32,
    flip_x: bool,
    skin: SkinId,
    tf: Transform,
) {
    let mut cell_pm = Pixmap::new(cell_w, cell_h).expect("cell pixmap");
    let cell_data = cell_pm.data_mut();
    let ox = cell_col * cell_w;
    let oy = cell_row * cell_h;

    for y in 0..cell_h {
        for x in 0..cell_w {
            let sx = if flip_x { cell_w - 1 - x } else { x };
            let px = swap_cat_pixel(sheet.pixel(ox + sx, oy + y), skin);
            let idx = ((y * cell_w + x) * 4) as usize;
            let a = px[3] as f32 / 255.0;
            cell_data[idx] = ((px[0] as f32) * a).round() as u8;
            cell_data[idx + 1] = ((px[1] as f32) * a).round() as u8;
            cell_data[idx + 2] = ((px[2] as f32) * a).round() as u8;
            cell_data[idx + 3] = px[3];
        }
    }

    let paint = tiny_skia::PixmapPaint {
        quality: tiny_skia::FilterQuality::Nearest,
        ..Default::default()
    };
    let draw_tf = tf.pre_translate(dst_x, dst_y).pre_scale(zoom, zoom);
    pixmap.draw_pixmap(0, 0, cell_pm.as_ref(), &paint, draw_tf, None);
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
