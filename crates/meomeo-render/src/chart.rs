use meomeo_core::{Lang, PomodoroChartBar};
use tiny_skia::{Color, Paint, Pixmap, Rect, Transform};

use crate::{font, rgba_to_bgra};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PomodoroBarSlot {
    pub x_left: i32,
    pub x_right: i32,
    pub bar_top_y: i32,
    pub bar_bottom_y: i32,
    pub value_y: i32,
    pub label_y: i32,
    pub sessions: u32,
    pub is_today: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PomodoroChartLayout {
    pub width: u32,
    pub height: u32,
    pub title_rect: [i32; 4],
    pub bars: [PomodoroBarSlot; 7],
}

/// Renders a crisp pixel-art 7-day Pomodoro bar chart as top-down BGRA32 bytes for Win32 `StretchDIBits`.
pub fn render_pomodoro_chart_bgra(
    bars: &[PomodoroChartBar; 7],
    width: u32,
    height: u32,
    lang: Lang,
) -> Vec<u8> {
    render_pomodoro_chart_bgra_with_layout(bars, width, height, lang, true).0
}

/// Renders the 7-day Pomodoro chart bars/gridlines and returns layout coordinates for GDI overlays.
pub fn render_pomodoro_chart_bgra_with_layout(
    bars: &[PomodoroChartBar; 7],
    width: u32,
    height: u32,
    lang: Lang,
    draw_bitmap_labels: bool,
) -> (Vec<u8>, PomodoroChartLayout) {
    let mut slots = [PomodoroBarSlot::default(); 7];
    if width == 0 || height == 0 {
        return (
            Vec::new(),
            PomodoroChartLayout {
                width: 0,
                height: 0,
                title_rect: [0; 4],
                bars: slots,
            },
        );
    }
    let byte_len = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(4);
    let mut pm_opt = Pixmap::new(width, height);

    let wf = width as f32;
    let hf = height as f32;
    let tf = Transform::identity();
    let mut paint = Paint {
        anti_alias: false,
        ..Default::default()
    };

    let px_size = (hf / 92.0).clamp(1.0, 2.0);
    let top_pad = (15.0 * px_size).round();
    let bot_pad = (16.0 * px_size).round();
    let side_pad = (10.0 * px_size).round();
    let plot_x = side_pad;
    let plot_w = (wf - side_pad * 2.0).max(14.0);
    let plot_top = top_pad;
    let plot_bot = (hf - bot_pad).max(plot_top + 8.0);
    let plot_h = plot_bot - plot_top;

    if let Some(pm) = pm_opt.as_mut() {
        // Panel background (#FFFFFF)
        paint.set_color(Color::from_rgba8(255, 255, 255, 255));
        if let Some(bg) = Rect::from_xywh(0.0, 0.0, wf, hf) {
            pm.fill_rect(bg, &paint, tf, None);
        }

        // 2px solid ink border (#141414)
        paint.set_color(Color::from_rgba8(20, 20, 20, 255));
        for r in [
            Rect::from_xywh(0.0, 0.0, wf, 2.0),
            Rect::from_xywh(0.0, (hf - 2.0).max(0.0), wf, 2.0),
            Rect::from_xywh(0.0, 0.0, 2.0, hf),
            Rect::from_xywh((wf - 2.0).max(0.0), 0.0, 2.0, hf),
        ]
        .into_iter()
        .flatten()
        {
            pm.fill_rect(r, &paint, tf, None);
        }

        // 2 subtle mint horizontal gridlines (#D6EAD9)
        paint.set_color(Color::from_rgba8(214, 234, 217, 255));
        for frac in [0.33, 0.67] {
            let gy = (plot_top + plot_h * frac).round();
            if let Some(line) = Rect::from_xywh(plot_x, gy, plot_w, 1.0) {
                pm.fill_rect(line, &paint, tf, None);
            }
        }
    }

    let max_sessions = bars.iter().map(|b| b.sessions).max().unwrap_or(0).max(1);
    let slot_w = plot_w / 7.0;
    let bar_w = (slot_w * 0.56).clamp(6.0, 28.0).round();

    let vi_days = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];
    let en_days = ["M", "T", "W", "T", "F", "S", "S"];

    for (i, bar) in bars.iter().enumerate() {
        let slot_left = (plot_x + slot_w * i as f32).round() as i32;
        let slot_right = (plot_x + slot_w * (i + 1) as f32).round() as i32;
        let cx = (plot_x + slot_w * (i as f32 + 0.5)).round();
        let bx = (cx - bar_w * 0.5).round();

        let (bar_top_y, value_y) = if bar.sessions == 0 {
            let stub_y = (plot_bot - 2.0).max(plot_top);
            if let Some(pm) = pm_opt.as_mut() {
                paint.set_color(Color::from_rgba8(193, 211, 196, 255));
                if let Some(stub) = Rect::from_xywh(bx, stub_y, bar_w, 2.0) {
                    pm.fill_rect(stub, &paint, tf, None);
                }
            }
            (stub_y.round() as i32, plot_bot.round() as i32)
        } else {
            let ratio = (bar.sessions as f32 / max_sessions as f32).clamp(0.0, 1.0);
            let bh = (ratio * (plot_h - 2.0)).round().max(4.0);
            let by = (plot_bot - bh).max(plot_top);
            let val_y = (by - 6.0 * px_size).max(6.0 * px_size);

            if let Some(pm) = pm_opt.as_mut() {
                let (fill_col, hi_col) = if bar.is_today {
                    (
                        Color::from_rgba8(232, 157, 44, 255),
                        Color::from_rgba8(244, 186, 89, 255),
                    )
                } else {
                    (
                        Color::from_rgba8(38, 122, 62, 255),
                        Color::from_rgba8(57, 152, 84, 255),
                    )
                };
                paint.set_color(fill_col);
                if let Some(rect) = Rect::from_xywh(bx, by, bar_w, bh) {
                    pm.fill_rect(rect, &paint, tf, None);
                }
                paint.set_color(hi_col);
                if let Some(hi) = Rect::from_xywh(bx, by, bar_w, 1.0) {
                    pm.fill_rect(hi, &paint, tf, None);
                }
                // 1px ink outline around non-zero bar
                paint.set_color(Color::from_rgba8(20, 20, 20, 255));
                for edge in [
                    Rect::from_xywh(bx, by, bar_w, 1.0),
                    Rect::from_xywh(bx, (by + bh - 1.0).max(by), bar_w, 1.0),
                    Rect::from_xywh(bx, by, 1.0, bh),
                    Rect::from_xywh((bx + bar_w - 1.0).max(bx), by, 1.0, bh),
                ]
                .into_iter()
                .flatten()
                {
                    pm.fill_rect(edge, &paint, tf, None);
                }

                if draw_bitmap_labels {
                    let count_txt = bar.sessions.to_string();
                    font::draw_text_centered(
                        pm,
                        &count_txt,
                        cx,
                        val_y,
                        px_size,
                        Color::from_rgba8(20, 20, 20, 255),
                        tf,
                    );
                }
            }
            (by.round() as i32, val_y.round() as i32)
        };

        let label_y = (plot_bot + 2.0).round() as i32;
        if draw_bitmap_labels {
            if let Some(pm) = pm_opt.as_mut() {
                let wd_idx = (bar.weekday as usize).min(6);
                let day_lbl = match lang {
                    Lang::Vi => vi_days[wd_idx],
                    Lang::En => en_days[wd_idx],
                };
                let day_col = if bar.is_today {
                    Color::from_rgba8(184, 50, 42, 255)
                } else {
                    Color::from_rgba8(82, 91, 84, 255)
                };
                font::draw_text_centered(
                    pm,
                    day_lbl,
                    cx,
                    (plot_bot + 8.0 * px_size).min(hf - 4.0),
                    px_size,
                    day_col,
                    tf,
                );
            }
        }

        slots[i] = PomodoroBarSlot {
            x_left: slot_left,
            x_right: slot_right.max(slot_left + 1),
            bar_top_y,
            bar_bottom_y: plot_bot.round() as i32,
            value_y,
            label_y,
            sessions: bar.sessions,
            is_today: bar.is_today,
        };
    }

    let layout = PomodoroChartLayout {
        width,
        height,
        title_rect: [
            plot_x.round() as i32,
            3,
            (plot_x + plot_w).round() as i32,
            plot_top.round() as i32,
        ],
        bars: slots,
    };

    let mut out = vec![0u8; byte_len];
    if let Some(pm) = pm_opt.as_ref() {
        rgba_to_bgra(pm.data(), &mut out);
    }
    (out, layout)
}
