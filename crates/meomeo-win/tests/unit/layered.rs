use super::*;
use windows::Win32::UI::WindowsAndMessaging::WS_POPUP;

fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

#[test]
fn maximized_titled_window_over_autohide_taskbar_is_not_fullscreen() {
    let mon = rect(0, 0, 1366, 768);
    let win = rect(0, 0, 1366, 768);
    assert!(!is_fullscreen_window_candidate(
        "Chrome_WidgetWin_1",
        WS_CAPTION.0,
        true,
        win,
        mon,
    ));
}

#[test]
fn borderless_fullscreen_window_covering_monitor_is_fullscreen() {
    let mon = rect(0, 0, 1366, 768);
    let win = rect(0, 0, 1366, 768);
    assert!(is_fullscreen_window_candidate(
        "UnityWndClass",
        WS_POPUP.0,
        false,
        win,
        mon,
    ));
    assert!(is_fullscreen_window_candidate(
        "WindowsForms10.Window.8.app.0",
        WS_POPUP.0,
        true,
        win,
        mon,
    ));
}

#[test]
fn shell_and_alttab_overlays_are_never_treated_as_fullscreen() {
    let mon = rect(0, 0, 1366, 768);
    let win = rect(0, 0, 1366, 768);
    for cls in [
        "Progman",
        "WorkerW",
        "Shell_TrayWnd",
        "Shell_SecondaryTrayWnd",
        "MultitaskingViewFrame",
        "TaskListThumbnailWnd",
        "ForegroundStaging",
        "XamlExplorerHostIslandWindow",
        "NotifyIconOverflowWindow",
        "TopLevelWindowForOverflowXamlIsland",
        "Windows.UI.Core.CoreWindow",
    ] {
        assert!(
            !is_fullscreen_window_candidate(cls, WS_POPUP.0, false, win, mon),
            "{cls} must not hide MeoMeo"
        );
    }
}

#[test]
fn partial_window_is_not_fullscreen() {
    let mon = rect(0, 0, 1366, 768);
    let win = rect(10, 10, 1366, 768);
    assert!(!is_fullscreen_window_candidate(
        "UnityWndClass",
        WS_POPUP.0,
        false,
        win,
        mon,
    ));
}
