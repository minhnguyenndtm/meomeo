use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWINDOWATTRIBUTE};
use windows::Win32::Graphics::Gdi::{
    CreateFontW, CreatePen, CreateSolidBrush, DeleteObject, DrawTextW, FillRect, FrameRect,
    SelectObject, SetBkMode, SetTextColor, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET,
    DEFAULT_PITCH, DRAW_TEXT_FORMAT, DT_CENTER, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, FF_MODERN,
    FF_SWISS, FW_BOLD, FW_EXTRABOLD, FW_NORMAL, FW_SEMIBOLD, HBRUSH, HDC, HFONT, HPEN,
    OUT_DEFAULT_PRECIS, PS_SOLID, TRANSPARENT,
};

pub(super) const CLIENT_W_DIP: i32 = 920;
pub(super) const CLIENT_H_DIP: i32 = 610;
pub(super) const SIDEBAR_W_DIP: i32 = 188;
pub(super) const HEADER_H_DIP: i32 = 64;
pub(super) const MID_W_DIP: i32 = 448;

#[inline]
pub(super) const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

pub(super) const COL_MINT_BG: COLORREF = rgb(0xD6, 0xEA, 0xD9);
pub(super) const COL_GRID_LINE: COLORREF = rgb(0xBE, 0xD9, 0xC3);
pub(super) const COL_PREVIEW_BG: COLORREF = rgb(0xE8, 0xF4, 0xEA);
pub(super) const COL_WHITE: COLORREF = rgb(0xFF, 0xFF, 0xFF);
pub(super) const COL_INK: COLORREF = rgb(0x14, 0x14, 0x14);
pub(super) const COL_MUTED: COLORREF = rgb(0x52, 0x5B, 0x54);
pub(super) const COL_GREEN: COLORREF = rgb(0x26, 0x7A, 0x3E);
pub(super) const COL_AMBER: COLORREF = rgb(0xE8, 0x9D, 0x2C);
pub(super) const COL_RED: COLORREF = rgb(0xB8, 0x32, 0x2A);
pub(super) const COL_TAG_MINT: COLORREF = rgb(0xD4, 0xEB, 0xD9);
pub(super) const COL_HOVER: COLORREF = rgb(0xED, 0xF6, 0xEE);
pub(super) const COL_DIVIDER: COLORREF = rgb(0xDC, 0xE5, 0xDD);

#[inline]
pub(super) fn scale_px(dip: i32, dpi: u32) -> i32 {
    (dip as f32 * (dpi as f32 / 96.0)).round() as i32
}

#[derive(Clone, Copy)]
pub(super) enum FontSlot {
    Brand,
    Title,
    Nav,
    Ui,
    UiBold,
    Mono,
    MonoBold,
    Tag,
}

#[derive(Clone, Copy)]
pub(super) struct ThemeGdi {
    pub(super) font_brand: HFONT,
    pub(super) font_title: HFONT,
    pub(super) font_nav: HFONT,
    pub(super) font_ui: HFONT,
    pub(super) font_ui_bold: HFONT,
    pub(super) font_mono: HFONT,
    pub(super) font_mono_bold: HFONT,
    pub(super) font_tag: HFONT,
    pub(super) font_chart_val: HFONT,
    pub(super) font_chart_label: HFONT,
    pub(super) br_mint: HBRUSH,
    pub(super) br_white: HBRUSH,
    pub(super) br_ink: HBRUSH,
    pub(super) br_green: HBRUSH,
    pub(super) br_amber: HBRUSH,
    pub(super) br_red: HBRUSH,
    pub(super) br_muted: HBRUSH,
    pub(super) br_tag_mint: HBRUSH,
    pub(super) br_preview_bg: HBRUSH,
    pub(super) br_hover: HBRUSH,
    pub(super) pen_ink_1: HPEN,
    pub(super) pen_grid: HPEN,
    pub(super) pen_divider: HPEN,
}

