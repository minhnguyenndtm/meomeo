use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Vi,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    AppTitle,
    CallCatBack,
    SendCatRoaming,
    ToggleMusicNow,
    StopMusicNow,
    Size,
    IdleTime,
    Idle1Min,
    Idle3Min,
    Idle5Min,
    Idle10Min,
    IdleNever,
    DeskIdleBehavior,
    IdleModeMusicThenDoze,
    IdleModeMusicOnly,
    IdleModeDozeOnly,
    Skin,
    SkinBlack,
    SkinOrange,
    SkinWhite,
    SkinGrey,
    SkinTuxedo,
    SkinSiamese,
    SkinCalico,
    HeadAccessory,
    AccNone,
    AccGlasses,
    AccBeanie,
    AccBow,
    DeskProp,
    PropNone,
    PropCoffeeMug,
    PropMiniPlant,
    RoamZone,
    RoamZoneFullScreen,
    RoamZoneTaskbarEdge,
    Language,
    LangVi,
    LangEn,
    FullClickThrough,
    LaunchAtLogin,
    CheckForUpdates,
    Quit,
    UpdateChecking,
    UpdateUpToDate,
    UpdateAvailableTitle,
    UpdateAvailableBody,
    UpdateFailed,
    UpdateHashMismatch,
    SmartScreenTip,
    ClickThroughRestored,
    AutoHideFullscreen,
    Opacity,
    Opacity100,
    Opacity85,
    Opacity70,
    Opacity50,
    ShowKeyPopups,
    ShowKpmBadge,
    RgbKeyboardPulse,
    ResetPosition,
    SyncSystemAudio,
    PomodoroStart,
    PomodoroStop,
    PomodoroFocusDoneTitle,
    PomodoroFocusDoneBody,
    PomodoroBreakDoneTitle,
    PomodoroBreakDoneBody,
    CustomSkins,
    CustomSkinNone,
}

