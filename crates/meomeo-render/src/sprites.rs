use std::io::Cursor;
use std::sync::OnceLock;

use meomeo_core::SkinId;
use tiny_skia::{Color, Paint, Pixmap, Transform};

const DESK_SHEET_BYTES: &[u8] = include_bytes!("../../../assets/sprites/desk.png");
const ROAM_SHEET_BYTES: &[u8] = include_bytes!("../../../assets/sprites/roam.png");

pub const DESK_CELL_W: u32 = 104;
pub const DESK_CELL_H: u32 = 84;
pub const ROAM_CELL_W: u32 = 64;
pub const ROAM_CELL_H: u32 = 80;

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

        // Normalize to RGBA8 if needed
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

#[inline]
fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t)
        .round()
        .clamp(0.0, 255.0) as u8
}

#[inline]
fn lerp_rgb(c0: [u8; 3], c1: [u8; 3], t: f32) -> [u8; 3] {
    [
        lerp_u8(c0[0], c1[0], t),
        lerp_u8(c0[1], c1[1], t),
        lerp_u8(c0[2], c1[2], t),
    ]
}

fn color_dist(a: [u8; 3], b: [u8; 3]) -> i32 {
    (a[0] as i32 - b[0] as i32).abs()
        + (a[1] as i32 - b[1] as i32).abs()
        + (a[2] as i32 - b[2] as i32).abs()
}

/// Applies palette swap to cat pixels while leaving eyes/pinks/white-catchlights natural.
fn swap_cat_pixel(px: [u8; 4], skin: SkinId) -> [u8; 4] {
    if px[3] == 0 || skin == SkinId::Black {
        return px;
    }
    let [r, g, b, a] = px;
    let luma = (r as f32) * 0.299 + (g as f32) * 0.587 + (b as f32) * 0.114;

    // Preserve bright white eye catchlights / teeth
    if r > 195 && g > 195 && b > 195 {
        return px;
    }
    // Preserve pink inner ears, nose, tongue (pink has high blue, unlike yellow/amber eyes)
    if r > g.saturating_add(18) && b.saturating_add(14) >= g && b > 65 && luma > 80.0 {
        return px;
    }
    // Shift amber/golden iris (warm yellow-orange-brown, low blue) to skin-matching eye colors
    if r >= b.saturating_add(16) && g >= b.saturating_add(6) && luma > 38.0 {
        let t = ((luma - 38.0) / 135.0).clamp(0.0, 1.0);
        let [nr, ng, nb] = match skin {
            SkinId::Orange => lerp_rgb([36, 128, 48], [134, 228, 118], t),
            SkinId::White => lerp_rgb([42, 108, 198], [136, 212, 255], t),
            SkinId::Grey => lerp_rgb([48, 138, 78], [148, 228, 162], t),
            SkinId::Black => [r, g, b],
        };
        return [nr, ng, nb, a];
    }

    // Dark outline
    if luma < 26.0 {
        let [nr, ng, nb] = match skin {
            SkinId::Orange => [68, 34, 18],
            SkinId::White => [72, 70, 86],
            SkinId::Grey => [34, 38, 48],
            SkinId::Black => [r, g, b],
        };
        return [nr, ng, nb, a];
    }

    // Fur luminance ramp (charcoal black sheet spans ~26..85)
    let t = ((luma - 26.0) / 56.0).clamp(0.0, 1.0);
    let [nr, ng, nb] = match skin {
        SkinId::Orange => {
            if t < 0.5 {
                lerp_rgb([188, 92, 34], [240, 146, 66], t * 2.0)
            } else {
                lerp_rgb([240, 146, 66], [252, 198, 128], (t - 0.5) * 2.0)
            }
        }
        SkinId::White => {
            if t < 0.5 {
                lerp_rgb([186, 188, 204], [234, 234, 242], t * 2.0)
            } else {
                lerp_rgb([234, 234, 242], [254, 252, 255], (t - 0.5) * 2.0)
            }
        }
        SkinId::Grey => {
            if t < 0.5 {
                lerp_rgb([88, 94, 110], [144, 150, 166], t * 2.0)
            } else {
                lerp_rgb([144, 150, 166], [198, 204, 218], (t - 0.5) * 2.0)
            }
        }
        SkinId::Black => [r, g, b],
    };
    [nr, ng, nb, a]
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
    desk_mask_against_cell00: bool,
    tf: Transform,
) {
    let mut cell_pm = Pixmap::new(cell_w, cell_h).expect("cell pixmap");
    let cell_data = cell_pm.data_mut();
    let ox = cell_col * cell_w;
    let oy = cell_row * cell_h;

    for y in 0..cell_h {
        for x in 0..cell_w {
            let sx = if flip_x { cell_w - 1 - x } else { x };
            let mut px = sheet.pixel(ox + sx, oy + y);
            if px[3] > 0 && skin != SkinId::Black {
                let is_desk_prop = if desk_mask_against_cell00 && (cell_col != 0 || cell_row != 0) {
                    if y >= 56 {
                        let mut matched = false;
                        for dy in -2i32..=2 {
                            let ny = y as i32 + dy;
                            if ny < 0 || ny >= cell_h as i32 {
                                continue;
                            }
                            for dx in -2i32..=2 {
                                let nx = sx as i32 + dx;
                                if nx < 0 || nx >= cell_w as i32 {
                                    continue;
                                }
                                let base = sheet.pixel(nx as u32, ny as u32);
                                let base_luma =
                                    (base[0] as i32 + base[1] as i32 + base[2] as i32) / 3;
                                let thresh = if base_luma > 105 { 95 } else { 52 };
                                if base[3] > 128
                                    && color_dist(
                                        [px[0], px[1], px[2]],
                                        [base[0], base[1], base[2]],
                                    ) < thresh
                                {
                                    matched = true;
                                    break;
                                }
                            }
                            if matched {
                                break;
                            }
                        }
                        matched
                    } else {
                        false
                    }
                } else {
                    desk_mask_against_cell00 && cell_col == 0 && cell_row == 0
                };
                if !is_desk_prop {
                    px = swap_cat_pixel(px, skin);
                }
            }
            let idx = ((y * cell_w + x) * 4) as usize;
            // tiny-skia expects premultiplied RGBA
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
    if let Some(rect) = tiny_skia::Rect::from_xywh(cx - w * 0.5, cy, w, 4.0) {
        let paint = Paint {
            anti_alias: false,
            ..Default::default()
        };
        let mut p = paint;
        p.set_color(Color::from_rgba8(16, 18, 26, 65));
        pixmap.fill_rect(rect, &p, tf, None);
    }
}