impl ThemeGdi {
    pub(super) unsafe fn create(dpi: u32) -> Self {
        let s = |d: i32| scale_px(d, dpi);
        let mk_font = |face: PCWSTR, h: i32, weight: i32, family: u32| -> HFONT {
            CreateFontW(
                -h,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET.0 as u32,
                OUT_DEFAULT_PRECIS.0 as u32,
                CLIP_DEFAULT_PRECIS.0 as u32,
                CLEARTYPE_QUALITY.0 as u32,
                DEFAULT_PITCH.0 as u32 | family,
                face,
            )
        };
        let ui = w!("Segoe UI");
        let mono = w!("Consolas");
        Self {
            font_brand: mk_font(ui, s(15), FW_EXTRABOLD.0 as i32, FF_SWISS.0 as u32),
            font_title: mk_font(ui, s(20), FW_BOLD.0 as i32, FF_SWISS.0 as u32),
            font_nav: mk_font(ui, s(13), FW_BOLD.0 as i32, FF_SWISS.0 as u32),
            font_ui: mk_font(ui, s(12), FW_NORMAL.0 as i32, FF_SWISS.0 as u32),
            font_ui_bold: mk_font(ui, s(12), FW_SEMIBOLD.0 as i32, FF_SWISS.0 as u32),
            font_mono: mk_font(mono, s(11), FW_NORMAL.0 as i32, FF_MODERN.0 as u32),
            font_mono_bold: mk_font(mono, s(11), FW_BOLD.0 as i32, FF_MODERN.0 as u32),
            font_tag: mk_font(mono, s(10), FW_BOLD.0 as i32, FF_MODERN.0 as u32),
            font_chart_val: mk_font(mono, s(11), FW_BOLD.0 as i32, FF_MODERN.0 as u32),
            font_chart_label: mk_font(ui, s(11), FW_SEMIBOLD.0 as i32, FF_SWISS.0 as u32),
            br_mint: CreateSolidBrush(COL_MINT_BG),
            br_white: CreateSolidBrush(COL_WHITE),
            br_ink: CreateSolidBrush(COL_INK),
            br_green: CreateSolidBrush(COL_GREEN),
            br_amber: CreateSolidBrush(COL_AMBER),
            br_red: CreateSolidBrush(COL_RED),
            br_muted: CreateSolidBrush(COL_MUTED),
            br_tag_mint: CreateSolidBrush(COL_TAG_MINT),
            br_preview_bg: CreateSolidBrush(COL_PREVIEW_BG),
            br_hover: CreateSolidBrush(COL_HOVER),
            pen_ink_1: CreatePen(PS_SOLID, 1, COL_INK),
            pen_grid: CreatePen(PS_SOLID, 1, COL_GRID_LINE),
            pen_divider: CreatePen(PS_SOLID, 1, COL_DIVIDER),
        }
    }

    pub(super) fn font(&self, slot: FontSlot) -> HFONT {
        match slot {
            FontSlot::Brand => self.font_brand,
            FontSlot::Title => self.font_title,
            FontSlot::Nav => self.font_nav,
            FontSlot::Ui => self.font_ui,
            FontSlot::UiBold => self.font_ui_bold,
            FontSlot::Mono => self.font_mono,
            FontSlot::MonoBold => self.font_mono_bold,
            FontSlot::Tag => self.font_tag,
        }
    }

    pub(super) fn slot_for(&self, f: HFONT) -> Option<FontSlot> {
        if f.0.is_null() {
            return None;
        }
        [
            (self.font_brand, FontSlot::Brand),
            (self.font_title, FontSlot::Title),
            (self.font_nav, FontSlot::Nav),
            (self.font_ui, FontSlot::Ui),
            (self.font_ui_bold, FontSlot::UiBold),
            (self.font_mono, FontSlot::Mono),
            (self.font_mono_bold, FontSlot::MonoBold),
            (self.font_tag, FontSlot::Tag),
        ]
        .into_iter()
        .find(|(h, _)| *h == f)
        .map(|(_, slot)| slot)
    }

    pub(super) unsafe fn destroy(self) {
        for f in [
            self.font_brand,
            self.font_title,
            self.font_nav,
            self.font_ui,
            self.font_ui_bold,
            self.font_mono,
            self.font_mono_bold,
            self.font_tag,
            self.font_chart_val,
            self.font_chart_label,
        ] {
            if !f.0.is_null() {
                let _ = DeleteObject(f);
            }
        }
        for b in [
            self.br_mint,
            self.br_white,
            self.br_ink,
            self.br_green,
            self.br_amber,
            self.br_red,
            self.br_muted,
            self.br_tag_mint,
            self.br_preview_bg,
            self.br_hover,
        ] {
            if !b.0.is_null() {
                let _ = DeleteObject(b);
            }
        }
        for p in [self.pen_ink_1, self.pen_grid, self.pen_divider] {
            if !p.0.is_null() {
                let _ = DeleteObject(p);
            }
        }
    }
}