pub fn t(lang: Lang, key: Key) -> &'static str {
    match (lang, key) {
        (Lang::Vi, Key::AppTitle) => "MeoMeo",
        (Lang::En, Key::AppTitle) => "MeoMeo",

        (Lang::Vi, Key::CallCatBack) => "Gọi mèo về bàn phím",
        (Lang::En, Key::CallCatBack) => "Call cat back to desk",

        (Lang::Vi, Key::SendCatRoaming) => "Cho mèo đi dạo",
        (Lang::En, Key::SendCatRoaming) => "Send cat roaming",
        (Lang::Vi, Key::ToggleMusicNow) => "Đeo tai nghe ngay",
        (Lang::En, Key::ToggleMusicNow) => "Put on headphones now",
        (Lang::Vi, Key::StopMusicNow) => "Tháo tai nghe",
        (Lang::En, Key::StopMusicNow) => "Take off headphones",

        (Lang::Vi, Key::Size) => "Kích thước",
        (Lang::En, Key::Size) => "Size",

        (Lang::Vi, Key::IdleTime) => "Thời gian rảnh đi dạo",
        (Lang::En, Key::IdleTime) => "Idle before roaming",

        (Lang::Vi, Key::Idle1Min) => "1 phút",
        (Lang::En, Key::Idle1Min) => "1 minute",
        (Lang::Vi, Key::Idle3Min) => "3 phút",
        (Lang::En, Key::Idle3Min) => "3 minutes",
        (Lang::Vi, Key::Idle5Min) => "5 phút",
        (Lang::En, Key::Idle5Min) => "5 minutes",
        (Lang::Vi, Key::Idle10Min) => "10 phút",
        (Lang::En, Key::Idle10Min) => "10 minutes",
        (Lang::Vi, Key::IdleNever) => "Không bao giờ",
        (Lang::En, Key::IdleNever) => "Never",

        (Lang::Vi, Key::DeskIdleBehavior) => "Hành vi khi rảnh",
        (Lang::En, Key::DeskIdleBehavior) => "Desk idle behavior",
        (Lang::Vi, Key::IdleModeMusicThenDoze) => "Nghe nhạc rồi ngủ gật",
        (Lang::En, Key::IdleModeMusicThenDoze) => "Listen to music, then doze",
        (Lang::Vi, Key::IdleModeMusicOnly) => "Chỉ nghe nhạc",
        (Lang::En, Key::IdleModeMusicOnly) => "Music only",
        (Lang::Vi, Key::IdleModeDozeOnly) => "Chỉ ngủ gật (Zzz)",
        (Lang::En, Key::IdleModeDozeOnly) => "Doze only (Zzz)",

        (Lang::Vi, Key::Skin) => "Bộ lông (Skin)",
        (Lang::En, Key::Skin) => "Coat (Skin)",
        (Lang::Vi, Key::SkinBlack) => "Mèo đen cổ điển",
        (Lang::En, Key::SkinBlack) => "Classic Black",
        (Lang::Vi, Key::SkinOrange) => "Mèo cam",
        (Lang::En, Key::SkinOrange) => "Orange",
        (Lang::Vi, Key::SkinWhite) => "Mèo trắng",
        (Lang::En, Key::SkinWhite) => "White",
        (Lang::Vi, Key::SkinGrey) => "Mèo mướp xám",
        (Lang::En, Key::SkinGrey) => "Grey Tabby",
        (Lang::Vi, Key::SkinTuxedo) => "Mèo Tuxedo",
        (Lang::En, Key::SkinTuxedo) => "Tuxedo",
        (Lang::Vi, Key::SkinSiamese) => "Mèo Xiêm",
        (Lang::En, Key::SkinSiamese) => "Siamese",
        (Lang::Vi, Key::SkinCalico) => "Mèo tam thể",
        (Lang::En, Key::SkinCalico) => "Calico",

        (Lang::Vi, Key::HeadAccessory) => "Phụ kiện đầu",
        (Lang::En, Key::HeadAccessory) => "Head accessory",
        (Lang::Vi, Key::AccNone) => "Không đeo",
        (Lang::En, Key::AccNone) => "None",
        (Lang::Vi, Key::AccGlasses) => "Kính ngầu",
        (Lang::En, Key::AccGlasses) => "Glasses",
        (Lang::Vi, Key::AccBeanie) => "Mũ len",
        (Lang::En, Key::AccBeanie) => "Beanie",
        (Lang::Vi, Key::AccBow) => "Nơ xinh",
        (Lang::En, Key::AccBow) => "Ribbon bow",

        (Lang::Vi, Key::DeskProp) => "Đồ trên bàn",
        (Lang::En, Key::DeskProp) => "Desk prop",
        (Lang::Vi, Key::PropNone) => "Trống",
        (Lang::En, Key::PropNone) => "None",
        (Lang::Vi, Key::PropCoffeeMug) => "Ly cà phê",
        (Lang::En, Key::PropCoffeeMug) => "Coffee mug",
        (Lang::Vi, Key::PropMiniPlant) => "Chậu cây nhỏ",
        (Lang::En, Key::PropMiniPlant) => "Mini plant",

        (Lang::Vi, Key::RoamZone) => "Vùng đi dạo",
        (Lang::En, Key::RoamZone) => "Roam zone",
        (Lang::Vi, Key::RoamZoneFullScreen) => "Toàn màn hình",
        (Lang::En, Key::RoamZoneFullScreen) => "Full screen",
        (Lang::Vi, Key::RoamZoneTaskbarEdge) => "Dọc thanh Taskbar",
        (Lang::En, Key::RoamZoneTaskbarEdge) => "Along Taskbar",

        (Lang::Vi, Key::Language) => "Ngôn ngữ",
        (Lang::En, Key::Language) => "Language",
        (Lang::Vi, Key::LangVi) => "Tiếng Việt",
        (Lang::En, Key::LangVi) => "Tiếng Việt",
        (Lang::Vi, Key::LangEn) => "English",
        (Lang::En, Key::LangEn) => "English",

        (Lang::Vi, Key::FullClickThrough) => "Click xuyên hoàn toàn (Ctrl+Alt+Shift+M)",
        (Lang::En, Key::FullClickThrough) => "Full Click-Through (Ctrl+Alt+Shift+M)",

        (Lang::Vi, Key::LaunchAtLogin) => "Khởi động cùng Windows",
        (Lang::En, Key::LaunchAtLogin) => "Launch at login",

        (Lang::Vi, Key::CheckForUpdates) => "Kiểm tra cập nhật",
        (Lang::En, Key::CheckForUpdates) => "Check for updates",

        (Lang::Vi, Key::Quit) => "Thoát",
        (Lang::En, Key::Quit) => "Quit",

        (Lang::Vi, Key::UpdateChecking) => "Đang kiểm tra cập nhật...",
        (Lang::En, Key::UpdateChecking) => "Checking for updates...",
        (Lang::Vi, Key::UpdateUpToDate) => "Bạn đang dùng phiên bản mới nhất.",
        (Lang::En, Key::UpdateUpToDate) => "You are running the latest version.",
        (Lang::Vi, Key::UpdateAvailableTitle) => "Có bản cập nhật mới",
        (Lang::En, Key::UpdateAvailableTitle) => "Update available",
        (Lang::Vi, Key::UpdateAvailableBody) => "Đã có phiên bản mới. Tải và cài đặt ngay?",
        (Lang::En, Key::UpdateAvailableBody) => {
            "A new version is available. Download and install now?"
        }
        (Lang::Vi, Key::UpdateFailed) => "Không thể kiểm tra hoặc tải cập nhật.",
        (Lang::En, Key::UpdateFailed) => "Could not check or download update.",
        (Lang::Vi, Key::UpdateHashMismatch) => {
            "Cảnh báo: Mã kiểm tra SHA-256 không khớp. Đã hủy cập nhật."
        }
        (Lang::En, Key::UpdateHashMismatch) => {
            "Warning: SHA-256 checksum mismatch. Update aborted."
        }
        (Lang::Vi, Key::SmartScreenTip) => "Mẹo: Mọi tín hiệu phím chỉ xử lý trong bộ nhớ.",
        (Lang::En, Key::SmartScreenTip) => {
            "Tip: All keyboard input is processed strictly in memory."
        }
        (Lang::Vi, Key::ClickThroughRestored) => "Đã tắt chế độ click xuyên hoàn toàn.",
        (Lang::En, Key::ClickThroughRestored) => "Full Click-Through disabled.",

        (Lang::Vi, Key::AutoHideFullscreen) => "Tự ẩn khi toàn màn hình",
        (Lang::En, Key::AutoHideFullscreen) => "Auto-hide in fullscreen",

        (Lang::Vi, Key::Opacity) => "Độ mờ",
        (Lang::En, Key::Opacity) => "Opacity",
        (Lang::Vi, Key::Opacity100) => "100%",
        (Lang::En, Key::Opacity100) => "100%",
        (Lang::Vi, Key::Opacity85) => "85%",
        (Lang::En, Key::Opacity85) => "85%",
        (Lang::Vi, Key::Opacity70) => "70%",
        (Lang::En, Key::Opacity70) => "70%",
        (Lang::Vi, Key::Opacity50) => "50%",
        (Lang::En, Key::Opacity50) => "50%",

        (Lang::Vi, Key::ShowKeyPopups) => "Hiện phím bấm",
        (Lang::En, Key::ShowKeyPopups) => "Show key popups",

        (Lang::Vi, Key::ShowKpmBadge) => "Hiện tốc độ gõ (KPM)",
        (Lang::En, Key::ShowKpmBadge) => "Show typing speed (KPM)",

        (Lang::Vi, Key::RgbKeyboardPulse) => "Hiệu ứng đèn phím RGB",
        (Lang::En, Key::RgbKeyboardPulse) => "RGB keyboard pulse",

        (Lang::Vi, Key::ResetPosition) => "Đưa mèo về góc mặc định",
        (Lang::En, Key::ResetPosition) => "Reset desk position",

        (Lang::Vi, Key::SyncSystemAudio) => "Đồng bộ nhạc hệ thống",
        (Lang::En, Key::SyncSystemAudio) => "Sync with system audio",

        (Lang::Vi, Key::PomodoroStart) => "Bắt đầu Pomodoro (25/5)",
        (Lang::En, Key::PomodoroStart) => "Start Pomodoro (25/5)",
        (Lang::Vi, Key::PomodoroStop) => "Dừng Pomodoro",
        (Lang::En, Key::PomodoroStop) => "Stop Pomodoro",
        (Lang::Vi, Key::PomodoroFocusDoneTitle) => "Hết phiên tập trung!",
        (Lang::En, Key::PomodoroFocusDoneTitle) => "Focus session complete!",
        (Lang::Vi, Key::PomodoroFocusDoneBody) => "Mèo đi dạo nghỉ ngơi 5 phút nhé.",
        (Lang::En, Key::PomodoroFocusDoneBody) => "Time for a 5-minute break.",
        (Lang::Vi, Key::PomodoroBreakDoneTitle) => "Hết giờ nghỉ!",
        (Lang::En, Key::PomodoroBreakDoneTitle) => "Break is over!",
        (Lang::Vi, Key::PomodoroBreakDoneBody) => "Mèo đã quay lại bàn phím rồi.",
        (Lang::En, Key::PomodoroBreakDoneBody) => "MeoMeo is back at the desk.",

        (Lang::Vi, Key::CustomSkins) => "Skin tùy chỉnh",
        (Lang::En, Key::CustomSkins) => "Custom skins",
        (Lang::Vi, Key::CustomSkinNone) => "Mặc định (Dùng skin có sẵn)",
        (Lang::En, Key::CustomSkinNone) => "None (Use built-in skin)",
    }
}
