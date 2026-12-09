use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SkinId {
    #[default]
    Black,
    Orange,
    White,
    Grey,
    Tuxedo,
    Siamese,
    Calico,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HeadAccessory {
    #[default]
    None,
    Glasses,
    Beanie,
    Bow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DeskProp {
    #[default]
    None,
    CoffeeMug,
    MiniPlant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RoamZone {
    #[default]
    FullScreen,
    TaskbarEdge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DeskIdleMode {
    #[default]
    MusicThenDoze,
    MusicOnly,
    DozeOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomPalette {
    pub outline: [u8; 3],
    pub fur_dark: [u8; 3],
    pub fur_mid: [u8; 3],
    pub fur_light: [u8; 3],
    pub eye_dark: [u8; 3],
    pub eye_mid: [u8; 3],
    pub eye_bright: [u8; 3],
}

impl CustomPalette {
    pub fn from_toml_str(s: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenPos {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub lang: Lang,
    pub scale: f32,
    /// Minutes of inactivity before the cat leaves the desk to roam. 0 = Never.
    pub idle_minutes: u32,
    pub desk_idle_mode: DeskIdleMode,
    pub full_click_through: bool,
    pub launch_at_login: bool,
    pub auto_update_check: bool,
    pub last_update_check_epoch_days: u64,
    pub desk_pos: Option<ScreenPos>,
    pub skin: SkinId,
    pub auto_hide_fullscreen: bool,
    pub opacity: f32,
    pub show_key_popups: bool,
    pub show_kpm_badge: bool,
    pub rgb_keyboard_pulse: bool,
    pub head_accessory: HeadAccessory,
    pub desk_prop: DeskProp,
    pub roam_zone: RoamZone,
    pub sync_system_audio: bool,
    pub pomodoro_focus_mins: u32,
    pub pomodoro_break_mins: u32,
    pub custom_skin: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            lang: Lang::Vi,
            scale: 1.0,
            idle_minutes: 3,
            desk_idle_mode: DeskIdleMode::MusicThenDoze,
            full_click_through: false,
            launch_at_login: false,
            auto_update_check: true,
            last_update_check_epoch_days: 0,
            desk_pos: None,
            skin: SkinId::Black,
            auto_hide_fullscreen: false,
            opacity: 1.0,
            show_key_popups: true,
            show_kpm_badge: false,
            rgb_keyboard_pulse: true,
            head_accessory: HeadAccessory::None,
            desk_prop: DeskProp::None,
            roam_zone: RoamZone::FullScreen,
            sync_system_audio: false,
            pomodoro_focus_mins: 25,
            pomodoro_break_mins: 5,
            custom_skin: None,
        }
    }
}

impl Config {
    pub fn clamp(&mut self) {
        self.scale = self.scale.clamp(0.6, 1.5);
        if !self.opacity.is_finite() {
            self.opacity = 1.0;
        }
        self.opacity = self.opacity.clamp(0.4, 1.0);
        self.pomodoro_focus_mins = self.pomodoro_focus_mins.clamp(1, 120);
        self.pomodoro_break_mins = self.pomodoro_break_mins.clamp(1, 60);
    }

    pub fn from_toml_str(s: &str) -> Result<Self, toml::de::Error> {
        let mut cfg: Self = toml::from_str(s)?;
        cfg.clamp();
        Ok(cfg)
    }

    pub fn to_toml_string(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_toml_deserializes_with_v03_defaults() {
        let legacy = r#"
lang = "en"
scale = 1.25
idle_minutes = 5
skin = "orange"
"#;
        let cfg = Config::from_toml_str(legacy).expect("parse legacy config");
        assert_eq!(cfg.lang, Lang::En);
        assert!((cfg.scale - 1.25).abs() < f32::EPSILON);
        assert_eq!(cfg.idle_minutes, 5);
        assert_eq!(cfg.skin, SkinId::Orange);
        assert!(!cfg.auto_hide_fullscreen);
        assert!((cfg.opacity - 1.0).abs() < f32::EPSILON);
        assert!(cfg.show_key_popups);
        assert!(!cfg.show_kpm_badge);
        assert!(cfg.rgb_keyboard_pulse);
        assert!(!cfg.sync_system_audio);
        assert_eq!(cfg.pomodoro_focus_mins, 25);
        assert_eq!(cfg.pomodoro_break_mins, 5);
        assert!(cfg.custom_skin.is_none());
    }

    #[test]
    fn custom_palette_parses_from_toml() {
        let toml_str = r#"
outline = [10, 12, 16]
fur_dark = [40, 20, 60]
fur_mid = [90, 50, 130]
fur_light = [160, 120, 200]
eye_dark = [20, 60, 60]
eye_mid = [60, 180, 170]
eye_bright = [140, 240, 230]
"#;
        let pal = CustomPalette::from_toml_str(toml_str).expect("parse custom palette");
        assert_eq!(pal.fur_mid, [90, 50, 130]);
        assert_eq!(pal.eye_bright, [140, 240, 230]);
    }
}