pub(super) unsafe fn tint_titlebar(hwnd: HWND) {
    // DWMWA_CAPTION_COLOR = 35, DWMWA_TEXT_COLOR = 36 (Windows 11 22H2+)
    let cap_col: u32 = COL_MINT_BG.0;
    let txt_col: u32 = COL_INK.0;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWINDOWATTRIBUTE(35),
        (&cap_col as *const u32).cast(),
        std::mem::size_of::<u32>() as u32,
    );
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWINDOWATTRIBUTE(36),
        (&txt_col as *const u32).cast(),
        std::mem::size_of::<u32>() as u32,
    );
}

pub(super) unsafe fn draw_text_str(hdc: HDC, text: &str, rc: &mut RECT, flags: u32) {
    let mut w: Vec<u16> = text.encode_utf16().collect();
    if !w.is_empty() {
        let _ = DrawTextW(hdc, &mut w, rc, DRAW_TEXT_FORMAT(flags | DT_NOPREFIX.0));
    }
}

pub(super) unsafe fn draw_neo_box(
    hdc: HDC,
    rc: RECT,
    fill: HBRUSH,
    shadow_br: HBRUSH,
    border_px: i32,
    shadow_px: i32,
) {
    if shadow_px > 0 {
        let sh = RECT {
            left: rc.left + shadow_px,
            top: rc.top + shadow_px,
            right: rc.right + shadow_px,
            bottom: rc.bottom + shadow_px,
        };
        let _ = FillRect(hdc, &sh, shadow_br);
    }
    let _ = FillRect(hdc, &rc, fill);
    draw_thick_border(hdc, rc, shadow_br, border_px);
}

pub(super) unsafe fn draw_thick_border(hdc: HDC, rc: RECT, br: HBRUSH, t: i32) {
    if t <= 0 {
        return;
    }
    if t == 1 {
        let _ = FrameRect(hdc, &rc, br);
        return;
    }
    let top = RECT {
        left: rc.left,
        top: rc.top,
        right: rc.right,
        bottom: rc.top + t,
    };
    let bot = RECT {
        left: rc.left,
        top: (rc.bottom - t).max(rc.top),
        right: rc.right,
        bottom: rc.bottom,
    };
    let left = RECT {
        left: rc.left,
        top: rc.top,
        right: rc.left + t,
        bottom: rc.bottom,
    };
    let right = RECT {
        left: (rc.right - t).max(rc.left),
        top: rc.top,
        right: rc.right,
        bottom: rc.bottom,
    };
    let _ = FillRect(hdc, &top, br);
    let _ = FillRect(hdc, &bot, br);
    let _ = FillRect(hdc, &left, br);
    let _ = FillRect(hdc, &right, br);
}

pub(super) unsafe fn draw_pill(
    hdc: HDC,
    dpi: u32,
    theme: ThemeGdi,
    pos: (i32, i32),
    text: &str,
    fill: HBRUSH,
    text_col: COLORREF,
) -> i32 {
    let s = |d: i32| scale_px(d, dpi);
    let w = s(16) + (text.chars().count() as i32) * s(7);
    let h = s(22);
    let rc = RECT {
        left: pos.0,
        top: pos.1,
        right: pos.0 + w,
        bottom: pos.1 + h,
    };
    let _ = FillRect(hdc, &rc, fill);
    draw_thick_border(hdc, rc, theme.br_ink, s(2).max(2));
    let prev = SelectObject(hdc, theme.font_tag);
    SetBkMode(hdc, TRANSPARENT);
    SetTextColor(hdc, text_col);
    let mut tr = rc;
    draw_text_str(
        hdc,
        text,
        &mut tr,
        DT_CENTER.0 | DT_VCENTER.0 | DT_SINGLELINE.0,
    );
    let _ = SelectObject(hdc, prev);
    w
}
