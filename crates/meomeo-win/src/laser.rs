use std::cell::Cell;
use std::sync::OnceLock;

use tiny_skia::{Color, Paint, PathBuilder, Pixmap, Transform};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, IsWindow, RegisterClassExW, SetWindowPos,
    ShowWindow, HMENU, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOSIZE, SW_HIDE, SW_SHOWNOACTIVATE,
    WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::layered::{window_dpi_scale, LayeredSurface};

const LASER_CLASS: PCWSTR = w!("MeoMeoLaserWindow");

static LASER_CLASS_REGISTERED: OnceLock<()> = OnceLock::new();

thread_local! {
    static LASER_HWND: Cell<isize> = const { Cell::new(0) };
    static LASER_HALF_SIZE: Cell<i32> = const { Cell::new(12) };
    static LASER_TEMP_HIDDEN: Cell<bool> = const { Cell::new(false) };
}

unsafe extern "system" fn laser_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn ensure_laser_class(hinst: HINSTANCE) {
    LASER_CLASS_REGISTERED.get_or_init(|| {
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(laser_wnd_proc),
            hInstance: hinst,
            lpszClassName: LASER_CLASS,
            ..Default::default()
        };
        RegisterClassExW(&wc);
    });
}

fn render_laser_pixmap(size: u32) -> Option<Pixmap> {
    let mut pm = Pixmap::new(size, size)?;
    let center = size as f32 * 0.5;
    let tf = Transform::identity();

    let rings = [
        (center * 0.85, Color::from_rgba8(255, 36, 48, 52)),
        (center * 0.55, Color::from_rgba8(255, 48, 60, 145)),
        (center * 0.30, Color::from_rgba8(255, 76, 86, 255)),
        (center * 0.14, Color::from_rgba8(255, 224, 224, 255)),
    ];
    for (r, color) in rings {
        if let Some(path) = PathBuilder::from_circle(center, center, r) {
            let mut paint = Paint {
                anti_alias: true,
                ..Default::default()
            };
            paint.set_color(color);
            pm.fill_path(&path, &paint, tiny_skia::FillRule::Winding, tf, None);
        }
    }
    Some(pm)
}

pub unsafe fn active_hwnd() -> Option<HWND> {
    let raw = LASER_HWND.with(Cell::get);
    if raw == 0 {
        return None;
    }
    let hwnd = HWND(raw as *mut _);
    if IsWindow(hwnd).as_bool() {
        Some(hwnd)
    } else {
        LASER_HWND.with(|c| c.set(0));
        None
    }
}

pub unsafe fn show(hinst: HINSTANCE, dpi_ref_hwnd: HWND, cursor_x: i32, cursor_y: i32) {
    if active_hwnd().is_some() {
        move_to(cursor_x, cursor_y);
        return;
    }
    ensure_laser_class(hinst);

    let dpi_scale = window_dpi_scale(dpi_ref_hwnd).clamp(1.0, 2.5);
    let size = (24.0 * dpi_scale).round().clamp(24.0, 48.0) as i32;
    let half = size / 2;

    let Ok(hwnd) = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        LASER_CLASS,
        w!("MeoMeo Laser"),
        WS_POPUP,
        cursor_x - half,
        cursor_y - half,
        size,
        size,
        HWND::default(),
        HMENU::default(),
        hinst,
        None,
    ) else {
        return;
    };

    if let Some(pm) = render_laser_pixmap(size as u32) {
        let mut surface = LayeredSurface::new();
        surface.present(hwnd, &pm, Some((cursor_x - half, cursor_y - half)), 255);
        // `surface` drops immediately here so zero GDI objects remain allocated between updates.
    }

    LASER_HWND.with(|c| c.set(hwnd.0 as isize));
    LASER_HALF_SIZE.with(|c| c.set(half));
    if !LASER_TEMP_HIDDEN.with(Cell::get) {
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
}

pub unsafe fn set_temp_hidden(hidden: bool) {
    LASER_TEMP_HIDDEN.with(|c| c.set(hidden));
    let Some(hwnd) = active_hwnd() else {
        return;
    };
    let cmd = if hidden { SW_HIDE } else { SW_SHOWNOACTIVATE };
    let _ = ShowWindow(hwnd, cmd);
}

pub unsafe fn move_to(cursor_x: i32, cursor_y: i32) {
    let Some(hwnd) = active_hwnd() else {
        return;
    };
    let half = LASER_HALF_SIZE.with(Cell::get);
    let _ = SetWindowPos(
        hwnd,
        HWND_TOPMOST,
        cursor_x - half,
        cursor_y - half,
        0,
        0,
        SWP_NOACTIVATE | SWP_NOSIZE,
    );
}

pub unsafe fn hide() {
    LASER_TEMP_HIDDEN.with(|c| c.set(false));
    let raw = LASER_HWND.with(|c| c.replace(0));
    if raw != 0 {
        let hwnd = HWND(raw as *mut _);
        if IsWindow(hwnd).as_bool() {
            let _ = DestroyWindow(hwnd);
        }
    }
}
